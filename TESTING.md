# Test günlüğü · 2026-12-12

## Android ARM64 · b2a8b7c

Gradle 9.5.0 ile Kotlin debug derlemesi geçti. İlk APK eklentilerden başka ABI dosyaları da taşıdı. Son pakette yalnız arm64-v8a var. `app-arm64-v8a-debug.apk` (130163257 bayt), SHA-256 `fb6aadeebecfe68ad888ced9dfd2a83e45f6a05eb27513f2d992ffc838fad5df`. apksigner v2 ve zipalign -c -P 16 4 geçti. aapt ile tr.taigalabs.cloud, sürüm 0.6.1-dev, ABI sürüm kodu 2007, minimum API 26 ve hedef 36 doğrulandı. APK içinden çıkarılan libtaiga_lan.so üzerinde 14 JNI ve iki FFI simgesi mevcut. Cihazda kurulum, Keystore, JNI çağrıları ve R8 testi yapılmadı.

## Yerel Windows 11 x64 · 5f418b8 üzerine b2a8b7c

- Geçti — Python taşıyıcı testi, gerçek Flutter 3.50.3 taşıyıcı üretimi, kilitli Rust derlemesi, `cargo check --locked --lib --tests --features app` ve `cargo test --locked --lib --features app app::tests::paired_transfer` (1 geçti, 98 filtrelendi). Rust iki kullanılmayan bellek alanı için tek uyarı verdi.
- Geçti — Flutter bağımlılık çözümü, `flutter analyze --no-pub --no-fatal-infos` (8 eski API bildirimi, hata veya uyarı yok), açılış ve tema testleri 360 ve 1280 pikselde (2/2). İlk denemede Windows Dart çalıştırıcısını engelledi, sonraki normal çalıştırma geçti.
- Geçti — Windows debug ve profil derlemesi. Profilde ilk Flutter karesinden sonra görünür pencere, yanıt veren işlem ve yüklenmiş flutter_windows, avcodec, avutil, swscale, swresample modülleri. Restic 0.20.0 sürümü, imzası ve SHA-256 doğrulandı.
- Geçti — Windows debug klasöründeki taiga_lan.dll ayrı süreçte yüklendi. taiga_request ile oturum açmadan state isteği beklenen yönetici oturumu reddini verdi, taiga_free çağrıldı. Arayüzde oturum açılmadı.
- Engellendi — Windows debug açılışı, olay 3077 ve 0xc0e90002. Flutter debug DLL'i SDK kopyasıyla byte düzeyinde aynı SHA-256 değerine sahip. Güvenlik ayarı değiştirilmedi.
- Bekliyor — DPAPI ile gerçek kimlik oluşturma, oturum, kamera, ekran, ses, yedek, donanımlı video ve iki cihaz testleri. Uygulama verisi oluşturulmadı.

## 0.3.0-dev · Linux hedefli kontroller

8/8 Rust kütüphane testi geçti. Özel adresler, ALPN ayrımı, bozuk kasa, oturum kilidi ve yeniden açmada güven/iptal, QR imza değişikliği + tekrar + süre, keşif kaynak imzası, dizin sınırı ve ikili aktarım. Son test tek süreçte iki ayrı Iroh endpoint ve geçici kasa kullanır. QR metniyle onay öncesi güven reddi, paylaşım öncesi liste reddi, her iki yönde 131077 bayt aktarımı, içerik eşitliği, üzerine yazma reddi, iptal sinyali doğrulandı. 8 MiB aktarım 256 KiB ilerlemeden sonra bağlantı kapatılarak kesildi. Boş olmayan eksik önbellek ve ikinci istekle tam dosya doğrulandı.

Cargo check ve Clippy (-D warnings) ile varsayılan ve app kodları Linux'ta kontrol edildi. Dart dosyaları wasm-fmt/dart_fmt 0.4.0 ile sözdizimi/biçim kontrolünden geçti. Android XML ve pubspec YAML ayrıştırıldı. Flutter analyzer, native platform derleme, kamera, multicast ağı, otomatik yeniden deneme zamanlaması, gerçek cihaz, süreç ölümü ve 4 GiB üzeri dosya test edilmedi. Önceki istemciler ve paketler yeniden derlenmedi.

