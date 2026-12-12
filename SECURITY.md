# Güvenlik sınırları

## 0.3 uygulama motoru

- 90 saniyelik QR içinde tam anahtar, LAN adresi, son zaman, 32 bayt OS rastgele nonce ve Ed25519 imzası var. Davet yalnız bellekte, ilk geçerli talepte tüketilir. Tarayan ekranın kimliğini gösteren cihazda **tam olarak karşılaştırmadan onaylama**. Fotoğraflanmış QR ilk talebi engelleyebilir. Saatler yakın olmalı. Her iki uç QUIC kimliğini doğrular. İki kasa yazımı dağıtık atomik işlem değildir.
- Uygulama başlatılınca açık kimlik ve adres imzalı olarak 10 saniyede bir 239.255.73.41:43741 grubuna TTL 1 ile duyurulur. Yerel ağdaki gözlemciler cihazı izleyebilir. Multicast soketi tüm IPv4 adreslerinde dinler, ilk özel IPv4 arayüzüne katılır. Kaynak ve imza kontrolü güven vermez. Çevrimiçi durum son 35 saniyedeki başarılı bağlantıya dayanır. Güvenilir uçlara yaklaşık 15 saniyede bir yeniden ping denenir. Ağ arayüzü değişimi ve tamamen durdurma henüz yok.
- Güven dosya izni sağlamaz. Eş başına açıkça seçilen tek dosya veya dizin oturuma özel, salt okunur. Kök cap-std dizin yetkisiyle açılır. Bağlantılar ve uygunsuz yol bileşenleri reddedilir. Paylaşım değişimi/iptal ilgili işlemlere iptal sinyali verir. Klasör içindeki yeni içerik de açılır. Windows junction ve dosya değişimi yarışlarını gerçek cihazda sına. Bir dizinde en fazla 1024 kayıt ve 1 MiB yanıt. Sayfalama henüz yok.
- AndroidKeyStore AES-256-GCM ve kullanıcı DPAPI rastgele kasa parolasını sarar. Özel Ed25519 anahtarı işlem belleğine açılır. Eksik anahtar ya da kasa sessizce yenilenmemeli. İlk kurulum iki dosya arasında kesilirse kullanıcı müdahalesi gerekebilir. Bellekteki açık anahtar materyali, önbellek ve disk geri alma risklerini ayrıca değerlendir.
- Alıcı önbelleği, indirilenler ve gönderim geçici kopyaları içerik olarak şifrelenmez. Ek disk alanı gerekir. Otomatik önbellek temizliği henüz yok. Boş alan yetmiyorsa yeniden denemeyi durdur. Yalnız kişisel cihazlar ve güvenilen ağda deneyin.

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

## 0.4 bağlantıları

Relay boşken seçili özel IPv4 arayüzüne, ağ yoksa loopback adresine bağlanılır. Yalnız açılışta açıkça girilen HTTPS Iroh relay adresi internet yolunu etkinleştirir. Bu durumda UDP soketi tüm IPv4 arayüzlerini kullanır. Uzak erişim QUIC kimliği ve yerel güven listesi gerektirir. İlk eşleştirme yerel uçlarla sınırlandırılır. Her iki uç aynı kendi barındırdığınız Iroh relay adresini kullanmalıdır. Trafik şifrelidir, relay adres ve trafik metadatasını görür. CGNAT ve UDP kısıtlarında doğrudan bağlantı garantisi yok. Üçüncü taraf ücretsiz relay seçilmedi. Sunucu, trafik ve süreklilik kullanıcının sorumluluğundadır. Android arka planda keşif durur, bu durum diğer açık oturumları sonlandırmaz.

Kurtarma yalnız yerel komuttan erişilir. TaigaLabs-Recovery.key açık kurtarma sırrıdır. Çevrimdışı, erişimi kısıtlı ve kaynakla farklı fiziksel medyada tutulmalı. Her yeni depoya ayrı boş anahtar dizini seçilir. Aynı sürücü koruma sağlamaz. Farklı bölüm de aynı diskte olabilir. Windows disk numarası ölçümü belirsiz kalabilir. Restic check ve gerçek geri yükleme ayrı işlemlerdir. Format kararı üretilmez. Append-only garantisi REST sunucusunun ayrı yönetim politikasına bağlıdır.

