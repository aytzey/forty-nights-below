#!/usr/bin/env bash
# build.sh [edit|pack]   UE = folder of the engine. Builds the game, then the editor's part and Content; `pack` makes the finished game in dist/.
set -eu
cd -- "$(dirname -- "$(readlink -f -- "$0")")"
UE=${UE:-$HOME/UnrealEngine}
P=$PWD/engine/FortyNights.uproject
cargo build --release --locked
"$UE/Engine/Build/BatchFiles/Linux/Build.sh" FortyNightsEditor Linux Development "$P" -waitmutex
"$UE/Engine/Binaries/Linux/UnrealEditor-Cmd" "$P" -run=pythonscript -script="$PWD/engine/Tools/make.py" -unattended -nullrhi -nosplash -stdout | grep -E 'Nights:|Error|Traceback|assert' || true
[[ ${1:-edit} == pack ]] || exit 0
"$UE/Engine/Build/BatchFiles/RunUAT.sh" BuildCookRun -project="$P" -platform=Linux -clientconfig=Shipping -build -cook -stage -pak -iostore -package -nodebuginfo -archive -archivedirectory="$PWD/dist" -unattended -nop4 -utf8output
rsync -a --delete assets/ --exclude=audio dist/Linux/FortyNights/assets/
cp docs/CREDITS.md dist/Linux/
rm -f dist/Linux/FortyNights/Binaries/Linux/*.{debug,sym} dist/Linux/Manifest_*.txt
