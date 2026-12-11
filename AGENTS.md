# TaigaLabs geliştirme kuralları

- Önce bu dosyayı, PROGRESS.md ve görevle ilgili belgeleri oku. Her oturumda tek doğrulanabilir hedef seç. Mevcut checkout'u kullan, açık istek olmadan worktree açma.
- TaigaSystemCloud, Developed by TaigaLabs, Personal Device Ecosystem. Türkçe öncelikli, İngilizce için metinleri ayrıştır. Android telefon/tablet ve Windows 10/11 eşit rollü. Sahte cihaz, çalışmayan düğme, telemetri, reklam, zorunlu hesap, ücretli API, oyun veya yapay zekâ modülü ekleme.
- TaigaLabs marka imzası kriptografik imza değildir. Anahtar, token, kullanıcı dosyası veya derleme çıktısı commit etme. Depoyu özel tut. Ücretli çalıştırma, veri kaybı ve önemli lisans/güvenlik riskini önceden bildir. Actions tetikleme maliyetini kontrol et.
- SECURITY.md sınırlarına uy. Özellikle kaynağı silme, canlı erişim, Cloud, senkronizasyon ve yedeği ayır. İzinleri aşma. İstemci ve sunucu rollerini tek cihaza sabitleme.
- Yeni bağımlılıkta sürüm, lisans, telif, açık duyuruları ve paketleme maliyetini kontrol et. DEPENDENCIES.md ve THIRD_PARTY_NOTICES.md güncelle. Gerekçesiz motor değişimi veya aynı rol için ikinci motor ekleme.
- BUILD.md ile ilgili testleri çalıştır. Başarısızlığı, çalıştırılmayan ve cihaz bekleyen testleri ayır. FEATURES.md, TESTING.md, CHANGELOG.md ve her görev sonunda PROGRESS.md güncelle. Anlamlı küçük commitler oluştur. Push sonucunu uzak ref ile doğrula, force push yapma.