0.4 Cloud yetkisi tek cihazda ortak havuzdaki tüm sürümleri okuma ve yeni içerik ekleme hakkıdır. Silme ve komut çalıştırma yetkisi vermez. Disk şifreleme ve kapasite yönetimi cihaz sahibindedir. Yazma izni alan bir cihaz depolamayı tüketebilir.

### Etkileşimli paylaşım

Görüntü ve dokunma varsayılan olarak kapalıdır. Sistem onaylı paylaşım bir eşe ve en fazla 300 saniyeye bağlı. Giriş için paylaşan cihazda ayrıca izin istenir. Yeni kareyle verilen 24 baytlık rastgele bilet tek kullanımlıdır ve karenin üretiminden en geç iki saniye sonra geçersizdir. Onay yalnız kuyruğa kabul anlamına gelir. İstemci olayı otomatik tekrar göndermez.

Android erişilebilirlik hizmeti yalnız hareket gönderebilir. Pencere metni ve bildirim içeriği okuma yetkisi istemez. Yerel kullanıcı sistem ayarından açmalıdır. Bu güçlü izin, açık uygulamalarda geri alınamaz işlemler yapabilir. Yalnız güvenilir eşle, hassas uygulamalar kapalıyken deneyin. Kilit ve ekran sınırı kontrolü vardır, fiziksel cihazda doğrulanmadı. Android 14+ etkileşim için tam ekran boyutu doğrulanmalıdır. Paylaşım bildirimden durdurulabilir. Hizmet etkin bırakılmış olsa bile tek başına ağdan girişe izin vermez. Dağıtım öncesi erişilebilirlik politikası ve izin açıklamalarını cihazda sınayın.

Windows adaptörü yalnız seçilen görünür pencereyi Windows.Graphics.Capture ile yakalamayı hedefler. Tüm masaüstü yedeği yok. İzinli tıklamalar hedef öndeyken istemci alanındaki aynı alt pencereye yönlendirilir. Metin yalnız odaktaki standart Edit alanına, parola ve salt okunur stil denetimiyle gönderilir. Sistem kısayolları, yönetici erişimi ve genel klavye enjeksiyonu yok. Özel denetimler ve modern tarayıcılar bu olayları reddedebilir. Pencere boyutu değişince veya simge durumuna küçültülünce paylaşım kapanır. Uygulama içeriği hassas olabilir. Başka gizli bilgi içeren pencereyi seçmeyin. Saha testi yapılmadan güvenlik garantisi verilmez.

Cloud kopyasını üçüncü cihazdan başlatmak için kaynakta hem yönetici eşe Cloud ve kopya başlatma hem de hedef eşe Cloud izni gerekir. Hedef de kaynak eşe Cloud izni vermelidir. İstek yalnız katalogdaki ad ve BLAKE3 özetine bağlanır. Birden çok izinli cihaz diski doldurabilir. Kopya bağımsız Restic yedeği değildir.

Çalışma alanına eşitleme ayrıca yerel onay ister. Böyle bir klasörü okuyabilen diğer cihazlar yeni içeriği de okuyabilir. Yereldeki BLAKE3 son uygulanan değerle aynıysa eski sürüm çöpe alınır. Çakışma halinde uzak içerik ayrı sürümde kalır. Eskiyi çöpe alma ve yeniyi yayımlama ayrı atomik taşımalardır. Güç kesilirse önce çöp kutusu ve sürümler denetlenmelidir. Tarama değişikliği boyut ve son değiştirme zamanından anlar, aynı zamana ve boya döndürülen değişiklikleri kaçırabilir. Bağımsız yedek tutun.

0.4 alıcı Iroh Blobs önbelleğinde uygulama açıkken her 12 saatte yerleşik temizlik çalışır. Devam edebilir işler özetleriyle, devam eden akışlar geçici etiketle korunur. Tamamlanan bağımsız dosyalar, Cloud nesneleri ve Restic deposu temizlik kapsamına girmez. Bu işlem diskten güvenli veri silme veya şifreleme garantisi vermez.

