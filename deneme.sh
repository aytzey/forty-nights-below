#!/usr/bin/env bash
set -eu
cd -- "$(dirname -- "$(readlink -f -- "$0")")"
export XDG_DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}/dipkok-deneme"
exec ./play.sh
