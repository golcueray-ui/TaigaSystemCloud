# Güvenlik sınırları

Bugün uygulama port açmaz, kayıt tutmaz, dosya yazmaz ve Android manifestinde izin istemez. Sistem seçicisinin sunduğu sağlayıcı veya bağlı ağ diski kendi bağlantısını kullanabilir. SHA-256 tek başına gönderenin kimliğini veya dosyanın okuma sırasında sabit kaldığını kanıtlamaz. Hassas özetleri paylaşmayın.

## Ağdan önce gerekli

- Android Keystore ve Windows kullanıcı kapsamlı CNG/DPAPI. Özel anahtar dışarı aktarılmamalı. QR ile açık anahtar bağlama, ilk eşleşmede iki tarafta onay, kurulu güveni kayıpsız saklama, iptalde etkin oturumları kapatma. Standart kütüphaneler, tekrar saldırısına karşı taze sınamalar, TLS 1.3 destek kontrolü. Kimlik değişiminde sessiz yeniden eşleşme yok.
- Varsayılan ret. Okuma, yazma, ekran, giriş, pano ve güç ayrı yetkiler. Serbest komut kabuğu açma. Yerel servis gerekirse işletim sistemi erişim kontrolü kullan. Kayıtlarda anahtar, içerik, tam yol tutma.
- Kök dışına kaçış, sembolik bağ, junction, alternatif veri akışı ve doğrulamadan sonra yol değiştirme testleri. Android'de yalnızca verilen URI kapsamı. Dosyayı otomatik silme. Kritik işlemlerde yeniden doğrulama.
- Yedek deposunu ayrı yazma yetkisi ve append-only ile koru. Saklama ve temizlik yetkisi ayrı. Kaynakla aynı fiziksel disk, farklı bölüm bile olsa arıza koruması sağlamaz. Diskin fiziksel kimliği belirsizse uyar. Çevrimdışı kurtarma anahtarı, doğrulanmış anlık görüntü ve boş hedefe gerçek geri yükleme olmadan format onayı verme. Yerel katalog silinerek geri dönüş sınanmalı.
- Güncellemede SHA-256 yanında güvenilir yayıncı imzası ve sürüm gerileme kontrolü gerekli. Debug imzasını üretime taşıma. Her bağımlılık değişikliğinde upstream güvenlik duyuruları ve geçişli bağımlılıkları yeniden denetle.
