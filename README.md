# Little-Dove

A small, quiet browser. Mobile first.

The name and the design language are carried over from the original
Little-Dove website - see [DESIGN.md](DESIGN.md) for the concept.

## Status

First version in progress: the mobile client.

## Stack

- **Rust** throughout.
- **Slint** for the browser chrome (Rust-native UI, built for mobile).
- The platform **WebView** renders pages: Android System WebView on the
  phone.
- **Google** is the search engine behind the address bar.

## Layout

```
crates/
  ld-core/    the brain: address parsing, search, tabs
  ld-ui/      the mobile client: Slint chrome + platform webview bridge
.github/
  workflows/android.yml   builds, signs and publishes the beta APK
```

## Building

### Desktop (development)

```sh
cargo run -p ld-ui
```

There is no web engine on desktop yet, so pages are only logged. The
phone is the real target.

### Android APK

What you need once, on a build machine (or in CI, where it is already
set up):

- Android SDK + NDK (the NDK is the Android C/C++/Rust linker toolchain)
- a JDK
- `rustup target add aarch64-linux-android`
- `cargo install cargo-apk`

Then:

```sh
export ANDROID_HOME=...       # SDK
export ANDROID_NDK_HOME=...   # NDK
cargo apk build -p ld-ui --release --features android --no-default-features
```

The APK lands under `target/release/apk/`.

## Signing and the beta release

APKs must be signed to install. The CI workflow signs with a keystore
kept in GitHub secrets and attaches the result to a beta release.

Make a keystore (once, and keep it safe - losing it means you can never
update the app under the same identity):

```sh
keytool -genkeypair -keystore release.keystore -alias little-dove \
  -keyalg RSA -keysize 2048 -validity 10000
base64 -w0 release.keystore   # paste into the ANDROID_KEYSTORE_BASE64 secret
```

Secrets used by `.github/workflows/android.yml`:

| Secret                    | What it is                     |
| ------------------------- | ------------------------------ |
| `ANDROID_KEYSTORE_BASE64`  | the keystore file, base64      |
| `ANDROID_KEYSTORE_PASSWORD`| keystore password              |
| `ANDROID_KEY_ALIAS`        | key alias (`little-dove`)      |
| `ANDROID_KEY_PASSWORD`     | key password                   |

To cut a beta: push a tag like `v0.1.0-beta.1`. The workflow builds the
APK, signs it, zips the source and publishes the release.

To install on the phone, download `little-dove-beta.apk` from the
release and open it (allow installs from that source once).

## Roadmap

- [x] Core: address parsing, Google search, tab model
- [x] Mobile UI shell: address line, tab strip, menu, incognito
- [ ] Real page rendering bridge on Android
- [ ] History and bookmarks (SQLite)
- [ ] Settings (search engine, home page)
- [ ] Signed APK beta