ZIP işlemleri yalnız yerel çalışma alanından, ayrı geçici hedef ve çakışmasız yayımlamayla çalışır. Mutlak yol, üst dizin, bağlantı, şifreli girdi ve örtüşen alanlar reddedilir. Kötü niyetli genişlemeye karşı 16.384 kayıt, 64 seviye, 64 MiB serbest alan payı ve 64 MiB üzerindeki içerik için 500 kat açılma sınırı var. Bu kaynak korumaları normal dosya aktarımı için kota değildir. Arşivlere sır veya anahtar koymayın.

## 0.5 medya ve yerel işlemler

Her uzak aralık isteğinde paylaşım denetlenir. Oturum damgası paylaşım kimliği, boyut ve değişim zamanını içerir. Kriptografik içerik özeti değildir. Daha önce teslim edilen veya oynatıcıya alınan baytlar geri çekilemez. Tam dosya aktarımı için BLAKE3 doğrulamasını kullan. Android SAF seçimi yalnız okuma verir. İçe aktarılan bağımsız kopya çalışma alanı paylaşımına tabi olur. Uygulama zorla kapanırsa özel önbellekte geçici kopya kalabilir.

Wake-on-LAN yalnız yerel kullanıcı onayı ile özel IPv4 arayüzünden UDP 9 yayını yapar. MAC ağda görünür. Paket teslimi ve cihazın uyanması doğrulanamaz. Uzaktan komut kabul etmez.

## 0.6 yerel sahip ve cihaz rolleri

İlk kurulum yalnız güvenilen işletim sistemi hesabında yapılmalı. Sahip yerel kullanıcıdır. Ağdan gelen rol beyanı kabul edilmez. İlk yönetici kurulumunda TSC1 kimliği ve eşleri korunur, şifreli TSC2 içine Argon2id parola ve rastgele kurtarma kodu doğrulayıcıları ile eş rolleri kaydedilir. Eski istemciler TSC2 açamaz. Geçişten önce platform anahtarları ve profili koru. Parola sıfırlama kodu yenilenir. Kod kayıp DPAPI veya Keystore anahtarının yerini tutmaz. Yerel işletim sistemi ele geçirilmesine ve eski dosyanın geri konmasına karşı koruma yok.

Eşler Standart başlar, kaynak izinleri yoktur. Kendi cihazında destek verilecek eşi Destek olarak işaretle. Bu eş yalnız ping alabilir ve gönderebilir, kendi cihazındaki paylaşımı yerelden onaylarsa görüntü ve izinli giriş isteklerini sen başlatabilirsin. Destek rolü eşin kendi cihazının sahipliğini değiştirmez. Yerel cihazdaki açık FFI oturumu aynı süreçte güvenilir kabul edilir. Merkezi çok kullanıcılı hesap yönetimi yok.

## Taiga Vault V1

Her işlem ayrı parola gerektirir. Kalıcı açık kasa anahtarı yoktur. Yönetici hesabı kurtarma kodu bu parolayı sıfırlamaz. Windows dışa aktarması için yalnız özel, paylaşılmayan bir hedef seç. Yetkili hedefte geçici dosya kullanılır, tamamı doğrulanmadan son adıyla yayımlanmaz. Güç kesilirse geçici açık kopya kalabilir. Flutter metinlerinin bellekten güvenli silinmesi garanti edilmez. Android dosya seçicisinin açık metni önbelleğe alması engellenene kadar Android arayüzü kapalıdır.

Taşınabilir ikili biçim TAIGAV01, 16 bayt rastgele tuz, 19 bayt rastgele STREAM nonce, 2 bayt büyük endian şifreli başlık uzunluğu, şifreli JSON [dosya adı,boyut]. Argon2id v19 m=65536 KiB t=3 p=1, 32 bayt anahtar. XChaCha20Poly1305 STREAM BE32 ilk next kaydı başlık, ardından her tam 262144 bayt için next, kalan için boş olsa bile last. Her kayıtta 16 bayt etiket. Ek bayt reddedilir. Dosya boyutu gizlenmez. Orijinal silinmez. Canlı cihaz güven deposundan ayrı dosyadır.

## Taiga Update · çevrimdışı denetim

