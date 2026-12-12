# TaigaSystemCloud · 0.6.1-dev ve 0.7 entegrasyonları

**Developed by TaigaLabs** · [Test kanıtları](TESTING.md) · [Cihaz listesi](DEVICE_TESTS.md) · [Kaynaklar ve lisans sınırları](INTEGRATIONS.md)

**Galaxy S23** — ARM64 debug APK üretildi. Paket imzası, yerel mimari ve JNI adları doğrulandı. Telefondaki Keystore, izin ve açılış testleri bekliyor.

**2026-12-12 · Windows 11 x64** — Profil derlemesinde ilk pencere açıldı. Debug derlemesi üretildi ancak bu bilgisayarda Windows Uygulama Denetimi Flutter debug DLL'ini engelledi. Motorun oturum öncesi erişim reddi ayrı bir FFI çağrısıyla doğrulandı. Eşleştirme, yedek ve canlı paylaşım kabulü bekliyor.

Durumlar yalnız yazıldığı alt işlevi kapsar. Bir satırın tümü için kabul verilmedi. Fiziksel Windows, Android ve internet testi yapılmadı.

- **A · Tamamlandı ve test edildi** — Belirtilen motor davranışı hedefli Linux testinde gözlendi. Önceki testler de günlüğe dahildir.
- **B · Kaynak kodu tamamlandı, fiziksel cihaz testi bekliyor** — Belirtilen platform yolu kaynakta bağlı. Flutter analizi, gerçek SDK ile derleme ve donanım doğrulaması bekler. Derleme hataları olabilir.
- **C · Teknik engel nedeniyle tamamlanamadı** — Eksik entegrasyon veya doğrulamayı engelleyen somut koşul son sütunda. Kimi eksikler ek uygulama kodu gerektirir.

