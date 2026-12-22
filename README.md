<p align="center"><img src="apps/desktop/assets/mark.png" width="92" alt="WeePeeN"></p>
<h1 align="center">WeePeeN</h1>
<p align="center">Aether for your desktop · رابط دسکتاپ اِتِر</p>
<p align="center">
  <a href="#english">English</a> · <a href="#fa">فارسی</a> · <a href="https://github.com/rezasmind/WeePeeN/releases/tag/v0.5.0">Downloads / دریافت برنامه</a>
</p>

<p align="center">
  <img src="docs/home.png" width="42%" alt="Globe with Finland selected / انتخاب فنلاند روی کرهٔ زمین">
  &nbsp;&nbsp;
  <img src="docs/locations.png" width="42%" alt="Search locations and connect / جست‌وجو و انتخاب کشور">
</p>

<a id="english"></a>
## English

Choose a location on the globe, compare connection profiles in **Speed**, and decide which apps use [Aether](https://github.com/CluvexStudio/Aether). The globe shows your selection. Check the exit IP after connecting: a requested country may be unavailable.

| [Download v0.5.0](https://github.com/rezasmind/WeePeeN/releases/tag/v0.5.0) | Network coverage |
| --- | --- |
| [macOS · Apple silicon](https://github.com/rezasmind/WeePeeN/releases/download/v0.5.0/WeePeeN-0.5.0-macos-arm64.zip) | System TUN via sing-box or a local SOCKS5 proxy |
| [Windows · x64 preview](https://github.com/rezasmind/WeePeeN/releases/download/v0.5.0/WeePeeN-0.5.0-windows-x64-proxy.zip) | SOCKS5 only. Apps must opt in. Cross-compiled, awaiting Windows runtime testing. |

**Mac:** Unzip, move WeePeeN to Applications and open it. For system routing, enable **Protect All Mac Apps** in Settings and approve the helper installation. Press the power button. If DNS or routes remain changed after disconnecting, choose **Settings → Restore Network**. The build is ad-hoc signed and has no Apple notarization.

**Windows:** Extract the entire ZIP and run `WeePeeN.exe` with Microsoft Edge WebView2 Runtime installed. Connect, then enter the displayed SOCKS5 host and port in your browser’s proxy settings. Enable proxy DNS if supported. Remove the proxy setting when you disconnect. The build is unsigned.

**Routing:** Open **Iran Direct** or **Routing**. DIRECT sends traffic outside the tunnel, PROXY uses Aether, and BLOCK denies matching destinations. Use a domain, IP or CIDR per rule. Review bypass rules before connecting.

<a id="fa"></a>
<div dir="rtl" lang="fa">

<h2>راهنمای فارسی</h2>

<p>روی کرهٔ زمین بزنید و کشور دلخواهتان را انتخاب کنید. در بخش <b>Speed</b> می‌توانید سرعت اتصال‌ها را مقایسه کنید. نشانگر روی نقشه کشور انتخابی شما را نشان می‌دهد. ممکن است اتصال از آن کشور ممکن نباشد، پس بعد از اتصال، نشانی آی‌پی خروجی را بررسی کنید.</p>

<h3><a href="https://github.com/rezasmind/WeePeeN/releases/download/v0.5.0/WeePeeN-0.5.0-macos-arm64.zip">دریافت نسخهٔ مک با تراشهٔ اپل</a></h3>

<p>فایل فشرده را باز کنید و برنامه را به پوشهٔ Applications ببرید. برای عبور ترافیک برنامه‌های مک از تونل، گزینهٔ <b>Protect All Mac Apps</b> را در تنظیمات روشن کنید و اجازهٔ نصب سرویس کمکی را بدهید. سپس دکمهٔ اتصال را بزنید. اگر بعد از قطع اتصال، اینترنت به حالت قبل برنگشت، در تنظیمات <b>Restore Network</b> را انتخاب کنید. این نسخه امضای محلی دارد و اپل آن را تأیید نکرده است.</p>

<h3><a href="https://github.com/rezasmind/WeePeeN/releases/download/v0.5.0/WeePeeN-0.5.0-windows-x64-proxy.zip">دریافت نسخهٔ آزمایشی ویندوز ۶۴ بیتی</a></h3>

<p>همهٔ فایل‌ها را از حالت فشرده خارج کنید. برای اجرای <bdi>WeePeeN.exe</bdi> به <bdi>Microsoft Edge WebView2 Runtime</bdi> نیاز دارید. پس از اتصال، نشانی و درگاه نمایش‌داده‌شده را در تنظیمات پروکسی مرورگر وارد کنید و در صورت امکان، درخواست‌های DNS را هم از پروکسی بفرستید. پس از قطع اتصال، پروکسی مرورگر را غیرفعال کنید.</p>

<p><b>نسخهٔ ویندوز فقط پروکسی SOCKS5 دارد.</b> ترافیک سایر برنامه‌ها از مسیر عادی می‌گذرد. این نسخه امضای دیجیتال ندارد و هنوز روی ویندوز آزمایش نشده است.</p>

<h3>مسیریابی</h3>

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

The UI uses Dioxus and [Rust/UI](https://rust-ui.com/). Coastlines come from [Natural Earth](https://www.naturalearthdata.com/) (public domain). The release packages bundle [Aether v2.5.0](https://github.com/CluvexStudio/Aether/tree/v2.5.0) and its transports. macOS also includes [sing-box v1.14.10](https://github.com/SagerNet/sing-box/tree/v1.14.10). See the included license notices.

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
