"""Check the generated runner overlays without Flutter, Gradle or package builds."""
from pathlib import Path
import re
import runpy
import tempfile
import unittest
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[1]
configure = runpy.run_path(str(ROOT / "scripts/prepare-ui.py"))["configure"]


class RunnerTests(unittest.TestCase):
    def test_overlay(self):
        with tempfile.TemporaryDirectory() as tmp:
            app = Path(tmp)
            android = app / "android/app"
            package = android / "src/main/kotlin/tr/taigalabs/cloud"
            package.mkdir(parents=True)
            (package / "MainActivity.kt").touch()
            gradle = android / "build.gradle.kts"
            gradle.write_text('namespace = "tr.taigalabs.cloud"\n'
                              'applicationId = "tr.taigalabs.cloud"\n'
                              'minSdk = flutter.minSdkVersion\n')
            runner = app / "windows/runner"
            runner.mkdir(parents=True)
            (runner.parent / "CMakeLists.txt").write_text(
                'set(BINARY_NAME "cloud")\nset(INSTALL_BUNDLE_LIB_DIR ".")')
            (runner / "flutter_window.cpp").write_text(
                'RegisterPlugins(flutter_controller_->engine());')
            (runner / "main.cpp").write_text('L"cloud"')
            (app / "analysis_options.yaml").write_text("include: package:flutter_lints/flutter.yaml")
            configure(app, ROOT / "ui")
            self.assertFalse((app / "analysis_options.yaml").exists())
            self.assertEqual((app / "pubspec.lock").read_bytes(),
                             (ROOT / "ui/pubspec.lock").read_bytes())
            self.assertTrue((runner / "taiga_codec.h").is_file())
            self.assertTrue((runner / "taiga_video.h").is_file())
            self.assertTrue((runner / "taiga_audio.h").is_file())
            self.assertTrue((runner / "taiga_sound.h").is_file())
            self.assertTrue((runner / "taiga_health.h").is_file())
            self.assertTrue((runner / "taiga_document.h").is_file())
            self.assertTrue((runner / "taiga_player.h").is_file())
            self.assertIn("winmm", (runner / "CMakeLists.txt").read_text())
            self.assertIn("TAIGA_FFMPEG_ROOT", (runner / "CMakeLists.txt").read_text())
            self.assertIn("swresample-5.dll", (runner / "CMakeLists.txt").read_text())
            self.assertIn("RegisterTaigaCapture", (runner / "flutter_window.cpp").read_text())
            self.assertIn('proguardFiles("taiga-jni.pro")', gradle.read_text())
            rules = (android / "taiga-jni.pro").read_text()
            bridge = (ROOT / "engine/src/bridge.rs").read_text()
            self.assertIn("boolean consume(byte[]);", rules)
            self.assertIn('"([B)Z"', bridge)
            for file in package.glob("*.kt"):
                owner = None
                for line in file.read_text().splitlines():
                    if match := re.match(r"class (\w+)", line):
                        owner = match[1]
                    if match := re.search(r"external fun (\w+)", line):
                        self.assertIn(f"-keep class tr.taigalabs.cloud.{owner} ", rules)
                        self.assertIn(f"Java_tr_taigalabs_cloud_{owner}_{match[1]}(", bridge)
            manifest = ET.parse(android / "src/main/AndroidManifest.xml")
            ns = "{http://schemas.android.com/apk/res/android}"
            services = {e.get(ns + "name"): e for e in manifest.iter("service")}
            share = services["tr.taigalabs.cloud.ProjectionService"]
            self.assertEqual(share.get(ns + "exported"), "false")
            self.assertEqual(share.get(ns + "foregroundServiceType"), "mediaProjection")
            self.assertNotIn("android.permission.QUERY_ALL_PACKAGES",
                             {e.get(ns + "name") for e in manifest.iter("uses-permission")})


if __name__ == "__main__":
    unittest.main()
