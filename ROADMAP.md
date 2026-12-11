# Yol haritası

0. **Temel kararlar** — aday ön incelemesi ve bulut derlemesi yapıldı. Entegrasyon başına lisans ve güvenlik kontrolü sürecek.
1. **Uygulama** — mevcut iki istemciyi güvenli kimlik, kalıcılık ve ortak yetenek modeliyle genişlet. Türkçe metin kaynakları, masaüstünde açık tema, tablet yerleşimi ve erişilebilirlik testleri. Sadece çalışan bölümleri göster.
2. **Bağlantı** — önce iki yerel test istemcisi, karşılıklı doğrulama, QR, güven iptali ve keşif. LAN ölçümlerinden sonra IPv6, NAT ve kendi relay seçeneği.
3. **Dosyalar** — kök izinleri, iki panel, aktarım kuyruğu, parça doğrulama, kesinti, çakışma, arama, filtre, önizleme, medya akışı, çöp kutusu ve işlem geçmişi. Üçüncü cihazla başlatma ayrı onaylı.
4. **Ekran** — önce onaylı izleme, sonra giriş, ses, çoklu ekran, kalite, kayıt ve donanım hızlandırma. İzin ve iptal testleri.
5. **Cloud** — depolama rolleri, kota yerine gerçek kapasite, sürüm, çevrimdışı erişim, indeks, çoklu kopya ve isteğe bağlı indirme.
6. **Kurtarma** — Restic deneyi, disk topolojisi, önemli klasör ve program listesi, şifreleme, artımlı yedek, anahtar kurtarma, append-only, katalogsuz geri yükleme ve format sihirbazı.
7. **Senkronizasyon** — iki yönlü eşitleme, medya yedekleme, silme ve çakışma politikası, toplu şüpheli değişimde durdurma.
8. **Cihazlar ve otomasyon** — pano, bildirim, sağlık, güç, Wake-on-LAN, izinli işlemler, Wi-Fi/şarj/pil/zaman tetikleyicileri.
9. **Dayanıklılık** — her aşamadaki testleri cihaz matrisi, kesinti, düşük alan ve kaynak ölçümleriyle tamamla.
10. **Dağıtım** — tek APK ve EXE/MSI, lisanslar, güvenli imza, güncelleme ve kaldırma, SHA-256 ve özel Releases.

Hedef gezinme sırası Ana sayfa, Cihazlar, Uzaktan kontrol, Dosyalar, Cloud, Yedekleme ve kurtarma, Otomasyon, Ayarlar. İlk kullanılabilir sürüm için FEATURES.md kabul satırlarının gerçek hedeflerde doğrulanması gerekir.

### 0.2 ilerlemesi

Aşama 1 ve 2 kesişiminde CLI kimliği ve doğrudan QUIC ping doğrulandı. Öncelik işletim sistemi anahtar koruması ile ortak Rust güven yöneticisi, ardından Flutter üzerinden aynı iki uç deneyi. Ağ keşfi ve Blobs aktarımı bu güven sınırına bağlanacak.

### 0.3 ilerlemesi

Aşama 2 ve 3 için QR ve izin deneyi ile çift yönlü Iroh Blobs aktarımı geçti. Sonraki hedefler ağ değişimi, iptal, uygulama yeniden başladığında aktarım devamı, platform köprüleri ve Android belge sağlayıcıları. Ayrıntılar PROGRESS.md içinde.
