# TaigaLabs · Derleme
## 0.6.1-dev · Yerel Windows 11 x64 · 2026-12-12

Yerel Windows ve Android test derlemelerine izin verildi. Actions, ücretli işlem ve yayın kapalı. Aşağıdaki Java/Swing paketleme komutları tarihsel.

Doğrulanan ortam Flutter 3.50.3, Dart 3.14.3, Python 3.12.14, Rust MSVC 1.94.0, Visual Studio 2022 Build Tools (VCTools, x64 MSVC, CMake), Windows SDK 10.0.26100.0. Kilitli Dart çözümü 3.14+ gerektiriyor. PowerShell'de depo kökünden çalıştır. Yerel SDK yollarını kendi kurulumuna uyarla. Çıktılar OneDrive dışında kalır.

```powershell
$dev = "$env:LOCALAPPDATA\TaigaDev"
$env:Path = "$dev\flutter\bin;$HOME\.cargo\bin;$env:Path"
$env:CARGO_TARGET_DIR = "$dev\target"
$env:TAIGA_FFMPEG_ROOT = "$dev\ffmpeg-n7.1.5-12-g1fdbca85aa-win64-lgpl-shared-7.1"
$env:PYTHONUTF8 = '1'
$py = "$HOME\.cache\codex-runtimes\codex-primary-runtime\dependencies\python\python.exe"
& $py scripts/test-ui-bridge.py
& $py scripts/prepare-ui.py --build-dir "$dev\work"
$app = Read-Host 'Betikte yazdırılan cloud dizininin tam yolu'
Push-Location engine
cargo rustc --locked --features app --lib --crate-type cdylib
if ($LASTEXITCODE) { throw 'Rust DLL derlenemedi' }
Pop-Location
Copy-Item "$dev\target\debug\taiga_lan.dll" "$app\windows"
Set-Location $app
flutter --suppress-analytics pub get
```

Yalnızca eklenti sembolik bağlantı hatası (1314) çıkarsa, kilitli Windows eklentisi için aşağıdaki yerel dizin bağlantısı yeterli oldu. Geliştirici Modu değiştirilmedi. Paket sürümü veya önbellek yolu değiştiğinde önce `.flutter-plugins-dependencies` dosyasını kontrol et.

```powershell
$pkg = "$env:LOCALAPPDATA\Pub\Cache\hosted\pub.dev\windows_file_picker-2.2.0"
New-Item -ItemType Junction -Path "$app\windows\flutter\ephemeral\.plugin_symlinks\windows_file_picker" -Target $pkg
flutter --suppress-analytics pub get --offline
```

```powershell
flutter --suppress-analytics analyze --no-pub --no-fatal-infos
flutter --suppress-analytics test --no-pub
flutter --suppress-analytics build windows --debug --no-pub
flutter --suppress-analytics build windows --profile --no-pub
$out = "$app\build\windows\x64\runner\Profile"
Start-Process "$out\TaigaSystemCloud.exe" -WorkingDirectory $out
```

Debug ve Profile klasörlerini bir bütün olarak tut. Bu bilgisayarda Windows Uygulama Denetimi Debug içindeki `flutter_windows.dll` yüklemesini 0xc0e90002 ile engelledi. SDK dosyası ve kopyanın SHA-256 değerleri aynı. Koruma açıkken Profile penceresi açıldı. İki dizinde de Rust debug DLL kullanıldı. Bu sürümde Dart ilk motor çağrısında DLL'i açar. Girişten önce motor erişimi reddedilir. İlk açılış için parola veya hesap oluşturmak gerekmez.

