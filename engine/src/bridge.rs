//! Small UTF-8 JSON command ABI. Secrets never cross the Dart boundary.
use crate::{app::Node, session::Session};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    ffi::{CStr, CString, c_char},
    path::PathBuf,
    sync::{Arc, OnceLock},
};
use tokio::{
    runtime::Runtime,
    sync::{Mutex, OnceCell},
};
use zeroize::Zeroizing;

static RUNTIME: OnceLock<Runtime> = OnceLock::new();
static NODE: OnceCell<Arc<Node>> = OnceCell::const_new();
static READY: Mutex<Option<Credentials>> = Mutex::const_new(None);
struct Credentials {
    home: PathBuf,
    password: Zeroizing<String>,
    create: bool,
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_tr_taigalabs_cloud_MainActivity_prepare(
    mut env: jni::JNIEnv,
    _: jni::objects::JObject,
    dir: jni::objects::JString,
    secret: jni::objects::JByteArray,
    create: jni::sys::jboolean,
) -> jni::sys::jboolean {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<()> {
        if NODE.get().is_some() {
            return Ok(());
        }
        let home = PathBuf::from(String::from(env.get_string(&dir)?));
        let key = Zeroizing::new(env.convert_byte_array(secret)?);
        ensure!(
            key.len() == 32 && home.is_absolute(),
            "Platform anahtarı geçersiz"
        );
        let password = Zeroizing::new(data_encoding::HEXLOWER.encode(&key));
        *READY.blocking_lock() = Some(Credentials {
            home,
            password,
            create: create != 0,
        });
        Ok(())
    }))
    .is_ok_and(|r| r.is_ok()) as u8
}

#[cfg(windows)]
mod dpapi {
    use super::*;
    use chacha20poly1305::aead::{OsRng, rand_core::RngCore};
    use std::{
        fs,
        io::Write,
        ptr::{null, null_mut},
    };
    use windows_sys::Win32::{Foundation::LocalFree, Security::Cryptography::*};
    use zeroize::Zeroize;
    fn protect(input: &[u8], encrypt: bool) -> Result<Zeroizing<Vec<u8>>> {
        ensure!(!input.is_empty() && input.len() <= 8192, "Anahtar boyutu");
        let source = CRYPT_INTEGER_BLOB {
            cbData: input.len() as u32,
            pbData: input.as_ptr().cast_mut(),
        };
        let mut out = CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: null_mut(),
        };
        // User scope only. DPAPI allocates the result with LocalAlloc.
        unsafe {
            let ok = if encrypt {
                CryptProtectData(
                    &source,
                    null(),
                    null(),
                    null(),
                    null(),
                    CRYPTPROTECT_UI_FORBIDDEN,
                    &mut out,
                )
            } else {
                CryptUnprotectData(
                    &source,
                    null_mut(),
                    null(),
                    null(),
                    null(),
                    CRYPTPROTECT_UI_FORBIDDEN,
                    &mut out,
                )
            };
            if ok == 0 {
                return Err(std::io::Error::last_os_error().into());
            }
            let buf = std::slice::from_raw_parts_mut(out.pbData, out.cbData as usize);
            let copy = Zeroizing::new(buf.to_vec());
            buf.zeroize();
            LocalFree(out.pbData.cast());
            Ok(copy)
        }
    }
    pub(super) fn credentials() -> Result<Credentials> {
        let home = PathBuf::from(std::env::var_os("LOCALAPPDATA").context("Uygulama dizini yok")?)
            .join("TaigaLabs/TaigaSystemCloud");
        fs::create_dir_all(&home)?;
        let file = home.join("device.key");
        let create = !file.try_exists()?;
        let key = if create {
            ensure!(!home.join("device.tsc").try_exists()?, "Anahtar eksik");
            let mut key = Zeroizing::new(vec![0; 32]);
            OsRng
                .try_fill_bytes(&mut key)
                .map_err(|_| anyhow::anyhow!("Rastgele veri yok"))?;
            let mut tmp = tempfile::NamedTempFile::new_in(&home)?;
            tmp.write_all(&protect(&key, true)?)?;
            tmp.as_file().sync_all()?;
            tmp.persist_noclobber(file)?;
            key
        } else {
            protect(&fs::read(file)?, false)?
        };
        ensure!(key.len() == 32, "Anahtar boyutu");
        Ok(Credentials {
            home,
            password: Zeroizing::new(data_encoding::HEXLOWER.encode(&key)),
            create,
        })
    }
}

