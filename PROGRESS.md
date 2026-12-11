# Devam noktası · 2026-12-11

TaigaSystemCloud / TaigaLabs. İlk kaynaklar GitHub feature/bootstrap dalına gönderildi. Başlangıç main commit'i ecc567d yalnız README içeriyordu. Yeni oturumda önce dalı kontrol et. Ana dalda birleştirme veya yayın bu oturumda yapılmadı. Actions yalnız varsayılan dala girdikten sonra manuel kullanılabilir.

Aşama 0 ön incelemesi ve aşama 1'in yerel doğrulama dilimi yapıldı. DEPENDENCIES.md 21 adayı kapsıyor. Harici motor eklenmedi. Java ortak çekirdek, Android SDK ve Swing kararı DECISIONS.md içinde. BUILD.md ve TESTING.md ile devam et. Bulut araçları build/toolchain altındaysa source scripts/env.sh yeterli. Test APK'sı ve JAR build altında, Git dışında. Android cihaz, Windows EXE ve gerçek kullanıcı testi bekliyor.

**Sonraki küçük görev:** Ağ açmadan kalıcı cihaz kimliği. Önce cihaz açık anahtarı kimliği, sürümlü yetenek modeli ve anahtar sağlayıcı arayüzü. Android Keystore ve Windows kullanıcıya bağlı CNG sağlayıcısının kullanılabilirliğini kontrol et. Düz metin yedek anahtara düşme. Aynı cihaz yeniden başlatıldığında kimlik korunmalı, iki kurulum farklı olmalı, yanlış anahtar reddedilmeli, anahtar kaybında sessiz güven devri olmamalı. JVM sözleşme testleri ve platform testlerini ayır. Ardından iki uçlu LAN eşleşme deneyi.

Kullanıcı telefon üzerinden çalışıyor. PC istemeden bulut testlerini yap. Referans cihazlar Galaxy S23 ve Windows 11 Ryzen 5 5500, RTX 3060 Ti, 16 GB, 1440p. Donanımı veya disk kapasitesini sabit varsayma. Gizlilik, ücretsiz kullanım, tek paket ve format güvenliği öncelikli.
