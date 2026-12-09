#!/usr/bin/env bash
# apk.sh - compila o Univo Injecao (100% Rust) e monta o APK sem Gradle: aapt2 (so o manifesto) + a biblioteca
# libunivo_injecao.so (aarch64) + zipalign + apksigner. Chave propria em ~/.local/share/univo-injecao/ (fora do git).
#   ferramentas/apk.sh            compila e assina -> target/Univo-Injecao.apk
#   ferramentas/apk.sh instalar   ... e instala no A12 (adb install -r; desfazer: adb uninstall br.univo.injecao)
set -euo pipefail
R="$(cd "$(dirname "$0")/.." && pwd)"
SDK="$HOME/Projetos/ferramentas/android-sdk-linux"; BT="$SDK/build-tools/36.0.0"
NDK="$SDK/ndk/27.2.12479018/toolchains/llvm/prebuilt/linux-x86_64/bin"
JAR="$HOME/.local/share/android-sdk/platforms/android-31/android.jar"
export PATH="/home/linuxbrew/.linuxbrew/opt/rustup/bin:$PATH"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$NDK/aarch64-linux-android31-clang"
export CC_aarch64_linux_android="$NDK/aarch64-linux-android31-clang" AR_aarch64_linux_android="$NDK/llvm-ar"
(cd "$R" && cargo build --release --target aarch64-linux-android -p univo-injecao)
T="$(mktemp -d)"; trap 'find "$T" -delete' EXIT
mkdir -p "$T/lib/arm64-v8a"
cp "$R/target/aarch64-linux-android/release/libunivo_injecao.so" "$T/lib/arm64-v8a/"
"$BT/aapt2" link -o "$T/base.apk" -I "$JAR" --manifest "$R/android/AndroidManifest.xml"
(cd "$T" && zip -q -0 base.apk lib/arm64-v8a/libunivo_injecao.so)   # .so sem compressao: o Android mapeia direto
"$BT/zipalign" -p -f 4 "$T/base.apk" "$T/alinhado.apk"
K="$HOME/.local/share/univo-injecao"; mkdir -p "$K"
[ -f "$K/chave.jks" ] || keytool -genkeypair -keystore "$K/chave.jks" -storepass univo-injecao -keypass univo-injecao \
  -alias univo -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Univo Injecao" >/dev/null
"$BT/apksigner" sign --ks "$K/chave.jks" --ks-pass pass:univo-injecao --out "$R/target/Univo-Injecao.apk" "$T/alinhado.apk"
"$BT/apksigner" verify "$R/target/Univo-Injecao.apk"
echo "APK: $R/target/Univo-Injecao.apk ($(du -k "$R/target/Univo-Injecao.apk" | cut -f1) KB)"
[ "${1:-}" = instalar ] && adb install -r "$R/target/Univo-Injecao.apk"
exit 0