Debian 13 x64 bulutta temiz araç kurulumu ve tekrar derleme başarılı. Temurin 17.0.21.1+2. BUILD.md komutlarıyla yeniden çalıştırılabilir.

- scripts/test.sh 10/10 geçti. Boş akış ve abc SHA-256 vektörleri, kısa okumalı 1 MiB + 9 bayt, eşitlik, tek bayt değişimi, eski sonucu temizleme, Türkçe kapasite, bilinmeyen kapasite, okuma hatası ve iptal.
- scripts/desktop.sh JAR üretti. Swing paneli headless 900×540 çizildi. Görsel kalite ve seçici etkileşimi doğrulanmadı.
- scripts/android.sh APK üretti. apksigner v2 ve v3 geçti. aapt başlatıcı, API 26/35 ve izin yokluğunu gösterdi. DEX içinde MainActivity ve ortak sınıflar görüldü. SHA-256 kontrolü geçti. Eski Activity sonuç ve inset API'leri için derleyici uyarısı var.
- actionlint 1.7.9 geçti. Actions çalıştırılmadı. Windows jpackage, gerçek kurulum, Android emülatör ve fiziksel cihaz test edilmedi.

## Sonraki doğrulama

Galaxy S23 ve tablet üzerinde açık/koyu tema, döndürme, sistem çubukları, uzun içerik, belge seçimini iptal ve izin kaybı. Windows 10/11 üzerinde kurulum, kaldırma, Türkçe yollar, yüksek DPI ve klavye. Her iki tarafta bağımsız özet karşılaştırması, 4 GiB üzeri akış ve okuma sırasında kaynak değişimi. Sonraki modüllerde güven iptali, yeniden oynatma, yol kaçışı, dolu disk, ağ ve güç kesintisi, bozulmuş parça ve katalogsuz kurtarma. Gerçek cihaz sonuçlarını model ve sistem sürümüyle kaydet.

## 0.2.0-dev · 2026-12-11

- Linux Rust 1.94.0 derleme, fmt, clippy -D warnings ve 3 birim testi geçti. Kasa biçimi, ayrı ALPN ve özel IP kuralı sınandı.
- scripts/test-lan.py loopback, tek özel IP ve aynı makinenin iki ayrı özel IPv4 adresinde geçti. Gerçek UDP/QUIC akışları. Üç bağımsız kimlik, tekrar init reddi, yanlış parola, kayıt dışı eş, yanlış istemci kimliği, iki taraflı kayıt, süreç yeniden başlatma, iki yönlü PING/PONG, yerel iptal, bozuk ve kayıp kasa sınandı. Farklı fiziksel cihazlar veya yönlendirici üzerinden trafik sınanmadı.
- Cargo audit 376 bağımlılıkta bilinen açık raporlamadı. Bir chrono bakım uyarısı var. actionlint geçti. Actions çalıştırılmadı.
- MSVC araçları ve GNU libgcc bu makinede yoktu. LLVM-MinGW gnullvm ile otomatik simge dışa aktarımını kısıtlayıp libunwind statik bağlandı. Windows PE32+ x64 konsol çıktısı ve Android API 26 ARM64 ELF oluşturuldu. İkili biçimler ve dinamik bağımlılıklar incelendi. İki hedefte de çalıştırma yapılmadı.
- Java 10/10, JAR yeniden derleme ve headless çizim geçti. Mevcut APK SHA-256 doğrulandı. Java kaynakları ve APK değiştirilmedi.
- Sırada iki fiziksel uç, kesinti sırasında eş kayıt tutarlılığı, eşzamanlı iptal, güven deposu geri alma, donanım destekli koruma ve Flutter köprü testleri var.

## 0.4 hedefli kontroller