TAIGA_RELEASE_PUBLIC_KEY derleme ortamında tanımlanmış, yalnız sürüm imzası için ayrılmış Ed25519 açık anahtarıdır. Özel anahtar repoya veya istemciye girmez. Bu sürümde pin tanımlanmadı. Yokluğunda kontrol kapalıdır. İmza 64 ham bayt ve girdi en çok 16 KiB özgün UTF-8 JSON baytlarıdır. Alanlar product (TaigaSystemCloud), version (kararlı SemVer), platform ve arch (Rust OS ve ARCH), bytes, blake3 (hex), changes. Paket çalıştırılmaz. Dağıtım öncesinde yeniden doğrulama, işletim sistemi imzası, anahtar döndürme, kalıcı geri sürüm koruması ve kurtarma gereklidir.

## HTTPS indirme kuyruğu

Yalnız HTTPS 443 ve genel IPv4 alan adı. DNS sonucundan tek adres sabitlenir. Yönlendirme ve proxy kapalı. Yerel kullanıcı her indirme ve sürdürme için göndereni, bağlantıyı, adı ve BLAKE3 değerini denetler. Gönderenin verdiği özet kaynağın güvenilirliğini kanıtlamaz. Gizli URL göndermeyin. İçerik çalıştırılmaz. İndirme alanı yönetilen gelen kutusudur. Kuyruk 12 kayıtla ve gönderen başına 4 kayıtla sınırlı, tek etkin görev, hedef hız 4 MiB/sn. İptal veya oturum sonu kısmi veriyi kaybettirebilir. Zorla süreç sonlandırmada geçici dosyaların temizliği bekliyor. TLS için mevcut ring sağlayıcısının kuantum sonrası anahtar değişimi desteği yok.

## Video izleme
Android ekranı yalnız yeni MediaProjection onayı, görünür bildirim, önceden eşleşmiş tek izleyici ve en fazla beş dakika ile açılır. Video giriş yetkisi vermez. İstemci ekranı kapatınca uzaktaki paylaşım süresi içinde aynı izleyici tekrar bağlanabilir. Yayınlayan kişi Durdur ile izni kaldırır. Bekleyen dört erişim birimi aşılırsa ana kare beklenir. Ağ ve donanım tamponları ayrıca ölçülmelidir. Aynı QUIC oturumu için video1 isteği, ardından en fazla 2 MiB boyutlu uzunluk önekli ikili erişim birimleri kullanılır. H.264/H.265 dağıtımındaki bölgesel patent yükümlülükleri ayrıca incelenmelidir.

Video kodlayıcı izleyici yokken kareleri JNI üzerinden kopyalamaz. İlk bağlantı veya yeniden bağlanma için 30 saniye tanınır. Video paylaşımı ekran kilidinde ve süre dolduğunda kapatılır. Etkin oturumun mevcut denetimi saniyede bir kez Rust kuyruğuna bakar. Taşmada bit hızı hedefi dörtte bir azaltılır, beş sakin örnekte başlangıç hedefinin onda biri kadar artırılır. Kodek değişikliği reddederse dinamik ayar bırakılır. Bu mekanizma uçtan uca bant genişliği ölçmez. Android üzerinde henüz sınanmadı.

### Uygulamalar ve bildirimler

Yerel WinGet sorgusu dışarıdan komut veya paket adı almaz. WinGet, sistemdeki kaynaklara ve App Installer kurulumuna güvenmeyi gerektirir. Uzaktaki eşin tek kullanımlık liste isteği yalnız yerelde incelenip seçilmiş en çok 20 ad ve sürümü alabilir. Kayıt defterinden kaldırma dizesi çalıştırılmaz. Destek rolüne erişim kapalıdır. Son 50 uygulama içi bildirim süreç belleğinde kalır. Gelen metnin türü hedefte İleti olarak atanır. İşlem özetlerine yol, bağlantı, parola veya kurtarma anahtarı eklenmez. Windows sistem bildirimleri alınmaz. Android için aşağıdaki isteğe bağlı sayaç sınırları geçerlidir.

### Windows video önkoşulları

Monitör paylaşımı tüm masaüstünü ve bildirimleri gösterebilir. Tek pencere varsayılandır. Paylaşan kişi seçimi yaptıktan sonra izleme oturumu açılır. Video girişi kendiliğinden etkinleştirmez. WGC erişim kaybı, boyut değişikliği, iptal, görüntüleme süresinin bitmesi ve izleyicisiz 30 saniye yakalamayı sonlandırır. Beklenen davranış cihazda sınanmalıdır. Kod çözme güvenilmeyen girdiyi işler. Güncel ve doğrulanmış FFmpeg paylaşımlı kütüphaneleri ve güncel sürücüler gereklidir. Üst sınırlar 2 MiB birim ve 2560×1440 ya da dikey karşılığıdır.

