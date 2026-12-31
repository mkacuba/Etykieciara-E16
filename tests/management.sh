#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export HOME=$tmp/home PATH=$tmp/mock:$PATH MOCK=$tmp
bin=$HOME/.local/bin
cfg=$HOME/.config/etykieciara
unit=$HOME/.config/systemd/user
mkdir -p "$bin" "$cfg" "$unit" "$tmp/mock" "$tmp/etykieciara"
cp deploy/etykieciara.service "$unit/"
cp deploy/etykieciara "$bin/"
echo old >"$bin/etykieciara-web"
echo external >"$bin/supvan-printer-app"
printf 'ETY_LISTEN=192.168.1.50:9988\nETY_KEY=testkey0123456789\n' >"$cfg/server.env"
cp "$cfg/server.env" "$tmp/original"
touch "$cfg/Etykieciara.html"
cp -r deploy LICENSE THIRD_PARTY_NOTICES "$tmp/etykieciara/"
echo new >"$tmp/etykieciara/etykieciara-web"
cd "$tmp"
cat >mock/systemctl <<'SH'
#!/bin/sh
echo "$*" >>"$MOCK/log"
SH
cat >mock/curl <<'SH'
#!/bin/bash
case "${!#}" in
    */latest) printf 'https://github.com/mkacuba/Etykieciara-E16/releases/tag/v0.4.1';;
    */dev/null) [[ ! -e $MOCK/broken ]];;
    *) while [[ $1 != -o ]]; do shift; done; cp "$MOCK/$(basename "${!#}")" "$2";;
esac
SH
chmod +x mock/*
case $(uname -m) in aarch64) arch=arm64;; *) arch=x86_64;; esac
asset=etykieciara-$arch.tar.gz
tar czf "$asset" etykieciara
echo missing > SHA256SUMS
if "$bin/etykieciara" update; then exit 1; fi
sha256sum "$asset" > SHA256SUMS
touch broken
if "$bin/etykieciara" update; then exit 1; fi
grep -qx old "$bin/etykieciara-web"
rm broken
"$bin/etykieciara" update
grep -qx new "$bin/etykieciara-web"
"$bin/etykieciara" update | grep 'Already up to date'
cmp original "$cfg/server.env"
echo n | "$bin/etykieciara" uninstall
test -x "$bin/etykieciara"
"$bin/etykieciara" uninstall --yes
test ! -e "$bin/etykieciara-web"
test ! -e "$bin/etykieciara"
test ! -e "$unit/etykieciara.service"
cmp original "$cfg/server.env"
cp etykieciara/deploy/etykieciara.service "$unit/"
python3 etykieciara/deploy/etykieciara uninstall --purge --yes
test ! -e "$cfg/server.env"
test ! -e "$cfg/Etykieciara.html"
grep -qx external "$bin/supvan-printer-app"
echo 'Management tests passed'
