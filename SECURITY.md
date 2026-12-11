# Güvenlik sınırları

0.1 grafik istemcisi port açmaz, kayıt tutmaz, dosya yazmaz ve Android manifestinde izin istemez. Sistem seçicisinin sunduğu sağlayıcı veya bağlı ağ diski kendi bağlantısını kullanabilir. SHA-256 tek başına gönderenin kimliğini veya dosyanın okuma sırasında sabit kaldığını kanıtlamaz. Hassas özetleri paylaşmayın.

## 0.2 deneysel LAN sınırı

- Şifreli kasa yalnız CLI içindir. 16 bayt rastgele salt, 24 bayt rastgele nonce ve XChaCha20-Poly1305 şifreli gövde. RustCrypto Argon2id v19, 64 MiB, 3 tur, 1 yol. Açık gövde TSC1, 32 bayt Iroh anahtar tohumu, ardından 32 baytlık eş açık anahtarlarıdır. Dizin özel olmalı. Yalnız açık init oluşturabilir. Geçici dosyaya şifreli yazım, sync, atomik değiştirme ve süreç kilidi kullanılır. Eski geçerli dosyanın geri konulması iptali geri alabilir. Kasa kopyası kimliği klonlar. Güçlü benzersiz parola ve korunan dizin kullan.
- Her iki uç diğerinin 64 haneli hex açık kimliğini bağımsız güvenilir kanaldan doğrular. Otomatik ilk güven yok. Eşleştirme ve ping için ayrı ALPN kullanılır. Iroh QUIC/TLS oturumunda her iki kimlik sınanır. Sunucu beklenmeyen kimliğe uygulama akışı açmaz. Bağlantı kanıtı ve yerel kaydetme ayrı işlemlerdir. Kesintide tek taraf kaydedebilir, iki listeden kontrol edip eşleştirmeyi tekrarla.
- Açıkça verilen özel IPv4 veya loopback üzerinde tek oturum, 45 saniye, 4 bayt PING/PONG. Genel IP, wildcard, adres yayımı ve relay yok. Özel IP aynı fiziksel LAN kanıtı değildir. İlk yabancı istek denemeyi sonlandırabilir. İptal yereldir, kasa kilidi nedeniyle oturum bitince uygulanır. Dosya, ekran ve komut izni vermez.
- Iroh SecretKey yazılımda anahtar baytlarını gerektiriyor. Android Keystore ile dışa aktarılamayan sarmalama anahtarı, Windows kullanıcı DPAPI ile saklama planlanıyor. Bu, Ed25519 tohumunun çalışma anında bellekte bulunmasını engellemez. Üretim öncesi anahtar ve izin modeli ayrıca test edilmeli.

## Ürün erişiminden önce gerekli

- Android Keystore ve Windows kullanıcı kapsamlı CNG/DPAPI. Özel anahtar dışarı aktarılmamalı. QR ile açık anahtar bağlama, ilk eşleşmede iki tarafta onay, kurulu güveni kayıpsız saklama, iptalde etkin oturumları kapatma. Standart kütüphaneler, tekrar saldırısına karşı taze sınamalar, TLS 1.3 destek kontrolü. Kimlik değişiminde sessiz yeniden eşleşme yok.
- Varsayılan ret. Okuma, yazma, ekran, giriş, pano ve güç ayrı yetkiler. Serbest komut kabuğu açma. Yerel servis gerekirse işletim sistemi erişim kontrolü kullan. Kayıtlarda anahtar, içerik, tam yol tutma.
- Kök dışına kaçış, sembolik bağ, junction, alternatif veri akışı ve doğrulamadan sonra yol değiştirme testleri. Android'de yalnızca verilen URI kapsamı. Dosyayı otomatik silme. Kritik işlemlerde yeniden doğrulama.
- Yedek deposunu ayrı yazma yetkisi ve append-only ile koru. Saklama ve temizlik yetkisi ayrı. Kaynakla aynı fiziksel disk, farklı bölüm bile olsa arıza koruması sağlamaz. Diskin fiziksel kimliği belirsizse uyar. Çevrimdışı kurtarma anahtarı, doğrulanmış anlık görüntü ve boş hedefe gerçek geri yükleme olmadan format onayı verme. Yerel katalog silinerek geri dönüş sınanmalı.
- Güncellemede SHA-256 yanında güvenilir yayıncı imzası ve sürüm gerileme kontrolü gerekli. Debug imzasını üretime taşıma. Her bağımlılık değişikliğinde upstream güvenlik duyuruları ve geçişli bağımlılıkları yeniden denetle.
