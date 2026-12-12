# Devam noktası · 0.6.1-dev ve 0.7 entegrasyonları · 2026-12-12

## Yerel ilk açılış · feature/bootstrap · 2026-12-12

Başlangıç 5f418b8, kaynak düzeltmeleri b2a8b7c. Yerel araç kurulumu ve Windows/Android debug testlerine izin verildi. Actions, ücretli işlem, yayın ve üretim dağıtımı kapalı. Aşağıdaki bulut oturumu kısıtları tarihsel.

- Geçici taşıyıcı `%LOCALAPPDATA%\TaigaDev\work\taiga-ddmjmw95\cloud`. Kalıcı kaynaklar depoda. [Yerel adımlar](BUILD.md) ve [test kayıtları](TESTING.md).
- Windows 11 x64 `build\windows\x64\runner\Profile\TaigaSystemCloud.exe` açıldı ve yanıt verdi. FFmpeg modülleri yüklendi. Rust motoru ayrı FFI testinde oturumsuz erişimi reddetti. Debug EXE açılışında flutter_windows.dll, 0xc0e90002 ile engellendi. Güvenlik ayarlarına dokunulmadı.
- Galaxy S23 için `build\app\outputs\flutter-apk\app-arm64-v8a-debug.apk` hazır. Kotlin, ARM64, APK imza ve JNI adları geçti. Telefona kurulmadı.
- Sıradaki doğrulama kullanıcıyla ilk yerel oturum, DPAPI ve S23 Keystore. Önceki cihaz verisini veya anahtarı silme. Yedekleme, paylaşım ve gerçek medya testleri yapılmadı.

## Önceki bulut durumu · feature/bootstrap

Son kaynak kaydı `55f2827`. Bu bölüm aşağıdaki eski görev günlüklerinden önce okunmalı. Ana dal korunuyor. Java/Swing tarihsel. Tam derleme, çapraz derleme, kurulum paketi, Actions, yayın ve ücretli işlem için izin yok. Sürüm yayımlanmadı. [Kabul tablosu](FEATURES.md), [entegrasyonlar](INTEGRATIONS.md), [güvenlik](SECURITY.md), [test kanıtları](TESTING.md) ve [cihaz listesi](DEVICE_TESTS.md) geçerlidir.

`8333fda` sonrasındaki önceden kaydedilmiş FFmpeg, Tether, NectarLink, PhoneBox, MediaCodec ve Iroh çalışması korundu. Devamda uzak ve yerel `7e03266` eşitti. Mevcut 30 kaynak klonu yeniden indirilmedi.

| Kayıt | Devam oturumunda bağlanan kapsam |
|---|---|
| e3fee06 · d633f70 | Cloud mantıksal boyut, tekil içerik ve gerçek disk alanı. Android SAF kasa okuma ve doğrulama sonrası dışa aktarma |
| ec4425d · 6bc0174 | Tether ses politikası, oturuma bağlı sistem sesi, FFmpeg çözünürlük ve donanım seçimi |
| 4d79d5e · 58f7526 | Yerel onaylı WinGet, Android mağaza, telefon taslağı, seçilen genel bildirimlerin sayısı |
| e07f932 · 78a27a6 · a6b5605 | Paylaşım nesline bağlı kuyruk, SAF sayfalama ve çalışma alanı içe aktarımı, yeni cihaz kopyalama sihirbazı |
| 9d36bea | İzinli cihaz sağlığı, pil sıcaklığı ve ısıl uyarıda yeni eşitlemeyi bekletme, Windows uygulama ve grafik belleği |
| 2227813 · 0ffedd0 | Ortak salt okunur medya köprüsü, Windows PDF ve MediaPlayer, Android ileri geri arama |
| 55f2827 | Manuel eş güncellemesi, iki kez imza doğrulaması, kuyrukta yayın özeti ve boyut sabitleme |

