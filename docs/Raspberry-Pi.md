# Run Etykieciara on CachyOS or Raspberry Pi OS

Use one Linux machine as the print server. The editor runs in a browser on
your phone or computer. The server sends PWG Raster to CUPS, and
`supvan-printer-app` manages the Bluetooth connection to the Supvan/Katasymbol E16.

Reserve a LAN IPv4 address for the server in your router. Replace the example
addresses below with that address. Allow TCP port 9988 only on a trusted LAN.
HTTP is unencrypted. Do not forward this port to the internet.

## 1. Install build tools

### CachyOS

```sh
sudo pacman -S --needed git base-devel cups nodejs npm rustup openssl python qrencode
rustup default stable
```

### Raspberry Pi 4 with 64-bit Raspberry Pi OS

Run these commands on the Pi from a regular user account. Use the same
account for the driver and the web service. It must have access to CUPS.

```sh
sudo apt update
sudo apt install -y git build-essential pkg-config libssl-dev cups cups-client cups-ipp-utils nodejs npm python3 qrencode curl openssl
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
. "$HOME/.cargo/env"
rustup default stable
```

### Check versions on either system

```sh
node --version
npm --version
rustc --version
```

Use Node.js 24 or newer and stable Rust. If your distribution provides
an older Node.js, upgrade it before continuing and reopen your shell.

## 2. Check the printer before building the server

Disconnect any previous Bluetooth host. Install the separate
[E16 driver](https://github.com/mkacuba/supvan-cups/tree/e16) and configure
the E16/T16 profile for 203 dpi, a 96-dot print head and 15 mm tape.
Create a local CUPS queue named `Katasymbol_E16` using the driver's IPP URI.
Its prefix should be `ipp://localhost:8631/ipp/print/supvan_e16_t16_`.
Use the full URI for your device.

```sh
systemctl --user is-active supvan-printer-app
lpstat -v Katasymbol_E16
lpstat -p Katasymbol_E16
lpstat -a Katasymbol_E16
command -v lp lpstat cancel ipptool
```

Check that the IPP test file `get-printer-attributes.test` is installed.
Print a test label through CUPS before proceeding. To start user services
at boot without an interactive login, run:

```sh
loginctl enable-linger "$USER"
```

## 3. Build on the target machine

An x86_64 executable will not run on an ARM64 Raspberry Pi.

```sh
git clone https://github.com/mkacuba/Etykieciara-E16.git
cd Etykieciara-E16
npm ci --ignore-scripts
npm run build
cargo build --manifest-path server/Cargo.toml --release --locked -j 2
```

## 4. Install one service and create a private pairing page

### CachyOS user service

```sh
./deploy/install.sh 192.168.1.20 9988
systemctl --user status etykieciara.service
python3 deploy/pair.py
xdg-open "$HOME/.config/etykieciara/Etykieciara.html"
```

The example server address is `http://192.168.1.20:9988`.

### Raspberry Pi system service

Replace `pi` and `/home/pi` with the driver account and its home directory.

```sh
sudo ./deploy/install-system-service.sh 192.168.1.50 9988 pi
sudo systemctl status etykieciara.service
sudo -u pi python3 deploy/pair.py /etc/etykieciara/server.env /home/pi/Etykieciara.html
```

The installer copies the server to `/usr/local/bin/etykieciara-web`, installs
`/etc/systemd/system/etykieciara.service` and enables it at boot. It generates
an access key on first install and preserves existing settings. To change
the address, edit `ETY_LISTEN` in `/etc/etykieciara/server.env`, then run:

```sh
sudo systemctl daemon-reload
sudo systemctl restart etykieciara.service
```

Regenerate the pairing page after changing the address or key. Copy the
HTML file over SSH to a trusted computer or open it locally on the Pi.

### Pair a browser

Open the link on the private page or scan its QR code from a phone on the
same Wi-Fi. The browser stores the key locally. Anyone with the page or QR
code can submit print jobs. Keep both private.

## 5. Verify the Pi after a reboot

Reboot when convenient with `sudo reboot`. Reconnect and run:

```sh
systemctl is-enabled etykieciara.service
systemctl is-active etykieciara.service
curl http://192.168.1.50:9988/
```

Expect `enabled`, `active` and an HTML document, respectively.

## Troubleshooting

```sh
sudo journalctl -u etykieciara.service -n 50 --no-pager
sudo systemctl status etykieciara.service
lpstat -o Katasymbol_E16
```

For the user service, run `journalctl --user -u etykieciara.service -n 50`.
If printer status is unavailable, check browser authorization, HTTP server
connectivity and IPP reporting by the driver. CUPS can accept jobs even
when printer status is temporarily unavailable.

## Templates

A new label shows the current date as `DD.MM.YYYY`. Save a default template
to override it. Use `{dt|DD.MM.YYYY}` for a date that updates at print time.
Projects and templates are stored per browser. Use the export and import
commands in the templates menu to transfer them between devices.
