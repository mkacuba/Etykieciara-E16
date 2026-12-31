#!/usr/bin/env bash
# Build a Type 2 AppImage on a native Linux runner. GTK and WebKitGTK
# come from the host so the web engine receives distribution updates.
set -euo pipefail
cd "$(dirname "$0")/.."
arch=$(uname -m)
case $arch in
    x86_64) sha=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d ;;
    aarch64) sha=00cbdfcf917cc6c0ff6d3347d59e0ca1f7f45a6df1a428a0d6d8a78664d87444 ;;
    *) echo "Unsupported CPU: $arch" >&2; exit 1 ;;
esac
test -s dist/index.html
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
curl -fsSL --retry 3 "https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-$arch" -o "$tmp/runtime"
echo "$sha  $tmp/runtime" | sha256sum --check -
cargo build --manifest-path src-tauri/Cargo.toml --release --locked --features custom-protocol
app=$tmp/AppDir
mkdir -p "$app/usr/bin" "$app/usr/share/doc/etykieciara"
install -m755 src-tauri/target/release/etykieciara "$app/usr/bin/"
cp LICENSE THIRD_PARTY_NOTICES packaging/AppImage-LICENSE docs/E16.md "$app/usr/share/doc/etykieciara/"
cp src-tauri/icons/icon.png "$app/etykieciara.png"
ln -s etykieciara.png "$app/.DirIcon"
install -Dm644 "$app/etykieciara.png" "$app/usr/share/icons/hicolor/512x512/apps/etykieciara.png"
cat > "$app/etykieciara.desktop" <<'DESKTOP'
[Desktop Entry]
Type=Application
Name=Etykieciara E16
Comment=Design labels for Supvan/Katasymbol E16
Exec=etykieciara
Icon=etykieciara
StartupWMClass=etykieciara
Categories=Graphics;Utility;
Terminal=false
DESKTOP
cat > "$app/AppRun" <<'RUN'
#!/bin/sh
set -eu
exec "$(dirname "$0")/usr/bin/etykieciara" "$@"
RUN
chmod +x "$app/AppRun"
mksquashfs "$app" "$tmp/image" -noappend -all-root -comp gzip -no-progress
out=Etykieciara-E16-$arch.AppImage
cat "$tmp/runtime" "$tmp/image" > "$out"
chmod +x "$out"
(cd "$tmp" && "$OLDPWD/$out" --appimage-extract >/dev/null)
cmp "$tmp/squashfs-root/usr/bin/etykieciara" "$app/usr/bin/etykieciara"