### Ortak pano

Pano kendiliğinden okunmaz. İzin bir eş için, en çok 1024 bayt düz metin ve tek alımla 60 saniye geçerlidir. Bekleyen izin gizlenince veya erişim kaldırılınca temizlenir. Gönderenin önizleme ve alıcının sistem panosuna yazma onayı ayrıdır. OTP filtresi olasılıksaldır. Parola veya kişisel veri göndermeyin. İşletim sistemi panosu uygulama dışındadır.

Yalnız elle kaydedilen geçmiş yerel clips-v1.enc içindedir. Cihazın korunan anahtarından BLAKE3 derive_key ile ayrı bağlamda anahtar elde edilir. RustCrypto XChaCha20-Poly1305 her atomik kayıt için rastgele 24 bayt nonce kullanır. Cihaz anahtarını kaybederseniz geçmiş açılamaz. Eski geçerli dosyayı geri koymaya karşı koruma yoktur. Yedi gün saklama, sabitlenenler hariç ilk sonraki erişimde uygulanır. Toplam 50 kayıt sınırı vardır. Silme fiziksel diskte güvenli yok etme garantisi sağlamaz.

### Medya

Uzak eylem yalnız altı medya isteğinden biri olabilir. Hedefte önce medya izni, sonra 30 saniye içinde yerel kullanıcı onayı gerekir. Rastgele onay kimliği yalnız hedefe verilir ve bir kez tüketilir. Gizlenme, rol değişikliği ve yetki kaldırma bekleyen onayı iptal eder. Uzak isteğin alındığı bilgisi yürütme sonucu değildir. Pano, mikrofon, karıştırıcı, profil düzenleme ve çalıştırma uzaktan çağrılamaz. Mikrofon düğmesi Windows varsayılan kayıt aygıtının sessiz durumunu yerel onayla değiştirir, ses yakalamaz.

### Video üzerinden ayrı giriş izni

Yayınlayan kişi yalnız görüntü yerine açıkça denetimi seçerse, canlı akış üzerinde giriş bileti verilebilir. Android'de ayrıca erişilebilirlik servisi ve ekran boyutu onayı gerekir. Monitör paylaşımında giriş kapalıdır. Windows yalnız öndeki seçili pencerede sınırlı fare olayları ve standart, yazılabilir, parola olmayan Edit alanına kısa düz metin kabul eder. Eski JPEG akışı korunur.

video1 isteğindeki tickets alanı sadece uyum göstergesidir. Sunucu yerel izni ve canlı akışı denetler. Ana kareden sonra tür 3 paketinde metin yetkisi bayrağı ve 24 rastgele bayt taşınır. Bilet ilk denemede tüketilir, iki saniyeyi geçemez. Akışın yaşam süresi nesnesi bırakılınca bekleyen bilet ve giriş de geçersiz olur. Yeni izleyici kaydı önceki değerleri sıfırlar. Kontrol verisi ayrı Iroh isteğinde gider. Gönderilen girişin işletim sistemi tarafından uygulanması garanti edilmez.

Cloud özeti tam Cloud yetkisi gerektirir. Liste satırlarından yükleyen cihazın kimliği çıkarılır. Dizin sayfaları 100 kayıtla sınırlıdır. Eski istemciler yalnız ilk sayfayı göreceği için iki ucu birlikte güncelleyin. Hesap içerik dizinine dayanır, disk doğrulaması yapmaz. Boş ve toplam alan ayrı dosya sistemi ölçümleridir. JSON dizini bütün olarak belleğe alınır.

### Android kasa belgeleri

Yalnız yerel Flutter oturumu ve sistemin belge seçicisi kullanılır. Kotlin sadece kendi açtığı tanıtıcıyı özel JNI çağrısına ödünç verir. Ağ ve JSON istekleri tanıtıcı kabul etmez. Parola pano veya günlük üzerinden geçirilmez. Değiştirilebilir tamponlar temizlenir ancak Dart dizgileri ve platform kopyalarının bütünüyle silinmesi garanti edilemez. Sistemden yerel belge istenir. Sağlayıcıya güvenilmelidir.

