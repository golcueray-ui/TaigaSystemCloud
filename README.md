# TaigaSystemCloud

## 0.6.1-dev · geliştirme sürümü

[Rust motoru](engine/src/app.rs) Iroh eşleştirmesi, izinli dosya yönetimi, kalıcı aktarım, sürümlü Cloud ve eşitleme sunar. Restic ile temiz profilden kurtarma Linux üzerinde denendi. Ekran ve giriş bağdaştırıcıları cihaz doğrulaması bekliyor. [Flutter kaynakları](ui/lib/main.dart) henüz platformlarla derlenmedi. Bu sürüm için indirilebilir paket yok. [Kapsam](FEATURES.md) ve [testler](TESTING.md).

[Kaynak entegrasyonları](INTEGRATIONS.md) arasında PhoneBox panel düzeni, NectarLink istek sınırı ve scrcpy MediaCodec ayarları var. Windows ve Android için video ve sistem sesi kaynakları mevcut. Linux üzerinde FFmpeg ve iki Iroh ucu sınandı. Fiziksel FPS, gecikme ve ses uyumu henüz ölçülmedi. [Cihaz kabul listesi](DEVICE_TESTS.md) tamamlanmadı.

**Developed by TaigaLabs** · Personal Device Ecosystem

Windows 10/11 ve Android telefon/tablet için kişisel cihaz, dosya ve kurtarma projesi. Özel depo [golcueray-ui/TaigaSystemCloud](https://github.com/golcueray-ui/TaigaSystemCloud), ana dal `main`. Arayüz dili Türkçe.

## 0.2.0-dev bağlantı motoru

Ayrı Rust komut satırı aracıyla kalıcı kimlik, karşılıklı eşleştirme, güven iptali ve doğrudan QUIC bağlantısı sınanabilir. [Çalıştırma](BUILD.md) ve [güvenlik sınırları](SECURITY.md). Flutter güncel arayüzdür. Aşağıdaki Java istemcileri bağımsız çalışır.

## 0.1.0-dev arşivi · eski prototip

Uygulamayı açın. Görünen kapasite, masaüstünde kullanıcı klasörünün, Android'de uygulama verisinin bulunduğu birime aittir. Kaynağı ve kopyayı sistem seçicisinden sırayla seçin. Uygulama iki okumanın bayt sayısını ve SHA-256 özetini karşılaştırır. Özet metnini seçip kopyalayabilirsiniz. Bir dosya değiştiyse yeniden seçin. Sonuçlar oturumluk ve yereldir.

Aynı dosyayı iki kez seçmek de eşleşme verir. Sonuç bağımsız kopya, dosya kökeni veya başarılı yedek kanıtı değildir. **Format kararı için kullanmayın.** Ağ, eşleştirme, yedek ve uzaktan erişim henüz yok. Üyelik, reklam ve telemetri yok.

[Derleme ve paketler](BUILD.md) · [Özellikler](FEATURES.md) · [Testler](TESTING.md) · [Güvenlik](SECURITY.md) · [Devam noktası](PROGRESS.md)
