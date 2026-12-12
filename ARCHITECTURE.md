# Mimari · TaigaLabs

## 0.4 uygulama akışı

Flutter → yerel JSON FFI → Rust Node → kimliği doğrulanan Iroh QUIC bağlantısı. Yerel komut kümesi uzak protokolden daha geniştir. Uzak taraf özelleştirilmiş bir komut listesiyle sınırlıdır. Eş olmanın ötesinde Cloud, çoğaltma, çalışma alanı, eşitleme, sağlık, sesli çağrı ve ekran girişine ayrı izin gerekir. Eşleme özel IPv4 üzerinden başlar. İnternet erişimi için iki cihaz da aynı kullanıcı denetimindeki HTTPS Iroh relay adresini seçer. Varsayılan dış relay yok.

| Veri | Kaynak ve yaşam döngüsü |
|---|---|
| Canlı erişim | Kullanıcının seçtiği harici kök salt okunur. Yazmalar yalnız yönetilen workspace içinde. Çöp ve sahneleme ayrı tutulur. |
| Aktarım | jobs.json atomik kuyruk, FsStore alıcı önbelleği, son hedef inbox. Gönderim yalnız yetkili tek dosyayı sunar. |
| Cloud | cloud.json sürüm indeksi ve cloud altında BLAKE3 nesneleri. İzinli üç düğümlü kopyada başlatan yalnızca talep iletir. |
| Eşitleme | mirrors-v1.json koşullar ve son uygulanmış özetler. mirrors içinde bağımsız sürümler. Çift yön için iki tarafta da yerel uygulama izni gerekir. |
| Bağımsız yedek | Restic v2 deposu ve ayrı kurtarma anahtarı. Uygulama kataloglarından bağımsızdır. Otomatik zamanlama oturumla sona erer. |
| Ekran | Android MediaProjection veya Windows.Graphics.Capture → yerel Rust belleğinde son JPEG → izinli izleyici. Giriş tek kullanımlık kare biletiyle ayrı kuyruğa alınır. Android JNI ve Windows C ABI uygulayıcıları yalnızca yerel paylaşım süresince tüketir. |

Yapılandırma ve çalışma dizinleri kullanıcı hesabı ve cihaz disk korumasına dayanır. Uygulama anahtarları Dart'a taşınmaz. Önizleme ve dışa aktarma için dosya parçaları, izleyici için görüntü kareleri taşınır. JSON kayıtları bağımsız atomik güncellenir, dosyalar arası işlem garantisi yoktur. Eski notlar sürüm tarihçesidir.

## 0.3 ortak oturum ve uygulama katmanı

Session TSC1 kilidini, açık kimliği ve güven listesini sahiplenir. CLI manuel ALPN ile devam eder. app özelliği yeni taigalabs/session/3 ALPN üzerinden Node, tek Tokio çalışma zamanı ve kısıtlı JSON komutları sağlar. Yeni dosya protokolü eski CLI ile konuşmaz.

Flutter Isolate.run içinden taiga_request çağırır, sonucu taiga_free ile bırakır. Yalnız komutlar, durum ve yollar taşınır. Anahtar ve dosya içeriği Dart'a dönmez. Android platform kanalı güvenli açılışı başlatır. JNI sırrı Rust'a verir. Windows tarafında DPAPI kullanılır.

Her get isteği için ayrı geçici Iroh Blobs deposu yalnız istenen dosyayı sunar. Alıcı FsStore önbelleği sunucuya bağlanmaz. Alıcı hash bazında eksik aralıkları ister. Hedefte geçici kopya tam BLAKE3 ve boyut doğrulamasından geçer, mevcut hedefi değiştirmeyen hard link ile yayımlanır. Kaynak silinmez.

## 0.2 Rust bağlantı motoru

`engine/src/lib.rs` Iroh Endpoint, doğrudan özel IPv4, süre sınırı ve iki ALPN protokolünü kapsar. `main.rs` yalnızca CLI adaptörü ve güven politikasını uygular. `vault.rs` şifreli kalıcılığı sağlar. Ağ kütüphanesini bir UI üzerinden çağırmadan önce güven kontrolünü ve kimlik deposunu ortak bir Rust oturum yöneticisine taşı. Düşük seviyeli Lan çağrısı tek başına kayıtlı eş politikası değildir. Grafik uygulamalar henüz bu motoru çağırmıyor.

## 0.1 çalışan referans istemciler

