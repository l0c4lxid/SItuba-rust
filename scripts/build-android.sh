#!/usr/bin/env bash
set -euo pipefail

TARGET="${1:-aarch64-linux-android}"
case "$TARGET" in
  aarch64-linux-android) ABI="arm64-v8a" ;;
  x86_64-linux-android)  ABI="x86_64" ;;
  *)
    echo "Target tidak didukung: $TARGET (gunakan aarch64-linux-android atau x86_64-linux-android)" >&2
    exit 1
    ;;
esac

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
APP_DIR="$REPO_ROOT/app"
ANDROID_RES="$APP_DIR/android-res"
DX_ANDROID_DIR="$REPO_ROOT/target/dx/situba/release/android/app"
DX_APP_DIR="$DX_ANDROID_DIR/app"
DX_APP_RES="$DX_APP_DIR/src/main/res"
DX_JNI_LIBS="$DX_APP_DIR/src/main/jniLibs"
DX_MANIFEST="$DX_APP_DIR/src/main/AndroidManifest.xml"
DX_GRADLE="$DX_APP_DIR/build.gradle.kts"

read_workspace_version() {
  python3 - "$REPO_ROOT/Cargo.toml" <<'PY'
import re, sys
with open(sys.argv[1], "r", encoding="utf-8") as f:
    text = f.read()
m = re.search(r'(?ms)\[workspace\.package\].*?^\s*version\s*=\s*"([^"]+)"', text)
if not m:
    raise SystemExit("Tidak dapat membaca [workspace.package].version dari Cargo.toml")
print(m.group(1).strip())
PY
}

compute_version_code() {
  python3 - "$1" <<'PY'
import re, sys
clean = sys.argv[1].strip().lstrip("vV")
m = re.match(r'^(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?(?:\+.*)?$', clean)
if not m:
    raise SystemExit(f"Format SemVer tidak valid: {sys.argv[1]}")
major, minor, patch = int(m.group(1)), int(m.group(2)), int(m.group(3))
pre = m.group(4)
offset = 99
if pre:
    offset = 1
    for part in reversed(pre.split(".")):
        if part.isdigit():
            offset = max(1, min(98, int(part)))
            break
print(major * 1_000_000 + minor * 10_000 + patch * 100 + offset)
PY
}

VERSION_NAME="${ANDROID_VERSION_NAME:-$(read_workspace_version)}"
VERSION_NAME="${VERSION_NAME#v}"
VERSION_NAME="${VERSION_NAME#V}"
VERSION_CODE="${ANDROID_VERSION_CODE:-$(compute_version_code "$VERSION_NAME")}"

DX_BIN="${DX_BIN:-$(command -v dx || true)}"
if [[ -z "$DX_BIN" && -x "$HOME/.cargo/bin/dx" ]]; then
  DX_BIN="$HOME/.cargo/bin/dx"
fi
if [[ -z "$DX_BIN" ]]; then
  echo "dx CLI tidak ditemukan di PATH maupun ~/.cargo/bin/dx" >&2
  exit 1
fi

echo "[1/5] Membersihkan jniLibs & ikon lama sebelum dx bundle..."
rm -rf "$DX_JNI_LIBS"
if [[ -d "$DX_APP_RES" ]]; then
  find "$DX_APP_RES" -type f \( -name "ic_launcher.png" -o -name "ic_launcher_foreground.png" -o -name "ic_launcher_background.xml" \) -delete
fi

echo "[2/5] Menjalankan dx bundle release untuk target $TARGET ($ABI) v$VERSION_NAME (code $VERSION_CODE)..."
(
  cd "$APP_DIR"
  "$DX_BIN" bundle --android --release --package-types apk --no-default-features --features mobile --target "$TARGET"
)

echo "[3/5] Menyalin ikon SITUBA & resource FileProvider..."
rm -f "$DX_APP_RES/drawable/ic_launcher_background.xml" "$DX_APP_RES/drawable-v24/ic_launcher_foreground.xml"
find "$DX_APP_RES" -type f -name "ic_launcher.webp" -delete || true

