# Durum · 0.2.0-dev motor ve 0.1.0-dev istemciler

Durumlar Planlandı → Geliştiriliyor → Derlendi → Otomatik test edildi → Gerçek cihazda test edildi → Tamamlandı. Platform nedeniyle kısıtlı ayrıca işaretlenir. Alt bileşen başarısı bütün özelliği onaylamaz.

| İşlev | Durum | Sınır |
|---|---|---|
| Akış SHA-256, uzunluk, karşılaştırma, kapasite biçimi | Otomatik test edildi | JVM, aktarım yok |
| Masaüstü paneli | Otomatik test edildi | Linux headless çizim, seçim etkileşimi bekliyor |
| Android açık/koyu panel, seçici, kapasite ve Hakkında | Derlendi | API 26+, paket ve imza kontrolü |
| Windows uygulama paketi | Geliştiriliyor | JAR var, EXE bekliyor |
| Şifreli kimlik, yeniden başlatmada kalıcılık, güven iptali ve yabancı kimliği reddetme | Otomatik test edildi | CLI, işletim sistemi deposu bekliyor |
| Karşılıklı tam kimlik eşleştirmesi ve iki yönlü LAN ping | Otomatik test edildi | Linux üzerinde iki süreç, fiziksel ağ ve grafik arayüz bekliyor |
| İnternet, P2P ve relay | Planlandı | Ağ koşullarına bağlı |
| Dosya aktarımı, doğrulama, kopmada veri koruması | Planlandı | Şimdilik yalnız yerel karşılaştırma |
| Canlı ekran ve kontrol | Planlandı | Android'de onaysız yakalama platform nedeniyle kısıtlı |
| Canlı dosya erişimi ve kişisel Cloud | Planlandı | Ayrı davranışlar |
| Bağımsız yedek ve gerçek kurtarma | Planlandı | Format onayı yok |
| Senkronizasyon, yönetim, otomasyon | Planlandı | ROADMAP.md |
