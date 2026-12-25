#!/usr/bin/env bash
set -eu
cd -- "$(dirname -- "$(readlink -f -- "$0")")"
game=dist/Linux/FortyNights/Binaries/Linux/FortyNights-Linux-Shipping
if [[ ! -x "$game" || ! -r dist/Linux/FortyNights/assets/art/below.png ]]; then
    echo 'Missing game files. In a source checkout run ./build.sh pack.' >&2
    exit 1
fi
if [[ -z ${DISPLAY:-} && -S /tmp/.X11-unix/X0 ]]; then export DISPLAY=:0; fi
export DISABLE_LSFGVK=1

# Keep the preview and the main expedition in separate windows and save directories.
save="${XDG_DATA_HOME:-$HOME/.local/share}/dipkok"
mkdir -p -- "$save"
exec 9<>"$save/oyun.lock"
if read -r pid < "$save/oyun.lock" && [[ "$pid" =~ ^[0-9]+$ ]]; then
    win=$(wmctrl -lp 2>/dev/null | awk -v pid="$pid" '$3==pid && /Forty Nights Below/ {print $1;exit}')
    if [[ -n "$win" ]] && wmctrl -ia "$win"; then exit 0; fi
fi
if ! flock -n 9; then
    echo 'This expedition is already open.' >&2
    exit 0
fi
printf '%s\n' "$$" > "$save/oyun.lock"
exec "$game" FortyNights "$@"
