#!/usr/bin/env bash
set -euo pipefail

version="${1:?pass the Cargo package version}"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "invalid release version: $version" >&2; exit 2; }
[[ "$(uname -m)" == "x86_64" ]] || { echo "Linux package requires an x86_64 host" >&2; exit 2; }
[[ -f target/release/focustime ]] || { echo "missing target/release/focustime" >&2; exit 2; }

stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
root="$stage/focustime"
install -D -m 755 target/release/focustime "$root/usr/bin/focustime"
install -D -m 644 assets/logo/logo-icon.png "$root/usr/share/pixmaps/focustime.png"
install -D -m 644 LICENSE "$root/usr/share/doc/focustime/copyright"
install -d "$root/usr/share/applications" "$root/DEBIAN" dist
cat > "$root/usr/share/applications/focustime.desktop" <<'DESKTOP'
[Desktop Entry]
Type=Application
Name=FocusTime
Comment=Local Pomodoro focus timer
Exec=focustime
Icon=focustime
Categories=Utility;Office;
Terminal=false
DESKTOP
cat > "$root/DEBIAN/control" <<CONTROL
Package: focustime
Version: $version
Section: utils
Priority: optional
Architecture: amd64
Maintainer: FocusTime contributors <noreply@github.com>
Depends: libc6, libgcc-s1, libxkbcommon0, libwayland-client0, libx11-6
Description: FocusTime Pomodoro timer
 A local desktop focus timer with session history and activity overview.
CONTROL
package="dist/focustime-v${version}-linux-x86_64.deb"
dpkg-deb --build --root-owner-group "$root" "$package"
[[ -s "$package" ]] || { echo "empty Debian package" >&2; exit 1; }
echo "$package"
