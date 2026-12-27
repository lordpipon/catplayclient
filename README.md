# Catplay Client

Catplay for Windows, Linux, and Android. The apps open the live [Catplay.org](https://catplay.org) interface. Desktop uses Tauri and Android uses the system WebView.

## Downloads

Open the latest successful [Build installers run](https://github.com/lordpipon/catplayclient/actions/workflows/installers.yml) and download the artifact for your platform.

| Platform | Package | How to run |
| --- | --- | --- |
| Windows x64 | NSIS `*-setup.exe` | Extract the download and run the installer. Microsoft WebView2 is required. |
| Linux x86-64 | `.AppImage` | Extract it, run `chmod +x Catplay*.AppImage`, then open it. Ubuntu 22.04 is the build baseline. |
| Android 8.0+ | `Catplay-Android.apk` | Extract and install. The APK uses Android debug signing for sideloading. |

Use email sign-in for an in-app session. External HTTPS links, including Google sign-in, open in the system browser.

## Build locally

With Node.js, stable Rust, and the [Tauri platform prerequisites](https://v2.tauri.app/start/prerequisites/) installed:

```sh
cd src-tauri
npx --yes @tauri-apps/cli@2 build --bundles nsis -- --locked
# On Linux, use --bundles appimage instead.
```

With JDK 17, Gradle 8.9, and Android SDK platform 35 and build tools 34.0.0 installed:

```sh
cd android
gradle assembleDebug
```

Catplay artwork comes from the [Catplay repository](https://github.com/lordpipon/catplay) and retains its [CC BY-NC 4.0 license](src-tauri/LICENSE-CATPLAY). The client source is MIT licensed.
