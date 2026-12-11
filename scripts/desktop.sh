#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
mkdir -p build/desktop
javac --release 17 -encoding UTF-8 -Xlint:all -Werror -d "$out" {core,desktop}/src/tr/taigalabs/cloud/*.java
jar --create --file build/desktop/TaigaSystemCloud.jar --main-class tr.taigalabs.cloud.DesktopApp -C "$out" .
java -Djava.awt.headless=true -jar build/desktop/TaigaSystemCloud.jar --smoke