async fn start(cmd: &Value) -> Result<Value> {
    let mut ready = READY.lock().await;
    #[cfg(windows)]
    if ready.is_none() {
        *ready = Some(dpapi::credentials()?);
    }
    let creds = ready.as_mut().context("Güvenli cihaz deposu açılamadı")?;
    let path = creds.home.join("device.tsc");
    ensure!(
        creds.create || path.try_exists()?,
        "Kasa bulunamadı, yeni kimlik oluşturulmadı"
    );
    let mut session = Session::open(path, creds.password.clone(), creds.create)?;
    creds.create = false;
    if let Some(code) = session.authenticate(
        cmd["mode"].as_str().unwrap_or("login"),
        cmd["password"].as_str().context("Parola gerekli")?,
        cmd["recovery"].as_str().unwrap_or(""),
    )? {
        return Ok(json!(code));
    }
    let node = Node::start(
        session,
        creds.home.clone(),
        cmd["relay"].as_str().unwrap_or(""),
    )
    .await?;
    #[cfg(target_os = "android")]
    let _ = node.cleanup_saf();
    ensure!(NODE.set(node).is_ok(), "Açık oturum var");
    *ready = None;
    Ok(Value::Null)
}
fn dispatch(input: &[u8]) -> Result<Value> {
    ensure!(input.len() < 16384, "İstek sınırı");
    let cmd: Value = serde_json::from_slice(input)?;
    let runtime = RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .worker_threads(2)
            .build()
            .expect("runtime")
    });
    runtime.block_on(async {
        {
            if cmd["op"] == "start" {
                if let Some(node) = NODE.get() {
                    node.reauthenticate(cmd["password"].as_str().context("Parola gerekli")?)?;
                    return Ok(Value::Null);
                }
                return start(&cmd).await;
            }
            let node = NODE.get().context("Önce yönetici oturumunu açın")?;
            node.command(cmd).await
        }
    })
}

/// # Safety
/// Input must be a live, NUL-terminated UTF-8 string for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn taiga_request(input: *const c_char) -> *mut c_char {
    let value = std::panic::catch_unwind(|| {
        if input.is_null() {
            return json!({"error":"Boş istek"});
        }
        match dispatch(unsafe { CStr::from_ptr(input) }.to_bytes()) {
            Ok(v) => json!({"result":v}),
            Err(e) => json!({"error":e.to_string()}),
        }
    })
    .unwrap_or_else(|_| json!({"error":"Motor hatası"}));
    CString::new(value.to_string()).unwrap().into_raw()
}
/// # Safety
/// Pass a result returned by taiga_request exactly once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn taiga_free(value: *mut c_char) {
    if !value.is_null() {
        drop(unsafe { CString::from_raw(value) })
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_tr_taigalabs_cloud_ProjectionService_begin(
    mut env: jni::JNIEnv,
    _: jni::objects::JObject,
    peer: jni::objects::JString,
    pointer: jni::sys::jboolean,
) -> jni::sys::jboolean {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<()> {
        let id = String::from(env.get_string(&peer)?).parse()?;
        let node = NODE.get().context("Motor kapalı")?;
        node.start_screen(id)?;
        if pointer != 0 {
            node.allow_pointer(id, false)?;
        }
        Ok(())
    }))
    .is_ok_and(|r| r.is_ok()) as u8
}
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_tr_taigalabs_cloud_ProjectionService_frame(
    env: jni::JNIEnv,
    _: jni::objects::JObject,
    bytes: jni::objects::JByteArray,
) -> jni::sys::jboolean {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<()> {
        NODE.get()
            .context("Motor kapalı")?
            .screen_image(env.convert_byte_array(bytes)?)
    }))
    .is_ok_and(|r| r.is_ok()) as u8
}
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_tr_taigalabs_cloud_ProjectionService_end(
    _: jni::JNIEnv,
    _: jni::objects::JObject,
) {
    let _ = std::panic::catch_unwind(|| {
        if let Some(node) = NODE.get() {
            node.stop_screen()
        }
    });
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_tr_taigalabs_cloud_ProjectionService_pollGesture(
    env: jni::JNIEnv,
    _: jni::objects::JObject,
) -> jni::sys::jstring {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let node = NODE.get()?;
        let event = if node.viewer().is_none() {
            String::from("stop")
        } else {
            node.take_input()?.to_string()
        };
        Some(env.new_string(event).ok()?.into_raw())
    }))
    .ok()
    .flatten()
    .unwrap_or(std::ptr::null_mut())
}

