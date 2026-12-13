#!/usr/bin/env bash
set -euo pipefail

version="${1:?pass the Cargo package version}"
arch="${2:?pass aarch64 or x86_64}"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "invalid release version: $version" >&2; exit 2; }
case "$arch:$(uname -m)" in
    aarch64:arm64|x86_64:x86_64) ;;
    *) echo "macOS package architecture does not match the native runner" >&2; exit 2 ;;
esac
[[ -f target/release/focustime ]] || { echo "missing release executable" >&2; exit 2; }

stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
app="$stage/FocusTime.app"
install -d "$app/Contents/MacOS" "$app/Contents/Resources" dist
install -m 755 target/release/focustime "$app/Contents/MacOS/focustime"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>com.nguyentudung.focustime</string>
<key>CFBundleName</key><string>FocusTime</string>
<key>CFBundleDisplayName</key><string>FocusTime</string>
<key>CFBundleExecutable</key><string>focustime</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>CFBundleVersion</key><string>$version</string>
<key>CFBundleIconFile</key><string>FocusTime</string>
<key>LSMinimumSystemVersion</key><string>11.0</string>
<key>LSApplicationCategoryType</key><string>public.app-category.productivity</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
iconset="$stage/FocusTime.iconset"
mkdir -p "$iconset"
for size in 16 32 128 256 512; do
    sips -z "$size" "$size" assets/logo/logo-icon.png --out "$iconset/icon_${size}x${size}.png" >/dev/null
    twice=$((size * 2))
    sips -z "$twice" "$twice" assets/logo/logo-icon.png --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/FocusTime.icns"
plutil -lint "$app/Contents/Info.plist"

cert="${MACOS_CERTIFICATE_P12_BASE64:-}"
password="${MACOS_CERTIFICATE_PASSWORD:-}"
identity="${MACOS_SIGNING_IDENTITY:-}"
notary_key="${MACOS_NOTARY_KEY_BASE64:-}"
notary_id="${MACOS_NOTARY_KEY_ID:-}"
notary_issuer="${MACOS_NOTARY_ISSUER_ID:-}"
if [[ -n "$cert$password$identity" ]]; then
    [[ -n "$cert" && -n "$password" && -n "$identity" ]] || { echo "incomplete macOS signing secrets" >&2; exit 2; }
    keychain="$stage/focustime.keychain-db"
    keychain_password="$(openssl rand -hex 24)"
    security create-keychain -p "$keychain_password" "$keychain"
    security unlock-keychain -p "$keychain_password" "$keychain"
    printf '%s' "$cert" | base64 -D > "$stage/certificate.p12"
    security import "$stage/certificate.p12" -k "$keychain" -P "$password" -T /usr/bin/codesign
    security set-key-partition-list -S apple-tool:,apple: -s -k "$keychain_password" "$keychain"
    security list-keychains -d user -s "$keychain"
    codesign --force --deep --options runtime --timestamp --sign "$identity" "$app"
    codesign --verify --deep --strict "$app"
fi
if [[ -n "$notary_key$notary_id$notary_issuer" ]]; then
    [[ -n "$cert" && -n "$password" && -n "$identity" && -n "$notary_key" && -n "$notary_id" && -n "$notary_issuer" ]] || { echo "notarization requires complete signing and notary secrets" >&2; exit 2; }
    printf '%s' "$notary_key" | base64 -D > "$stage/AuthKey_${notary_id}.p8"
    ditto -c -k --sequesterRsrc --keepParent "$app" "$stage/notary.zip"
    xcrun notarytool submit "$stage/notary.zip" --key "$stage/AuthKey_${notary_id}.p8" --key-id "$notary_id" --issuer "$notary_issuer" --wait
    xcrun stapler staple "$app"
fi

base="focustime-v${version}-macos-${arch}"
ditto -c -k --sequesterRsrc --keepParent "$app" "dist/${base}.zip"
hdiutil create -volname FocusTime -srcfolder "$app" -ov -format UDZO "dist/${base}.dmg"
[[ -s "dist/${base}.zip" && -s "dist/${base}.dmg" ]] || { echo "empty macOS package" >&2; exit 1; }
echo "dist/${base}.zip"
echo "dist/${base}.dmg"