| Alan | A · Sınanan kapsam | B · Platform doğrulaması | C · Eksik kapsam ve neden |
|---|---|---|---|
| Taiga Admin | Sahip parolası, kurtarma kodu, cihaz rolleri, destek izolasyonu, erişim iptali, sahte yönetici reddi | Keystore, DPAPI, QR kamera ve kullanıcı onayı | Bağımsız çok kullanıcılı hesap deposu yok. Yetkiler yerel sahip ve eş kimliğine bağlı |
| Iroh bağlantısı | Yerel iki uç, oturum izni, keşif ve yeniden deneme mantığı, çevrimdışı sıfırlama | Wi-Fi ve mobil geçişi, isteğe bağlı relay, adres değişimi | Farklı ISS, CGNAT, IPv6 ve gerçek relay için bağımsız ağlar ve yetkili relay gerekli |
| Ağ teşhisi | Doğrudan yol, QUIC RTT, istek yanıt kaybı ve sınırlı rapor | Cihazda ağ türü ve kopma incelemesi | Uçtan uca kapasite testi, DNS ve güvenlik duvarı kök nedeni ayrıştırılmıyor |
| Uygulama ömrü | Gizlenince boş uç kapanışı, etkin aktarımın sürmesi, sonraki işin beklemesi | İsteğe bağlı bekleme, bağlantıları kapatma, gerçek kaynak bırakma | İşletim sistemi süreci sonlandırınca işi sürdürecek platform barındırıcısı yok. Boşta tüketim ölçülmedi |
| Masaüstü video | FFmpeg yazılım H.264 ve H.265, iki yönlü Iroh ikili akış, ana kare, çözünürlük değişimi ve kuyruk sınırı | Windows Graphics Capture pencere veya seçili monitör, MediaProjection, MediaCodec, FFmpeg NVENC/AMF/QSV adayları, D3D11VA, yazılım alternatifi, 720p/1080p/1440p ve 30/60 hedefleri, bit hızı uyarlaması | Gerçek FPS ve gecikme ölçülmedi. Eşzamanlı çoklu ekran, kesintisiz yön değişimi, kayıt ve çok oturum için görüntü yaşam döngüsü eksik. JPEG uyumluluk yolu ayrı |
| Giriş ve oturum | Tek kullanımlık bilet, ayrı izleyici ve giriş izni, Windows metin düzeni | Ön plandaki desteklenen pencerede tıklama, sürükleme ve Türkçe metin, Android erişilebilirlik hareketleri ve yerel durdurma | Evrensel klavye, çoklu dokunma ve gözetimsiz giriş yok. Yeniden bağlantı eski onayı canlandırmaz |
| Sistem sesi | Tether örnek dönüşümü, tampon, Iroh ses izni ve paket sınırları | WASAPI, waveOut, Android 10+ izinli medya sesi, AudioTrack, izleme sırasında telefon hoparlörü | Ayrı sanal hoparlör, mikrofon ve kamera aygıtları için onaylı yakalama ve Windows aygıt katmanı eksik. Opus yok, PCM16 mono |
| PhoneBox paneli | Yerleşim, iki şablon, istek üzerine veri, sınırlı koşullu makro ve tek kullanımlık uzaktan medya onayı | Widget seçimi, özel medya düğmeleri ve profiller, oynatıcı, Windows ana ve uygulama sesi, yerel mikrofon sessize alma | Sınırsız komut veya süreç sonlandırma yetkisi verilmez. Profil eylemleri izinli medya kümesiyle sınırlı |
| Sağlık ve otomasyon | RAM, disk, pil, sıcaklık eşikleri, izin iptali, eşitleme bekletme | Windows CPU/RAM, DXGI bellek bütçesi, görünür uygulama grupları, Android pil sıcaklığı, ısıl yük ve Wi-Fi | DXGI bütçesi GPU kullanım oranını vermez. PC sıcaklık sensörü ve ayrıntılı donanım arıza tanısı için güvenilir sağlayıcı yok |
| Güç ve cihazlar | Telefon çaldırma onayları, izinli cihaz verisi ve eş seçimi | Wake-on-LAN gönderimi, Android çaldırma | Uzak kapatma, yeniden başlatma ve uyku için hedefte onaylı işletim sistemi yürütücüsü yok. Uyanma ağ kartına ve ağa bağlı |
| Pano | Tek alımlık izin, OTP süzme, şifreli sınırlı metin geçmişi | Flutter sistem panosu ve elle gönderme | Arka planda sürekli pano izlenmez. İkili pano aktarım biçimi yok |
| Telefon ve bildirimler | İzinli SMS ve arama taslağı, sayaç erişimi, uygulama olayları, destek reddi | Android sistem ekranında kullanıcı gönderimi veya araması, seçili genel bildirim sayıları ve dinleyicinin kapanışı | SMS geçmişi, arama yönetimi, tam bildirim metni ve yanıt aktarımı yok. Özel içerik toplanmaz, Windows bildirim sağlayıcısı bağlı değil |
| Taiga Apps | Tek kullanımlık liste, WinGet paket kimliği, parola, yerel onay ve bilet iptali | Windows liste, ara, güncelleme denetimi, etkileşimli kur/güncelle/kaldır, Android görünür uygulamalar ve mağaza/ayarlar | Eşin doğrudan kurulum yetkisi yok. Android değişiklikleri sistem ekranıyla sınırlı |
| Taiga Update | İmzalı manifest, sürüm ve mimari reddi, onayda yeniden kontrol, özet ve boyuta sabitlenmiş eş aktarımı | Elle dosya seçimi ve yayın anahtarlı cihazda eş sorgusu | Üretim anahtarı, dağıtım paketi, platform yükleyicisi ve geri alma zinciri yok. Otomatik denetim kapalı |
| Taiga Download | URL ve izin kuralları, kullanıcı onayı, yetkisiz teklif reddi | Genel IPv4 HTTPS, oturum içi kuyruk, duraklatma, iptal, Range, hız ve bütünlük denetimi | Gerçek HTTPS kesintisi sınanmadı. Oturumdan sonra URL ve kısmi indirme saklanmaz |
| Evrensel dosyalar | Çalışma alanı oluşturma, kopyalama, taşıma, yeniden adlandırma, çöp ve geri alma, ZIP, arama, favoriler, geçmiş ve yetkili düzenleme | İki panel, sürükleme, Windows seçili kök, Android kalıcı SAF seçimi, 128 girdilik sayfalar ve doğrulamalı içe aktarma | Harici kökler yazmaya açık değil. SAF ağacı uzaktan doğrudan sunulmaz. Çevrimdışı tam indeks ve junction yarışları için ek çalışma gerekli |
| Aktarımlar | İki yön, klasör ağacı, kalıcı kuyruk, duraklatma, iptal, kısmi blob sürdürme, BLAKE3, eski paylaşım reddi | Gerçek süreç kesintisi, büyük dosya ve kilitli hedef | Boş dizinlerin ayrı taşınması ve Iroh genel hız sınırlayıcısı eksik |
| PDF, fotoğraf, video ve ses | İzinli aralık, C ABI ile rastgele konum, kısa son parça, iptal ve paylaşım değişimi | Android PdfRenderer, MediaPlayer ve fotoğraf. Windows Data.Pdf, ses/video MediaPlayer, D3D11 ve görsel önizleme | Gerçek biçim desteği işletim sistemi kodeklerine bağlı. Şifreli PDF açma yok |
| Kişisel Cloud ve depolama | Sürüm, tekilleştirme, üç cihaz arasında izinli kopya, 100 sonuçlu sayfalar, kategori, büyük ve tekrar eden içerik, fiziksel ve mantıksal bayt ayrımı | Uzak hedefler ve alan göstergesi | Yönetilen çoklu kopya, WebDAV, Explorer bağlama ve genel disk analizi yok. Analiz Cloud kayıtlarıyla sınırlı |
| Veri taşıma | Kullanıcı onayında envanteri yeniden kontrol, ayrı hedef, kaynak koruma ve doğrulanmış toplu kopya | Flutter yeni cihaz sihirbazı | Uygulama, sistem ayarları ve anahtarların otomatik klonlanması desteklenmez |
| Eşitleme | Tek yönlü sürüm alma, çift taraflı tercihe bağlı birleştirme, çakışmada iki kopya, toplu değişiklik koruması | Wi-Fi, güç, pil, sıcaklık ve medya koşulları | Android kamera ağacı izleyicisi ve süreç dışı işçi yok. Silme yedeklere yayılmaz |
| Kasa | Argon2id ve XChaCha20-Poly1305 akışı, yanlış parola, son blok, tek kullanımlık çıkış ve doğrulama | Android SAF doğrudan dosya tanıtıcıları, Windows seçili dosya | Dizin kasası, biyometrik anahtar sarma ve birleşik kasa yedeği eksik. Parolasız kurtarma yok |
| Elle yedek ve kurtarma | Restic gerçek dosya, depo kontrolü, temiz profilden eski sürüm ve seçili kurtarma | Windows disk ve program envanteri, seçili kaynaklar, manuel işlem | Yönetilen dağıtım, HTTPS append-only depo, fiziksel disk eşlemesi ve uygulama yeniden kurulumu eksik. Format güvenliği garantisi yok |
| Flutter ve platformlar | Runner dosya yerleşimi, sınırlı Kotlin tür ve Dart sözdizimi kontrolleri | Türkçe, açık/koyu, telefon, tablet ve masaüstü panelleri, FFI, JNI ve platform kanalları | Flutter SDK ve hedef platform çalıştırması yok. Tam ürün kabulü, dağıtım ve performans ölçümü bekliyor |

