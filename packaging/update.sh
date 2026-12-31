#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C
base=https://github.com/mkacuba/Etykieciara-E16/releases
fetch() { curl -q --proto '=https' --proto-redir '=https' -fsSL --connect-timeout 10 --max-time 180 "$@"; }
fail() { echo "$*" >&2; exit 1; }

portable() {
    [[ -n ${APPIMAGE:-} && $APPIMAGE == /* && $APPIMAGE != *$'\n'* &&
       -f $APPIMAGE && ! -L $APPIMAGE && -O $APPIMAGE && -w $APPIMAGE &&
       -x $APPIMAGE && -w ${APPIMAGE%/*} && $(stat -c %h "$APPIMAGE") == 1 &&
       $(realpath "$APPIMAGE") == "$APPIMAGE" && $APPIMAGE == "$HOME/"* &&
       $APPIMAGE != "$HOME/.local/share/"* && $APPIMAGE != "$HOME/.cache/"* &&
       $(head -c 11 "$APPIMAGE" | tail -c 3) == $'AI\002' ]] || return 1
    if command -v pacman >/dev/null && pacman -Qo "$APPIMAGE" &>/dev/null; then return 1; fi
    if command -v dpkg-query >/dev/null && dpkg-query -S "$APPIMAGE" &>/dev/null; then return 1; fi
    return 0
}

update() {
    local installed=$1 requested=$2 latest tag asset digest
    latest=$(fetch -o /dev/null -w '%{url_effective}' "$base/latest")
    tag=${latest##*/}
    [[ $latest == "$base/tag/$tag" && $tag =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] || fail 'Invalid release.'
    if [[ $tag == "$installed" || $(printf '%s\n' "$tag" "$installed" | sort -V | tail -1) != "$tag" ]]; then
        echo current
        return
    fi
    if [[ -z $requested ]]; then echo "$tag"; return; fi
    [[ $requested == "$tag" ]] && portable || fail 'Check the release and AppImage path again.'
    original=$(stat -c '%d:%i:%s:%y' "$APPIMAGE")
    tmp=$(mktemp -d -- "${APPIMAGE%/*}/.e16-update.XXXXXXXX")
    trap 'rm -rf -- "$tmp"' EXIT
    asset=Etykieciara-E16-$(uname -m).AppImage
    fetch "$base/download/$tag/SHA256SUMS" -o "$tmp/sums"
    digest=$(awk -v file="$asset" '$2==file {print $1}' "$tmp/sums")
    [[ $digest =~ ^[0-9a-f]{64}$ ]] || fail 'Missing checksum.'
    fetch "$base/download/$tag/$asset" -o "$tmp/new"
    (cd "$tmp"; printf '%s  new\n' "$digest" | sha256sum --check - >&2)
    [[ $(head -c 11 "$tmp/new" | tail -c 3) == $'AI\002' ]] || fail 'Invalid AppImage.'
    chmod 755 "$tmp/new"
    portable && [[ $original == "$(stat -c '%d:%i:%s:%y' "$APPIMAGE")" ]] || fail 'AppImage changed.'
    cp --reflink=auto -p -- "$APPIMAGE" "$tmp/old"
    mv -T -- "$tmp/old" "$APPIMAGE.bak"
    mv -T -- "$tmp/new" "$APPIMAGE"
    echo updated
}
