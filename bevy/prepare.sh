#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
work=$(mktemp -d)
export BAKE_DIR="$work"
godot --version | grep '^4\.8\.stable'
(cd .. && cp -a assets third_party *.gd *.uid *.tscn *.png* *.otf* project.godot "$work/")
cp tools/*.gd "$work/"
cp models/coach.glb "$work/"
python3 tools/adapt.py "$work"
sed 's/profile.gd/bake.gd/' ../benchmark/profile.tscn >"$work/bake.tscn"
sed -i 's@res://main.tscn@res://bake.tscn@' "$work/project.godot"
export XDG_DATA_HOME="$work/user"
export XDG_CONFIG_HOME="$work/config"
godot --headless --path "$work" --editor --import --quit
godot --headless --path "$work" --fixed-fps 60 --quit-after 3600 -- --quality=high | tee "$work/bake.log"
grep -q '^BAKED ' "$work/bake.log"
python3 tools/pack.py "$work"
mkdir -p data
cp -r "$work/sound" data/
cp "$work"/{temple.txt,speed[1-5].txt,track[1-5].txt,parts.txt,park.bin,park[1-7].bin} data/
cp ../font.otf data/
python3 tools/people.py
echo "Assets ready. Temporary files: $work"