**Geçiş uyarısı:** Eski canlı işin paylaşım nesli ve doğrulanmış içerik özeti birlikte eksikse otomatik devam yerine iptal edilir. Kullanıcının kaynağı yeniden seçmesi gerekir. Kaynak dosya silinmez. Önceki profil veya yedek anahtarları atılmamalı.

Linux hedefli sonuçları Windows ve Android kabulü sayma. Özellikle WGC/D3D11, Windows.Data.Pdf, MediaPlayer, gerçek JNI, MediaProjection, Android sağlayıcıları, WinGet, Flutter tür analizi ve arka planda süreç sonlandırma doğrulanmadı. Masaüstü kamera/mikrofon aygıt yönlendirmesi, tam sistem bildirimleri, telefon geçmişi ve işletim sistemi yükleyicisi mevcut değil. [FEATURES.md](FEATURES.md) C sütunu eksik kapsamı ayrıştırır. Otomatik yedek, otomatik güncelleme ve gizli erişim eklenmedi.

## Tarihsel geliştirme kayıtları

## 0.4 çalışma adımları

0.4.1 Kaydedilen işler, düzenlenebilir çalışma alanı ve önizleme komutları Rust içinde. Normal disk paylaşımları salt okunur kalır. UI ve ağ katmanları sırada.

0.4.2 İsteğe bağlı özel relay, arayüz yenileme, mesaj ve durum izinleri eklendi. Dış sunucu kullanılmadı. Fiziksel ağ doğrulaması bekliyor.

0.4.3 Restic 0.20.0 ile gerçek eski sürüm kurtarıldı. Windows paket motoru ve uzak REST doğrulaması bekliyor.

0.4.4 Cloud izni, sürüm listesi ve kuyruktan eski sürüm indirme testi geçti. UI ve otomasyon sırada.

0.4.5 Flutter panel, kuyruk, Cloud, izinler ve kurtarma FFI komutlarını kullanıyor. Dört Dart dosyası biçimlendirici ile ayrıştırıldı. Flutter analizi ve platform denemeleri bekliyor.

0.4.6 Tek yönlü çalışma alanı eşitleme ve otomasyon eklendi. İki uçlu sürüm, silme, izin ve koşul testi geçti. Android ölçümleri kaynak düzeyinde.

0.4.7 Ekran aktarımı için Android sistem izni, görünür hizmet ve Flutter izleyici kaynağı. Rust izleyici sınırı testi ve izole Kotlin hizmet kontrolü geçti. Android yakalama, JNI ve oynatma cihaz bekliyor.

0.4.8 İki uçta iç içe klasörler, aynı adlı iki dosya, kurtarma anahtarını liste dışı tutma, dışa aktarma ve üzerine yazma reddi geçti. Android akışla kaydetme ve Windows sürükleme UI doğrulanmadı.

0.4.9 Tek oturum için tekrarlı yedek, Rest Server adresi, Android sağlık verileri ve elle pano kopyalama. Zamanlayıcı testi ve gerçek Restic geri yükleme geçti. Zamanlayıcı cihazda bekliyor.

0.4.10 scripts/prepare-ui.py ile yeni geçici runner hazırlığı ve açılış widget testleri yazıldı. Betiğin dosya dönüşümü örnek şablonda kontrol edildi. Flutter create, pub, test ve platform çıktıları çalıştırılmadı.

0.4.11 Kesintiden kalan dört dosya incelendi. Ağ durdurma, açık yetkileri ve daveti sıfırlama, tekrar başlatmada güveni koruma kaydedildi. offline_resets_access geçti.

0.4.12 Çalışma alanında klasör kopyalama, atomik taşıma ve geri alma. Üç Linux dosya testi geçti. Android renameat2 ve Windows MoveFileExW cihaz doğrulaması bekliyor.

0.4.13 Giriş biletleri, Android sistem onayı ve Flutter dokunma arayüzü eklendi. İki uçlu giriş testi geçti. Android ve Windows gerçek cihaz kontrolü doğrulanmadı.

