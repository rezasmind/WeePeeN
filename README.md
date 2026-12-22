<p align="center"><img src="apps/desktop/assets/mark.png" width="92" alt="WeePeeN"></p>
<h1 align="center">WeePeeN</h1>
<p align="center">Aether for your desktop · رابط دسکتاپ اِتِر</p>
<p align="center">
  <a href="#english">English</a> · <a href="#fa">فارسی</a> · <a href="https://github.com/rezasmind/WeePeeN/releases/tag/v0.6.0">Downloads / دریافت برنامه</a>
</p>

<p align="center">
  <img src="docs/home.png" width="31%" alt="Globe with Finland selected / انتخاب فنلاند روی کرهٔ زمین">
  &nbsp;&nbsp;
  <img src="docs/locations.png" width="31%" alt="Search locations and connect / جست‌وجو و انتخاب کشور">
  &nbsp;&nbsp;
  <img src="docs/android.png" width="26%" alt="Android VPN connected / اتصال در اندروید">
</p>

<a id="english"></a>
## English

Choose a location on the globe, compare connection profiles in **Speed**, and decide which apps use [Aether](https://github.com/CluvexStudio/Aether). The globe shows your selection. Check the exit IP after connecting: a requested country may be unavailable.

| [Download desktop and mobile](https://github.com/rezasmind/WeePeeN/releases/tag/v0.6.0) | Network coverage |
| --- | --- |
| [macOS · Apple silicon](https://github.com/rezasmind/WeePeeN/releases/download/v0.5.0/WeePeeN-0.5.0-macos-arm64.zip) | System TUN via sing-box or a local SOCKS5 proxy |
| [Windows · x64 preview](https://github.com/rezasmind/WeePeeN/releases/download/v0.6.0/WeePeeN-0.6.0-windows-x64.zip) | System TUN via sing-box or SOCKS5. Windows runtime testing pending. |
| [Android · ARM64](https://github.com/rezasmind/WeePeeN/releases/download/v0.6.0/WeePeeN-0.6.0-android-arm64.apk) | Android 10+ · system VPN using Android VpnService. Tested on an Android 15 emulator. |

**Mac:** Unzip, move WeePeeN to Applications and open it. For system routing, enable **Protect All Mac Apps** in Settings and approve the helper installation. Press the power button. If DNS or routes remain changed after disconnecting, choose **Settings → Restore Network**. The build is ad-hoc signed and has no Apple notarization.

**Windows:** Extract the entire ZIP into its own folder. Run `WeePeeN.exe` with Microsoft Edge WebView2 Runtime installed. Keep **Windows system VPN** on, connect and approve the Windows administrator prompt. Check the VPN status before browsing. Disabling this option leaves only the local SOCKS5 proxy. This preview is unsigned. Live traffic counters are unavailable on Windows.

**Android:** Install the signed APK, choose **Smart fastest**, tap the power button and review Android’s VPN consent dialog. Tap again to disconnect. This is a direct download outside Google Play. Keep Play Protect enabled. Check the release checksums and verify the signing certificate before installing. The Android app routes IPv4, blocks IPv6, and excludes its own engine to prevent loops. Desktop routing rules are not available on mobile. Two upstream transports use 4 KB alignment, so compatibility with 16 KB devices is unverified.

APK signer SHA-256: `417a75b58eefbbd0ca8fbcecf626fd45a2d249e3faac2f7d68532903070768d2`.

**Routing:** Open **Iran Direct** or **Routing**. DIRECT sends traffic outside the tunnel, PROXY uses Aether, and BLOCK denies matching destinations. Use a domain, IP or CIDR per rule. Review bypass rules before connecting.

<a id="fa"></a>
<div dir="rtl" lang="fa">

<h2>راهنمای فارسی</h2>

<p>روی کرهٔ زمین بزنید و کشور دلخواهتان را انتخاب کنید. در بخش <b>Speed</b> می‌توانید سرعت اتصال‌ها را مقایسه کنید. نشانگر روی نقشه کشور انتخابی شما را نشان می‌دهد. ممکن است اتصال از آن کشور ممکن نباشد، پس بعد از اتصال، نشانی آی‌پی خروجی را بررسی کنید.</p>

<h3><a href="https://github.com/rezasmind/WeePeeN/releases/download/v0.5.0/WeePeeN-0.5.0-macos-arm64.zip">دریافت نسخهٔ مک با تراشهٔ اپل</a></h3>

<p>فایل فشرده را باز کنید و برنامه را به پوشهٔ Applications ببرید. برای عبور ترافیک برنامه‌های مک از تونل، گزینهٔ <b>Protect All Mac Apps</b> را در تنظیمات روشن کنید و اجازهٔ نصب سرویس کمکی را بدهید. سپس دکمهٔ اتصال را بزنید. اگر بعد از قطع اتصال، اینترنت به حالت قبل برنگشت، در تنظیمات <b>Restore Network</b> را انتخاب کنید. این نسخه امضای محلی دارد و اپل آن را تأیید نکرده است.</p>

<h3><a href="https://github.com/rezasmind/WeePeeN/releases/download/v0.6.0/WeePeeN-0.6.0-windows-x64.zip">دریافت نسخهٔ آزمایشی ویندوز ۶۴ بیتی</a></h3>

<p>فایل فشرده را کامل استخراج کنید. برای اجرای <bdi>WeePeeN.exe</bdi> به <bdi>Microsoft Edge WebView2 Runtime</bdi> نیاز دارید. گزینهٔ <bdi>Windows system VPN</bdi> را روشن نگه دارید و هنگام اتصال، درخواست دسترسی مدیر سیستم را بررسی کنید. اگر این گزینه خاموش باشد، فقط پروکسی محلی فعال می‌شود. نسخهٔ ویندوز امضای دیجیتال ندارد و هنوز روی ویندوز آزمایش نشده است.</p>

<h3><a href="https://github.com/rezasmind/WeePeeN/releases/download/v0.6.0/WeePeeN-0.6.0-android-arm64.apk">دریافت نسخهٔ اندروید ۱۰ به بالا برای ARM64</a></h3>

<p>پس از نصب فایل امضاشده، گزینهٔ <bdi>Smart fastest</bdi> را انتخاب کنید و دکمهٔ اتصال را بزنید. درخواست دسترسی وی‌پی‌ان اندروید را بررسی کنید. برای قطع اتصال، همان دکمه را دوباره بزنید. این نسخه خارج از گوگل‌پلی منتشر شده است. محافظ گوگل‌پلی را روشن نگه دارید. اتصال و قطع اتصال در شبیه‌ساز اندروید ۱۵ آزمایش شده است. در این نسخه ترافیک IPv4 از تونل عبور می‌کند و IPv6 مسدود است. قوانین مسیریابی دسکتاپ در نسخهٔ موبایل در دسترس نیستند.</p>

<h3>مسیریابی دسکتاپ</h3>

<p>برای اتصال مستقیم به سایت‌های ایرانی، گزینهٔ <b>Iran Direct</b> را بررسی کنید. در بخش <b>Routing</b> برای هر دامنه، نشانی آی‌پی یا بازهٔ شبکه یک قانون بنویسید. با <b>DIRECT</b> ترافیک خارج از تونل می‌گذرد، با <b>PROXY</b> از تونل عبور می‌کند و با <b>BLOCK</b> اتصال مسدود می‌شود.</p>

</div>

## Build · ساخت برنامه

On Apple silicon with Rust, Node.js and Xcode command line tools:

```sh
npm ci --prefix apps/desktop
npm run build:css --prefix apps/desktop
cargo test --workspace
./scripts/build-mac-app.sh
```

For the Windows preview, install cargo-xwin, the `x86_64-pc-windows-msvc` Rust target and LLVM (including `llvm-rc` on PATH), then run `bash scripts/build-windows.sh`. Both scripts verify upstream downloads with SHA-256. Release checksums are in `SHA256SUMS.txt`.

For Android, set `JAVA_HOME` to JDK 17 and `ANDROID_HOME` to an SDK with platform 35 and build tools 35.0.0. Run `bash scripts/build-android.sh`. The first run creates a private signing directory at `~/.local/share/weepeen/android-signing`. Keep it out of Git and back it up securely for updates. Android uses [hev-socks5-tunnel 2.21.0](https://github.com/heiher/hev-socks5-tunnel/tree/2.21.0).

The desktop UI uses Dioxus and [Rust/UI](https://rust-ui.com/). Coastlines come from [Natural Earth](https://www.naturalearthdata.com/) (public domain). The release packages bundle [Aether v2.5.0](https://github.com/CluvexStudio/Aether/tree/v2.5.0) and its transports. macOS and Windows include [sing-box v1.14.10](https://github.com/SagerNet/sing-box/tree/v1.14.10). See the included license notices.

## CLI Quick Commands (macOS)

From the project directory, after building:

```sh
export PATH="$PWD/target/release:$PATH"
```

```sh
aether-vpn-cli profiles
aether-vpn-cli preview --profile w1
aether-vpn-cli identities
aether-vpn-cli scan --max-candidates 60 --probe both
aether-vpn-cli speedtest --proxy socks5h://127.0.0.1:1819 --download-mb 10 --upload-mb 2
aether-vpn-cli race --download-mb 5 --upload-mb 1
aether-vpn-cli restore-network
```

## License

AGPL-3.0-only (matching upstream Aether).
