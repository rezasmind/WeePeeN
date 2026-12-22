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
sing=target/packages/sing-box-1.14.10-windows-amd64.zip
if [[ ! -f $sing ]]; then
  curl -fL --retry 3 https://github.com/SagerNet/sing-box/releases/download/v1.14.10/sing-box-1.14.10-windows-amd64.zip -o "$sing"
fi
echo "d7511909646e200c4e37ca518755d9c111d890eb41db7314e88c92c5f8005a77  $sing" | shasum -a 256 -c -
out=$(mktemp -d target/windows.XXXXXX)
unzip -q "$archive" aether.exe 'pt/*' 'LICENSES/*' -d "$out"
cp target/x86_64-pc-windows-msvc/release/weepeen.exe "$out/WeePeeN.exe"
unzip -jq "$sing" '*/sing-box.exe' '*/libcronet.dll' -d "$out"
unzip -p "$sing" '*/LICENSE' > "$out/LICENSES/sing-box.txt"
cp LICENSE "$out/LICENSES/WeePeeN.txt"
(cd "$out" && zip -qr ../../dist/WeePeeN-0.6.0-windows-x64.zip WeePeeN.exe aether.exe sing-box.exe libcronet.dll pt LICENSES)