0.4.14 Windows.Graphics.Capture, Flutter kanalı, Rust C ABI ve odağa bağlı işaretçi/metin kaynakları hazır. Rust veri düzeni testi ve örnek runner dönüşümü geçti. Windows SDK derlemesi ve fiziksel test yok.

0.4.15 Cloud yerel yükleme, eski sürümü Gelenlere alma, izinli cihazlar arası doğrudan çoğaltma. Üç düğüm ve sürüm testleri geçti. Farklı ağlarda aktarım bekliyor.

0.4.16 İki uçta çalışma alanına uygula seçeneği ile karşılıklı eşitleme ve çakışmada farklı adla kurtarma eklendi. İki Linux testi geçti. Çökme aralığı SECURITY.md içinde.

0.4.17 Iroh yol ve RTT ölçümü, dört eşle sınırlı paralel ping ve Android ağ değişimi sinyali eklendi. observe_path yerel testi geçti.

0.4.18 Restic ağaç seçimi, yedek öncesi disk uyarısı, temiz profilden seçili dosya kurtarma testi. Windows yerel program listesi JSON dışa aktarımı ve Flutter kaynakları platform bekliyor.

0.4.19 Iroh Blobs önbellek temizliği ve kesintide kayıt eklendi. 8 MiB aktarımda kuyruk ve depo yeniden açılıp parça korunarak bitirildi. Hedefli iki test ve Clippy geçti.

0.4.20 Telefonu çaldırma isteklerinde ayrı izin, yerel yanıt ve hız sınırı eklendi. Rust testi geçti. Fiziksel ses ve Windows sayaçları doğrulanmadı.

0.4.21 Favoriler, isteğe bağlı son 12 konum ve eş iptali temizliği eklendi. navigation_privacy testi geçti.

0.4.22 zip 9.9.0 ile yerel ZIP oluşturma/açma, UTF-8 içerik ve dizin kaçışı reddi geçti. Sadece ek bağımlılıklar incelendi. Flutter platform testi yok.

## 0.3 başlangıç noktası

GitHub dalı feature/bootstrap. main korunuyor. Rust + Flutter. Java ve Swing referansına özellik ekleme. Kullanıcı evine dönene ve talimatı değiştirene kadar yalnız kaynak geliştirme ve küçük kontroller. APK, EXE, MSI, JAR, kurulum paketi, çapraz derleme, tam build, Actions ve release yok. Ücretli servis kullanma. Önceki araştırmaları veya tam bağımlılık taramalarını tekrarlama.

- engine/src/session.rs mevcut TSC1 kasasını ortaklaştırdı. Eski CLI korunuyor. Yeni bağlantı yüzeyi Cargo app özelliğiyle açılıyor. İmzalı davet, ikinci cihaz onayı, imzalı yerel keşif, eş yönetimi, salt okunur yetki, Iroh Blobs ve BLAKE3 mevcut. Rust kütüphane testleri 8/8. Gerçek QUIC loopback, iki yönlü dosya ve 8 MiB kesinti testi geçti. TESTING.md sınırlarına bak.
- ui/ Flutter kaynakları, Kotlin Keystore → JNI, Windows kullanıcı DPAPI ve Dart FFI kaynakları eklendi. Flutter SDK yok. Dart yalnız sözdizimi kontrolünden geçti. Platform bağdaştırıcıları derlenmedi. Paket ve fiziksel cihaz testi yapılmadı.
- Sonraki dar görev, kullanıcı hâlâ uzaktaysa, oturum durdurma ve ağ değişiminde yeniden bağlanmayı sağlamlaştırmak. Android arka planında duyuruyu kes, IP değişiminde endpoint'i yeniden bağla, aktarım sırasında iptal ve süreç yeniden başlatma testlerini ekle. Ardından güvenli önbellek temizliği ve gelen dosyalar için Android SAF dışa aktarması.
- Derleme izni geldiğinde Flutter platform dosyalarını mevcut Kotlin/manifest ve Dart kaynaklarını koruyarak tamamla. Native kütüphane yükleme, Keystore ve DPAPI yeniden başlatma, anahtar kaybı, kamera, Windows güvenlik duvarı, S23 ile iki cihaz testi ve çok büyük dosya doğrulaması bekliyor.