Kaynak korunur. TAIGAV01 son bloğu doğrulanana kadar çıktı uygulamaya özel, isimsiz geçici dosyadadır. Açık kopya oluşturma ayrı onay gerektirir. Çıktı adı sistem seçicisine görünür. İkinci seçim için tek kullanımlık bilet iki dakika geçerlidir. Yalnız boş, normal, okunup yazılabilir hedef kabul edilir. Kaydetme sonrası BLAKE3 tekrar okunur. SAF atomik yayın garantilemez. Kesilme veya yazma hatasında seçilen yerde eksik, hatta şifresiz çıktı kalabilir. Uygulama hedef silmez. Kaynak için bir kopyalık geçici alan, ardından hedefte ayrıca çıktı alanı gerekir.

### Canlı sistem sesi

Ses iki uçta da başlangıçta kapalıdır. Yerel paylaşım ve izleme tercihi birlikte gerekir. Her paylaşım yeni yerel numara kullanır. Numara uzaktan alınmaz. Rust yalnız yetkili ve bağlı video izleyicisine, var olan QUIC oturumunda ses yollar. Herhangi bir ağ isteğiyle kayıt başlatılamaz. Windows varsayılan ses çıkışı pencere sınırını aşar ve diğer uygulamaları, bildirimleri veya özel konuşmaları içerebilir. Android 10 ve üstü RECORD_AUDIO ile MediaProjection onayı ister. Yalnız yakalanabilir USAGE_MEDIA kullanılır. Mikrofon veya telefon görüşmesi kaynağı seçilmez. Kayıp datagram tekrar gönderilmez.

WinGet değişiklikleri yalnız yerel Taiga Apps ekranında tam paket kimliği, winget kaynağında ayrıntı incelemesi, iki dakika içinde tek kullanımlık onay ve sahip parolası ister. Pencere gizlenince inceleme düşer. Uzak komut, kabuk, sessiz kip, otomatik sözleşme kabulü ve yeniden başlatma yok. Kimlik incelemesi sürümü sabitlemez. Kaynak veya paket bu arada değişebilir. Kurucu ve yayıncı ayrıca denetlenmeli. Kaldırma veri kaybına yol açabilir. Android yalnız kullanıcıyı sistem ekranına yönlendirir.

### Telefon ve bildirimler

Telefon taslağı ve bildirim özeti iki ayrı, varsayılanı kapalı cihaz iznidir. Her iki uçta destek rolü engellenir. Android hedefinde taslak yalnız öndeyken 60 saniye geçerli olur. Kullanıcı onayı, tek kullanımlık rastgele kimlik ve Android ekranı gerekir. Ekran paylaşımı sırasında taslak açılamaz. Kısa numara, USSD ve çok alıcılı adres kabul edilmez. Operatör ücreti doğurabilecek son işlem kullanıcıya aittir. Geçmiş ve kişi listesi okunmaz.

Android 8.1+ sistem bildirim erişimi geniş bir izindir. Android dinleyiciyi kendisi bağlayabilir. PublicCounts kullanıcı isteği yoksa veriye bakmadan ayrılır. İstek halinde en çok 500 etkin kaydın aynı profildeki herkese açık, temizlenebilir alt kümesi kullanılır. Özel kategoriler ve belirli paket adları elenir. Uygulama kimliği hassas olabilir. Filtre her bankayı tanıyamaz. Bu nedenle metin ve başlık okunmaz ve yalnız seçilen kimlikler ile sayılar bir kez iletilir. Kullanıcı erişimi sistem ayarlarından geri almalıdır. Arka planda eşitleme yok.

### Kök değişikliği

Yeni canlı erişim kuyruğu paylaşım açılışında üretilen rastgele kimliği saklar. getBound bu kimliği hedefte aynı dizin tanıtıcısına karşı denetler. Kök yeniden açılırsa, aynı yol ve dosya adı olsa bile seçim yenilenmelidir. Aramada ve dizin aktarımında tüm alt klasörler aynı kimliği taşır. Eski günlükte paylaşım kimliği ve sabitlenmiş içerik özeti olmayan bitmemiş canlı işler iptal durumunda açılır. Kaynak ve tamamlanan dosyalar silinmez. Özet sabitli eski işler hâlâ aynı BLAKE3 değerini gerektirir. Cloud ve eşitleme kendi sürüm kurallarını kullanır.

