#!/usr/bin/env bash
# Run in the directory containing the two tested app archives.
set -euo pipefail
version=${1:?Specify the release tag}
[[ $version =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]]
dir=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
driver=$(sed -n "s/^driver_version='\(.*\)'/\1/p" "$dir/install.sh.in")
gh release download "$driver" -R mkacuba/supvan-cups -D "$tmp" -p '*.tar.gz' -p SHA256SUMS
(cd "$tmp" && sha256sum -c SHA256SUMS)
for arch in arm64 x86_64; do
    tar tzf "etykieciara-$arch.tar.gz" > "$tmp/list"
    for file in etykieciara-web deploy/install.sh deploy/etykieciara deploy/pair.py LICENSE THIRD_PARTY_NOTICES; do
        grep -Fxq "etykieciara/$file" "$tmp/list"
    done
done
digest() { sha256sum "$1" | cut -d' ' -f1; }
sed -e "s/@VERSION@/$version/g" \
    -e "s/@APP_ARM@/$(digest etykieciara-arm64.tar.gz)/g" \
    -e "s/@APP_X64@/$(digest etykieciara-x86_64.tar.gz)/g" \
    -e "s/@DRV_ARM@/$(digest "$tmp/supvan-printer-app-arm64.tar.gz")/g" \
    -e "s/@DRV_X64@/$(digest "$tmp/supvan-printer-app-x86_64.tar.gz")/g" \
    "$dir/install.sh.in" > install.sh
bash -n install.sh
chmod 755 install.sh
install -m755 "$dir/../deploy/etykieciara" etykieciara
for machine in aarch64 x86_64; do
    file="Etykieciara-E16-$machine.AppImage"
    test -s "$file"
    chmod +x "$file"
done
sha256sum Etykieciara-E16-{aarch64,x86_64}.AppImage etykieciara-{arm64,x86_64}.tar.gz install.sh etykieciara > SHA256SUMS
