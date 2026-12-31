#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
source <(sed '/^main "\$@"$/d' packaging/install.sh.in)
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
uri1=${prefix}abc123
uri2=${prefix}def456
curl() { printf '<code>%s</code>\n' "${devices[@]}"; }
ipptool() { [[ $3 == "$uri1" || $3 == "$uri2" ]]; }
sleep() { :; }
sudo() {
    [[ $* == "lpadmin -h localhost -p Katasymbol_E16 -E -v $uri1 -m everywhere -o printer-is-shared=false" ]]
    echo "$uri1" > "$tmp/queue"
}
lpstat() {
    case $3 in
        -v) if [[ -f $tmp/queue ]]; then echo "device for $queue: $(cat "$tmp/queue")"; else echo 'No destinations added.'; return 1; fi ;;
        -a) echo "$queue accepting requests since Monday" ;;
        -p) echo "printer $queue is idle" ;;
    esac
}
devices=("${uri1/localhost/127.0.0.1}" "$uri2")
if (configure_queue); then exit 1; fi
[[ ! -e $tmp/queue ]]
E16_ID=abc123 configure_queue
[[ $(cat "$tmp/queue") == "$uri1" ]]
sudo() { exit 9; }
configure_queue
echo 'usb://Other' > "$tmp/queue"
if (configure_queue); then exit 1; fi
[[ $(cat "$tmp/queue") == usb://Other ]]
echo 'Queue tests OK'