for dir in "$ANDROID_RES"/*/; do
  name="$(basename "$dir")"
  mkdir -p "$DX_APP_RES/$name"
  cp -rf "$dir"* "$DX_APP_RES/$name/"
done

echo "[4/5] Menyesuaikan AndroidManifest.xml (FileProvider) & build.gradle.kts..."
HAS_SIGNING=0
if [[ -n "${ANDROID_KEYSTORE_PATH:-}" && -n "${ANDROID_KEYSTORE_PASSWORD:-}" && -n "${ANDROID_KEY_ALIAS:-}" && -n "${ANDROID_KEY_PASSWORD:-}" ]]; then
  HAS_SIGNING=1
fi

python3 - "$DX_MANIFEST" "$DX_GRADLE" "$VERSION_CODE" "$VERSION_NAME" "$HAS_SIGNING" <<'PY'
import os, re, sys

manifest_path, gradle_path, version_code, version_name, has_signing = sys.argv[1:6]
has_signing = has_signing == "1"

if os.path.exists(manifest_path):
    with open(manifest_path, "r", encoding="utf-8") as f:
        manifest = f.read()
    if "id.go.situba.app.fileprovider" not in manifest:
        provider = """        <provider
            android:name="androidx.core.content.FileProvider"
            android:authorities="id.go.situba.app.fileprovider"
            android:exported="false"
            android:grantUriPermissions="true">
            <meta-data
                android:name="android.support.FILE_PROVIDER_PATHS"
                android:resource="@xml/update_file_paths" />
        </provider>
    </application>"""
        manifest = manifest.replace("</application>", provider, 1)
        with open(manifest_path, "w", encoding="utf-8") as f:
            f.write(manifest)

with open(gradle_path, "r", encoding="utf-8") as f:
    gradle = f.read()

gradle = re.sub(r'versionCode\s*=\s*\d+', f'versionCode = {version_code}', gradle)
gradle = re.sub(r'versionName\s*=\s*"[^"]*"', f'versionName = "{version_name}"', gradle)
gradle = re.sub(
    r'(getByName\("release"\)\s*\{[^}]*?)isMinifyEnabled\s*=\s*true',
    r'\1isMinifyEnabled = false',
    gradle,
    flags=re.DOTALL,
)

if has_signing:
    def esc(s: str) -> str:
        return s.replace("\\", "\\\\").replace('"', '\\"')

    ks = os.environ["ANDROID_KEYSTORE_PATH"].replace("\\", "/")
    sp = esc(os.environ["ANDROID_KEYSTORE_PASSWORD"])
    ka = esc(os.environ["ANDROID_KEY_ALIAS"])
    kp = esc(os.environ["ANDROID_KEY_PASSWORD"])

    signing_block = f'''    signingConfigs {{
        create("release") {{
            storeFile = file("{ks}")
            storePassword = "{sp}"
            keyAlias = "{ka}"
            keyPassword = "{kp}"
        }}
    }}
    buildTypes {{'''
    if 'create("release")' not in gradle:
        gradle = re.sub(r'buildTypes\s*\{', lambda _: signing_block, gradle, count=1)
    if 'signingConfig = signingConfigs.getByName("release")' not in gradle:
        gradle = re.sub(
            r'(getByName\("release"\)\s*\{)',
            '\\1\n            signingConfig = signingConfigs.getByName("release")',
            gradle,
            count=1,
        )

with open(gradle_path, "w", encoding="utf-8") as f:
    f.write(gradle)
PY

if [[ ! -f "$DX_APP_RES/xml/update_file_paths.xml" ]]; then
  echo "ERROR: File resource FileProvider tidak ditemukan: $DX_APP_RES/xml/update_file_paths.xml" >&2
  exit 1
fi
if [[ ! -f "$DX_MANIFEST" ]] || ! grep -q "id.go.situba.app.fileprovider" "$DX_MANIFEST"; then
  echo "ERROR: AndroidManifest.xml tidak berisi provider id.go.situba.app.fileprovider" >&2
  exit 1
fi

if [[ "$HAS_SIGNING" -eq 1 ]]; then
  GRADLE_TASK="assembleRelease"
  BUILT_APK="$DX_APP_DIR/build/outputs/apk/release/app-release.apk"
else
  GRADLE_TASK="assembleDebug"
  BUILT_APK="$DX_APP_DIR/build/outputs/apk/debug/app-debug.apk"
fi

echo "[5/5] Mem-package APK dengan Gradle ($GRADLE_TASK)..."
(
  cd "$DX_ANDROID_DIR"
  chmod +x ./gradlew
  ./gradlew "$GRADLE_TASK"
)

if [[ -n "${OUTPUT_APK:-}" ]]; then
  mkdir -p "$(dirname "$OUTPUT_APK")"
  FINAL_APK="$OUTPUT_APK"
else
  OUT_DIR="$REPO_ROOT/target/apk-splits/$ABI"
  mkdir -p "$OUT_DIR"
  FINAL_APK="$OUT_DIR/situba-$ABI.apk"
fi

cp -f "$BUILT_APK" "$FINAL_APK"
SIZE_BYTES="$(wc -c < "$FINAL_APK")"
echo "Selesai: $FINAL_APK ($SIZE_BYTES byte)"
