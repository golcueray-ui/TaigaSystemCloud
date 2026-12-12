# TaigaSystemCloud · 0.6.1-dev

Durumlar yalnız belirtilen alt işlevler için geçerlidir. Windows veya Android üzerinde tamamlanmış ürün testi yok. Ayrıntılar [TESTING.md](TESTING.md) ve [SECURITY.md](SECURITY.md) içinde.

| Modül | Gerçek kanıt | Kalan kapsam |
|---|---|---|
| Kimlik ve güven | Linux'ta şifreli kasa, imzalı QR verisi, iki taraflı onay, iptal ve oturum izin sıfırlama otomatik test edildi | Keystore, DPAPI, kamera ve kurulumlar arasında kalıcılık |
| Bağlantı | İki yerel Iroh ucu, doğrudan yol ve QUIC RTT, ağ değişimi bildirimi, relay adres denetimi test edildi | Özel relay, mobil ağ, CGNAT, IPv6 ve gerçek yeniden bağlanma |
| Canlı dosyalar | Çalışma alanında dosya ve klasör kopyalama, taşıma, çöp ve geri alma, arama, ZIP, favoriler ve isteğe bağlı geçmiş otomatik test edildi | Harici kökler salt okunur. Android SAF ve medya cihaz testleri, Windows junction yarışları ve PDF/video akışı ve kapsamlı çevrimdışı dizin desteği |
| Aktarım | İki yönde dosya, klasör ağacı, çakışma reddi, kalıcı kuyruk, 8 MiB kesinti ve önbelleğin yeniden açılması, BLAKE3 ve temizlik test edildi | Gerçek süreç sonlandırma, çok büyük dosyalar, hız sınırı, boş uzak klasör kopyası |
| Kişisel Cloud | Aynı içerik tekilleştirme, yerel yükleme, eski sürümü alma ve üçüncü cihazın yetkili cihazlar arasında kopya başlatması Linux'ta test edildi | Otomatik çoklu kopya, yükleme kuyruğu, ortak klasör yönetimi, dizin entegrasyonu |
| Format ve kurtarma | Restic 0.20.0 tam kontrol, ayrı anahtarla temiz profilden tüm sürüm ve tek dosya kurtarma Linux'ta test edildi | Windows disk topolojisi, yönetilen motor paketi, HTTPS Rest Server ve append-only. Program envanteri Windows kaynağı hazır, yeniden kurulum yok |
| Ekran ve giriş | İki uçta izleyici sınırları, tek kullanımlık giriş bileti, Windows metin veri düzeni test edildi. Android servisleri tek başına Kotlin tür kontrolünden geçti | Tüm grafik ve fiziksel giriş zinciri doğrulanmadı. JPEG uyumluluk yolunda 5 dakika ve yaklaşık 2 kare/sn üst sınırı. Windows tek pencere ve standart Edit alanı, Android dokunma/kaydırma. Ses, tam klavye, çoklu monitör, kayıt, doğrulanmış yüksek FPS ve gözetimsiz erişim yok |
| Eşitleme | Varsayılan tek yönlü sürüm alımı, karşılıklı isteğe bağlı uygulama, iki kopyayı koruyan çakışma, medya seçimi ve toplu değişiklik denetimi | Android kamera klasörü, arka plan işçisi, gerçek güç kesintisi. Silme yayılmaz |
| Cihazlar | İzinli bilgi ve ileti kaynakları, çaldırma izni/tekrar sınırı, CPU hesabı sınandı | Telefon sesi, Windows ölçümleri, gerçek sistem bildirimleri, uygulama ve güç işlemleri, Wake-on-LAN donanım testi. Serbest komut yok |
| Otomasyon | Eş çevrimiçiyken kuyruk, pil/ağ koşulları, elle Restic ve disk uyarısı kaynakta. Kural testleri geçti | Otomatik yedekleme kapalı. Süreç sonu ve fiziksel ölçümler bekleniyor |
| Flutter | Türkçe, açık/koyu, iki panel, arama, izinler, kayıtlar ve diğer modüller FFI üzerinden bağlı kaynakta. Dart sözdizimi kontrol edildi | Flutter SDK analizi, widget testleri, gerçek runner ve mobil/masaüstü etkileşimi |
| Yönetim ve işlem geçmişi | Yerel sahip, eş rolleri, tek kullanımlık katalog, izinli ileti, yerel olaylar, elle WinGet sorgusu kaynağı | Bağımsız kullanıcı hesapları, uygulama değişiklikleri, sistem bildirimleri yok |
| Kasa, güncelleme ve indirme | Tek dosya şifreleme, yerel imza denetimi ve onaylı HTTPS kuyruğunun izinleri Linux testlerinden geçti | Android dosya kasası, anahtar dağıtımı, güncelleme sunumu, gerçek HTTP sürdürme ve kurulum bekliyor |
| Android video | Iroh ikili akış ve kuyruk sınırı sentetik test edildi. MediaCodec ve JNI kaynağı mevcut | Gerçek H.264/H.265 görüntü, ses, gecikme, Windows video ve hızlı giriş doğrulanmadı |
| Panel · 0.7 başlangıcı | PhoneBox düzeni ve talebe bağlı veri testi. İki şablon ve Android medya sesi kaynağı | GPU, sıcaklık, süreç ve uygulama sesi, makro, sağlık, taşıma, depolama analizi, pano geçmişi, kamera, mikrofon, SMS ve arama entegrasyonu yok |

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
