#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
sdk=${ANDROID_HOME:-/opt/homebrew/share/android-commandlinetools}
tools="$sdk/build-tools/35.0.0"
platform="$sdk/platforms/android-35/android.jar"
export JAVA_HOME=${JAVA_HOME:-/opt/homebrew/opt/openjdk@17/libexec/openjdk.jdk/Contents/Home}
export PATH="$JAVA_HOME/bin:$tools:$PATH"
mkdir -p target/packages dist
out=$(mktemp -d "$PWD/target/android.XXXXXX")
pkg="$PWD/target/packages"
fetch() {
  if [[ ! -f "$pkg/$1" ]]; then curl -fL --retry 3 "$2" -o "$pkg/$1"; fi
  echo "$3  $pkg/$1" | shasum -a 256 -c -
}
fetch aether-android-arm64.tar.gz https://github.com/CluvexStudio/Aether/releases/download/v2.5.0/aether-android-arm64.tar.gz 24e5ada7cab528da4c876c6686c3b67f3500a70e4a146139f18a620800c12c5f
fetch hev-socks5-tunnel.aar https://github.com/heiher/hev-socks5-tunnel/releases/download/2.21.0/hev-socks5-tunnel.aar 1bbdf035cf1185bcff63a3c8396b4949cff8cf385023d3f4d16dff786902ad34
lib="$out/lib/arm64-v8a"
mkdir -p "$lib" "$out/res/drawable-nodpi" "$out/classes" "$out/gen" "$out/assets"
for pair in aether:aether pt/psiphon-tunnel-core:psiphon pt/lyrebird:lyrebird; do
  tar -xOf "$pkg/aether-android-arm64.tar.gz" "${pair%:*}" > "$lib/lib${pair#*:}.so"
done
tar -xzf "$pkg/aether-android-arm64.tar.gz" -C "$out/assets" LICENSES
cp LICENSE "$out/assets/LICENSES/WeePeeN.txt"
if [[ ! -f "$pkg/hev-LICENSE.txt" ]]; then
  curl -fsSL https://raw.githubusercontent.com/heiher/hev-socks5-tunnel/2.21.0/LICENSE -o "$pkg/hev-LICENSE.txt"
fi
cp "$pkg/hev-LICENSE.txt" "$out/assets/LICENSES/"
unzip -p "$pkg/hev-socks5-tunnel.aar" jni/arm64-v8a/libhev-socks5-tunnel.so > "$lib/libhev-socks5-tunnel.so"
unzip -p "$pkg/hev-socks5-tunnel.aar" classes.jar > "$out/hev.jar"
cp apps/desktop/assets/mark.png "$out/res/drawable-nodpi/"
cp apps/android/globe.png "$out/res/drawable-nodpi/"
aapt2 compile --dir "$out/res" -o "$out/res.zip"
aapt2 link -I "$platform" --manifest apps/android/AndroidManifest.xml --java "$out/gen" -A "$out/assets" -o "$out/app.apk" "$out/res.zip"
javac --release 11 -classpath "$platform:$out/hev.jar" -d "$out/classes" "$out/gen/com/weepeen/app/R.java" apps/android/*.java
d8 --release --min-api 29 --lib "$platform" --output "$out" "$out/hev.jar" "$out/classes/com/weepeen/app/"*.class
(cd "$out" && zip -q app.apk classes.dex lib/arm64-v8a/*.so)
zipalign -P 16 4 "$out/app.apk" "$out/aligned.apk"
sign=${WEEPEEN_SIGN_DIR:-"$HOME/.local/share/weepeen/android-signing"}
(
  umask 077
  mkdir -p "$sign"
  if [[ ! -e "$sign/release.p12" && ! -e "$sign/password" ]]; then
    openssl rand -hex 32 > "$sign/password"
    keytool -genkeypair -alias weepeen -keyalg RSA -keysize 3072 -validity 10000 -dname "CN=WeePeeN" -keystore "$sign/release.p12" -storepass:file "$sign/password" -storetype PKCS12
  fi
)
apk=dist/WeePeeN-0.6.0-android-arm64.apk
apksigner sign --ks "$sign/release.p12" --ks-pass "file:$sign/password" --out "$apk" "$out/aligned.apk"
apksigner verify --verbose --print-certs "$apk"
