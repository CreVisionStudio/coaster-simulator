#!/usr/bin/env bash
# Separate copy: never install the benchmark driver into the user's game.
set -euo pipefail
cd "$(dirname "$0")"
here=$PWD
out=${1:-"$here/out"}
mkdir -p "$out"
out=$(realpath "$out")
work=$(mktemp -d)
echo "Isolated project: $work"
godot --version | grep '^4\.8\.stable'
(
  cd ..
  cp -a assets third_party *.gd *.uid *.tscn *.png* *.otf* project.godot export_presets.cfg "$work/"
)
cp capture.gd profile.gd profile.tscn "$work/"
sed -i 's@res://main.tscn@res://profile.tscn@' "$work/project.godot"
godot --headless --path "$work" --editor --import --quit
godot --headless --path "$work" --export-release 'Linux (x86_64)' "$out/profile.x86_64"
godot --headless --path "$here/godot" --export-release 'Linux (x86_64)' "$out/replay.x86_64"
export PARK_FILE="$out/park.bin"
export XDG_DATA_HOME="$work/user"
unset PARK_CAPTURE
"$out/profile.x86_64" --headless --fixed-fps 60 -- --quality=high | tee "$out/profile.log"
test "$(grep -c '^STEP ' "$out/profile.log")" -eq 18
PARK_CAPTURE=management godot --headless --path "$work" --resolution 1280x720 --fixed-fps 60 -- --quality=high | tee "$out/capture.log"
grep -q '^CAPTURE ' "$out/capture.log"
test -s "$PARK_FILE.tsv"
python3 batch.py "$PARK_FILE" "$out/ready.bin"
