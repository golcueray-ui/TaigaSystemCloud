#!/usr/bin/env bash
# Linux x64 development tools only. Android SDK terms apply.
set -euo pipefail
cd "$(dirname "$0")/.."
base="$PWD/build/toolchain"
if [[ -e "$base" ]]; then echo "$base already exists; check BUILD.md"; exit 1; fi
mkdir -p build
scratch=$(mktemp -d "$PWD/build/bootstrap.XXXXXXXX")
trap 'rm -rf "$scratch"' EXIT
cd "$scratch"
fetch() {
  curl --proto '=https' --proto-redir '=https' --fail --location --silent --show-error "$1" -o "$2"
  echo "$3  $2" | sha256sum --check -
}
fetch https://github.com/adoptium/temurin17-binaries/releases/download/jdk-17.0.21.1%2B2/OpenJDK17U-jdk_x64_linux_hotspot_17.0.21.1_2.tar.gz \
    jdk.tar.gz 0b0ac5eab6db6abaec68c9913bcddb31321e5da411c45073d520d9c125e6f7b4
fetch https://dl.google.com/android/repository/platform-35_r02.zip \
    platform.zip 0988cacad01b38a18a47bac14a0695f246bc76c1b06c0eeb8eb0dc825ab0c8e0
fetch https://dl.google.com/android/repository/build-tools_r35.0.1_linux.zip \
    tools.zip 5993499f3229a021b89f87088c57242aeefaa62316bf3d69da7de40bfd5350f1
mkdir -p tools/jdk tools/sdk
tar xf jdk.tar.gz --strip-components=1 -C tools/jdk
unzip -q platform.zip -d tools/sdk/platforms
unzip -q tools.zip -d tools/sdk/build-tools
mv tools/sdk/build-tools/{android-15,35.0.1}
mv -T tools "$base"
