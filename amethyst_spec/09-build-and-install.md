# 09 — Build and install

Toolchain: Blood 0.0.22 (`~/.blood/toolchains/v0.0.22/blood`), Clang 19+.

```sh
cd <repo>
blood pkg fetch
BLOOD_CC="$PWD/tools/bloodcc" blood check
BLOOD_CC="$PWD/tools/bloodcc" blood test
BLOOD_CC="$PWD/tools/bloodcc" blood build -o amethyst
```

Linux needs Wayland/X11/XCB dev packages plus wgpu-native v29 in `/usr/local`
or via a `BLOOD_CC` wrapper that adds `-I<prefix>/include -L<prefix>/lib`.
Android: `android_app/build_apk.sh` (NDK 27, build-tools 35).
Windows/macOS/Android/Linux artifacts are produced by `.github/workflows/ci.yml`.
Install paths: GitHub release assets (tar.gz, zip, Inno setup.exe, MSI, APK).
