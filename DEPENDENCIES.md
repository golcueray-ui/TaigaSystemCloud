# Bileşen değerlendirmesi · 2026-12-11

## Yerel derleme · 2026-12-12

- `ui/pubspec.lock` Flutter 3.50.3 ve Dart 3.14.3 ile çözüldü. 43 pub.dev girdisi ve 5 SDK girdisi var. Doğrudan Dart bağımlılıkları değişmedi.
- [FFmpeg Windows](https://github.com/FFmpeg-Builds/FFmpeg-Builds/releases/tag/autobuild-2026-07-31-14-10) n7.1.5-12-g1fdbca85aa win64-lgpl-shared-7.1, SHA-256 `0f376f96fb38554ccefb1b2ae9c7c6a7b351f0e60a372b38262c320e8392c5d0`. Paylaşımlı, statik kapalı, GPL ve nonfree etkin değil. MSVC dumpbin ile avcodec → swresample bağımlılığı doğrulandı. Dört DLL toplam yaklaşık 67 MiB. Yalnız yerel deneme, güvenlik ve lisans incelemesi tamamlanmadan dağıtılmamalı.
- [Restic 0.20.0](https://github.com/restic/restic/releases/tag/v0.20.0) Windows amd64 ZIP, SHA-256 `bba9061c3dce081701ab353ec8cb73a78be73b71a538aad560f2d1067602b7fe`. SHA256SUMS imzası [yayıncı anahtarı](https://restic.readthedocs.io/en/stable/020_installation.html) ile doğrulandı. Yerel EXE yaklaşık 38 MiB.
- [cargo-ndk 4.1.2](https://github.com/bbqsrc/cargo-ndk/releases/tag/v4.1.2) Windows MSVC x64, Brendan Molloy, MIT veya Apache-2.0. Yayıncı arşivi SHA-256 `e2687c647748a8fb1c06981a4fc39376a5b5f640474db3f73de7ae247b7c55e0`. Yalnız geliştirme aracı, pakete girmez.

0.1 grafik istemcilerinde harici motor veya Maven paketi yok. 0.2 Rust motorunun gerçek bağımlılıkları aşağıda ayrıca kayıtlı. Derleme girdileri BUILD.md ve scripts/bootstrap-linux.sh içinde sabit. CI eylemleri commit SHA ile sabit. Aşağıdakiler entegrasyon öncesi araştırmadır.

GitHub REST üzerinden 21 deponun varsayılan dalı, son gönderimi, lisans tanıması ve yayımlanmış güvenlik duyuruları kontrol edildi. Her biri için yapı manifesti okundu. Hiçbiri arşivlenmiş görünmedi. Tarih son gönderimdir, kararlılık ölçüsü değildir. Lisanslar ön inceleme düzeyindedir. Her dosyanın, alt modülün ve geçişli bağımlılığın denetimi, gerçek performans ve paket boyutu ölçümü bekliyor. W Windows, A Android anlamındadır.

| Depo · son gönderim (2026) | Lisans göstergesi | Entegrasyon, platform ve karar |
|---|---|---|
| [rustdesk/rustdesk](https://github.com/rustdesk/rustdesk) 12-11 | AGPL-3.0 | W/A ekran ve giriş. 1.5.5 Rust/Flutter, codec ve yerel kütüphaneler. Fork güncellemeleri yüksek maliyetli. Referans. |
| [rustdesk/rustdesk-server](https://github.com/rustdesk/rustdesk-server) 12-05 | AGPL-3.0 | hbbs/hbbr ayrı erişilebilir sunucu. Yalnız RustDesk protokolü seçilirse. |
| [restic/restic](https://github.com/restic/restic) 12-08 | BSD-2-Clause | W yedek için öncelikli Go CLI adayı v0.20.0. Tek pakette özel dizin, JSON çıktı ve VSS testi. A için SAF akışları ve yürütme kısıtları çözülmedi. |
| [restic/rest-server](https://github.com/restic/rest-server) 12-08 | BSD-2-Clause | Go servis, erişilebilir depoda append-only. TLS, ayrı yönetici ve silme yetkisi gerekir. Telefonda sürekli servis varsayma. |
| [syncthing/syncthing](https://github.com/syncthing/syncthing) 12-11 | MPL-2.0 | v2.2.0 W arka plan Go motoru adayı. REST yalnız yerel ve kimlik doğrulamalı. İkinci keşif ağı ve indeks maliyeti çözülmeden ekleme. |
| [researchxxl/syncthing-android](https://github.com/researchxxl/syncthing-android) 12-11 | MPL-2.0 | A Gradle uygulaması. Pil, servis ve izin referansı, ikinci APK paketleme. |
| [messense/dav-server-rs](https://github.com/messense/dav-server-rs) 11-26 | Apache-2.0 | [dav-server](https://crates.io/crates/dav-server) 0.12.0 Cargo.toml ve paket indeksi eşleşti. W/A için Rust HTTP adaptörü ve JNI gerekir. İlk LAN sürümünde WebDAV sunucusu yok. Alternatif rclone serve. |
| [KDE/kdeconnect-android](https://github.com/KDE/kdeconnect-android) 12-11 | GPL-2.0 göstergesi | A Gradle eklentileri, pano ve bildirim izin örnekleri. Ayrı protokol ekleme. |
| [KDE/kdeconnect-kde](https://github.com/KDE/kdeconnect-kde) 12-11 | Dosya bazlı GPL alternatifleri | W Qt/KDE CMake bağımlılıkları ağır. core/device.cpp SPDX karma. Tasarım referansı. |
| [Genymobile/scrcpy](https://github.com/Genymobile/scrcpy) 12-11 | Apache-2.0 | W istemci ve A sunucu, SDL/FFmpeg. Normal görüntüleme ADB ister. OTG yalnız giriş için istisna. Ana motor elendi. |
| [bk138/droidVNC-NG](https://github.com/bk138/droidVNC-NG) 12-09 | GPL-2.0 göstergesi | A VNC sunucusu, MediaProjection ve erişilebilirlik referansı. Ek protokol, ayrı istemci ve güvenlik yüzeyi. |
| [localsend/localsend](https://github.com/localsend/localsend) 12-11 | Apache-2.0 | W/A Flutter uygulaması. LAN keşif referansı. Keşif ile güveni ayır. |
| [n0-computer/iroh](https://github.com/n0-computer/iroh) 12-11 | MIT veya Apache-2.0 | v1.7.0 Rust QUIC ve relay adayı. W/A için FFI, Android ABI, enerji, kimlik saklama ve kendi relay deneyi gerekli. |
| [n0-computer/iroh-blobs](https://github.com/n0-computer/iroh-blobs) 12-10 | MIT veya Apache-2.0 | 0.105.0, Rust 1.91, bao-tree. Sadece Iroh seçilirse parçalı doğrulama ve devam deneyi. |
| [juanfont/headscale](https://github.com/juanfont/headscale) 12-11 | BSD-3-Clause | Go kontrol sunucusu. W/A uyumlu VPN istemcisi ve ayrı lisans kontrolü ister. Tek kurulum hedefinde elendi. |
| [rclone/rclone](https://github.com/rclone/rclone) 12-11 | MIT | W Go CLI, WebDAV alternatifi. A servis ve depolama uyarlaması ek yük. Şimdilik gereksiz. |
| [9001/copyparty](https://github.com/9001/copyparty) 12-06 | MIT | Python dosya sunucusu, arama ve medya. W mümkün, A paketleme ve ek web yüzeyi maliyetli. |
| [spacedriveapp/spacedrive](https://github.com/spacedriveapp/spacedrive) 12-07 | Apache-2.0 kök manifest | Rust workspace, dağıtık indeks referansı. W/A gömülü API ve indeks maliyeti kanıtlanmadı. |
| [zhanghai/MaterialFiles](https://github.com/zhanghai/MaterialFiles) 10-15 | GPL-3.0 göstergesi | A Gradle dosya yöneticisi. SAF davranış referansı, kaynak alınmadı. |
| [rustic-rs/rustic_core](https://github.com/rustic-rs/rustic_core) 12-10 | Apache-2.0 veya MIT | 0.14.0 Rust 1.91, Restic biçimi. JNI ve 1.0 öncesi API değişimi riski. Çift yönlü kurtarma kanıtı olmadan geçiş yok. |
| [fzyzcjy/flutter_rust_bridge](https://github.com/fzyzcjy/flutter_rust_bridge) 12-10 | MIT | W/A Dart ve Rust kod üretimi. JVM istemcilerinde gerekmiyor. |

## Duyurular ve geçiş koşulları

- [dav-server](https://github.com/messense/dav-server-rs/security/advisories/GHSA-jj29-x8v4-w733) için XML kaynak tüketimi düzeltmesi 0.12.0. [Iroh](https://github.com/n0-computer/iroh/security/advisories/GHSA-rqw2-29g8-jwxw) ve relay için 1.4.2 düzeltmelerini içermeyen sürümleri dışla.
- [LocalSend](https://github.com/localsend/localsend/security/advisories/GHSA-hxmj-fjxh-v795) web paylaşımı düzeltmesi 1.19.0. Syncthing web GUI ve relay geçmişi, rclone ve copyparty duyuruları entegrasyon anında tekrar incelenmeli. Duyuru yokluğu güvenlik kanıtı değildir.
- Sürüm adayları pin değildir. Entegrasyonda tam sürüm, kaynak SHA, imza, SBOM, lisans metinleri ve arayüz uyumluluk testi ekle. Önce ayrı testte platform/ABI, RAM, pil ve kesinti ölç. Sonra tek motor seç. Dış hizmet varsayılan olarak kullanma.

## 0.2 Rust motorunda kullanılanlar

Sürümler engine/Cargo.lock ile kilitli. Iroh 1.7.0 (MIT veya Apache-2.0) varsayılan özellikler kapalı, tls-ring açık. Tokio 1.54.1 MIT. RustCrypto argon2 0.5.3, chacha20poly1305 0.10.1, zeroize 1.9.2, tempfile 3.27.0 ve anyhow 1.0.105 MIT veya Apache-2.0. rpassword 7.5.5 Apache-2.0. Blobs veya başka bir ağ motoru eklenmedi.

cargo-audit 0.23.0 taramasında ilk age denemesi x25519-dalek üzerinden curve25519-dalek 4.1.3 getiriyordu. RUSTSEC-2026-0620 nedeniyle kaldırıldı. Son kilitte 5.1.0 var. Iroh → netwatch → chrono 0.4.46 için RUSTSEC-2026-0543 bakım uyarısını izle. Uyarı bastırılmadı.

## 0.3 eklemeleri

- [Iroh Blobs 0.105.0](https://github.com/n0-computer/iroh-blobs) fs-store özelliğiyle Rust motoruna entegre edildi. Yerel QUIC üzerinde test edildi. cap-std 4.0.3 dizin yetkileri, BLAKE3 1.8.9 bütünlük, socket2 0.6.7 ve if-addrs 0.15.0 multicast içindir. Rust sürümleri engine/Cargo.lock içinde.
- [Flutter FFI](https://pub.dev/packages/ffi) 2.2.0, [qr_flutter](https://pub.dev/packages/qr_flutter) 4.1.0, [mobile_scanner](https://pub.dev/packages/mobile_scanner) 7.5.1, [file_picker](https://pub.dev/packages/file_picker) 13.6.1 kaynakta sabit. Pub çözümü/derlemesi yapılmadı. jni 0.21.1 ve windows-sys 0.61.2 hedefe özel.
- Bu oturum tam güvenlik taraması içermedi. Üretimden önce güncel kilitleri ve mobil eklentilerin yerel dağıtım şartlarını incele.

## 0.4

Restic v0.20.0 CLI BSD-2-Clause. Uygulama sadece kendi dizinindeki engines/restic(.exe) yolunu kullanır. Linux testi için doğrulanmış hazır motor geçici dizindeydi. Dağıtımda sabit sürüm, doğrulanmış imza ve sağlama toplamı ile motoru ekle. Rest Server ayrı bir isteğe bağlı HTTPS depo hedefi. Iroh tabanlı çoğaltma için ikinci Syncthing kimliği eklenmedi. Serde 1.0.230 MIT veya Apache-2.0 kuyruk için doğrudan kullanılır.

0.4 klasör taşıma işlemleri için zaten Cargo.lock içinde bulunan rustix 1.1.6 doğrudan kullanılır. Linux ve Android hedeflerinde fs özelliğiyle renameat2 NOREPLACE, Windows tarafında mevcut windows-sys 0.61.2 MoveFileExW. Kilide yeni paket eklenmedi. Sürüm güncellemesinde hedef testleri ve duyuru kontrolü gerekli.

### 0.4 yerel ZIP

[zip-rs/zip2](https://github.com/zip-rs/zip2) 9.9.0 (MIT), varsayılan özellikler kapalı, deflate-flate2-zlib-rs etkin. Akış tabanlı ZIP ve Deflate desteği, ayrı süreç yok. Cargo.lock ekleri crc32fast 1.5.6, flate2 1.1.11 ve typed-path 0.13.0 (MIT veya Apache-2.0), zlib-rs 0.6.9 (Zlib) ve hedefe bağlı nix 0.32.0 (MIT). Yerel RustSec kayıtlarında zip için 9.0.5, zlib-rs için 0.4.0 ve nix için 0.23.0 düzeltme eşikleri geçiliyor. Yalnız eklenen paketler incelendi. Dağıtım öncesi güncel denetim gerekli.

## 0.5 kapsamı

Yeni harici motor eklenmedi. Android sistemindeki DocumentsContract, ProxyFileDescriptorCallback, MediaPlayer ve PdfRenderer ile Windows GDI+ kullanıldı. RustDesk (AGPL-3.0) kodu aktarılmadı. scrcpy (Apache-2.0) ADB bağımlılığı nedeniyle seçilmedi. WebRTC (BSD tarzı lisans) medya için aday, codec ve üçüncü taraf bildirimleri seçilecek dağıtım üzerinde ayrıca denetlenmeli. Bu üçü paketlenmedi.

### 0.6 kaynak kararı
[Kaynak dosyaları ve sabit revizyonlar](INTEGRATIONS.md). NectarLink MPL istek sınırlayıcısı std dışında bağımlılık getirmez. Çekirdeği tümüyle eklemek Iroh 1.3 gereksinimi, portmapper, ayrı mDNS yaması ve aws-lc-rs özelliklerini devreye alır. Yalnız gereken küçük modül alındı.

### 0.6.1 ve 0.7 panel çalışması

PhoneBox MIT yerleşim işlevleri Rust'a, scrcpy Apache-2.0 biçim seçimi Kotlin'e uyarlandı. Kaynaklar ve kararlar [INTEGRATIONS.md](INTEGRATIONS.md), lisans metinleri [engine/licenses](engine/licenses) altında. Yeni .NET hizmeti, ADB sunucusu veya ikinci P2P motoru yok. windows-sys 0.61.2 Appx özelliği yerel App Installer çözümlemesi için açıldı. WinGet dağıtılmıyor. Sorgu yalnız uygun Windows kurulumlarında kullanılabilir. Donanım kodekleri ve patent koşulları dağıtım öncesinde ayrıca değerlendirilmeli.

### Devam oturumu
Tether MIT ses tamponu ve örnek dönüşümleri, PhoneBox MIT süreç ve sıcaklık uyarlamaları mevcut kaynaklara eklendi. Windows SDK içinde DXGI, PSAPI, Windows.Data.Pdf, MediaPlayer, D3D11, WASAPI ve winmm kullanılıyor. Android SAF, MediaPlayer, AudioPlaybackCapture ve sistem niyetleri ayrı hizmet paketi gerektirmez. İmzalı indirme Iroh, semver ve BLAKE3 ile mevcut kuyruğu kullanır. Dosya eşlemesi ve gerçek entegrasyon sınırları [INTEGRATIONS.md](INTEGRATIONS.md) içinde. Testteki GPL yazılım kodlayıcıları uygulamaya dağıtılmadı. Seçilecek FFmpeg derlemesinin lisans bayrakları ile patent ve dağıtım koşulları ayrıca kontrol edilmelidir.