// Only the in-process Windows capture adapter calls this ABI. No peer request
// can open a sharing session or read the local input queue.
#[cfg(any(windows, test))]
mod desktop_capture {
    use super::*;
    #[repr(C)]
    pub struct Action {
        points: [i32; 4],
        text: [u16; 257],
    }
    pub(super) fn action(event: &Value) -> Option<Action> {
        let mut out = Action {
            points: [0; 4],
            text: [0; 257],
        };
        if let Some(text) = event["text"].as_str() {
            if text.len() > 256 || text.is_empty() || text.chars().any(char::is_control) {
                return None;
            }
            for (out, ch) in out.text.iter_mut().zip(text.encode_utf16()) {
                *out = ch;
            }
        } else {
            for (i, point) in out.points.iter_mut().enumerate() {
                let value = event["points"][i].as_u64()?;
                if !(1..10000).contains(&value) {
                    return None;
                }
                *point = value as i32;
            }
        }
        Some(out)
    }
    /// # Safety
    /// The caller supplies exactly 64 readable bytes of hexadecimal endpoint id.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn taiga_cast_begin(peer: *const u8, interactive: u8) -> u8 {
        std::panic::catch_unwind(|| -> Option<()> {
            if peer.is_null() {
                return None;
            }
            let id = std::str::from_utf8(unsafe { std::slice::from_raw_parts(peer, 64) })
                .ok()?
                .parse()
                .ok()?;
            let node = NODE.get()?;
            node.start_screen(id).ok()?;
            if interactive == 1 {
                node.allow_pointer(id, true).ok()?;
            }
            Some(())
        })
        .is_ok_and(|v| v.is_some()) as u8
    }
    /// # Safety
    /// The locally approved id is exactly 64 readable bytes.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn taiga_sound_begin(peer: *const u8) -> u64 {
        std::panic::catch_unwind(|| -> Option<u64> {
            if peer.is_null() {
                return None;
            }
            let id = std::str::from_utf8(unsafe { std::slice::from_raw_parts(peer, 64) })
                .ok()?
                .parse()
                .ok()?;
            NODE.get()?.allow_audio(id).ok()
        })
        .ok()
        .flatten()
        .unwrap_or(0)
    }
    /// # Safety
    /// Null probes for a subscriber. Otherwise pcm points to 960 bytes.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn taiga_sound_pcm(serial: u64, pcm: *const u8) -> u8 {
        std::panic::catch_unwind(|| {
            let data = if pcm.is_null() {
                &[][..]
            } else {
                unsafe { std::slice::from_raw_parts(pcm, 960) }
            };
            NODE.get().is_some_and(|n| n.system_audio(serial, data))
        })
        .unwrap_or(false) as u8
    }
    thread_local! {
        static CONVERTER:std::cell::RefCell<Option<(u64,crate::app::sound_mix::Converter)>>=const{std::cell::RefCell::new(None)};
    }
    /// # Safety
    /// A null buffer starts a converter on this capture thread. Otherwise
    /// bytes points to len readable bytes in the negotiated device format.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn taiga_sound_mix(
        serial: u64,
        kind: u32,
        channels: u32,
        hz: u32,
        bytes: *const u8,
        len: usize,
    ) -> u8 {
        std::panic::catch_unwind(|| {
            CONVERTER.with(|slot| {
                let mut context = slot.borrow_mut();
                if bytes.is_null() {
                    *context = crate::app::sound_mix::Converter::new(kind, channels as usize, hz)
                        .map(|c| (serial, c));
                    return context.is_some();
                }
                if len > 1_536_000 {
                    return false;
                }
                let Some((current, mix)) = context.as_mut() else {
                    return false;
                };
                *current == serial
                    && mix.feed(unsafe { std::slice::from_raw_parts(bytes, len) }, |p| {
                        NODE.get().is_some_and(|n| n.system_audio(serial, p))
                    })
            })
        })
        .unwrap_or(false) as u8
    }
    /// # Safety
    /// The local capture worker owns the complete packet for this call.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn taiga_video_packet(data: *const u8, len: usize) -> u8 {
        std::panic::catch_unwind(|| -> Option<()> {
            if data.is_null() || !(2..=2 * 1024 * 1024).contains(&len) {
                return None;
            }
            NODE.get()?
                .video_packet(unsafe { std::slice::from_raw_parts(data, len) }.to_vec())
                .ok()
        })
        .is_ok_and(|v| v.is_some()) as u8
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn taiga_video_feedback() -> i32 {
        std::panic::catch_unwind(|| NODE.get().map_or(-1, |node| node.video_feedback()))
            .unwrap_or(-1)
    }

    /// # Safety
    /// Peer points at exactly 64 readable hex bytes. The callback runs on this
    /// thread only, cannot retain the packet, and must remain valid until return.
    /// A null packet checks whether the local viewing window is still open.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn taiga_av_receive(
        peer: *const u8,
        audio: u8,
        render: extern "C" fn(*const u8, usize) -> u8,
    ) -> u8 {
        std::panic::catch_unwind(|| -> Result<()> {
            ensure!(!peer.is_null(), "Kimlik gerekli");
            let id =
                std::str::from_utf8(unsafe { std::slice::from_raw_parts(peer, 64) })?.parse()?;
            let node = NODE.get().context("Oturum yok")?;
            RUNTIME.get().context("Motor yok")?.block_on(async {
                let video = node.receive_video(id, audio != 0, |packet| {
                    ensure!(render(packet.as_ptr(), packet.len()) == 1, "İzleme durdu");
                    Ok(())
                });
                let closed = async {
                    while render(std::ptr::null(), 0) == 1 {
                        tokio::time::sleep(std::time::Duration::from_millis(125)).await;
                    }
                };
                tokio::select! {biased; _=closed=>Ok(()), result=video=>result}
            })
        })
        .is_ok_and(|v| v.is_ok()) as u8
    }

    /// # Safety
    /// data must reference a readable JPEG buffer of len bytes during this call.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn taiga_cast_frame(data: *const u8, len: usize) -> u8 {
        std::panic::catch_unwind(|| -> Option<()> {
            if data.is_null() || len > 650_000 {
                return None;
            }
            NODE.get()?
                .screen_image(unsafe { std::slice::from_raw_parts(data, len) }.to_vec())
                .ok()
        })
        .is_ok_and(|v| v.is_some()) as u8
    }
    /// # Safety
    /// out must be an aligned writable Action. -1 stops capture immediately.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn taiga_cast_poll(out: *mut Action) -> i32 {
        std::panic::catch_unwind(|| {
            let Some(node) = NODE.get() else {
                return -1;
            };
            if out.is_null() || node.viewer().is_none() {
                return -1;
            }
            let Some(event) = node.take_input().and_then(|v| action(&v)) else {
                return 0;
            };
            unsafe { out.write(event) };
            1
        })
        .unwrap_or(-1)
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn taiga_cast_stop() {
        let _ = std::panic::catch_unwind(|| {
            if let Some(node) = NODE.get() {
                node.stop_screen()
            }
        });
    }
    #[test]
    fn windows_input_layout() {
        assert_eq!(std::mem::size_of::<Action>(), 532);
        assert!(action(&json!({"text":"a\nb"})).is_none());
        let a = action(&json!({"text":"Türkçe"})).unwrap();
        assert_eq!(String::from_utf16(&a.text[..6]).unwrap(), "Türkçe");
        assert_eq!(a.text[6], 0);
        assert!(action(&json!({"points":[120,0,90,400]})).is_none());
    }
}