Rust jobs::durable_pause_and_pin ve library::edit_scope geçti. Kuyruk yeniden açılma, özet değişikliği, iptal, üzerine yazma reddi, üst dizine kaçış reddi, taşıma ve çöp kutusundan geri alma sınandı.

0.4 Ağ yapılandırması için HTTPS, kullanıcı bilgisi ve query reddi sınandı. Gerçek relay, NAT ve arayüz geçişi çalıştırılmadı.

Restic 0.20.0 resmî Linux amd64 paketinin SHA-256 değeri GitHub sürüm metadatası ile eşleşti (0ccd9fa7885074a24603b051e01bf9bd8b5e45d6a1791e9d9887e9e9372107f7). Geçici dizinde restore_real_file entegrasyon testi geçti. İki farklı içerik, iki snapshot, check --read-data, ilk snapshot için restore --verify ve dosya karşılaştırması, dolu hedef reddi. Bu test yalnız TAIGA_RESTIC_TEST ile doğrulanmış yerel motora açıkça yöneltilir. Windows ve REST sunucusu denenmedi.

cloud::versions_and_dedup geçti. İki QUIC ucu arasında yetkisiz yükleme reddi, aynı içeriğin yeniden gönderimi, ikinci sürüm ve ilk sürümün kalıcı kuyruktan geri çekilmesi doğrulandı.

## 0.4.0-dev · 2026-12-12

Linux üzerinde önceki aşamalarda doğrulanan hedefler: kalıcı kuyruk ve içerik sabitleme, çalışma alanı sınırı, özel relay URL denetimi, iki Iroh uçlu sürümlü Cloud, tek yönlü eşitleme, klasör aktarımı, güvenli dışa aktarma, izleyici yetkisi, yedek zamanlayıcısı. Restic 0.20.0 ile iki anlık görüntü, tam kontrol, önceki sürümü geri yükleme ve dolu hedefi reddetme geçti. Kamera, Windows, Android ve gerçek internet sınanmadı.
Bu oturumda offline_resets_access ve cargo fmt --check geçti. Çevrimdışı geçiş uç noktayı kapatıyor, oturum izinleri siliniyor ve eş kimliği kalıyor. Yeniden bağlanmada gerçek ağ testi bekliyor.

viewer_scope kontrolünde gerçek iki Iroh düğümü ve test kare baytları kullanıldı. Yalnız görüntü izni, yanlış eş, biletin yeniden kullanımı, koordinat sınırı, klavye yetkisi ve oturum sonu bekleyen girdinin atılması geçti. GestureService ve ProjectionService birlikte yalnız Kotlin/JVM tür kontrolünden geçti. API 35 sınıflarına karşı geçici çıktı silindi. MainActivity, Android JNI, sistem izinleri ve gerçek hareketler doğrulanmadı.

windows_input_layout Linux Rust testinde C giriş yapısı boyutu, Türkçe UTF-16, sonlandırıcı ve kontrol karakteri reddi geçti. C++ tarafı ve Flutter platform kanalı derlenmedi. Örnek şablonda Python dönüşümü, Dart biçim ayrıştırması ve Rust Clippy geçti.

three_device_copy ve versions_and_dedup geçti. Üç gerçek yerel Iroh düğümünde önce yetki reddi, sonra doğrudan kopya, başlatan cihazda boş katalog, yerel sürümün dışarı alınması, hedef çakışması ve aynı boyutta bozulmuş nesnenin reddi sınandı.

conflict_keeps_both ve pull_versions geçti. Karşılıklı uygulamada ilk aktarım, ters yönde güncelleme, iki tarafta ayrışan içerik ve uzak sürümü başka adla kurtarma sınandı. Büyük ağaç ve taşıma sırasında kapanma bekliyor.

observe_path gerçek iki yerel Iroh uç noktasında ağ değişimi sinyalinin öncesinde ve sonrasında seçili doğrudan yolu ve QUIC gidiş-dönüş süresini gördü. Bu sinyal fiziksel ağ değişimi, STUN veya relay kanıtı sağlamaz.