## Geçmiş kayıtlar

Aşağıdaki notlar yazıldıkları aşamayı yansıtır. Güncel durum için yukarıdaki tablo geçerlidir.

## Önceki istemciler ve erken testler

| İşlev | Durum | Sınır |
|---|---|---|
| Akış SHA-256, uzunluk, karşılaştırma, kapasite biçimi | Otomatik test edildi | JVM, aktarım yok |
| Masaüstü paneli | Otomatik test edildi | Linux headless çizim, seçim etkileşimi bekliyor |
| Android açık/koyu panel, seçici, kapasite ve Hakkında | Derlendi | API 26+, paket ve imza kontrolü |
| Windows uygulama paketi | Geliştiriliyor | JAR var, EXE bekliyor |
| Şifreli kimlik, yeniden başlatmada kalıcılık, güven iptali ve yabancı kimliği reddetme | Otomatik test edildi | CLI, işletim sistemi deposu bekliyor |
| Karşılıklı tam kimlik eşleştirmesi ve iki yönlü LAN ping | Otomatik test edildi | Linux üzerinde iki süreç, fiziksel ağ ve grafik arayüz bekliyor |

0.5 · İki özel IP arasında 256 KiB sınırlı aralık okuma testi geçti. Android yerel ve uzak fotoğraf, PDF ve medya oynatma kaynağı eklendi. Codec ve JNI doğrulanmadı.