// Both OS readers share this request builder. Never pass an operation supplied
// by a codec, Flutter caller or peer through to the command dispatcher.
fn media_request(text: &[u8], offset: u64, count: usize) -> Result<Value> {
    ensure!(
        text.len() < 16384 && (1..=262144).contains(&count),
        "Okuma sınırı"
    );
    let source: Value = serde_json::from_slice(text)?;
    let total = source["bytes"].as_u64().context("Boyut yok")?;
    ensure!(
        offset < total && source["stamp"].is_string() && source["path"].is_string(),
        "Geçersiz okuma"
    );
    let mut req = json!({"op":"local","action":"range","path":source["path"],"area":source["area"],"stamp":source["stamp"],"offset":offset,"count":count});
    if !source["peer"].is_null() {
        ensure!(
            source["peer"].is_string() && source["epoch"].is_string(),
            "Paylaşımı yenileyin"
        );
        req["op"] = json!("range");
        req["peer"] = source["peer"].clone();
        req["epoch"] = source["epoch"].clone();
    }
    req["bytes"] = json!(total);
    Ok(req)
}

fn read_media(text: &[u8], offset: u64, count: usize) -> Result<Vec<u8>> {
    let req = media_request(text, offset, count)?;
    let result = dispatch(&serde_json::to_vec(&req)?)?;
    decode_media(&req, &result, offset, count)
}

