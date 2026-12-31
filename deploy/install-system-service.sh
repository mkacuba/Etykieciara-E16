#!/bin/sh
# Install the already-built Etykieciara web server as a system service.
# Run as root on the Raspberry Pi after building server/target/release/etykieciara-web.
set -eu

if [ "$(id -u)" -ne 0 ]; then
    echo "Run this installer as root, for example with sudo." >&2
    exit 1
fi

repo_dir=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
lan_ip=${1:?Usage: sudo ./deploy/install-system-service.sh LAN_IP [PORT] [USER]}
port=${2:-9988}
run_user=${3:-${SUDO_USER:-}}

case "$lan_ip:$port" in
    *[!0-9.:]*) echo "Expected an IPv4 address and numeric port" >&2; exit 1 ;;
esac
if [ -z "$run_user" ] || ! id "$run_user" >/dev/null 2>&1; then
    echo "Provide an existing Linux user that runs supvan-printer-app as the third argument." >&2
    exit 1
fi

binary="$repo_dir/server/target/release/etykieciara-web"
if [ ! -x "$binary" ]; then
    echo "Missing $binary" >&2
    echo "Build first with: npm ci --ignore-scripts && npm run build && cargo build --manifest-path server/Cargo.toml --release --locked -j 2" >&2
    exit 1
fi

install -d -o root -g "$run_user" -m 0750 /etc/etykieciara
install -m 0755 "$binary" /usr/local/bin/etykieciara-web
install -m 0644 deploy/etykieciara-system.service /etc/systemd/system/etykieciara.service.tmp
sed "s/__ETY_USER__/$run_user/g" /etc/systemd/system/etykieciara.service.tmp > /etc/systemd/system/etykieciara.service
rm -f /etc/systemd/system/etykieciara.service.tmp
chmod 0644 /etc/systemd/system/etykieciara.service

config=/etc/etykieciara/server.env
if [ ! -e "$config" ]; then
    key=$(openssl rand -hex 20)
    printf 'ETY_LISTEN=%s:%s\nETY_KEY=%s\n' "$lan_ip" "$port" "$key" > "$config"
fi
chown root:"$run_user" "$config"
chmod 0640 "$config"

systemctl daemon-reload
systemctl enable --now etykieciara.service
echo "Installed and started etykieciara.service for $run_user."
echo "Generate the QR page with: sudo -u $run_user python3 $repo_dir/deploy/pair.py $config"