0.5 · Restic tek dosya seçimi, ayrılmış anahtar adlarının reddi ve boş alan uyarısı. Linux restore_real_file gerçek depoda geçti (tek dosya yedeği dahil), Dart sözdizimi geçti. Klasör alan tahmini ve Windows cihaz testi bekliyor.

0.5 · Android API 26+ SAF kalıcı salt okuma, izin kaldırma ve içe aktarma kaynağı. TreeAccess API 35 izole Kotlin ve Dart sözdizimi geçti. Linux folder_and_export çakışmada mevcut içeriği korudu. Sistem seçici ve Flutter köprüsü cihazda sınanmadı. Dizin başına 4096 öğe sınırı, geçici ikinci kopya için disk gerekir.

0.5 · Otomatik Iroh ping hatalarında bekleme 15–120 saniye, ağ değişiminde erken deneme. Yerel ağ modülünün dört testi geçti. CGNAT, ISS geçişi ve özel relay fiziksel test bekliyor.

0.5 · Otomasyon sayfasında elle onaylı Wake-on-LAN, özel IPv4 ağı ve 10 saniye sınırı. Paket ve hatalı adres testi geçti. Yayın gönderilmedi, fiziksel uyanma doğrulanmadı. Uzaktan güç komutu açılmadı.

0.5 · Kare boyutuna göre JPEG kalitesi, gecikmeye bağlı izleme aralığı, geniş görünüm ve hata halinde giriş sıfırlama kaynakta. viewer_scope Türkçe metin ve giriş iptali dahil geçti. Kotlin API 35 izole kontrolü ve Dart sözdizimi geçti. Windows C++ ve gerçek paylaşım bekliyor. Üst sınır 2 kare/sn.

0.5 · Restic restore --dry-run ile seçili veri boyutunu hedefin boş alanıyla karşılaştırır. Eksik özette durur ve yazmadan önce hedefi yeniden denetler. restore_space ve gerçek restore_real_file geçti. Depolama yarışı ve dosya sistemi ek yükü nedeniyle garanti vermez.

0.5 · Her paylaşım değişiminde yeni aralık oturumu gerekiyor. İki özel IP üzerinde media_addresses iznin kaldırılmasını, aynı dosyaya yeni izin verildikten sonra eski oturumun reddini ve yeni okumayı doğruladı.

0.5 · 11 farklı hedefli Rust testi geçti. Ayrıntılar TESTING.md, cihazda bekleyenler DEVICE_TESTS.md. Platform derlemesi ve dağıtım yapılmadı.

0.6 · Yerel yönetici kurulumu, parola, dönen kurtarma kodu, şifreli TSC2 eş rolleri. admin_isolation ve persistent_trust_and_lock geçti. Flutter giriş ve rol menüsü kaynakta. Platform geçişi ve bağımsız kullanıcı hesapları bekliyor.

0.6 · Gizli boş uç kapanma ve açılma, ağ modülü, çift yönlü aktarım, eşitleme ve gerçek Restic kurtarma geçti. Sürekli eş pingi ve yedek zamanlayıcısı kaldırıldı. İşletim sistemi süreç sonu bekleniyor.

0.6 · Taiga Vault tek dosya RustCrypto STREAM, şifreli ad ve parola başına işlem. vault_stream yanlış parola, kesinti, geri açma ve çakışmada geçti. Windows UI doğrulanmadı, Android güvenli giriş çıkış bekliyor.

0.6 · Taiga Update yerel sürüm ve imza doğrulaması. signed_release sahte anahtar, geçersiz imza, eski sürüm, yanlış mimari ve farklı içerik reddini doğruladı. Gerçek yayın anahtarı ve kurulum yok.

0.6 · İndirme için iki uçta izin, onay ve iptal testi ile URL, IP, ad ve kuyruk sınırı testi geçti. HTTP içerik akışı, Range, hız ve mobil TLS henüz doğrulanmadı. Uygulama yeniden başlatılınca sürdürme yok.

0.6 · Kaydedilmemiş dört dosya korundu. Taiga Apps yerel arama, Android ayarları, 20 kayıtlık tek kullanımlık 90 saniye paylaşım ve ileti okundu/temizle eklendi. one_time_catalog geçti. Kurulum, kaldırma ve sistem bildirimi eşitlemesi yok.