## Önceki çalışma · 0.2

GitHub feature/bootstrap dalında devam et. main birleştirilmedi. engine/ Rust 1.94.0 + Iroh 1.7.0. CLI'da şifreli kalıcı kimlik, elle doğrulanan iki açık anahtarla eşleştirme, liste, iptal, doğrudan QUIC ve iki yönlü ping çalıştı. BUILD.md komutları ve TESTING.md sonuçlarına bak. Motor Windows x64 ve Android ARM64 için çapraz derlendi. Sadece Linux'ta çalıştırıldı. Aynı makinenin iki özel adresi fiziksel cihaz testinin yerini tutmaz. chrono bakım uyarısı izlenecek.

Java/Swing ve Android 0.1 referanslarını koru. Yeni ekranları Flutter'da hedefle. Rust tek bağlantı motoru, Kotlin işletim sistemi adaptörü. Karar ve kanıtlar DECISIONS.md sonunda. Flutter SDK indirme alanı bu ortamda 403 verdi. Flutter derlemesi ve Actions çalıştırılmadı. Ücretli iş başlatma.

**0.2 sonundaki hedef (tarihsel):** CLI'daki eş politikası ve kasa işlemlerini test edilebilir ortak Rust oturum yöneticisine çıkar. Anahtar sağlayıcı sınırı ve Android Keystore sarmalama adaptörüyle başla. Yeni kimlik oluşturma, yeniden başlatma ve anahtar kaybını doğrula. Ardından Windows DPAPI ve Flutter kimlik/eşleştirme ekranını aynı motora bağla. Ham anahtarı Dart'a verme. QR, keşif, dosya aktarımı, masaüstü kontrolü ve yedek henüz yok.

## Önceki çalışma · 0.1

TaigaSystemCloud / TaigaLabs. İlk kaynaklar GitHub feature/bootstrap dalına gönderildi. Başlangıç main commit'i ecc567d yalnız README içeriyordu. Yeni oturumda önce dalı kontrol et. Ana dalda birleştirme veya yayın bu oturumda yapılmadı. Actions yalnız varsayılan dala girdikten sonra manuel kullanılabilir.

Aşama 0 ön incelemesi ve aşama 1'in yerel doğrulama dilimi yapıldı. DEPENDENCIES.md 21 adayı kapsıyor. Harici motor eklenmedi. Java ortak çekirdek, Android SDK ve Swing kararı DECISIONS.md içinde. BUILD.md ve TESTING.md ile devam et. Bulut araçları build/toolchain altındaysa source scripts/env.sh yeterli. Test APK'sı ve JAR build altında, Git dışında. Android cihaz, Windows EXE ve gerçek kullanıcı testi bekliyor.

**0.1 sonundaki hedef (tarihsel):** Ağ açmadan kalıcı cihaz kimliği. Önce cihaz açık anahtarı kimliği, sürümlü yetenek modeli ve anahtar sağlayıcı arayüzü. Android Keystore ve Windows kullanıcıya bağlı CNG sağlayıcısının kullanılabilirliğini kontrol et. Düz metin yedek anahtara düşme. Aynı cihaz yeniden başlatıldığında kimlik korunmalı, iki kurulum farklı olmalı, yanlış anahtar reddedilmeli, anahtar kaybında sessiz güven devri olmamalı. JVM sözleşme testleri ve platform testlerini ayır. Ardından iki uçlu LAN eşleşme deneyi.

Kullanıcı telefon üzerinden çalışıyor. PC istemeden bulut testlerini yap. Referans cihazlar Galaxy S23 ve Windows 11 Ryzen 5 5500, RTX 3060 Ti, 16 GB, 1440p. Donanımı veya disk kapasitesini sabit varsayma. Gizlilik, ücretsiz kullanım, tek paket ve format güvenliği öncelikli.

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
