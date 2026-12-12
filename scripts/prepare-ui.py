"""Prepare fresh Flutter runners inside ignored build/ or a local build directory.

Never run flutter create in the source tree. Do not build or install anything.
"""
from pathlib import Path
import argparse
import re
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def configure(app: Path, source: Path) -> None:
    gradle = app / "android/app/build.gradle.kts"
    config = gradle.read_text(encoding="utf-8")
    for key in ("namespace", "applicationId"):
        if not re.search(rf'{key}\s*=\s*"tr\.taigalabs\.cloud"', config):
            raise ValueError(f"Beklenmeyen Flutter şablonu · {key}")
    config, n = re.subn(r'minSdk\s*=\s*flutter\.minSdkVersion',
                        'minSdk = maxOf(26, flutter.minSdkVersion)', config)
    if n != 1:
        raise ValueError("Android en düşük sürüm alanı bulunamadı")
    if not (app / "android/app/src/main/kotlin/tr/taigalabs/cloud/MainActivity.kt").is_file():
        raise ValueError("Kotlin taşıyıcısı eksik")
    rules = "taiga-jni.pro"
    shutil.copyfile(source / "android/app" / rules, gradle.parent / rules)
    config += """
// Preserve the native ABI in any minified build type.
android.buildTypes.configureEach {
    proguardFiles("taiga-jni.pro")
}
"""
    gradle.write_text(config, encoding="utf-8")

    windows = app / "windows"
    cmake = windows / "CMakeLists.txt"
    config = cmake.read_text(encoding="utf-8")
    if 'set(BINARY_NAME "cloud")' not in config or 'INSTALL_BUNDLE_LIB_DIR' not in config:
        raise ValueError("Windows yerleşimi desteklenmiyor")
    config = config.replace('set(BINARY_NAME "cloud")', 'set(BINARY_NAME "TaigaSystemCloud")')
    config += '''
# Native engine must come from this checkout, not a global DLL search path.
install(FILES "${CMAKE_CURRENT_SOURCE_DIR}/taiga_lan.dll"
  DESTINATION "${INSTALL_BUNDLE_LIB_DIR}" COMPONENT Runtime)
'''
    cmake.write_text(config, encoding="utf-8")
    native = windows / "runner/taiga_capture.cpp"
    shutil.copyfile(source / "native/windows/taiga_capture.cpp", native)
    for header in ("taiga_codec.h", "taiga_video.h", "taiga_audio.h", "taiga_sound.h", "taiga_health.h", "taiga_document.h", "taiga_player.h"):
        shutil.copyfile(source / "native/windows" / header, native.parent / header)
    window = windows / "runner/flutter_window.cpp"
    host = window.read_text(encoding="utf-8")
    hook = "RegisterPlugins(flutter_controller_->engine());"
    if host.count(hook) != 1:
        raise ValueError("Pencere eklenti kaydı bulunamadı")
    host = host.replace(hook, hook + """
  extern void RegisterTaigaCapture(flutter::BinaryMessenger*, HWND);
  RegisterTaigaCapture(flutter_controller_->engine()->messenger(), GetHandle());""")
    window.write_text(host, encoding="utf-8")
    with (windows / "runner/CMakeLists.txt").open("a", encoding="utf-8") as target:
        target.write("""
target_sources(${BINARY_NAME} PRIVATE "taiga_capture.cpp")
target_link_libraries(${BINARY_NAME} PRIVATE windowsapp d3d11 dxgi dwmapi gdiplus comctl32 ole32 winmm psapi)
set_source_files_properties(taiga_capture.cpp PROPERTIES COMPILE_OPTIONS "/utf-8;/EHsc;/std:c++20")
# Use a reviewed local shared SDK only. No downloads, PATH lookup or static linkage.
if(DEFINED ENV{TAIGA_FFMPEG_ROOT})
  file(TO_CMAKE_PATH "$ENV{TAIGA_FFMPEG_ROOT}" TAIGA_AV)
  if(NOT IS_ABSOLUTE "${TAIGA_AV}")
    message(FATAL_ERROR "TAIGA_FFMPEG_ROOT must be absolute")
  endif()
  target_include_directories(${BINARY_NAME} SYSTEM PRIVATE "${TAIGA_AV}/include")
  target_compile_definitions(${BINARY_NAME} PRIVATE TAIGA_FFMPEG=1)
  foreach(pair IN ITEMS avcodec-61 avutil-59 swscale-8)
    string(REGEX REPLACE "-[0-9]+$" "" lib "${pair}")
    if(NOT EXISTS "${TAIGA_AV}/lib/${lib}.lib" OR NOT EXISTS "${TAIGA_AV}/bin/${pair}.dll")
      message(FATAL_ERROR "Incomplete shared SDK: ${pair}")
    endif()
    target_link_libraries(${BINARY_NAME} PRIVATE "${TAIGA_AV}/lib/${lib}.lib")
    add_custom_command(TARGET ${BINARY_NAME} POST_BUILD COMMAND ${CMAKE_COMMAND}
      -E copy_if_different "${TAIGA_AV}/bin/${pair}.dll" "$<TARGET_FILE_DIR:${BINARY_NAME}>")
  endforeach()
  # Shared avcodec builds may import swresample even without direct app calls.
  if(EXISTS "${TAIGA_AV}/bin/swresample-5.dll")
    add_custom_command(TARGET ${BINARY_NAME} POST_BUILD COMMAND ${CMAKE_COMMAND}
      -E copy_if_different "${TAIGA_AV}/bin/swresample-5.dll" "$<TARGET_FILE_DIR:${BINARY_NAME}>")
  endif()
endif()
""")
    runner = windows / "runner/main.cpp"
    runner.write_text(runner.read_text(encoding="utf-8").replace(
        'L"cloud"', 'L"TaigaSystemCloud"'), encoding="utf-8")
    shutil.copyfile(source / "pubspec.yaml", app / "pubspec.yaml")
    # The counter template references flutter_lints, absent from our pubspec.
    (app / "analysis_options.yaml").unlink(missing_ok=True)
    if (source / "analysis_options.yaml").exists():
        shutil.copyfile(source / "analysis_options.yaml", app / "analysis_options.yaml")
    for directory in ("lib", "android/app/src/main"):
        shutil.copytree(source / directory, app / directory, dirs_exist_ok=True)
    # Only the throwaway template contains this test. It targets the counter demo.
    (app / "test/widget_test.dart").unlink(missing_ok=True)
    if (source / "test").exists():
        shutil.copytree(source / "test", app / "test", dirs_exist_ok=True)
    if (source / "pubspec.lock").exists():
        shutil.copyfile(source / "pubspec.lock", app / "pubspec.lock")
    (app / "android/app/src/main/jniLibs/arm64-v8a").mkdir(parents=True, exist_ok=True)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--build-dir", type=Path, default=ROOT / "build",
                        help="Parent of the temporary runners, e.g. outside OneDrive")
    build = parser.parse_args().build_dir.resolve()
    flutter = shutil.which("flutter")
    if not flutter:
        raise SystemExit("Flutter SDK bulunamadı")
    build.mkdir(parents=True, exist_ok=True)
    app = Path(tempfile.mkdtemp(prefix="taiga-", dir=build)) / "cloud"
    subprocess.run([flutter, "--suppress-analytics", "create", "--no-pub",
                    "--platforms=windows,android", "--android-language=kotlin",
                    "--org=tr.taigalabs", "--project-name=cloud", str(app)], check=True)
    configure(app, ROOT / "ui")
    print(f"TaigaSystemCloud · platform çalışma dizini\n{app}")


if __name__ == "__main__":
    main()