0.6 · NectarLink MPL sınırlayıcı gerçek gelen Iroh isteklerine bağlandı. İki upstream test, iki eşin bağımsız kota testi, tek kullanımlık katalog ve admin_isolation geçti. INTEGRATIONS.md kaynak ve lisans kanıtlarını içeriyor.

0.6.1 çalışması · video_scope iki Iroh ucu ile izinsiz bağlantı, boyut sınırı, ana kareyi bekleme ve oturum sonlandırmayı sınadı. Sentetik baytlar kullanıldı, gerçek kodek ve FPS ölçümü yok.

0.6.1-dev · Android H.264/H.265 gönderici ve çözümleyici kaynağı, JNI ile Iroh ve Flutter seçimleri. ProjectionService, GestureService ve VideoCodec izole API 35 Kotlin kontrolü geçti. JNI ve gerçek görüntü doğrulanmadı. Windows video, ses, yüksek hızlı giriş yok.

0.7 çalışma alanı · PhoneBox MIT yerleşimi, iki şablon, kalıcı kart seçimi, Android yerel medya sesi ve talep üzerine ölçümler. Özgün JS karşılaştırması, iki Rust panel testi ve Linux Clippy geçti. Android ses ve Windows metrikleri cihaz bekliyor.

0.6 · İzin, indirme, yedek ve aktarım sonuçları yerel bildirim listesine bağlandı. Çaldırma talebi yetki iptalinde silinir. private_notices dahil 18 hedefli Rust testi ve Clippy geçti. İşletim sistemi bildirimleri okunmuyor.

0.6.1 · Yerel video kuyruğu geri bildirimi, bit hızı uyarlaması ve izleyicisiz 30 saniye sonunda kapanma eklendi. İki Rust video testi, Clippy ve üç Kotlin dosyasının API 35 kontrolü geçti. Fiziksel kodek, JNI ve kaynak ölçümü bekliyor.

0.6 · Elle teşhiste üç istekten yanıt veren bağlantıların anlık QUIC kayıp ve gönderim sayıları gösterilir. observe_path yerel iki uçta yol, adres gizliliği, sayaçlar ve sürüm için geçti. Relay ve dış internet doğrulanmadı.

0.6 · Taiga Apps yerel WinGet sorgusu eklendi. listing_only, one_time_catalog, isolated_limits ve Clippy geçti. Windows sorgusu denenmedi. Paket değiştirme ve uzak kurulum yok.

Platform · R8 için JNI koruması ve geçici şablon kontrolü eklendi. scripts/test-ui-bridge.py geçti. Yedi Kotlin dosyası Android API 35 ile geçici Flutter imza tanımları kullanılarak denetlendi. Gerçek Flutter, R8 ve JNI çalıştırılmadı.

Yaşam döngüsü · Yeni kuyruk işi ve eşitleme görünürlük bekliyor. Gizlenince bekleyen davet, çaldırma ve liste onayları kaldırılır. foreground_queue_boundary iki uçta etkin kopyanın bitmesini, ikincinin görünür olana kadar beklemesini doğruladı. İşletim sistemi süreç sonu test edilmedi.

8333fda sonrası · FFmpeg ve Tether uyarlaması ile H.264 ve H.265 gerçek Linux yazılım döngüsü 8+8 kare geçti. Dört Rust video ve giriş testi geçti. Windows sürücüsü ve gerçek ekran cihaz bekliyor.

Windows video · WGC pencere ve monitör seçimi, FFmpeg SDK koşullu kodlama ve izleyici, Flutter bağlantısı eklendi. Geçici taşıyıcı testi ve Dart sözdizimi geçti. Windows derlemesi ve donanım testi yapılmadı.

codec_over_iroh ve scripts/test-codec.py geçti. İki yönde başlık ve sekizer kare aynı baytlarla ulaştı, çözülen test görüntülerinin piksel ve boyut kontrolü geçti. Gerçek zamanlı performans ölçülmedi.

Ortak pano · NectarLink OTP modülü, cihaz anahtarıyla şifrelenen yerel geçmiş, tek kullanımlık 60 saniyelik paylaşım ve Flutter sayfası eklendi. 11 hedefli Rust testi, Clippy ve Dart sözdizimi geçti. Sistem panosu cihaz bekliyor.