1. Varsayılan çalışma dizini `build/taiga-*/cloud`. Betik Kotlin girişini, manifesti, Dart kaynaklarını, kilidi ve testleri kopyalar. Şablon farklıysa durur.
2. Kalıcı kaynaklar ui/ altındadır. Geçici taşıyıcıyı yeniden üretirken önceki dizindeki kullanıcı değişikliklerini koru.
3. Windows x64 üzerinde engine/ altında `cargo rustc --locked --features app --lib --crate-type cdylib`. Debug taiga_lan.dll dosyasını hazırlanan Flutter dizinindeki windows/ altına koy. CMake yükleme adımı DLL dosyasını uygulama yanına yerleştirir. Yedekleme testi için resmi imzası ve SHA-256 değeri denetlenmiş Restic 0.20.0 motorunu yalnızca çalışan uygulamanın yanındaki engines/restic.exe konumuna yerleştir. Otomatik paketleme henüz yok.
4. Android için aşağıdaki ARM64 adımlarını kullan. libtaiga_lan.so, MainActivity.prepare ve MediaReader.readRange ve VideoViewer.receive, VideoViewer.consume([B)Z ve ProjectionService.begin/frame/packet/feedback/pollGesture/end JNI adlarını kontrol et. R8 küçültme ile bu girişler korunmalı. Android tarafında harici Restic motoru etkin değil.
5. Dağıtım imzası, güncelleme, lisans bildirimleri ve yayın paketleri ayrı aşama.

### Galaxy S23 · ARM64 debug · Windows

Taşıyıcıyı hazırlayan aynı PowerShell oturumunda depo köküne dön. Google SDK lisansı kabul edilmiş olmalı. Android SDK 36, Build Tools 36.0.0, Platform Tools, NDK r28c, Temurin 17 ve cargo-ndk 4.1.2 kullan. `rustup target add aarch64-linux-android --toolchain 1.94.0` bir kez yeterli. Gradle 9.5.0 proje sarmalayıcısından gelir.

```powershell
$env:JAVA_HOME = "$dev\jdk-17.0.21.1+2"
$env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"
$env:ANDROID_NDK_HOME = "$env:ANDROID_HOME\ndk\28.2.13676358"
$env:ANDROID_NDK_ROOT = $env:ANDROID_NDK_HOME
$env:Path = "$env:JAVA_HOME\bin;$env:ANDROID_HOME\platform-tools;$env:ANDROID_HOME\cmdline-tools\latest\bin;$env:Path"
Push-Location engine
cargo ndk -t arm64-v8a --platform 26 -o "$dev\jni" rustc --locked --features app --lib --crate-type cdylib
if ($LASTEXITCODE) { throw 'ARM64 motoru derlenemedi' }
Pop-Location
Copy-Item "$dev\jni\arm64-v8a\libtaiga_lan.so" "$app\android\app\src\main\jniLibs\arm64-v8a"
Set-Location $app
flutter --suppress-analytics build apk --debug --target-platform android-arm64 --split-per-abi --no-pub
```

Çıktı `build/app/outputs/flutter-apk/app-arm64-v8a-debug.apk`. cargo-ndk ek kitaplıklar kopyalayabildiğinden yalnız motoru taşı. Aksi halde paket gereksiz DLL veya SO içerebilir. Eklentilerin diğer mimarilerini dışarıda bırakmak için ABI ayrımı gerekli. APK içindeki `lib/arm64-v8a/libtaiga_lan.so` ve JNI adlarını kontrol et. Debug anahtarı kullanıcı dizininde kalmalı. Önceki kurulumun imzası uyuşmazsa kaldırmak verileri silebilir.

## 0.3 sınırlı kontroller

engine içinde yalnız ilgili kod değiştiğinde Cargo 1.94 ile cargo check --locked --lib --tests --features app ve cargo test --locked --lib --features app app::tests::paired_transfer kullanılabilir. App varsayılan CLI'dan ayrı. Mevcut Actions yeni app özelliğini otomatik çalıştırmaz.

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

Flutter istemcisi eklenince manuel iki ayrı hedef kullan. SDK sürümünü ve yükleyici eyleminin SHA'sını sabitle. [flutter-action](https://github.com/subosito/flutter-action) veya doğrulanmış resmî SDK arşivi, pubspec.lock ve Cargo.lock kullan. Linux'ta Android SDK/NDK, Rust ABI kütüphanesi, flutter analyze, flutter test ve flutter build apk. Windows runner'da C++ Desktop iş yükü, MSVC Rust DLL ve flutter build windows. Önbelleği platform, SDK ve kilit dosyalarına bağla. Dağıtım anahtarını test işlerine verme. Flutter işi tanımlanmadı.

Windows paylaşım kaynağı ui/native/windows/taiga_capture.cpp, hazırlama betiğiyle runner içine taşınır. Visual Studio C++ masaüstü, C++/WinRT ve güncel Windows SDK gerekir. Windows 10 1903+ CreateForWindow desteğini, D3D11, yazılımsal WARP, görünür durdurma düğmesini, kilitlenme ve DPI değişimini ayrıca sınayın. Windows 11 x64 üzerinde derlendi. Paylaşım ve giriş testleri bekliyor.

`python3 scripts/test-ui-bridge.py` geçici şablonda hazırlama betiğini, Windows kanca metnini, Android manifestini ve JNI isimlerini denetler. Hazırlama betiği R8 için ui/android/app/taiga-jni.pro dosyasını build türlerine ekler. Bu test Gradle, C++ veya Flutter çalıştırmaz. Gerçek şablonda ayrıca R8 küçültmeli kurulum ile görüntü almayı sınamak gerekir.

### Windows video seçeneği

Windows 11 x64 profil açılışında dört DLL yüklendi. Kodlama ve çözme cihaz testi bekliyor. Flutter taşıyıcısı hazırlanırken başlıklar kopyalanır. Windows CMake yapılandırması sırasında TAIGA_FFMPEG_ROOT tanımlı değilse video seçenekleri kapalıdır. Tanımlıysa yalnız doğrulanmış, güvenilir konumda tutulan x64 MSVC uyumlu FFmpeg 7.1 paylaşımlı geliştirme kiti kullanılmalı. include altında başlıklar, lib altında avcodec.lib, avutil.lib, swscale.lib **içe aktarma** kitaplıkları ve bin altında avcodec-61.dll, avutil-59.dll, swscale-8.dll gerekir. Betik ağdan kitaplık indirmez. Bu SDK için avcodec-61.dll ayrıca swresample-5.dll gerektirir. Hazırlama betiği mevcutsa aynı SDK'dan kopyalar. LGPL yapılandırmasını ve her kodeğin lisansını doğrulamadan dağıtma. GPL, nonfree veya statik SDK kullanma. FFmpeg'in libx264 ve libx265 seçenekleri yalnız Linux test ortamına aittir.
