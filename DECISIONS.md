# Kararlar · 2026-12-11

**Bağımsız uygulama.** RustDesk 1.5.5 fork'u ekran, ses, giriş, Flutter ve rendezvous özelliklerine hızlı başlangıç sağlar. Buna karşılık Rust, Flutter, yerel codec bağımlılıkları, upstream birleştirmeleri, ayrı güven modeli ve AGPL koşulları tüm ürünü etkileyebilir. Cloud ve bağımsız kurtarma yine geliştirilir. Ayrı uygulama daha fazla ekran mühendisliği gerektirir fakat dosya izinleri, kimlik ve kurtarmayı tek politikada kurar. RustDesk kodu kopyalanmadı. Ekran aşamasında lisans ve entegrasyon kararı tekrar açılacak.

**Ortak JVM çekirdeği.** Java 17 standart kütüphanesi, Android SDK ve Swing ile tek test edilen okuma yolu, Android'de doğrudan SAF, Windows'ta paketlenebilir runtime. Flutter SDK indirme alanı bu bulutta engelliydi. Bu tercih ayrıca ilk aşamada JNI, ikinci dil ve harici UI paketlerini önler. Bedeli iki arayüz, JVM belleği ve Swing erişilebilirlik/tema çalışmasıdır. UI yayılmadan ölçüm yap. Yerel yüksek performans motorlarını yalnızca ölçüm ve ABI testiyle ekle.

**Başlangıçta çevrimdışı.** Dosya karşılaştırması, ilerideki transfer doğrulamasının sınırlı bir parçasını bugün kullanılır kılar. Ağ, kalıcı veri ve ayrıcalıklı servis açılmaz. İlk LAN deneyi için platform TLS ve doğrulanmış eş anahtarı değerlendirilecek. Iroh seçilirse aynı rol için ikinci bağlantı altyapısı kurulmaz. Restic ve Syncthing yalnızca adaydır.

## 0.2 — Kalıcı katmanlar ve geçiş kararı

İlk Java kararı prototiple sınırlandı. Geçici bir SDK engeli ürün mimarisini belirlememeli. Asıl maliyet iki arayüz ve iki ayrı dosya, kimlik ve bağlantı uygulamasını yıllarca eş tutmaktır. Mevcut Java/Swing ve Android uygulamaları dosya doğrulaması için çalışan referans olarak korunuyor.

| Katman | Karar ve bedeli |
|---|---|
| Flutter/Dart | Hedef ortak arayüz. Masaüstünde klavye, pencere ve iki panel, telefonda dokunma ve tablette geniş yerleşim. Erişilebilirlik, ilk açılış, 1440p kare süresi, pil ve RAM ölçülmeden performans garantisi yok. |
| Rust | Tek eş ve aktarım motoru. Iroh 1.7 doğrudan kullanıldı. Derleme ve ABI maliyeti var. Büyük dosya blokları ve görüntü kareleri Dart kanalına kopyalanmamalı. |
| Kotlin | Yalnız Android yaşam döngüsü, Keystore, SAF, MediaProjection ve servisler. JVM'de ikinci ağ veya güven deposu oluşturma. Java referans sınıflarını gerektiğinde doğrudan çağır. |
| Windows | Kullanıcı kapsamlı DPAPI/CNG adaptörü ve gerektiğinde yerel görüntü yüzeyi. Swing yeni ürün ekranları için genişletilmeyecek. |

Önerilen köprü flutter_rust_bridge üzerinden küçük komutlar, durum olayları ve iptal. Cihaz anahtarı veya parola Dart'a dönmemeli. Önce gerçek motorla kimlik gösterimi ve iki yönlü ping, sonra mevcut dosya işlevinin aynı test vektörleriyle taşınması. Eşdeğerlik sağlanana kadar prototipi silme.

### Hazır motorlarla çalışma

- [Iroh FFI](https://github.com/n0-computer/iroh-ffi) ve [Kotlin kılavuzu](https://github.com/n0-computer/iroh-ffi/blob/main/README.kotlin.md) kontrol edildi. Maven'de computer.iroh:iroh var. Kotlin derleme tarifi JDK 21+, Gradle ve Android için NDK içeriyor. JVM tarafında Java çağrıları için Kotlin asenkron API uyarlaması ve ABI paketleme gerekir. Resmî 1.0 yüzeyine Blobs dahil değil. Flutter + JVM + özel Blobs köprüsü yerine Rust'ta tek Iroh örneği kullanılacak. Blobs eklenmeden önce geçici disk tüketimi, yarım parça, SAF ve sürüm uyumu ölçülmeli.
- [RustDesk lib.rs](https://github.com/rustdesk/rustdesk/blob/master/src/lib.rs), [Cargo](https://github.com/rustdesk/rustdesk/blob/master/Cargo.toml), [Flutter manifesti](https://github.com/rustdesk/rustdesk/blob/master/flutter/pubspec.yaml) ve [CI](https://github.com/rustdesk/rustdesk/blob/master/.github/workflows/flutter-build.yml) incelendi. librustdesk cdylib üretir fakat client, server, rendezvous_mediator, hbb_common, scrap, enigo, özel texture eklentileri ve eski FRB 1.80 birbirine bağlı. Doğrudan Iroh soketi takılabilen bağımsız ekran SDK'sı varsayılmamalı. Ekran aşamasında sabit upstream sürümle ayrı bir yakalama/yerel texture deneyi yap. Tam motor seçilirse AGPL ve dağıtım incelemesinden sonra bağlantı rolünü tekrar değerlendir, iki genel P2P ağını paralel çalıştırma. Kod alınmadı.
- [Restic Windows](https://github.com/restic/restic/blob/master/doc/020_installation.rst) ve Syncthing için paket içine sürümü ve imzası doğrulanmış özel dizinde EXE eklemek, Go araçlarını yeniden yazmaktan ucuz. Restic'i görev süresince JSON ve korumalı parola kanalıyla çalıştır. Syncthing yönetimi yalnız loopback, ayrı API anahtarı, keşif ve relay çakışması kontrolü gerektirir. Android'de [Syncthing fork](https://github.com/researchxxl/syncthing-android/blob/main/app/build.gradle.kts) libsyncthing.so ve ABI bazlı paketleme kullanıyor. Arka plan kısıtları ve SAF klasörleri ayrıca çözülmeli. Restic için ilk Android yolu, seçilen içeriği yetkili depolama cihazına gönderip orada yedeklemektir. Uçtan uca geri yükleme testi olmadan yedek durumu verilmez.

## 0.3 sınırları

Dart tarafında küçük JSON çağrıları için dart:ffi kullanıldı. Kod üretimi ve ek bir çalışma zamanı gerektirmiyor. Uzun işlemler isolate içinde, veri düzlemi Rust'ta. Native entegrasyon testi bekliyor. İki uç da yerel izin verip uzaktan dosya çekebilir. İstenmeyen uzak yazmayı engellemek için hedef her zaman alıcı tarafından belirlenir. Uzak dosya adı klasör seçemez. Iroh Blobs için bağlantı başına tek içerik deposu seçimi disk ve yeniden okuma maliyeti karşılığında diğer dosyaların açılmasını önler.
