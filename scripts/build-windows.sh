#!/usr/bin/env bash
# Cross-compile the WebView2 desktop preview on macOS.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p target/packages dist
archive=target/packages/aether-windows-x86_64.zip
if [[ ! -f $archive ]]; then
  curl -fL --retry 3 https://github.com/CluvexStudio/Aether/releases/download/v2.5.0/aether-windows-x86_64.zip -o "$archive"
fi
echo "5e1200abf0c4ad0ed26677d4af8622b08aa4adb8005abd9bd28ed1e03102ed0e  $archive" | shasum -a 256 -c -
(cd apps/desktop && npm run build:css && llvm-rc /fo ../../target/mark.res icon.rc)
cargo xwin rustc --release --locked --target x86_64-pc-windows-msvc -p aether-vpn-desktop --bin weepeen -- -C "link-arg=$PWD/target/mark.res"
out=$(mktemp -d target/windows.XXXXXX)
unzip -q "$archive" aether.exe 'pt/*' 'LICENSES/*' -d "$out"
cp target/x86_64-pc-windows-msvc/release/weepeen.exe "$out/WeePeeN.exe"
cp LICENSE "$out/LICENSES/WeePeeN.txt"
(cd "$out" && zip -qr ../../dist/WeePeeN-0.5.0-windows-x64-proxy.zip WeePeeN.exe aether.exe pt LICENSES)
