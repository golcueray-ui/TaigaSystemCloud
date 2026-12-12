# TaigaSystemCloud 0.6.1-dev · Fiziksel doğrulama

Developed by TaigaLabs

2026-12-12 · Windows 11 x64, b2a8b7c. Profil penceresi açıldı. Debug açılışı 0xc0e90002 ile engellendi. Kısmi [test kanıtları](TESTING.md) tam kabul kutularını kapatmaz. [BUILD.md](BUILD.md) sırasını izle. Windows 10/11, Galaxy S23 ve tablet için sonuçları ayrı kaydet. Test verisi kullan, gizli anahtarları ve kişisel adresleri günlüğe ekleme.

- [ ] Flutter analiz, widget testleri, C++ kayıtları, FFI ve JNI. DPAPI ve Keystore ile yeniden aç. Anahtar yoksa eski kasanın üzerine yazılmamalı.
- [ ] Çift taraflı QR onayı ve süresi geçmiş davet reddi. LAN, farklı ISS, mobil veri, CGNAT, özel HTTPS relay ve relay kesintisi. Doğrudan yol ve RTT ölç. Ağ değişiminde güveni koru, iptal edilen eşe bağlanma.
- [ ] Windows C ve D üzerinde izinli alt klasör, reddedilen ACL, junction ve bağlantı değişimi. Android SAF seçimi, yeniden başlatma, sağlayıcı kaybı, izni kaldırma, büyük dizin ve yetersiz alan. Yarım dosya çalışma alanında görünmemeli.
- [ ] İki yönde büyük aktarım, duraklatma, iptal, yeniden açma ve BLAKE3 karşılaştırması. Aktif iş sırasında paylaşımın değiştirilmesini ayrıca sına.
- [ ] Android yerel ve uzak PDF sayfaları, büyük fotoğraf, ses/video açılışı, ileri okuma, düşük bant genişliği ve izin iptali. RAM, geçici disk, ağ baytları ve kapatınca kaynakların bırakılmasını ölç.
- [ ] İki yönde yalnız izleme, giriş izni reddi, zaman aşımı ve yerel durdurma. Windows ön plandaki seçili pencere ve standart metin alanında Çığ şİöü, Android kilit ve yön değişiminde dokunmanın durması. Yeni izinsiz giriş olmamalı.
- [ ] Windows disk ve program envanteri, aynı fiziksel diskin iki bölümü, ayrı yedek diski, çevrimdışı kurtarma anahtarı. Restic tam kontrol, temiz profilde seçili eski dosya ve tam kurtarma, yetersiz alan ve yarıda kesinti. İçeriği bağımsız doğrula. Format işlemi yapma.
- [ ] Şarj, düşük pil, ağ koşulları ve elle yedekleme ve zamanlayıcı bulunmadığı. Wake-on-LAN için izinli kablolu cihaz, BIOS ve ağ kartı desteği, yayın engeli ve gerçek uyanma durumunu ayrı kaydet.

## 0.6 ve panel için ek kabul testleri

