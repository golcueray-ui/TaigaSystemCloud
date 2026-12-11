# TaigaLabs · Derleme

## Linux x64 bulut

Bash, curl, tar, zip, unzip, OpenSSL ve sha256sum gerekir. Android SDK kullanım koşulları geçerlidir. `build/toolchain` yoksa bir kez `scripts/bootstrap-linux.sh` çalıştır. Araçlar yerelse tekrar indirme. Betik mevcut dizinin üzerine yazmaz. Temurin 17.0.21.1+2, Android platform 35 r02 ve Build Tools 35.0.1 SHA-256 ile doğrulanır. SDK ve JDK hazırsa JAVA_HOME, PATH ve ANDROID_HOME üzerinden de kullanılabilir.

```bash
source scripts/env.sh
scripts/test.sh
scripts/desktop.sh
scripts/android.sh
(cd build && sha256sum -c TaigaSystemCloud-debug.apk.sha256)
```

Masaüstünde grafik oturumu ve Java 17 ile `java -jar build/desktop/TaigaSystemCloud.jar`. Android 8+ için `build/TaigaSystemCloud-debug.apk`. Sadece test paketi, uygulama kimliği `tr.taigalabs.cloud.debug`. Her çalıştırmada geçici anahtar üretilir ve silinir. İmza değiştiği için önceki testin üzerine kurulum başarısız olabilir. Kaldırma uygulama verisini siler. Yayın anahtarı için çevrimdışı yedekli ayrı süreç gerekli. Android'in güvenlik kontrollerini devre dışı bırakma.

## Windows ve GitHub Actions

Windows x64 JDK 17, Git Bash ve WiX 3.x ile test ve desktop betiklerini çalıştır. Sonra PowerShell'de `./scripts/windows.ps1`. Beklenen çıktı `build/windows/TaigaSystemCloud-0.1.0.exe` ve SHA-256 dosyası. İmzasız EXE SmartScreen uyarısı verebilir. Windows'ta henüz denenmedi.

`.github/workflows/build.yml` yalnız workflow_dispatch. Varsayılan dala girdikten sonra Actions → TaigaLabs test packages → Run workflow. Tek hedef seçilir. Bütçe kutusu işaretlenmeden iş atlanır. Kutucuk maliyeti teknik olarak engellemez. Önce kalan kotayı ve aşımda durdurma ayarını kontrol et. 12 dakika zaman aşımı, 3 gün artifact saklama. Otomatik release yok. Runner imajında JDK 17 ve Android araçları hazır olduğundan ek önbellek yok.

2026-12-11 tarihinde [runner listesi](https://github.com/actions/runner-images), [GitHub Free kotası](https://github.com/github/docs/blob/main/data/reusables/billing/actions-included-quotas.md) ve [standart fiyatlar](https://github.com/github/docs/blob/main/data/reusables/billing/actions-standard-runner-prices.md) kontrol edildi. windows-2025 x64 ve ubuntu-24.04 mevcut. Özel depoda Free için aylık 12 USD dahil hesaplama, 500 MB artifact ve depo başına 10 GB cache belirtiliyor. Standart x64 Windows 0,010 USD/dk ve Linux 0,006 USD/dk. Bu hesaba ait plan, bakiye ve harcama limiti bilinmiyor. İmaj, fiyat ve şartlar değişebilir.