Restic 0.20.0 ile restore_real_file genişletildi ve geçti. Kaynak dalı yeniden adlandırıldı. Eski uygulama verisi bulunmayan farklı bir dizinden, ayrı bir konuma kopyalanmış kurtarma anahtarı ve depo ile sürümler listelendi. ls ile iki öğe görüldü, geniş joker reddedildi, ilk sürümden yalnız seçilen dosya geri geldi. Bu test Windows formatı veya fiziksel disk arızası simülasyonu değildir. Windows program listesi çalıştırılmadı.

cache_retains_resumable_jobs ve reopen_partial_blob geçti. Boşaltma işleminde sabitlenmiş duraklatılmış iş ve yayımlanan dosya kaldı, kullanılmayan geçici nesne silindi. İki yerel Iroh uç noktası arasında 8 MiB akış kesildi, kuyruk ve FsStore kapatılıp açıldı, eksik olmayan önbellek parçası saptandı, devam edildi ve çıktı bayt bayt karşılaştırıldı. İşletim sistemi süreç öldürmesi veya ani güç kesintisi sınanmadı.

ring_requires_consent gerçek Iroh çiftinde izin yokken ret, izinli talepte yerel onay yanıtı, bir dakika içinde ikinci çağrı reddi ve CPU sayaç farkları ile geçti. Onay testte taklit edildi. Telefonun ses üretmesi, Windows sayaç okumaları ve Android yaşam döngüsü henüz denenmedi.

navigation_privacy geçti. Bilinmeyen eş ve geçersiz yol reddedildi, geçmiş varsayılan olarak kapalı kaldı, tekrarlanan konum tekilleştirildi ve güven iptali sonrası eşe ait favori yüklenmedi.

archive_scope testinde UTF-8 dosya adları, boş alt klasör, ZIP oluşturma/açma, hedef çakışması ve gerçek üst dizin kaçış girdili arşivin reddi geçti. Büyük arşiv, cihaz yetersiz alanı ve Windows özel yol testleri bekliyor.

Son ZIP entegrasyonu sonrasında önceki app::tests::paired_transfer tekrar geçti. Cargo fmt --check ve Linux app kitaplığı/testleri için Clippy -D warnings temiz. Bu oturumun hedefli testleri tam uygulama, Flutter, platform, tam test paketi veya paketleme çalışması değildir.

## 0.5.0-dev

media_addresses geçti. Aynı bulut makinesindeki iki özel IPv4 adresine bağlanan Iroh uçlarıyla izin reddi, aralık sonunda kısa okuma, tek istek üst sınırı ve değişmiş dosya reddi denendi. Örnek baytlar codec testi değildir. MediaReader.kt tek başına Android API 35 tip kontrolünden geçti. JNI ve oynatma cihaz bekliyor.

2026-12-12 · 11 farklı hedefli Rust testi geçti. Ağ modülünde opt_in, bounded_backoff, offline_resets_access ve observe_path. Diğerleri media_addresses, folder_and_export, durable_pause_and_pin, viewer_scope, wake_packet_scope, restore_space ve restore_real_file. Sonuncusu geçici Linux deposunda gerçek Restic 0.20.0 kullandı. Format kontrolü ve Linux app kitaplık/test Clippy (-D warnings) geçti. Tüm test takımı çalıştırılmadı.

TreeAccess, MediaReader ve ProjectionService + GestureService ayrı API 35 Kotlin kontrollerinden geçti. Değişen Dart dosyaları dart_fmt ile ayrıştırıldı. Flutter analiz, MainActivity köprüsü, C++, medya codec ve gerçek donanım sonuçları yok. [Cihaz listesi](DEVICE_TESTS.md).