Tek süreç. `core` Android veya masaüstü API'si bilmez. Fingerprint akıştan 128 KiB bloklarla SHA-256 ve 64 bit boyut üretir. Akışı açıp kapatan platformdur. Comparison iki sonucu RAM'de tutar. Yeni okuma eski sonucu önce geçersiz kılar. UI iş parçacığı yalnızca durumu değiştirir. Java 17 araç zinciri, Android için Java 8 sözdizimi ve API 26 tabanı kullanılır.

`android` sistem belge seçicisi ve StatFs kullanır. Kalıcı URI izni istemez. `desktop` Swing, JFileChooser ve kullanıcı biriminin kullanılabilir alanını kullanır. Masaüstü paketinde jpackage ile çalışma zamanı taşınacak. `tests` ortak JVM testleridir. Ayrı UI maliyeti prototiple sınırlı. İş kurallarını ekranlara taşımayın.

## Planlanan sınırlar

1. Yerel anahtar sağlayıcısı → kalıcı cihaz kimliği → doğrulanmış eş → her işlem için ayrı izin. IP, görünen ad ve keşif paketi kimlik kanıtı olamaz. Windows ve Android alıcı veya gönderen olabilir. Eşleşmede yetenekler sürümlü olarak müzakere edilir.
2. Yerel SQLite kataloğu yalnızca gerekli olduğunda. Şema sürümü, işlem içinde ileri migrasyon, önce tutarlı kopya, daha yeni şemayı yazmaya kapatma ve geri dönüş testi. Sırlar işletim sisteminde. JSON yedek manifesti katalogdan bağımsız, sürümlü ve şifreli depoda.
3. Bağlantıda aynı LAN'da keşif ve doğrudan doğrulanmış oturum önce gelir. İnternette ulaşılabilir IPv6 veya IPv4, sonra eş bulma ve NAT geçişi, son seçenek şifreli relay. STUN dış adres adayını bildirir, TURN trafik taşır. Iroh kendi relay mekanizmasına sahiptir. İkisini birden kurma. CGNAT, simetrik NAT ve UDP kısıtları doğrudan yolu engelleyebilir. Güvenlik duvarını otomatik açma. Kendi relay'i için dışarıdan erişim, trafik ve sürekli açık makine gerekir. Ücretsiz üçüncü taraf sürekliliği varsayılmaz.
4. Dosya kökleri yetkiyle sınırlandırılır. Kesintide geçici hedef ve doğrulanmış parça günlüğü tutulur. Yeniden bağlanmada kaynak sürümü kontrol edilir. Tam içerik, uzunluk ve hedef diske yazma doğrulanmadan görünür hedefe geçilmez. Çakışma ayrı ad veya açık onay gerektirir.
5. Canlı erişim uzaktaki aslı okur. Cloud belirlenen fiziksel birimlerde ortak alan tutar. Senkronizasyon değişiklikleri ve onaylı silmeleri yayabilir. Yedek bağımsız anlık görüntüler tutar, diğer modların silmelerini almaz. Yedek hedefine normal dosya yetkisi verme.

## Ekran ve cihazlar

Android 14+ hedeflerinde her yakalama oturumu için kullanıcı onayı, mediaProjection türü foreground service, ilgili servis izinleri, görünür bildirim, VirtualDisplay öncesi callback ve onStop temizliği planlanır. AccessibilityService giriş için ayrı ve kullanıcı tarafından etkinleştirilen yetkidir. Güvenli yüzeyleri, kilidi ve üretici kısıtlarını aşma. Android'de sessiz sürekli kontrol vaat edilmez. Windows için kullanıcı oturumu ve ayrıcalıklı görevler ayrılacak. GPU kodlayıcı, ses, ekran ve giriş yetenekleri dinamik ölçülecek. Android sürüm ve dağıtım kuralları uygulama öncesi yeniden kontrol edilmeli.

