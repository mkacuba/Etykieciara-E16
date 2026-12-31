# Etykieciara E16

Design and print labels on a **Supvan/Katasymbol E16** from a phone or computer.
Run the web server on a Raspberry Pi or a Linux PC and open the editor in a
browser on the same network. A Linux desktop app is also available.

The Rust server sends PWG Raster jobs to a local CUPS queue named
`Katasymbol_E16`. The separate [E16 printer driver](https://github.com/mkacuba/supvan-cups/tree/e16)
handles Bluetooth. Only the server needs a connection to the printer.

## Desktop AppImage

Download the build for your Linux desktop and make it executable.

| CPU | Download |
| --- | --- |
| Intel or AMD 64-bit | [Etykieciara-E16-x86_64.AppImage](https://github.com/mkacuba/Etykieciara-E16/releases/latest/download/Etykieciara-E16-x86_64.AppImage) |
| ARM64, including a Raspberry Pi with a desktop | [Etykieciara-E16-aarch64.AppImage](https://github.com/mkacuba/Etykieciara-E16/releases/latest/download/Etykieciara-E16-aarch64.AppImage) |

```sh
chmod +x Etykieciara-E16-x86_64.AppImage
./Etykieciara-E16-x86_64.AppImage
```

Use the aarch64 filename on ARM64. The desktop app uses the system GTK 3
and WebKitGTK 4.1 libraries and prints through the existing local CUPS queue
and Supvan driver. It does not start a web server or change printer settings.
See [desktop requirements and troubleshooting](docs/E16.md).

## Quick install for the web server

Power on the printer and disconnect it from other hosts. Run as a regular
user on a 64-bit Raspberry Pi or x86_64 PC with systemd and sudo.

```sh
wget -O install.sh https://github.com/mkacuba/Etykieciara-E16/releases/latest/download/install.sh
bash install.sh
```

The installer sets up Bluetooth, the Supvan driver, CUPS and the web server.
Open `~/.config/etykieciara/Etykieciara.html` privately to pair your browser.
Use only on a trusted LAN. See [installation and troubleshooting](docs/Install.md).

## Update or uninstall

Run as the user who installed the web server, without sudo.

```sh
etykieciara update
etykieciara uninstall
```

These are separate commands. Uninstall asks for confirmation and keeps
your settings, the printer driver and the CUPS queue. See the
[management guide](docs/Install.md#update-and-uninstall) for v0.2.0 migration,
configuration removal and systems without `~/.local/bin` on PATH.

## Manual setup from source

1. Follow the [CachyOS and Raspberry Pi setup guide](docs/Raspberry-Pi.md)
   to install dependencies and check the printer queue.
2. Build the server and install the user or system service.
3. Generate a private pairing page with `deploy/pair.py`. Scan the QR code
   on your phone or open the link on your computer. Keep this page private.

For desktop installation, tape dimensions, print direction and margin
calibration, see the [Linux desktop and printing guide](docs/E16.md).

## Build the web server

Use Node.js 24 or newer, npm and stable Rust. Build on the target machine.
The Rust build embeds the compiled editor, so rebuild it after UI changes.

```sh
npm ci --ignore-scripts
npm run build
cargo build --manifest-path server/Cargo.toml --release --locked -j 2
```

The executable is `server/target/release/etykieciara-web`. The printer
driver and CUPS are installed separately.

## Dates and templates

The starter label contains `{dt|DD-MM-YYYY}`. Preview and print resolve it
using the local date on the device running the editor. For example, 1 January
2027 prints as `01-01-2027`, even if the preview was opened the night before.
Saved templates take precedence. Replace any fixed date in a saved template
with the variable to opt in. Export templates before switching devices.

## Development checks

```sh
npm run sv-check
npm run lint
node --test tests/*.test.mjs
cargo test --locked --manifest-path server/Cargo.toml
cargo test --locked --manifest-path src-tauri/Cargo.toml
```

## Authors and credits

**QRAK_** maintains [Etykieciara](https://github.com/mkacuba/Etykieciara-E16).
The E16 adaptation includes the Rust web server, Tauri desktop integration,
CUPS print path and printer-specific controls. See the [design notes](docs/decisions/0001-incremental-rust.md).

The editor, UI components and translations are based on
[NiimBlue 2026.10.0](https://github.com/MultiMote/niimblue/tree/937200ff498653d74924ca30d473318dfaf91bd9)
by **MultiMote** and [contributors](https://github.com/MultiMote/niimblue/graphs/contributors).
The editor also uses types and utilities from MultiMote's
[NiimBlueLib](https://github.com/MultiMote/niimbluelib) 0.49.1 (MIT).

The [UTF-8 conversion function](src/utils/qrcode.ts) came through NiimBlue
from Kazuhiko Arase's [qrcode-generator](https://github.com/kazuhikoarase/qrcode-generator)
(MIT, Copyright © 2011 Kazuhiko Arase).

The E16/T16 driver builds on [supvan-cups](https://github.com/heeen/supvan-cups)
by Florian Hänel and contributors (MIT), via
[efcroasdell's E-series work](https://github.com/efcroasdell/supvan-cups/tree/1d9d534e7631c521c22f167b97bbdf9458f5bbe8).

### Inspiration

Thanks to **khromov** and the Katasymbol Web contributors for
[Supvan & Katasymbol web print studio](https://github.com/khromov/supvan-katasymbol-printer-web-ui)
(MIT). Its browser-based label design and printing workflow inspired this project.

## License

Etykieciara is distributed under the [MIT License](LICENSE), preserving
the original NiimBlue notice, Copyright (c) 2024 MultiMote.

See [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES) for dependency versions,
copyright notices and license texts, including Noto Sans (OFL-1.1),
Material Icons and PDF.js (Apache-2.0), and print_raster (BSD-3-Clause).
Include both files when redistributing the application.