PhoneBox · Windows oturum karıştırıcısı, Android medya denetimi, 12 adımlı yerel koşullu profil ve hedefte tek kullanımlık medya onayı eklendi. macro_flow, one_time_media, admin_isolation, Clippy, geçici Kotlin ve Dart kontrolleri geçti. Fiziksel sonuç bekleniyor.

Görüntülü kontrol · Ayrı onaylı video bileti, Android dokunma ve Windows seçili pencere tıklaması, standart alana Türkçe metin aktarım yolu eklendi. video_input_scope ve gerçek kodek taşıması geçti. Mobil ve Windows girişinin fiziksel uygulaması sınanmadı.

Cloud · Hedefte arama, sabit dizin sınırı, güncel ve büyük dosyalar, tekrarlar, kategori ve geçmiş alanı Flutter ekranına bağlandı. Üç Rust testi geçti. Arayüz cihaz bekliyor.

Android kasa · Sistem belge seçimi, anonim geçici çıktı, süreli tek kullanımlık yayın ve BLAKE3 geri okuma eklendi. İki Rust testi geçti. Gerçek SAF ve JNI cihaz bekliyor.

Sistem sesi · Tether tamponu ve dönüşümü, Iroh datagramları, Windows WASAPI ve Android Playback Capture, Flutter çift onayı kaynakta. 25 hedefli test ve FFmpeg döngüsü geçti. Cihaz sesi, hız ve platform bağlaması doğrulanmadı.

Taiga Apps · WinGet tek paket inceleme, sahip parolası, etkileşimli kurulum, güncelleme ve kaldırma ile görünür Android paketi için mağaza bağlantısı eklendi. Beş yetki testi geçti. Windows ve Android çalışma zamanı bekleniyor.

Telefon · Android kullanıcı onaylı SMS taslağı ve çevirici, elle seçilen herkese açık uygulama sayaçları Flutter ve Iroh üzerinden bağlandı. İki motor testi geçti. Sistem izinleri cihaz bekliyor.

Canlı dosyalar · Paylaşım kimliği arama ve kuyrukta korunuyor. Kök değişince eski iş yeni konumu okuyamıyor. Kimliksiz ve özetsiz eski canlı işler yeniden seçim gerektiriyor. 13 aktarım, eşitleme ve Cloud testi geçti.

Android klasörleri · 128 satırlık gezinme, kimlik denetimi, tek geçici kopya, kesinti temizliği ve çakışmasız yayın eklendi. İki Rust testi geçti. Gerçek sağlayıcı bekleniyor.

Taşıma · Flutter kaynak ve alt klasör seçimi, alan kontrolü, ikinci inceleme, kalıcı kuyruk ve son 20 grubun doğrulanma durumu bağlandı. 12 motor testi geçti. Android telefon izni elle teşhiste de yenilenir.

Video · Windows kuyruk baskısına göre çözünürlük ve hedef bit hızı değişimi, D3D11VA seçimi, aynı akışta MediaCodec ve FFmpeg yeniden yapılandırması eklendi. İki kodekte yazılımsal 9/9 geçiş testi ve Iroh 8/8 geçti. GPU ve FPS ölçülmedi.

Cihaz sağlığı · İzinli Iroh raporu, Android ısıl eşitleme koşulu, Windows DXGI bütçesi ve görünür uygulama grupları eklendi. Rust izin ve eşik testleri geçti. Sensör ve arayüz cihaz testi bekliyor.

Windows PDF sayfalama ve Android ±10 sn arama kaynakta. media_dispatch_scope ve iki Iroh uçlu media_addresses testleri geçti. PDF, görsel ve medya oynatımı cihaz doğrulaması bekliyor.

Windows oynatıcı · WinRT MediaPlayer, D3D11, ses, duraklatma ve atlama dosya ekranına bağlandı. Gerçek C ABI ile Iroh aralık okuma ve iptal sınandı. Windows oynatma ve kodek uyumluluğu doğrulanmadı.

Taiga Update · Elle eş denetimi, imza ve sürüm kontrolü, inceleme sonrası tekrar doğrulama ve özete bağlı Iroh kuyruğu. İki uçlu Linux testi geçti. Gerçek yayın anahtarı ve işletim sistemi kurulumu yok.
