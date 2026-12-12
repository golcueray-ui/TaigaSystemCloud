# TaigaSystemCloud · Developed by TaigaLabs

0.1.0-dev kaynak ağacına aday projelerden kod veya motor taşınmadı. JAR çalışma zamanını içermez. APK Android platform API'lerini kullanır. Android SDK ve Build Tools geliştirme araçlarıdır, pakete SDK kopyalanmaz. [SDK koşulları](https://developer.android.com/studio/terms).

Linux geliştirmede [Eclipse Temurin OpenJDK](https://adoptium.net/) 17 kullanıldı. Windows jpackage ile birlikte dağıtılacak OpenJDK runtime için GPLv2 + Classpath Exception ve modül bazlı üçüncü taraf şartları geçerlidir. Dağıtılan JDK sağlayıcısını doğrula, runtime/legal ağacını ve telifleri koru, ilgili kaynak erişimini ve yeniden dağıtım koşullarını yayın öncesinde kontrol et. Windows paketi henüz üretilmedi.

CI araçları actions/checkout ve actions/upload-artifact MIT, actionlint MIT. Uygulamayla paketlenmezler.

Özel depo yükümlülükleri kaldırmaz. MIT, BSD ve Apache bileşenlerinde telif ve lisansları, varsa gerekli NOTICE ve değişiklik bildirimlerini taşı. MPL kapsamındaki dosya değişiklikleri ve GPL kapsamındaki dağıtımlar için kaynak yükümlülüklerini kontrol et. AGPL değişikliklerinde ağ kullanıcılarına karşı kaynak sunma koşulları da doğabilir. Ayrı süreç kullanımı otomatik muafiyet değildir. Yayından önce gerçek dağıtım içeriğine göre incele.

## 0.2 geliştirme motoru

Iroh, Tokio, RustCrypto, zeroize, tempfile, anyhow ve rpassword lisans envanteri DEPENDENCIES.md içinde. Linux, Android ve Windows yerel motor çıktıları henüz dağıtıma hazırlanmadı. Windows çapraz derlemesi LLVM-MinGW libunwind içeriğini statik bağlar. Dağıtımdan önce LLVM istisnaları dahil araç zinciri bildirimlerini, Rust geçişli bağımlılıklarının telif ve lisans metinlerini gerçek hedef başına topla ve pakete dahil et. Bu özet yayın lisans paketinin yerini tutmaz.

0.3 Rust eklemelerinde iroh-blobs, cap-std, fs2, futures-util, socket2, jni, windows-sys ve serde_json MIT veya Apache-2.0 seçeneklerine sahip. BLAKE3 Apache-2.0 seçeneğine sahip. if-addrs MIT veya BSD-3-Clause. data-encoding ve tokio-util MIT. Flutter kaynaklarındaki ffi, mobile_scanner ve qr_flutter BSD tarzı lisanslar, file_picker MIT. Yayın öncesi gerçek geçişli paketler, platform kamera bileşenleri, lisans metinleri ve telifleri dahil edilmeli.

Restic v0.20.0 BSD-2-Clause. Motor henüz paketlenmedi. Yayın paketine upstream telif ve lisans dosyaları dahil edilmeli.

rustix 1.1.6 için Apache-2.0 seçeneği kullanılır. Upstream lisans seçenekleri Apache-2.0 WITH LLVM-exception, Apache-2.0 ve MIT. Dağıtım öncesi upstream telifleri ve tam Apache-2.0 metni pakete eklenmeli.
