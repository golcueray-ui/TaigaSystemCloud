# Devam noktası · 0.2.0-dev · 2026-12-11

GitHub feature/bootstrap dalında devam et. main birleştirilmedi. engine/ Rust 1.94.0 + Iroh 1.7.0. CLI'da şifreli kalıcı kimlik, elle doğrulanan iki açık anahtarla eşleştirme, liste, iptal, doğrudan QUIC ve iki yönlü ping çalıştı. BUILD.md komutları ve TESTING.md sonuçlarına bak. Motor Windows x64 ve Android ARM64 için çapraz derlendi. Sadece Linux'ta çalıştırıldı. Aynı makinenin iki özel adresi fiziksel cihaz testinin yerini tutmaz. chrono bakım uyarısı izlenecek.

Java/Swing ve Android 0.1 referanslarını koru. Yeni ekranları Flutter'da hedefle. Rust tek bağlantı motoru, Kotlin işletim sistemi adaptörü. Karar ve kanıtlar DECISIONS.md sonunda. Flutter SDK indirme alanı bu ortamda 403 verdi. Flutter derlemesi ve Actions çalıştırılmadı. Ücretli iş başlatma.

**Sonraki somut görev:** CLI'daki eş politikası ve kasa işlemlerini test edilebilir ortak Rust oturum yöneticisine çıkar. Anahtar sağlayıcı sınırı ve Android Keystore sarmalama adaptörüyle başla. Yeni kimlik oluşturma, yeniden başlatma ve anahtar kaybını doğrula. Ardından Windows DPAPI ve Flutter kimlik/eşleştirme ekranını aynı motora bağla. Ham anahtarı Dart'a verme. QR, keşif, dosya aktarımı, masaüstü kontrolü ve yedek henüz yok.

## Önceki çalışma · 0.1

TaigaSystemCloud / TaigaLabs. İlk kaynaklar GitHub feature/bootstrap dalına gönderildi. Başlangıç main commit'i ecc567d yalnız README içeriyordu. Yeni oturumda önce dalı kontrol et. Ana dalda birleştirme veya yayın bu oturumda yapılmadı. Actions yalnız varsayılan dala girdikten sonra manuel kullanılabilir.

Aşama 0 ön incelemesi ve aşama 1'in yerel doğrulama dilimi yapıldı. DEPENDENCIES.md 21 adayı kapsıyor. Harici motor eklenmedi. Java ortak çekirdek, Android SDK ve Swing kararı DECISIONS.md içinde. BUILD.md ve TESTING.md ile devam et. Bulut araçları build/toolchain altındaysa source scripts/env.sh yeterli. Test APK'sı ve JAR build altında, Git dışında. Android cihaz, Windows EXE ve gerçek kullanıcı testi bekliyor.

**0.1 sonundaki hedef (tarihsel):** Ağ açmadan kalıcı cihaz kimliği. Önce cihaz açık anahtarı kimliği, sürümlü yetenek modeli ve anahtar sağlayıcı arayüzü. Android Keystore ve Windows kullanıcıya bağlı CNG sağlayıcısının kullanılabilirliğini kontrol et. Düz metin yedek anahtara düşme. Aynı cihaz yeniden başlatıldığında kimlik korunmalı, iki kurulum farklı olmalı, yanlış anahtar reddedilmeli, anahtar kaybında sessiz güven devri olmamalı. JVM sözleşme testleri ve platform testlerini ayır. Ardından iki uçlu LAN eşleşme deneyi.

Kullanıcı telefon üzerinden çalışıyor. PC istemeden bulut testlerini yap. Referans cihazlar Galaxy S23 ve Windows 11 Ryzen 5 5500, RTX 3060 Ti, 16 GB, 1440p. Donanımı veya disk kapasitesini sabit varsayma. Gizlilik, ücretsiz kullanım, tek paket ve format güvenliği öncelikli.
