# TaigaSystemCloud · Developed by TaigaLabs

0.1.0-dev kaynak ağacına aday projelerden kod veya motor taşınmadı. JAR çalışma zamanını içermez. APK Android platform API'lerini kullanır. Android SDK ve Build Tools geliştirme araçlarıdır, pakete SDK kopyalanmaz. [SDK koşulları](https://developer.android.com/studio/terms).

Linux geliştirmede [Eclipse Temurin OpenJDK](https://adoptium.net/) 17 kullanıldı. Windows jpackage ile birlikte dağıtılacak OpenJDK runtime için GPLv2 + Classpath Exception ve modül bazlı üçüncü taraf şartları geçerlidir. Dağıtılan JDK sağlayıcısını doğrula, runtime/legal ağacını ve telifleri koru, ilgili kaynak erişimini ve yeniden dağıtım koşullarını yayın öncesinde kontrol et. Windows paketi henüz üretilmedi.

CI araçları actions/checkout ve actions/upload-artifact MIT, actionlint MIT. Uygulamayla paketlenmezler.

Özel depo yükümlülükleri kaldırmaz. MIT, BSD ve Apache bileşenlerinde telif ve lisansları, varsa gerekli NOTICE ve değişiklik bildirimlerini taşı. MPL kapsamındaki dosya değişiklikleri ve GPL kapsamındaki dağıtımlar için kaynak yükümlülüklerini kontrol et. AGPL değişikliklerinde ağ kullanıcılarına karşı kaynak sunma koşulları da doğabilir. Ayrı süreç kullanımı otomatik muafiyet değildir. Yayından önce gerçek dağıtım içeriğine göre incele.

## 0.2 geliştirme motoru

Iroh, Tokio, RustCrypto, zeroize, tempfile, anyhow ve rpassword lisans envanteri DEPENDENCIES.md içinde. Linux, Android ve Windows yerel motor çıktıları henüz dağıtıma hazırlanmadı. Windows çapraz derlemesi LLVM-MinGW libunwind içeriğini statik bağlar. Dağıtımdan önce LLVM istisnaları dahil araç zinciri bildirimlerini, Rust geçişli bağımlılıklarının telif ve lisans metinlerini gerçek hedef başına topla ve pakete dahil et. Bu özet yayın lisans paketinin yerini tutmaz.

0.3 Rust eklemelerinde iroh-blobs, cap-std, fs2, futures-util, socket2, jni, windows-sys ve serde_json MIT veya Apache-2.0 seçeneklerine sahip. BLAKE3 Apache-2.0 seçeneğine sahip. if-addrs MIT veya BSD-3-Clause. data-encoding ve tokio-util MIT. Flutter kaynaklarındaki ffi, mobile_scanner ve qr_flutter BSD tarzı lisanslar, file_picker MIT. Yayın öncesi gerçek geçişli paketler, platform kamera bileşenleri, lisans metinleri ve telifleri dahil edilmeli.

Restic v0.20.0 BSD-2-Clause. Windows yerel test klasörüne doğrulanmış motor eklendi. Yayın paketine upstream telif ve lisans dosyaları dahil edilmeli.

cargo-ndk 4.1.2 by Brendan Molloy is a build tool licensed under Apache-2.0 OR MIT. It is not bundled with the application.

rustix 1.1.6 için Apache-2.0 seçeneği kullanılır. Upstream lisans seçenekleri Apache-2.0 WITH LLVM-exception, Apache-2.0 ve MIT. Dağıtım öncesi upstream telifleri ve tam Apache-2.0 metni pakete eklenmeli.

### zip 9.9.0

The MIT License (MIT)

Copyright (c) 2014 Mathijs van de Nes

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

### zlib-rs 0.6.9

(C) 2024 Trifecta Tech Foundation

This software is provided 'as-is', without any express or implied
warranty. In no event will the authors be held liable for any damages
arising from the use of this software.

Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it
freely, subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not
   claim that you wrote the original software. If you use this software
   in a product, an acknowledgment in the product documentation would be
   appreciated but is not required.

2. Altered source versions must be plainly marked as such, and must not be
   misrepresented as being the original software.

3. This notice may not be removed or altered from any source distribution.

## 0.6

Daha önce kilitlenen bileşenlerden semver 1.0.28 ve reqwest 0.13.5 (MIT OR Apache-2.0), rustls 0.23.49 (Apache-2.0 OR ISC OR MIT) doğrudan kullanıma alındı. chacha20poly1305 0.10.1 STREAM özelliği açıldı. Dağıtımda bileşenlerin Cargo paketlerindeki özgün LICENSE ve telif metinlerini de ekle.

### NectarLink
The NectarLink contributors · thtbee/nectarlink bd0be0014c7096b74abb6b64bc2fdd147576e3f4. core/nectarlink-actions/src/ratelimit.rs ve def.rs içindeki RateClass birleştirilip engine/src/app/ratelimit.rs olarak uyarlandı. Bu dosya [MPL 2.0](engine/licenses/NectarLink-MPL-2.0.txt) kapsamındadır. Dağıtımda alıcılara bu dosyanın güncel kaynak biçimini, bildirimleri ve lisansı erişilebilir olarak sun. Özel repo bağlantısı tek başına yeterli değildir.

### scrcpy
Copyright (C) 2018 Genymobile
Copyright (C) 2018-2026 Romain Vimont

[Apache License 2.0](engine/licenses/scrcpy-Apache-2.0.txt). VideoCodec.kt adapts SurfaceEncoder.createFormat from Genymobile/scrcpy 3d624f8bab1295f3e8afc104296024128f62189a. TaigaLabs changed resolution, frame target, bit rate and latency settings and uses the public MediaProjection session. No scrcpy server is bundled.

### PhoneBox
Copyright (c) 2026 Ersin KOÇ. [MIT License](engine/licenses/PhoneBox-MIT.txt).
engine/src/app/dashboard.rs is a TaigaLabs Rust adaptation of gridForViewport, portraitLayout, portraitSize and widget-based demand checks from ersinkoc/phonebox 2c455b7d5cbb70f9d54258d0053ba67972e00178.

### Tether and FFmpeg

The local Windows test build also loads libswresample 5 through libavcodec 61 from the same shared LGPL build. The same FFmpeg distribution obligations apply.
Copyright (c) 2026 Nick Chapman. [MIT license](engine/licenses/Tether-MIT.txt).
TaigaLabs adapted the Tether vendor selection, encoder options, Annex B splitting and keyframe draining to C++ in ui/native/windows/taiga_codec.h.

Windows video uses external shared FFmpeg libraries (libavcodec, libavutil, libswscale). No FFmpeg binaries are included in this repository. Only use a verified LGPL-compatible configuration for distribution. Provide the corresponding library source, build and modification information, copyright and license texts, and allow replacement and reverse engineering for debugging library modifications. Do not distribute the test host's GPL build. Patent rights must be evaluated separately.

NectarLink contributors, revision bd0be0014c7096b74abb6b64bc2fdd147576e3f4. engine/src/app/otp.rs contains the core OTP detector and tests, formatted for this project. engine/src/app/clipboard.rs adapts core/nectarlink-core/src/clipboard_history.rs for text only, with TaigaLabs storage, key protection, transport and policy changes. Both files are covered by [MPL 2.0](engine/licenses/NectarLink-MPL-2.0.txt). Make their corresponding source, notices and license available to recipients upon distribution.

Additional MIT adaptations from PhoneBox (Copyright (c) 2026 Ersin KOÇ) in ui/native/windows/taiga_audio.h and engine/src/app/deck.rs. Sources are AudioControl.cs, ControlDeck.Native.cs, MacroFlow.cs and MacroConditionTests.cs. See [MIT terms](engine/licenses/PhoneBox-MIT.txt).

Tether Audio · Copyright (c) 2026 Nick Chapman. [MIT metni](engine/licenses/Tether-MIT.txt) playback.rs, sound_mix.rs ve taiga_sound.h uyarlamalarına da uygulanır. Kaynak ve dağıtımda bildirim korunmalıdır.

PhoneBox MIT (Copyright (c) 2026 Ersin KOÇ) also covers the adaptations in `ui/native/windows/taiga_health.h` and `engine/src/app/{health,sync}.rs`. See [full terms](engine/licenses/PhoneBox-MIT.txt).