Kaynaklar [MediaProjectionManager](https://github.com/aosp-mirror/platform_frameworks_base/blob/main/media/java/android/media/projection/MediaProjectionManager.java), [MediaProjection](https://github.com/aosp-mirror/platform_frameworks_base/blob/main/media/java/android/media/projection/MediaProjection.java), [AccessibilityService](https://github.com/aosp-mirror/platform_frameworks_base/blob/main/core/java/android/accessibilityservice/AccessibilityService.java). AOSP kaynak incelemesi yapıldı. developer.android.com doğrudan erişilemedi.

## 0.6 çalışma ömrü

Yerel giriş sonrasında Iroh başlar. Genel periyodik ping kaldırıldı. Yeniden bağlantı yalnız bekleyen aktarım varken denenir. Durum son teması ifade eder. Kullanıcı üç istekle teşhis yapabilir. Ön plan keşfi sürer. Gizlenen uygulamada aktif iş veya isteğe bağlı bekleme yoksa ağ ucu kapanır. Sürecin kapanmasına dayanıklı servis yoktur. Süreç içi görevler ve önbellek tamamen boşaltılmıyor. Restic zamanlayıcısı kaldırıldı. Tek okuma, GOMAXPROCS 2, Go yumuşak bellek hedefi 256 MiB, yükleme 4096 ve indirme 8192 KiB/sn. Bunlar ölçüm değildir.

## 0.6.1 ve panel

- Kimlik Iroh bağlantısından alınır. Hedefte gelen çağrı önce eş güvenini, destek rolünü ve ilgili istek sınırını, sonra işlem iznini denetler. Sahip oturumu yereldir. Uygulama listesi onayı tek kullanımlıktır. Alıcıya uygulama kimliği veya yerel yol verilmez.
- Görünürlük değişiminde Rust bekleyen işleri uyandırır. Gizlenince yeni kuyruk işi başlatılmaz, açık dosya kopyası süreç yaşadığı sürece sürebilir. Kural yoksa otomasyon zamanlayıcısı uyur. Bekleme seçeneği varsayılan kapalıdır. Eşleştirme ve katalog onayları gizlenince temizlenir. Restic varlığı düğüm açılırken alınır ve çalıştırma anında tekrar denetlenir.
- Android video yolu MediaProjection → MediaCodec Surface → JNI → Iroh video1 → JNI → MediaCodec SurfaceView. Flutter oturumu seçer. Kareler Dart veya JSON üzerinden geçmez. Iroh bağlantısı ve yetki modeli ortaktır. Dosya ve kontrol istekleri kendi akışlarını kullanır. Kayıpsız sıralı QUIC akışı gecikmeli paketleri bekletebilir. Üretim performansı ölçülmedi. JPEG yolu ayrı kalır.
- Panel yerleşimi ve ölçüm seçimi Rust'ta, görünüm Flutter'da, mobil donanım köprüsü Kotlin'dedir. Kalıcı kart adları kapalı listeden seçilir. Kullanıcı betiği veya dışarıdan makro çalıştırılmaz.

### Canlı video ve ses

Windows Graphics Capture, isteğe bağlı paylaşımlı FFmpeg SDK ile taiga_codec.h üzerinden aynı video1 akışını kullanır. Görüntü ve tek kullanımlık giriş bileti ayrı izinlidir. Ses için video isteği pcm48-v1 desteğini bildirir. Sunucuda kullanıcı onayı ve yeterli QUIC datagram boyutu varsa aynı bağlantıda tür 4, dört bayt büyük uçlu sıra numarası ve 960 bayt 48 kHz mono PCM16LE taşınır. 10 ms başına tek paket. Üretici dört paketle sınırlı. Alıcıda Tether tampon politikası 20 ms hedef ve 60 ms geçiş sınırıyla çalışır. Bunlar ölçüm değildir. Taşıma kayıplı ve sıkıştırmasızdır. Windows WASAPI → Rust karıştırıcı → Iroh → AudioTrack veya waveOut. Android kaynağı MediaProjection ile kullanıcı izinli medya sesidir. Dart kare veya örnek taşımaz.

### Dosyalar, aktarım ve platform sınırı
Canlı dizin komutları hedefteki paylaşım nesline bağlıdır. İzinli belge ve oynatma akışları tek Rust okuma denetiminden geçer. Android ProxyFileDescriptor ve Windows IRandomAccessStream işletim sisteminin aradığı konumu en fazla 256 KiB parçalarla karşılar. PDF sayfaları ve medya oynatıcısı ayrı yaşam döngülerine sahiptir. Aktarım günlüğü canlı dosyalar, imzalı paketler, taşıma ve eşitleme için mevcut Iroh Blobs işçisini kullanır. Taşıma kaynağı silmez. Güncelleme paketi çalıştırılmaz.

Cloud sürüm kayıtlarının mantıksal toplamı, tekil özetlerin içerik toplamı ve fiziksel disk boşluğu ayrıdır. Android kasa çıkışı kullanıcı hedefi seçmeden önce tüm doğrulama etiketlerinden geçer. Sağlık sorgusu bir istekle sınırlıdır. Yerel Android ısıl koşulları yeni eşitleme işini bekletebilir. Uzak ölçümler otomasyon komutu değildir.