## 0.6 · kurtarılan çalışma
Linux üzerinde one_time_catalog testi iki Iroh ucu arasında izinsiz listeleme, onaysız paylaşma, fazladan alanların çıkarılması, tek kullanımlık izin ve iptali doğruladı. AppCatalog.kt Android API 35 tek dosya Kotlin denetimini geçti. Dart kaynakları dart_fmt ile ayrıştırıldı. Windows kayıt defteri, Android kullanıcı arayüzü ve Flutter köprüsü cihaz testi bekliyor.

## 0.6.1-dev ve panel · 2026-12-12

099f259 sonrasındaki adımlarda Linux üzerinde 24 farklı Rust testi hedefli gruplar halinde geçti. Bu sayı tekrarlanan çalıştırmaları içermez. Tüm uygulama veya tüm test paketi çalıştırılmadı.

- Güvenlik ve işlem denetimi — admin_isolation, private_notices, ring_requires_consent, one_time_catalog, isolated_limits, listing_only, sensitive_calls_are_capped_per_minute_and_recover, reads_have_a_larger_budget_than_writes, signed_release, vault_stream, web_policy, offer_requires_grant_and_confirmation.
- Ağ ve kaynaklar — paired_transfer, foreground_queue_boundary, hidden_idle_endpoint, offline_resets_access, observe_path, pull_versions, conflict_keeps_both. İki yerel Iroh ucu arasında etkin kopya görünürlük kapalıyken tamamlandı, sıradaki iş görünürlük geri gelince başladı. Bu testte süreç canlı kaldı.
- Görüntü ve panel — viewer_scope, video_scope, bounded_video_feedback, phonebox_layout, demand_only. Sentetik paket testinde ilk ana kare öncesindeki kare yoksayıldı, ikinci izleyici ve sınır aşımı reddedildi. Özgün PhoneBox grid.js karşılaştırması [entegrasyon kaydında](INTEGRATIONS.md).
- Rust denetimi için engine içinde `cargo test --offline --locked --lib --features app -- <test adları>`, `cargo clippy --offline --locked --lib --features app --tests -- -D warnings`. Clippy geçti. Windows ve Android koşullu Rust kodu Linux Clippy tarafından denetlenmez.
- API 35 üzerinde AppCatalog ve projeksiyon sınıflarının izole Kotlin kontrolü geçti. Yedi Kotlin dosyası ayrıca geçici Flutter API imzalarıyla kontrol edildi. Flutter embedding uyumu henüz doğrulanmadı. Değişen Dart dosyaları dart_fmt ile ayrıştırıldı. `python3 scripts/test-ui-bridge.py` geçici şablon kontrolü geçti.
- Gerçek kodek, bit hızı, pil, gecikme, mobil ağ, dış relay, WinGet, Windows grafik yakalama, Android izin akışları, R8 ve Flutter analiz/cihaz sonuçları yok. [Fiziksel liste](DEVICE_TESTS.md) ayrı tutulur.

## 8333fda sonrası · masaüstü video aktarımı

`python3 scripts/test-codec.py` Linux üzerinde izole C++ paylaşımlı test kitaplığı ile 320×240 boyutunda sekiz farklı gri kareyi kodlar. Geliştirme başlıkları ve libavcodec, libavutil, libswscale gerektirir. Bu ortamda TAIGA_TEST_AV_FLAGS ile Debian 7.1.5 başlıkları ve mevcut 61/59/8 sistem kitaplıkları kullanıldı. codec_over_iroh bir yönde AVC, ters yönde HEVC örneğini gönderdi. Her yönde başlık ve sekiz erişim birimi bayt bayt aynıydı. Alıcı iki kodekte de 8/8 karede boyut ve örnek piksel toleransını doğruladı. Bu kontrollü teslim gerçek zamanlı performans ölçümü değildir. video_scope, bounded_video_feedback, viewer_scope, windows_input_layout ve geçici runner testi geçti. Windows SDK, gerçek WGC, Android MediaCodec ve dış ağ test edilmedi.