fn decode_media(req: &Value, result: &Value, offset: u64, count: usize) -> Result<Vec<u8>> {
    ensure!(req["bytes"] == result["bytes"], "Boyut değişti");
    let total = result["bytes"].as_u64().context("Boyut yok")?;
    let expected = total
        .checked_sub(offset)
        .context("Konum yok")?
        .min(count as u64) as usize;
    ensure!(result["stamp"] == req["stamp"], "Dosya değişti");
    let data = result["data"].as_str().context("Veri yok")?;
    ensure!(
        data.len() == data_encoding::BASE64.encode_len(expected),
        "Veri sınırı"
    );
    let bytes = data_encoding::BASE64.decode(data.as_bytes())?;
    ensure!(bytes.len() == expected, "Eksik veri");
    Ok(bytes)
}

/// # Safety
/// The request is a live NUL-terminated UTF-8 string. The caller exclusively
/// owns a writable buffer of at least count bytes for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn taiga_read_media(
    request: *const c_char,
    offset: u64,
    output: *mut u8,
    count: u32,
) -> i32 {
    if request.is_null() || output.is_null() {
        return -1;
    }
    std::panic::catch_unwind(|| {
        let Ok(bytes) = read_media(
            unsafe { CStr::from_ptr(request) }.to_bytes(),
            offset,
            count as usize,
        ) else {
            return -1;
        };
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), output, bytes.len()) };
        bytes.len() as i32
    })
    .unwrap_or(-1)
}

