#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
javac --release 17 -encoding UTF-8 -Xlint:all -Werror -d "$out" {core,tests}/src/tr/taigalabs/cloud/*.java
java -cp "$out" tr.taigalabs.cloud.CoreTest
