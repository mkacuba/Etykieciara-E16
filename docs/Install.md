# Installing Etykieciara E16 v0.4.3

This release runs the web editor and print server on a 64-bit Linux host
with systemd, Bluetooth, sudo, Bash, wget and a private LAN IPv4 address.
The packages target Raspberry Pi OS Bookworm or newer (ARM64), Debian 12+,
Ubuntu 24.04+ and current Arch / CachyOS (x86_64). No Node.js or Rust needed.
The Tauri desktop client is available from source only.

1. Turn on the printer, load 15 mm tape and disconnect any other Bluetooth
   host. The Supvan driver attempts automatic pairing. Keep other unpaired
   Supvan printers off during discovery.
2. Log in normally via SSH or the desktop. Download the installer as the
   user who will run both services. Do not run the script with sudo.

```sh
wget -O install.sh https://github.com/mkacuba/Etykieciara-E16/releases/download/v0.4.3/install.sh
bash install.sh
```

To select an interface, use `bash install.sh 192.168.1.50` with an address
assigned to the host. Otherwise the script uses the default IPv4 route.
Reserve the address in your router. For several E16 devices, rerun with
the suffix shown by the installer, for example
`env E16_ID=abc123 bash install.sh`.

3. Open `~/.config/etykieciara/Etykieciara.html` on a trusted computer
   (copy it via SSH if needed). Open the link or scan the QR code on the
   same Wi-Fi. The page contains a private print key. Never post it in issues.
4. Print a short label to verify physical feed and alignment. The installer
   checks IPP and HTTP without submitting a job.

## What changes

The installer checks the SHA256 hashes of both downloaded archives against
values embedded in the script. It installs OS dependencies with apt or pacman,
enables CUPS and Bluetooth, powers on the adapter and enables systemd user
lingering so the services start at boot. It installs the web server and
Supvan driver v0.5.1-e16.1 in `~/.local/bin`. A pre-existing external driver
service is retained and must already work. The managed driver binds to loopback
on port 8631. The installer creates a non-shared IPP Everywhere queue named
`Katasymbol_E16` only if missing. It leaves other queues and the default
printer unchanged. It does not open firewall ports.

The editor serves unencrypted HTTP on TCP 9988. Use a trusted LAN only.
Rerunning refreshes managed binaries and preserves `~/.config/etykieciara/server.env`.
The user service installer and the manual system-wide setup are alternatives.

## Troubleshooting

```sh
bluetoothctl show
systemctl --user status supvan-printer-app etykieciara
journalctl --user -u supvan-printer-app -n 50
lpstat -v Katasymbol_E16
lpstat -p Katasymbol_E16
```

If discovery times out, check the adapter and pair the printer in Bluetooth
settings if necessary. Rerun the installer. Existing setup steps are retained
after an error. Verify that the driver lists the printer at
`http://127.0.0.1:8631/`. The E16 requires an IPP path beginning with
`/ipp/print/supvan_e16_t16_`. Resolve conflicting or paused queues in CUPS
after checking for pending jobs. For source builds see [the manual guide](Raspberry-Pi.md).

## Update and uninstall

Use the same account that installed the user service, without sudo.
If the shell cannot find the command, use `~/.local/bin/etykieciara` or
add `~/.local/bin` to PATH. For fish, run `fish_add_path ~/.local/bin`.

### Upgrade from v0.2.0

The first version shipped without the management command. From an empty
directory, download and verify the standalone helper once:

```sh
wget -O etykieciara https://github.com/mkacuba/Etykieciara-E16/releases/latest/download/etykieciara
wget -O SHA256SUMS https://github.com/mkacuba/Etykieciara-E16/releases/latest/download/SHA256SUMS
grep '  etykieciara$' SHA256SUMS | sha256sum -c - && python3 ./etykieciara update
```

This also installs the command in `~/.local/bin`. To remove an older installation
instead, use `python3 ./etykieciara uninstall` after verifying the helper.

### Routine updates

Run `etykieciara update` when no print job is in progress. The command checks
the latest stable GitHub release, verifies the architecture-specific archive
against its SHA256SUMS and replaces changed application files. A running
service is restarted and checked over HTTP. If the check fails, the command
restores the previous files and attempts to restart the previous service.
A stopped service stays stopped. The printer can be off. The web updater
does not upgrade the separate Supvan driver or change OS packages.

### Removing the web server

Run `etykieciara uninstall` to disable and remove the user service, web binary,
management command and bundled application files. Confirm with y. The key
and pairing page are kept for reinstallation. To delete them as well, choose
`etykieciara uninstall --purge` **instead**. Use `--yes` for unattended removal.
Neither option removes browser data, exported QR pages, Bluetooth pairing,
CUPS queues, the driver, system packages or user lingering. These may be
shared. Manual system-wide installations are outside the scope of this CLI.
