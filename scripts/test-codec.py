"""Linux-only in-memory FFmpeg/Iroh integration test. No SDK or binary downloads."""
import ctypes
import os
from pathlib import Path
import shlex
import subprocess
import tempfile

root = Path(__file__).resolve().parents[1]
flags = os.getenv('TAIGA_TEST_AV_FLAGS') or subprocess.check_output(
    ['pkg-config', '--cflags', '--libs', 'libavcodec', 'libavutil', 'libswscale'], text=True)
with tempfile.TemporaryDirectory() as tmp:
    lib = Path(tmp) / 'test.so'
    subprocess.run(['g++', '-Wall', '-Wextra', '-Werror', '-std=c++17', '-fPIC', '-shared',
                    str(root/'scripts/test-codec.cpp'), '-o', str(lib), *shlex.split(flags)], check=True)
    api = ctypes.CDLL(str(lib))
    for idx, name in enumerate(('avc', 'hevc')):
        if api.resize_sample(idx) != 9:
            raise ValueError("Resolution change failed")
        print(name, "9/9 decoded across 320 → 480 → 320")
        if api.encode_sample(idx, os.fsencode(Path(tmp)/name)) != 9:
            raise ValueError('Encoder produced an unexpected access unit count')
    subprocess.run(['cargo', 'test', '--offline', '--locked', '--features', 'app', '--lib',
                    'codec_over_iroh', '--', '--ignored'], cwd=root/'engine', check=True,
                   env=dict(os.environ, TAIGA_TEST_VIDEO=tmp))
    for name in ('avc', 'hevc'):
        received = Path(tmp)/(name+'.received')
        if received.read_bytes() != (Path(tmp)/name).read_bytes():
            raise ValueError('Wire mismatch')
        if api.decode_sample(os.fsencode(received)) != 8:
            raise ValueError('Decoded pixels or frame count do not match')
        print(name, '8/8 frames, byte-identical Iroh stream')