Android kalıcı klasör erişimi okuma ile sınırlı. TreeAccess seçili satırın kimliğini, adını ve yetkiyi yeniden denetler. Kullanıcı kopyalamayı onayladığında Rust boyutu bilinen tanıtıcıyı 64 KiB tamponla özel saf-staging/pending dosyasına alır. Kopyayı tekrar okuyup BLAKE3 karşılaştırır ve yalnız doğrulanmış kopyayı mevcut dosya üzerine yazmadan çalışma alanına taşır. Bu alanı paylaşan eşler yeni kopyayı görebilir. Sonraki açılışta ve içe aktarma başında yalnız bekleyen geçici ad temizlenir. Önceki sürümden kalan ilgisiz önbellek dizinleri silinmez.

Yeni cihaza taşıma yalnız mevcut izinli canlı paylaşımı okur. Uygulama profilini kopyalamaz. Alt dizinlerde yol, boyut, paylaşım kimliği ve sağlayabildiği değişim zamanını tekrar karşılaştırır. Bu bir içerik anlık görüntüsü değildir. Aktarım sırasında BLAKE3 sabitlenir. Kullanıcı kaynağı korumalıdır. İki kat alan hesabı geçici önbellek tahminidir. Aynı diski başka işlemler doldurabilir.

Akış biçimi değiştiğinde eski giriş bileti ve bekleyen giriş olayı atılır. Başlığın ardından ana kare zorunludur. Kodek değişimi ve bir saniyeden sık yeniden yapılandırma reddedilir. Windows kalite değişimi yerel gönderici kuyruğuna dayanır. Uzak taraf kodlayıcı parametresi çalıştıramaz.

### Cihaz sağlığı
Uzak ölçüm mevcut Iroh sistem bilgisi iznini kullanır. Android pil sıcaklığı da bu kapsamda paylaşılır. Uzak değerler eşin beyanıdır, yerel otomasyon koşullarını değiştirmez. GPU bilgisi ve görünür uygulama listesi yalnız yerel Windows ekranında istenir. İşlem komut satırı, başlığı ve tam yolu aktarılmaz. Yeni bir tarama zamanlayıcısı yoktur.

Windows PDF ve Android medya köprüleri her yeni okuma için paylaşım neslini, hedef iznini, boyut ve değişim damgasını denetler. Bir aralık en fazla 256 KiB. Damga içerik özeti değildir. Eski eş bu bilgileri vermiyorsa güncel eşle tekrar açın. İzin iptali işletim sisteminin daha önce tamponladığı veriyi geri alamaz. Windows PDF bir defada bir sayfa işler. Sayfa başına 96 MiB okuma, 4096 çağrı ve 60 saniye sınırı yeni okumalar içindir, işletim sistemi ayrıştırıcısı için kesin RAM veya süre garantisi yoktur. Güvenilmeyen dosyalar için sistem güncellemeleri önemlidir.

### İzinli eşten elle güncelleme
Yalnız açık bir yerel istekte kaynak eşin paylaşım kökünden `taiga-release.json` (en çok 16 KiB) ve `taiga-release.sig` (64 ham Ed25519 baytı) alınır. Güven kökü derleme sırasında sabitlenen TAIGA_RELEASE_PUBLIC_KEY değeridir. Eşin cihaz anahtarı bu yetkiyi vermez. Destek cihazlarında ve yayın anahtarı olmayan kurulumda reddedilir. İmzalı sürümün ürün, işletim sistemi, mimari, kararlı SemVer ve mevcut sürüm sınırları kontrol edilir.
Onay anında bilgiler yeniden okunur. Eş, paylaşım nesli ve manifest özeti değişmemelidir. `taiga-package.bin` boyutu ve imzalı BLAKE3 özeti ilk kuyruk kaydına birlikte yazılır. Aktarım sonunda gelen kutusundaki Taiga-<özet>.bin hiçbir zaman çalıştırılmaz. Günlük bir güven kökü değildir. Kurulum ileride eklendiğinde imza ile platform yayıncısı tekrar doğrulanmalıdır. Sunucuya token aktarılmaz.
