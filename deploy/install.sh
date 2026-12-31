#!/bin/sh
# Run as the same user as supvan-printer-app on the CUPS host.
set -eu
cd "$(dirname "$0")/.."
ip=${1:?Usage: ./deploy/install.sh LAN_IP [PORT]}
port=${2:-9988}
case "$ip:$port" in *[!0-9.:]*) echo 'Expected IPv4 and port' >&2; exit 1;; esac
umask 077
cfg="$HOME/.config/etykieciara"
unit="$HOME/.config/systemd/user"
mkdir -p "$cfg" "$unit" "$HOME/.local/bin"
cli="$HOME/.local/bin/etykieciara"
if [ -e "$cli" ] && ! grep -q '^"""Manage a per-user Etykieciara' "$cli"; then
    echo "Refusing to overwrite an unrelated file at $cli" >&2
    exit 1
fi
install -m 755 deploy/etykieciara "$cli"
install -m 755 "${ETY_BINARY:-server/target/release/etykieciara-web}" "$HOME/.local/bin/etykieciara-web"
install -m 644 deploy/etykieciara.service "$unit/etykieciara.service"
if [ ! -e "$cfg/server.env" ]; then
    key=$(openssl rand -hex 20)
    printf 'ETY_LISTEN=%s:%s\nETY_KEY=%s\n' "$ip" "$port" "$key" > "$cfg/server.env"
else
    echo "Keeping existing configuration in $cfg/server.env"
fi
systemctl --user daemon-reload
systemctl --user enable etykieciara.service
systemctl --user restart etykieciara.service
echo "Generate the private pairing page with python3 deploy/pair.py"