#[test]
fn media_dispatch_scope() -> Result<()> {
    let mut source = json!({"op":"edit","action":"trash","path":"a.pdf","bytes":32768,"stamp":"abc","area":"workspace","peer":"peer"});
    let read = |v: &Value, offset, n| media_request(v.to_string().as_bytes(), offset, n);
    assert!(read(&source, 0, 64).is_err());
    source["epoch"] = json!("one");
    let cmd = read(&source, 200, 1024)?;
    assert_eq!(cmd["op"], "range");
    assert_eq!(cmd["action"], "range");
    assert_eq!(cmd["epoch"], "one");
    assert!(read(&source, 0, 262145).is_err());
    assert!(read(&source, u64::MAX, 64).is_err());
    source["peer"] = Value::Null;
    let local = read(&source, 0, 64)?;
    assert_eq!(local["op"], "local");
    assert!(local["epoch"].is_null());
    let mut response = json!({"bytes":32768,"data":"QUJD","stamp":"abc"});
    assert_eq!(decode_media(&local, &response, 32765, 4096)?, b"ABC");
    assert!(decode_media(&local, &response, 32765, 2).is_err());
    response["stamp"] = json!("changed");
    assert!(decode_media(&local, &response, 32765, 4096).is_err());
    response["bytes"] = json!(1);
    response["stamp"] = json!("abc");
    assert!(decode_media(&local, &response, 0, 3).is_err());
    Ok(())
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_tr_taigalabs_cloud_MediaReader_readRange(
    mut env: jni::JNIEnv,
    _: jni::objects::JObject,
    request: jni::objects::JString,
) -> jni::sys::jbyteArray {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<_> {
        let text = String::from(env.get_string(&request)?);
        let params: Value = serde_json::from_str(&text)?;
        let bytes = read_media(
            text.as_bytes(),
            params["offset"].as_u64().context("Konum")?,
            usize::try_from(params["count"].as_u64().context("Boyut")?)?,
        )?;
        Ok(env.byte_array_from_slice(&bytes)?.into_raw())
    }))
    .ok()
    .and_then(Result::ok)
    .unwrap_or(std::ptr::null_mut())
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_tr_taigalabs_cloud_ProjectionService_packet(
    env: jni::JNIEnv,
    _: jni::objects::JObject,
    data: jni::objects::JByteArray,
) -> jni::sys::jboolean {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<()> {
        ensure!(
            env.get_array_length(&data)? <= 2 * 1024 * 1024,
            "Video sınırı"
        );
        NODE.get()
            .context("Oturum yok")?
            .video_packet(env.convert_byte_array(data)?)
    }))
    .is_ok_and(|r| r.is_ok()) as u8
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_tr_taigalabs_cloud_VideoViewer_receive(
    mut env: jni::JNIEnv,
    viewer: jni::objects::JObject,
    peer: jni::objects::JString,
    audio: jni::sys::jboolean,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<()> {
        let id = String::from(env.get_string(&peer)?).parse()?;
        let node = NODE.get().context("Oturum yok")?;
        RUNTIME
            .get()
            .context("Motor yok")?
            .block_on(node.receive_video(id, audio != 0, |packet| {
                let array = env.auto_local(jni::objects::JObject::from(
                    env.byte_array_from_slice(packet)?,
                ));
                let ok = env
                    .call_method(
                        &viewer,
                        "consume",
                        "([B)Z",
                        &[jni::objects::JValue::Object(&array)],
                    )?
                    .z()?;
                ensure!(ok, "İzleme durdu");
                Ok(())
            }))
    }));
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_tr_taigalabs_cloud_ProjectionService_feedback(
    _: jni::JNIEnv,
    _: jni::objects::JObject,
) -> jni::sys::jint {
    std::panic::catch_unwind(|| NODE.get().map_or(-1, |node| node.video_feedback())).unwrap_or(-1)
}

#[cfg(target_os = "android")]
mod documents {
    use super::*;
    use jni::{
        JNIEnv,
        objects::{JByteArray, JObject, JString},
        sys::{jboolean, jint, jstring},
    };
    use std::{fs::File, os::fd::BorrowedFd};