- [ ] Yalnız deneme verisiyle TSC1 → TSC2 geçişinden önce profil ve işletim sistemi anahtarlarını koru. Eski istemci TSC2 okuyamaz. Eş kimliği değişmemeli. Hatalı giriş, tek kullanımlık kurtarma kodu, süreç yeniden açma, DPAPI hesabı ve Keystore kaybını sınayın.
- [ ] Sahip cihazında karşı tarafa destek rolü ver. Dosya, uygulama listesi, Cloud, iletiler ve ekran isteği reddedilmeli. Rol değişimi ve erişim iptali sürmekte olan isteği durdurmalı. Karşı yöndeki ekran paylaşımı için hedefin ayrı onayını sınayın.
- [ ] Windows kayıt defteri ve WinGet sorgusunu eski veya eksik App Installer, kaynak onayı yokluğu ve bağlantı kesintisiyle dene. Android'de yalnız görünür başlatıcı uygulamaları ve Ayarlar sayfası. 90 saniyelik seçili listeyi ikinci kez, izin iptali ve arka plana geçiş sonrası tekrar almayı dene. Paket değişikliği yapılmamalı.
- [ ] Bildirimlerde yalnız uygulama içi olaylar, 50 kayıt sınırı, işaretleme ve temizleme. İşlem kaydında URL, parola, dosya adı veya kurtarma kodu bulunmamalı.
- [ ] İzinli Android → Android MediaProjection paylaşımında iki uçta H.264 ve destek varsa H.265 dene. 720/1080/1440p ve 30/60 FPS hedeflerinde gerçek çözünürlüğü, düşen kareyi, gecikmeyi, RAM ve pili ölç. Ağ daralması, ikinci izleyici, kilit, yön değişimi, bildirimden durdurma, izleyicisiz 30 saniye ve beş dakika sonunda kapanışı dene. Video oturumu dokunma yetkisi vermemeli. Windows video henüz yok.
- [ ] Bekleme kapalıyken gizli boş uç, etkin aktarım sırasında gizleme, sıradaki işin beklemesi, yeniden açma, süreç ölümü ve Android Doze. Durdurulan aktarımda kısmi içeriği ve tamamlanan dosyayı ayrı doğrula. Ölçüm için Perfetto, Flutter DevTools ve Windows Performance Recorder kullan.
- [ ] Windows kişisel kasa için büyük deneme dosyası, hatalı parola, bozuk son blok, aynı ad ve özgün dosyanın korunması. Güncellemede yalnız test anahtarıyla bozuk imza, yanlış platform ve içerik reddi. Kurulum başlatma.
- [ ] İzinli HTTPS deneme kaynağıyla Range, kesinti, kota, süre aşımı, farklı özet, düşük alan ve iptal. Hedefte yerel onay öncesinde ağ isteği olmamalı.
- [ ] Paneli telefon, yatay tablet ve Windows penceresinde düzenle. Yeniden açmada düzen, görünmeyen kartın ölçüm yapmaması ve Android medya sesi tuşlarını doğrula.

- [ ] Aynı depoyu Windows ve Android üzerinden aç. 100 üstü kayıtta arama, ileri/geri, eşzamanlı yükleme, filtre, iptal, boş alan ve Cloud yetkisini geri almayı doğrula.

- [ ] Galaxy S23 üzerinde kasa → Windows → Android dönüşü. Boş, çok bloklu, Türkçe adlı belge, yanlış parola, bozuk son blok, boş alanın bitmesi, iki seçicinin iptali, 120 saniye, süreç kapanması ve salt akış sunan sağlayıcı. Kaynağı ve olası kısmi açık hedefi kontrol et. Kalıcı URI izni veya okunabilir uygulama önbelleği kalmamalı.

### 8333fda sonrası cihaz kabulü

- [ ] Windows → Android, Android → Windows, aynı platformlar. 720/1080/1440, 30/60 seçimi, H.264/H.265 ve desteklenmeyen kodek, pencere/monitör, hareketsiz masaüstü, döndürme, kilit, paylaşımı durdurma, bağlantı kaybı. Gerçek encoder/decoder adını, kare hızı, gecikme, CPU, GPU, pil ve kuyrukları ölç. TCP/QUIC relay koşullarını ayrı kaydet.
- [ ] Sistem sesi iki uçta kapalı, tek taraflı ve karşılıklı açık. WASAPI varsayılan aygıtı, 44.1/48 kHz, kulaklık değişimi, medya yakalamayı reddeden Android uygulaması ve izin iptali. Mikrofon açılmamalı. Gecikme, kayıp, yankı, yeniden bağlanma ve kapatınca kaynakları ölç.
- [ ] Denetim kapalıyken giriş reddi, süresi geçmiş bilet, öndeki Edit alanına Türkçe, parola alanı reddi, Android dokunma ve erişilebilirlik kapatma. Monitör yalnız görüntüleme.
- [ ] PhoneBox oturum kimliği değişince yanlış uygulama etkilenmemeli. Mikrofon sessize alma, koşullu profil, Android oynatıcı ve uzak onayın 30 saniye içinde geri alınması.
- [ ] İki yönde pano, OTP engeli, geçmiş kapalı varsayılan, silme, şifreli geçmişin yeniden açılması, arka planda ve destek rolünde paylaşım reddi.

