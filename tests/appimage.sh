#!/usr/bin/env bash
set -euo pipefail
export NIIMBLUE_E16_PROOF=/tmp/no-printer.pdf
export WEBKIT_DISABLE_DMABUF_RENDERER=1 LIBGL_ALWAYS_SOFTWARE=1
# Only inside this disposable GitHub runner container.
export WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1
"./Etykieciara-E16-$(uname -m).AppImage" --appimage-extract-and-run &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
for i in {1..45}; do
    kill -0 "$pid"
    if xdotool search --onlyvisible --name Etykieciara >/dev/null; then
        import -window root editor.png
        if (( $(identify -format '%k' editor.png) > 100 )); then
            echo "The application rendered a window on $(uname -m)"
            exit 0
        fi
    fi
    sleep 1
done
echo 'The editor did not render' >&2
exit 1
