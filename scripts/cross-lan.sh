#!/usr/bin/env bash
# Linux x64 host, Rust target installed through rustup.
set -euo pipefail
cd "$(dirname "$0")/../engine"
case "${1:-}" in
  android)
    export PATH="${ANDROID_NDK_ROOT:?}/toolchains/llvm/prebuilt/linux-x86_64/bin:$PATH"
    export CC_aarch64_linux_android=aarch64-linux-android26-clang
    export AR_aarch64_linux_android=llvm-ar
    export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=aarch64-linux-android26-clang
    cargo build --locked --target aarch64-linux-android
    ;;
  windows)
    export PATH="${LLVM_MINGW_ROOT:?}/bin:$PATH"
    export CC_x86_64_pc_windows_gnullvm=x86_64-w64-mingw32-clang
    export AR_x86_64_pc_windows_gnullvm=llvm-ar
    export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=x86_64-w64-mingw32-clang
    # Avoid auto-exporting dependencies' internal symbols from MinGW cdylibs.
    export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_RUSTFLAGS="-C link-arg=-Wl,--exclude-all-symbols"
    mkdir -p target/unwind
    cp "$LLVM_MINGW_ROOT/x86_64-w64-mingw32/lib/libunwind.a" target/unwind/
    cargo rustc --locked --target x86_64-pc-windows-gnullvm --bin taiga-lan -- -L "native=$PWD/target/unwind"
    llvm-objdump -p target/x86_64-pc-windows-gnullvm/debug/taiga-lan.exe >target/imports.txt
    if grep -i 'DLL Name: libunwind.dll' target/imports.txt; then exit 1; fi
    ;;
  *) echo "Usage: $0 android|windows" >&2; exit 2 ;;
esac
