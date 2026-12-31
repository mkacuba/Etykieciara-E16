#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
tmpdir=$(mktemp -d)
trap 'rm -rf -- "$tmpdir"' EXIT
export HOME=$tmpdir APPIMAGE="$tmpdir/My label printer.AppImage"
source packaging/update.sh
printf '\177ELF1234AI\002old' > "$APPIMAGE"
chmod +x "$APPIMAGE"
printf '\177ELF1234AI\002new' > "$HOME/replacement"
asset=Etykieciara-E16-$(uname -m).AppImage
fetch() {
    case "$1" in
      -o) echo "$base/tag/v0.5.0" ;;
      */SHA256SUMS) printf '%s  %s\n' "$(sha256sum "$HOME/replacement" | cut -d' ' -f1)" "$asset" > "$3" ;;
      */*.AppImage) cp "$HOME/replacement" "$3"; if [[ -n ${corrupt:-} ]]; then echo bad >> "$3"; fi ;;
      *) exit 1 ;;
    esac
}
[[ $(update v0.4.0 '') == v0.5.0 ]]
[[ $(update v0.6.0 '') == current ]]
[[ $(update v0.5.0 '') == current ]]
ln -s "$APPIMAGE" "$HOME/link"
if APPIMAGE="$HOME/link" portable; then exit 1; fi
cp "$APPIMAGE" "$HOME/original"
set +e
( set -e; corrupt=yes; update v0.4.0 v0.5.0 )
rc=$?
set -e
test "$rc" -ne 0
cmp "$HOME/original" "$APPIMAGE"
( update v0.4.0 v0.5.0 )
cmp "$HOME/original" "$APPIMAGE.bak"
cmp "$HOME/replacement" "$APPIMAGE"
test -x "$APPIMAGE"
echo 'AppImage update tests passed'