- [ ] Windows izole test hesabında güvenilir tek WinGet paketini incele. Uygulamayı gizleme, yanlış parola ve vazgeçme değişiklik başlatmamalı. Kurulum, güncelleme ve kaldırmada görünür Windows onaylarını, yetkisiz isteği ve gerçek çıkış kodlarını doğrula. Android mağazası olmayan profilde dürüst hata.

- [ ] Telefon taslağında geçersiz, kısa ve çoklu alıcı, süre, ekran kilidi, destek, yetki iptali, paylaşım sırasında engel ve Android seçim ekranı. Testte arama başlatma veya SMS gönderme.
- [ ] Bildirim erişimi reddi/iptali, iş profili, kilit, gizli içerik, SMS, banka, filtreler ve kullanıcı seçimlerini doğrula. Android dinleyicisi tek okuma sonrası ayrılmalı. Boşta bağlantı ve metin aktarımı olmamalı.

- [ ] Bir dosyayı ve klasörünü sıraya al. Hedefte paylaşımı kapatıp aynı adlı başka bir kökü aç. Eski iş başarısız olmalı. Yeniden seçilen iş doğru içerikle tamamlanmalı. İstemciyi yeniden başlatarak tekrarla.

- [ ] 4096 üstü SAF dizininde ilk ve son sayfa, geriye dönüş, silinen belge, değişen sağlayıcı sırası, çalışma alanı uyarısı ve kesinti sonrası yeniden açılışta geçici dosya temizliği.

- [ ] Yeni cihazda izinli alt klasörü seç, içeriği değiştir ve inceleme reddini dene. Boş alan, kullanıcı iptali, ağ kesintisi, yeniden başlatma, uzun Türkçe ad, fiziksel boyut ve özgün dosya karşılaştırması. Aktarim-N içinde sonuçlar tamamlanmadan kaynağı silme.

- [ ] Windows D3D11VA NV12/P010 ve GPU olmayan çözümleme, 4 saniye üzeri kuyruk baskısında kodlayıcı değişimi, bağlantı düzeldiğinde geri yükseltme, aynı oturumda MediaCodec yeniden yapılandırma ve önceki giriş biletinin reddi.

- Cihaz sağlığı ekranında Windows CPU için iki istek yap, DXGI Taiga bütçesini toplam GPU yükünden ayırt et. Görünür pencere grupları, erişilemeyen süreçler, kısmi liste ve boş GPU listesini dene. Uzağa süreç verisi gitmemeli.
- Android pil sıcaklığını sistem değeriyle karşılaştır. Isıl durum desteklenmiyorsa değer gösterilmemeli. Taze 40 °C veya ciddi ısıl uyarıda yeni eşitleme beklemeli. İzni kaldırıp uzak sorguyu yinele.

- Yerel ve uzak PDF dosyasında sayfa değiştir, yakınlaştır, yüklenirken kapat. Bozuk, büyük ve parola korumalı PDF ile hatayı kontrol et. Android MediaPlayer ile son 10 saniyeye ve başa git, aramayı desteklemeyen kaynakta düğmeleri kontrol et. İzni iptal et, aynı dosyayı yeniden paylaş. Eski görünüm yeni bayt okuyamamalı.

- Windows Dosyalar görünümünde yerel ve izinli uzak MP4, WebM, MP3 ve FLAC deneyin. Kodek olmayan sistemde hatayı, boşlukla duraklatmayı, ok tuşlarıyla aramayı, Esc ile kapatmayı, pencere boyutu ve portre oranlarını, ağ kopmasını ve izin iptalinden sonra yeni okuma engelini sınayın. WARP ve donanımlı görüntüyü ayrı ölçün. Pencere kapanınca ses ve yeni ağ istekleri durmalı.

- Taiga Update için yayıncı anahtarı bulunmayan istemcide tüm paket kabul yolları kapalı olmalı. İzole test anahtarı bulunan geliştirme ortamında [eş paylaşım biçimini](SECURITY.md) zararsız veriyle sınayın. Onay öncesinde yalnız metadata okunmalı. Onaydan sonra duraklatma, sürdürme, kaynak değişimi, yer yetersizliği ve imza reddini deneyin. Dosya açılmamalı.