video_input_scope iki yerel Iroh ucunda görüntülü oturum içinde Türkçe metni, biletin yeniden kullanım reddini ve akış kesilince son biletin geçersiz olduğunu doğruladı. Dört video ve ekran testi, Clippy ve gerçek FFmpeg taşıma testi tekrar geçti. İlk Kotlin kontrolündeki eksik View içe aktarımı düzeltildi. API 35 ve geçici Flutter imzalarıyla Kotlin kaynak kontrolü geçti.

## Cloud · 7e03266 sonrası

`cargo test --offline --locked --features app --lib -- app::cloud` ile 3 test geçti. 206 sürüm, 100 satır sınırı, eski dizin sınırı, eş içerik, tarihsel alan ve tutarsız boyut denendi. İki Iroh ucunda arama ve izin iptali, üç uçta kopya ve bozuk nesne reddi geçti. Dart biçimleyicisi operations.dart sözdizimini kabul etti.

## Kasa belge köprüsü

`app::personal` altındaki vault_stream ve vault_documents Linux üzerinde geçti. Türkçe ad, blok sınırı, kısmi blok, yanlış parola, kesik son blok, dolu hedef, farklı bilet, tekrar, iptal, süre ve bire bir geri okuma denendi. Clippy (app, lib ve tests, -D warnings) geçti. JNI belge modülü Linux üzerinde jni 0.21.1 ve eş imzalı geçici Node ile tür kontrolünden geçti. Kotlin kaynakları Android API 35 ve Flutter metot imzası ikameleriyle kontrol edildi. Dart biçimleyicisi phase ve operations kaynaklarını kabul etti. Gerçek Flutter, JNI bağlantısı ve SAF doğrulanmadı.

## Canlı oturum · sistem sesi

`cargo test --offline --locked --features app --lib -- app::sound_mix app::video app::playback` 25 geçti. Tether tampon politikası, kanal dönüşümü, örnekleme ve sınırlar, iki uçlu Iroh ses izni, eski üretici numarasının reddi, video ve tek kullanımlık giriş sınandı. Filtrede atlanan codec_over_iroh ayrıca scripts/test-codec.py üzerinden geçti. Linux FFmpeg yazılım yolunda AVC 8/8 ve HEVC 8/8. Flutter runner kopyalama testi, Clippy, screen.dart sözdizimi ve API 35 Kotlin tür kontrolü geçti. Kotlin denetiminde Flutter sınıflarının metot imzaları taklit edildi. Windows C++, Android bağlama, donanımsal kodlama ve ses çıkışı doğrulanmadı.

Taiga Apps · app::catalog ve admin_isolation, beş test geçti. Kimlik ve argüman sınırları, uzak ve sahte yönetici, parola, onay ve yeniden kullanım denendi. WinGet veya kurulum çalıştırılmadı.

Telefon · İlk testte destek rolüne geçirilecek test cihazının sahibi kurulmamıştı. Test verisine sahip kurulumu eklenince phone_control ve admin_isolation geçti. İki Iroh ucu, varsayılan ret, seçili sayacın başlıksız teslimi, sahte kimlik, iptal, tekrar, arka plan ve destek ayrımı sınandı. Clippy, API 35 Kotlin imza kontrolü ve Dart sözdizimi geçti. Gerçek Android izni, arama ve mesaj gönderimi denenmedi.

Aktarım · app::jobs, app::cache, folder_and_export, media_addresses, app::sync ve app::cloud ile 13 test geçti. stale_share içinde kuyruk yeniden açıldı, paylaşım aynı adlı başka bir dosyaya yönlendirildi, yeni kökten hiçbir dosya yayımlanmadı. legacy_queue_scope eski işlerin özet ve kaynak ayrımını doğruladı. Clippy geçti.

SAF · saf_publication ve edit_scope geçti. Tanıtıcıdan çok bloklu kopya, dizin aşımı, yanlış boyut, eski geçici dosya temizliği ve çakışmada koruma Linux üzerinde denendi. Clippy, Kotlin API 35 imza kontrolü, Dart sözdizimi ve JNI belge/ses eklerinin Linux üzerinde ikame Node ile tür kontrolü geçti.

