# TaigaLabs · Derleme
## 0.6.1-dev · ileride platform doğrulaması

Bu oturumda derleme ve dağıtım kapalı. Evde izin geldikten sonra aşağıdaki sırayı kullan. Alt bölümlerdeki Java araçları yalnız eski prototip içindir.

1. Flutter 3.41+ ve Dart 3.11+ ile depo kökünden `python scripts/prepare-ui.py`. Betik benzersiz bir `build/taiga-*/cloud` altında Flutter şablonları oluşturur. Kotlin girişini, manifesti, Dart kaynaklarını ve testleri kopyalar. Proje kaynakları korunur. Şablon farklıysa durur. Şu ana kadar yalnızca küçük örnek şablonda dosya dönüşümleri kontrol edildi.
2. Yazdırılan dizinde `flutter pub get`, `flutter analyze` ve `flutter test`. Başarılı çözümün pubspec.lock dosyasını inceleyip ui/ altına al. Sonraki değişikliklerin kaynağı her zaman ui/ olmalı. build/ geçici.
3. Windows x64 üzerinde engine/ altında `cargo rustc --locked --features app --lib --crate-type cdylib`. Debug taiga_lan.dll dosyasını hazırlanan Flutter dizinindeki windows/ altına koy. CMake yükleme adımı DLL dosyasını uygulama yanına yerleştirir. Yedekleme testi için resmi imzası ve SHA-256 değeri denetlenmiş Restic 0.20.0 motorunu yalnızca çalışan uygulamanın yanındaki engines/restic.exe konumuna yerleştir. Otomatik paketleme henüz yok.
4. Android için uyumlu Android NDK ve cargo-ndk ile engine/ içinde `cargo ndk -t arm64-v8a --platform 26 -o <çalışma-dizini>/android/app/src/main/jniLibs rustc --locked --features app --lib --crate-type cdylib`. libtaiga_lan.so, MainActivity.prepare ve MediaReader.readRange ve VideoViewer.receive, VideoViewer.consume([B)Z ve ProjectionService.begin/frame/packet/feedback/pollGesture/end JNI adlarını kontrol et. R8 küçültme ile bu girişler korunmalı. Android tarafında harici Restic motoru etkin değil.
5. Önce hata ayıklama modunda iki cihazı dene. Dağıtım imzası, güncelleme, lisans bildirimleri ve yayın paketleri ayrı aşama. Henüz bu komutlar platformlar üzerinde sınanmadı.

## 0.3 sınırlı kontroller

engine içinde yalnız ilgili kod değiştiğinde Cargo 1.94 ile cargo check --locked --lib --tests --features app ve cargo test --locked --lib --features app app::tests::paired_transfer kullanılabilir. App varsayılan CLI'dan ayrı. Mevcut Actions yeni app özelliğini otomatik çalıştırmaz.

İleride platform doğrulaması için ui/ altında Flutter 3.41+ ve Dart 3.11+ platform taşıyıcılarını tamamla. Var olan kaynakların üzerine otomatik oluşturma çalıştırma. Windows runner, Android Gradle dosyaları, Flutter kilidi ve native çıktı yerleşimi bekliyor. Rust kütüphanesinin app özellikli cdylib çıktısı Windows'ta uygulama yanında taiga_lan.dll, Android'de libtaiga_lan.so olmalı. JNI adı tr.taigalabs.cloud.MainActivity.prepare ile eşleşmeli. Android küçültme kurallarında koru. Bu oturumda paketleme yapılmadı.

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

## Rust LAN motoru 0.2.0-dev

Linux x64 için rustup, C araç zinciri ve Python 3 gerekir. engine/rust-toolchain.toml Rust 1.94.0 seçer. Depo kökünde çalıştır.

```bash
cd engine
rustup component add rustfmt clippy
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked
cd ..
python3 scripts/test-lan.py
```

Son komut yalnız loopback kullanır. İsteğe bağlı bir veya iki yerel RFC1918 IPv4 adresi verilirse bunlara bağlanır. Test geçici ve bağımsız kasalarla ayrı süreçler açar. Python test koşucusu Linux içindir. Actions içindeki rust-lan hedefi bu kontrolleri manuel sunar. Bu görevde tetiklenmedi.

### İki uçta kullanım

Her cihazda kullanıcıya özel dizinde `taiga-lan cihaz.tsc init` ile yeni kasa oluştur. Terminal parolayı görünmeden ister. Aynı kasayı kopyalama. `id` komutu mevcut açık kimliği gösterir. Her iki kimliği güvenilen ayrı kanaldan tam olarak karşılaştır. Aşağıdaki A_ID ve B_ID yerine 64 haneli açık kimlikleri, örnek IP'ler yerine cihazların yerel adreslerini kullan. Parolayı argüman olarak verme.

```text
A: taiga-lan cihaz.tsc pair-listen B_ID 192.168.1.10:45190
B: taiga-lan cihaz.tsc pair-connect A_ID 192.168.1.11:0 192.168.1.10:45190
A: taiga-lan cihaz.tsc list
B: taiga-lan cihaz.tsc list
B: taiga-lan cihaz.tsc listen A_ID 192.168.1.11:45190
A: taiga-lan cihaz.tsc connect B_ID 192.168.1.10:0 192.168.1.11:45190
A: taiga-lan cihaz.tsc revoke B_ID
```

Her dinleyici bir bağlantı kabul eder. Çift yönlü test için iki rolü değiştir. Dosya aktarımı yok. Güvenlik duvarını kapatma veya internete port yönlendirme yapma.

### Linux üzerinden motoru çapraz derleme

Rustup ile `rustup target add aarch64-linux-android x86_64-pc-windows-gnullvm`. ANDROID_NDK_ROOT NDK r27d köküne, LLVM_MINGW_ROOT LLVM-MinGW 20261202 Ubuntu x64 UCRT köküne işaret eder. İlgili araç mevcutken depo kökünde `scripts/cross-lan.sh android` veya `scripts/cross-lan.sh windows`. Çıktılar engine/target altındaki hedefin debug dizininde. Android ELF bir APK değildir. Windows konsol EXE'si kurulum paketi değildir. Üretimde Windows MSVC ve imzalı paketler ayrıca doğrulanacak.

### Flutter için CI kararı

Flutter istemcisi eklenince manuel iki ayrı hedef kullan. SDK sürümünü ve yükleyici eyleminin SHA'sını sabitle. [flutter-action](https://github.com/subosito/flutter-action) veya doğrulanmış resmî SDK arşivi, pubspec.lock ve Cargo.lock kullan. Linux'ta Android SDK/NDK, Rust ABI kütüphanesi, flutter analyze, flutter test ve flutter build apk. Windows runner'da C++ Desktop iş yükü, MSVC Rust DLL ve flutter build windows. Önbelleği platform, SDK ve kilit dosyalarına bağla. Dağıtım anahtarını test işlerine verme. Flutter projesi henüz eklenmediğinden çalışmayan Flutter işi tanımlanmadı.

Windows paylaşım kaynağı ui/native/windows/taiga_capture.cpp, hazırlama betiğiyle runner içine taşınır. Visual Studio C++ masaüstü, C++/WinRT ve güncel Windows SDK gerekir. Windows 10 1903+ CreateForWindow desteğini, D3D11, yazılımsal WARP, görünür durdurma düğmesini, kilitlenme ve DPI değişimini ayrıca sınayın. Bu kod platformda derlenmedi.

`python3 scripts/test-ui-bridge.py` geçici şablonda hazırlama betiğini, Windows kanca metnini, Android manifestini ve JNI isimlerini denetler. Hazırlama betiği R8 için ui/android/app/taiga-jni.pro dosyasını build türlerine ekler. Bu test Gradle, C++ veya Flutter çalıştırmaz. Gerçek şablonda ayrıca R8 küçültmeli kurulum ile görüntü almayı sınamak gerekir.

### Windows video seçeneği

Henüz doğrulanmadı. Flutter taşıyıcısı hazırlanırken başlıklar kopyalanır. Windows CMake yapılandırması sırasında TAIGA_FFMPEG_ROOT tanımlı değilse video seçenekleri kapalıdır. Tanımlıysa yalnız doğrulanmış, güvenilir konumda tutulan x64 MSVC uyumlu FFmpeg 7.1 paylaşımlı geliştirme kiti kullanılmalı. include altında başlıklar, lib altında avcodec.lib, avutil.lib, swscale.lib **içe aktarma** kitaplıkları ve bin altında avcodec-61.dll, avutil-59.dll, swscale-8.dll gerekir. Betik ağdan kitaplık indirmez. Çalışma zamanı bağımlılıkları ayrıca doğrulanmalı. LGPL yapılandırmasını ve her kodeğin lisansını doğrulamadan dağıtma. GPL, nonfree veya statik SDK kullanma. FFmpeg'in libx264 ve libx265 seçenekleri yalnız Linux test ortamına aittir.