    // Called synchronously inside ParcelFileDescriptor.use. The descriptor
    // never comes from a JSON command, a peer, or a Flutter method argument.
    unsafe fn duplicate(fd: jint) -> Result<File> {
        ensure!(fd >= 0, "Dosya kapalı");
        Ok(File::from(
            unsafe { BorrowedFd::borrow_raw(fd) }.try_clone_to_owned()?,
        ))
    }

    #[unsafe(no_mangle)]
    pub unsafe extern "system" fn Java_tr_taigalabs_cloud_TreeAccess_importDocument(
        mut env: JNIEnv,
        _: JObject,
        fd: jint,
        name: JString,
        size: jni::sys::jlong,
    ) -> jboolean {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<()> {
            let node = NODE.get().context("Oturum kapalı")?;
            let name = String::from(env.get_string(&name)?);
            let file = unsafe { duplicate(fd)? };
            node.cleanup_saf()?;
            node.import_saf(file, &name, u64::try_from(size).ok())
        }))
        .is_ok_and(|r| r.is_ok()) as u8
    }
    #[unsafe(no_mangle)]
    pub unsafe extern "system" fn Java_tr_taigalabs_cloud_VaultDocuments_stage(
        mut env: JNIEnv,
        _: JObject,
        ticket: JString,
        fd: jint,
        name: JString,
        password: JByteArray,
        encrypt: jboolean,
    ) -> jstring {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<jstring> {
            let node = NODE.get().context("Oturum kapalı")?;
            let token = String::from(env.get_string(&ticket)?);
            let name = String::from(env.get_string(&name)?);
            let pass = Zeroizing::new(env.convert_byte_array(password)?);
            let title = node.stage_document(
                token,
                unsafe { duplicate(fd)? },
                &name,
                std::str::from_utf8(&pass)?,
                encrypt != 0,
            )?;
            Ok(env.new_string(title)?.into_raw())
        }))
        .ok()
        .and_then(Result::ok)
        .unwrap_or(std::ptr::null_mut())
    }
    #[unsafe(no_mangle)]
    pub unsafe extern "system" fn Java_tr_taigalabs_cloud_VaultDocuments_finish(
        mut env: JNIEnv,
        _: JObject,
        ticket: JString,
        fd: jint,
    ) -> jboolean {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<()> {
            let node = NODE.get().context("Oturum kapalı")?;
            let token = String::from(env.get_string(&ticket)?);
            node.finish_document(
                &token,
                if fd < 0 {
                    None
                } else {
                    Some(unsafe { duplicate(fd)? })
                },
            )
        }))
        .is_ok_and(|r| r.is_ok()) as u8
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_tr_taigalabs_cloud_ProjectionService_soundBegin(
    mut env: jni::JNIEnv,
    _: jni::objects::JObject,
    peer: jni::objects::JString,
) -> jni::sys::jlong {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<u64> {
        let id = String::from(env.get_string(&peer)?).parse()?;
        NODE.get().context("Kapalı")?.allow_audio(id)
    }))
    .ok()
    .and_then(Result::ok)
    .unwrap_or(0) as i64
}
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_tr_taigalabs_cloud_ProjectionService_soundPcm(
    env: jni::JNIEnv,
    _: jni::objects::JObject,
    serial: jni::sys::jlong,
    pcm: jni::objects::JByteArray,
) -> jni::sys::jboolean {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<bool> {
        let node = NODE.get().context("Kapalı")?;
        if pcm.is_null() {
            return Ok(node.system_audio(serial as u64, &[]));
        }
        ensure!(env.get_array_length(&pcm)? == 960, "Ses boyutu");
        Ok(node.system_audio(serial as u64, &env.convert_byte_array(pcm)?))
    }))
    .is_ok_and(|r| matches!(r, Ok(true))) as u8
}

// Exercise the real process-wide ABI in a dedicated test process.
#[cfg(test)]
pub(crate) fn attach_media_test(node: Arc<Node>) -> Result<()> {
    ensure!(NODE.set(node).is_ok(), "Occupied test runtime");
    Ok(())
}