Taşıma · verified_migration, app::jobs, folder_and_export, admin_isolation, app::sync, app::cloud birlikte 12 test geçti. İçerik listesi değişirse onay kabul edilmez. Gelenler altındaki ayrı grup ve iki gerçek kopya kontrol edildi. Önceki filtrelerle kesişir, test sayıları toplanmamalıdır.

Çözünürlük · resolution_switch ile aynı Iroh akışında değişen başlık ve yeni ana kare öncesi bağımlı kareyi atma sınandı. app::video içinde 5 test geçti, codec_over_iroh ayrıca scripts/test-codec.py ile geçti. AVC ve HEVC başına 8 kare Iroh, ayrıca aynı FFmpeg çözümleyicisinde 320 → 480 → 320 genişlikte 9 kare başarılı. Linux yazılım yolu. D3D11VA denenmedi.

Cihaz sağlığı için iki Linux uç arasında info izni öncesi ret, izinli sorgu, iptal sonrası ret, 39,9 ve 40 °C sınırı, ciddi ısıl uyarı ve talep üzerine ölçüm testleri geçti. Windows runner dosya yerleştirme testi geçti. Android API 35 ile geçici Flutter türlerine karşı Kotlin kaynak kontrolü ve dört Dart dosyası sözdizimi kontrolü geçti. Bunlar cihaz testi değildir.

### Belge ve oynatıcı
`cargo test --offline --locked --features app --lib -- media_dispatch_scope media_addresses` ile sınır, işlem değiştirme, eski paylaşım, dosya değişimi ve iptal testleri geçti. Ayrı süreçte `cargo test --offline --locked --features app --lib -- seek_over_native_bridge --ignored` gerçek C ABI üzerinden iki Iroh ucu arasında 600017 baytlık sentetik dizide sondan başa, ileri, geri ve kısa son parça okumalarını doğruladı. 256 KiB üzeri istek ve erişim iptalinden sonraki okuma reddedildi. Test medya kod çözücüsü çalıştırmaz. Kotlin API 35 geçici tür kontrolü, library.dart sözdizimi ve runner dosya kopyalama denetimi geçti.

`cargo test --offline --locked --features app --lib -- app::update app::jobs` altı test geçti. peer_release iki yerel Iroh ucu ve geçici anahtar kullanır. İzin öncesi, yanlış anahtar, onay sırasında değişen imzalı manifest ve farklı içerik reddedildi. İzinli sabit örnek Iroh Blobs ile kuyruğa alınıp teslim edildi. Kurulum dosyası üretilmedi.

## 7e03266 sonrası toplu kanıt · 2026-12-12

Hedefli oturum günlüklerinde yinelenen test adları bir kez sayıldığında **74 farklı Rust testi** geçti. Farklı geliştirme adımlarında çalıştırıldılar. Son kaynakta tek seferde tam test çalıştırılmadı. Son dar kontrol `cargo test --locked --offline --features app --lib -- paired_transfer admin_isolation app::migration app::update app::media app::personal app::phone app::health` ile 11 geçti. Süreç genelindeki FFI testi bu grupta atlandı ve ayrı süreçte geçti. `cargo fmt --check` ve `cargo clippy --offline --locked --features app --lib --tests -- -D warnings` başarılı.

Restic `restore_real_file` temiz geçici profilde tekrar geçti. Yazılımsal FFmpeg testinde AVC ve HEVC için ayrı ayrı Iroh üzerinden 8/8 kare bayt eşitliği ve ayrı 320 → 480 → 320 geçişinde 9/9 çözme görüldü. Bu kare sayıları FPS ölçümü değildir. Gerçek GPU, termal yük, pil tüketimi, Windows C++ derlemesi, Android çalıştırma, Flutter analizi, internet ve relay deneyi yapılmadı. Kotlin geçici Flutter imzalarıyla denetlendi. Dart denetimi sözdizimiyle sınırlıdır.
