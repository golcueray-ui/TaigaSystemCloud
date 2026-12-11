# Test günlüğü · 2026-12-11

Debian 13 x64 bulutta temiz araç kurulumu ve tekrar derleme başarılı. Temurin 17.0.21.1+2. BUILD.md komutlarıyla yeniden çalıştırılabilir.

- scripts/test.sh 10/10 geçti. Boş akış ve abc SHA-256 vektörleri, kısa okumalı 1 MiB + 9 bayt, eşitlik, tek bayt değişimi, eski sonucu temizleme, Türkçe kapasite, bilinmeyen kapasite, okuma hatası ve iptal.
- scripts/desktop.sh JAR üretti. Swing paneli headless 900×540 çizildi. Görsel kalite ve seçici etkileşimi doğrulanmadı.
- scripts/android.sh APK üretti. apksigner v2 ve v3 geçti. aapt başlatıcı, API 26/35 ve izin yokluğunu gösterdi. DEX içinde MainActivity ve ortak sınıflar görüldü. SHA-256 kontrolü geçti. Eski Activity sonuç ve inset API'leri için derleyici uyarısı var.
- actionlint 1.7.9 geçti. Actions çalıştırılmadı. Windows jpackage, gerçek kurulum, Android emülatör ve fiziksel cihaz test edilmedi.

## Sonraki doğrulama

Galaxy S23 ve tablet üzerinde açık/koyu tema, döndürme, sistem çubukları, uzun içerik, belge seçimini iptal ve izin kaybı. Windows 10/11 üzerinde kurulum, kaldırma, Türkçe yollar, yüksek DPI ve klavye. Her iki tarafta bağımsız özet karşılaştırması, 4 GiB üzeri akış ve okuma sırasında kaynak değişimi. Sonraki modüllerde güven iptali, yeniden oynatma, yol kaçışı, dolu disk, ağ ve güç kesintisi, bozulmuş parça ve katalogsuz kurtarma. Gerçek cihaz sonuçlarını model ve sistem sürümüyle kaydet.
