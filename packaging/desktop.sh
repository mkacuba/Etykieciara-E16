# Appended to the installer functions in the native binary.
desktop_setup() {
    [[ $EUID != 0 ]] || die 'Run as a desktop user.'
    command -v pkexec >/dev/null || die 'Install polkit and start a desktop authentication agent.'
    systemctl --user show-environment >/dev/null || die 'User systemd session required.'
    case $(uname -m) in
        aarch64) arch=arm64; hash=d4b4f2448a093af302ec8504de443a13f4e218e0f4b2f197bfd1c10d644eccf3 ;;
        x86_64) arch=x86_64; hash=b7ceac5ad431e90d01d4297a1f8d09c1cabd2940f759b364cd1a10b34e890e8b ;;
        *) die 'Unsupported CPU.' ;;
    esac
    tmp=$(mktemp -d)
    trap 'rm -rf -- "$tmp"' EXIT
    cd "$tmp"
    if ! (command -v lpstat && command -v lpadmin && command -v bluetoothctl &&
          command -v ipptool && command -v wget && command -v curl && [[ -f /usr/sbin/cupsd || -f /usr/bin/cupsd ]]); then
        if command -v apt-get >/dev/null; then
            pkexec /usr/bin/apt-get update
            pkexec /usr/bin/apt-get install -y cups cups-client cups-ipp-utils bluez libdbus-1-3 curl wget
        elif command -v pacman >/dev/null; then
            pkexec /usr/bin/pacman -S --needed --noconfirm cups libcups bluez bluez-utils dbus curl wget
        else
            die 'Install CUPS, ipptool, BlueZ, curl and wget.'
        fi
    fi
    download supvan-cups "$driver_version" "supvan-printer-app-$arch.tar.gz" "$hash"
    pkexec /usr/bin/systemctl enable --now cups.service bluetooth.service
    bin=$HOME/.local/bin
    units=$HOME/.config/systemd/user
    mkdir -p "$bin" "$units"
    install_driver
    # configure_queue only invokes sudo for lpadmin. Never elevate the installer.
    sudo() {
        [[ $1 == lpadmin ]] || exit 1
        shift
        pkexec "$(command -v lpadmin)" "$@"
    }
    configure_queue
}
desktop_setup
