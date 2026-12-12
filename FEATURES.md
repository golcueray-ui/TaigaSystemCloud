# Durum · 0.4.0-dev motor ve 0.1.0-dev istemciler

Durumlar Planlandı → Geliştiriliyor → Derlendi → Otomatik test edildi → Gerçek cihazda test edildi → Tamamlandı. Platform nedeniyle kısıtlı ayrıca işaretlenir. Alt bileşen başarısı bütün özelliği onaylamaz.

| İşlev | Durum | Sınır |
|---|---|---|
| Akış SHA-256, uzunluk, karşılaştırma, kapasite biçimi | Otomatik test edildi | JVM, aktarım yok |
| Masaüstü paneli | Otomatik test edildi | Linux headless çizim, seçim etkileşimi bekliyor |
| Android açık/koyu panel, seçici, kapasite ve Hakkında | Derlendi | API 26+, paket ve imza kontrolü |
| Windows uygulama paketi | Geliştiriliyor | JAR var, EXE bekliyor |
| Şifreli kimlik, yeniden başlatmada kalıcılık, güven iptali ve yabancı kimliği reddetme | Otomatik test edildi | CLI, işletim sistemi deposu bekliyor |
| Karşılıklı tam kimlik eşleştirmesi ve iki yönlü LAN ping | Otomatik test edildi | Linux üzerinde iki süreç, fiziksel ağ ve grafik arayüz bekliyor |
| İnternet, P2P ve relay | Geliştiriliyor | Ağ koşullarına bağlı |
| QR davet metni, onay, yeniden kullanım reddi | Otomatik test edildi | Kamera ve ekran doğrulanmadı |
| İmzalı keşif, yeniden bağlanma | Geliştiriliyor | İmza ve adres testi geçti, multicast ve zamanlayıcı saha testi yok |
| Dosya aktarımı, doğrulama, kopmada devam | Otomatik test edildi | Linux loopback, 8 MiB, işlem içinde yeniden istek |
| Salt okunur klasör listeleme, izin ve iptal | Otomatik test edildi | Linux, Windows reparse ve Android belge sağlayıcıları bekliyor |
| Flutter, FFI, Android Keystore, Windows DPAPI | Geliştiriliyor | Kaynak var, platform doğrulaması yok |
| Canlı ekran ve kontrol | Geliştiriliyor | Android'de onaysız yakalama platform nedeniyle kısıtlı |
| Canlı dosya erişimi ve kişisel Cloud | Geliştiriliyor | Ayrı davranışlar |
| Bağımsız yedek ve gerçek kurtarma | Otomatik test edildi (Linux) | Format onayı yok |
| Senkronizasyon, yönetim, otomasyon | Geliştiriliyor | ROADMAP.md |

## 0.4 ekleri

Kuyruk kaydı ve çalışma klasörü işlemleri otomatik test edildi. Tam süreç yeniden başlatma, Windows junction ve cihaz testleri bekliyor.

İnternet ve cihaz bilgileri geliştiriliyor. Relay adres kontrolü otomatik test edildi. Gerçek NAT geçişi bekliyor.

Restic yerel şifreli yedekleme ve doğrulamalı geri yükleme Linux üzerinde otomatik test edildi. Format onayı yok.

Cloud yükleme, BLAKE3 tekilleştirme ve sürüm indirimi loopback testi geçti. Harici depolar ve otomatik çoğaltma bekliyor.

Flutter kaynakta · dar ekranda sekmeli dosyalar, genişte iki panel, Ctrl+E/J, izinler, metin ve cihaz bilgisi, sürüm indirme ve Restic. SDK doğrulaması yok.

Eşitleme ve otomasyon · Rust yerel iki uç testi geçti. Ayrı okuma izni, sürümlü alım, toplu değişiklik durdurması, medya ve Android ağ/pil kuralları. Çift yönlü birleşim ve kapalı uygulamada görev yok.

Ekran · Android kaynak ve Flutter izleyici geliştirmede. Yalnız görüntü, en çok 5 dakika, 2 kare/sn üst sınır. Windows yakalama, ses ve giriş yok.

Dosyalar · Alt klasör kuyruğu, paylaşımlarda arama, Windows dışa aktarma ve desteklenen sistemde akışla kaydetme. Arama cihaz başına en çok 200 sonuç. Boş klasör kopyalanmaz.

Otomatik yedek · 1, 6 veya 24 saatte tekrar, yalnızca ilk başarılı işlem sonrası. Hata tekrarı durdurur. Kalıcı sistem zamanlayıcısı ve uzak sunucu testi yok.

Platformlar · Runner hazırlama betiği ve iki genişlik için Flutter testi kaynakta. Gerçek Flutter şablonu ve native yerleşim denenmedi.

Ağ durdurma · Linux testi geçti. Flutter düğmesi ve gerçek Wi-Fi geçişi doğrulanmadı.

Klasör düzenleme · Linux testinde iç içe boş klasör, kopya doğrulama, hedef çakışması, sembolik bağ reddi ve çöp kutusundan dönüş geçti. Uzak Flutter menüsü izin sorguluyor.

Ekran girişi · İki uçta tek kullanımlık bilet ve izin sınırları test edildi. Android dokunma/kaydırma hizmeti kaynakta. Fiziksel giriş ve klavye cihaz testi yok.

Windows ekran kaynağı ve sınırlı giriş · Geliştiriliyor. Standart Edit metni ve tek pencere, ekran içi durdurma düğmesi. C++ ve gerçek cihazlar doğrulanmadı.

Cloud · Yerel ve üçüncü cihazdan izinli sürüm çoğaltma Linux döngü ağında test edildi. Aynı boyutta bozuk içerik reddedilir. Üç fiziksel cihaz ve otomatik çoğaltma bekliyor.

Senkronizasyon · İki tarafta izin verilirse karşılıklı uygulama Linux testinden geçti. Silme yayılmaz. Aynı dosyada çakışmada yerel içerik ve gelen sürüm korunur.

Ağ · Son seçilmiş doğrudan/relay yolu ve QUIC RTT ölçülüyor. Yerel sinyal testi geçti. Gerçek relay, CGNAT ve Wi-Fi/mobil geçiş sınanmadı.

Kurtarma · Temiz Linux profilinde ayrı anahtar kopyasıyla tek dosya geri getirildi. Başka dosya yazılmadı. Disk ön kontrolü ve Windows kayıtlı program listesi kaynakta. Otomatik kurulum yok.

Önbellek · Iroh GC, sıradaki ve duraklatılmış hash koruması, kesintiden sonra depo açma otomatik test edildi. Gerçek süreç ölümü ve güç kesintisi bekliyor.

Cihazlar · Android önde ve normal ses modundayken çaldırma, Windows CPU/RAM/pil kaynak kodu hazır. Linux izin testi ve CPU matematiği geçti. Ortam ölçümü yok.

Konumlar · Alan ve eşe göre yerel favoriler ve isteğe bağlı geçmiş Rust testinden geçti. Flutter kullanım testi yok.

ZIP · Çalışma alanında güvenli geçici hedef, çakışma reddi ve açma sınırları Linux testinden geçti. ZIP64 ve mobil cihaz testleri bekliyor.
