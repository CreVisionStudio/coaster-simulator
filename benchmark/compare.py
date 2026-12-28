"""Run on an idle, dedicated X display. Record visible startup and frame pacing."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import time
from statistics import mean, median
from math import ceil

from PIL import Image, ImageChops, ImageGrab, ImageStat


def summarize(times):
    if len(times) < 100 or min(times) <= 0:
        raise ValueError("need at least 100 positive frame intervals")
    slow = sorted(times, reverse=True)[:ceil(len(times) / 100)]
    return {"fps": 1e6 / mean(times), "low": 1e6 / mean(slow),
            "max_ms": max(times) / 1000}


def reduced(image):
    return image.convert("RGB").resize((80, 45), Image.Resampling.BOX)


def difference(a, b):
    return mean(ImageStat.Stat(ImageChops.difference(a, b)).mean)


def screen():
    image = ImageGrab.grab(xdisplay=os.environ["DISPLAY"])
    w, h = image.size
    if w < 1280 or h < 720:
        raise ValueError("display smaller than the benchmark window")
    return reduced(image.crop((w//2-640, h//2-360, w//2+640, h//2+360)))


def run(name, program, folder, frames, reference=None):
    env = dict(os.environ, PARK_FRAMES=str(frames))
    env.pop("PARK_SHOT", None)
    if reference is None:
        env["PARK_SHOT"] = str(folder / (name+".png"))
    elif difference(screen(), reference) < 8:
        raise RuntimeError("previous frame still visible")
    visible = None
    log = folder / (name+".log")
    with log.open("w") as out:
        start = time.perf_counter()
        with subprocess.Popen(program, stdout=out, stderr=out, env=env) as proc:
            try:
                while reference is not None and proc.poll() is None:
                    if difference(screen(), reference) < 3:
                        visible = time.perf_counter() - start
                        break
                    if time.perf_counter() - start > 300:
                        raise TimeoutError(name)
                    time.sleep(.01)
                if proc.wait(timeout=1800):
                    raise RuntimeError(f"{name} failed, see {log}")
            finally:
                if proc.poll() is None:
                    proc.terminate()
    text = log.read_text()
    times = json.loads(re.search(r"^FRAMES (.+)$", text, re.M)[1])
    count = int(re.search(r"^SURFACES (\d+)", text, re.M)[1])
    if len(times) != frames or count <= 0 or "ERROR:" in text:
        raise RuntimeError(f"invalid run, see {log}")
    if reference is None:
        img = Image.open(env["PARK_SHOT"])
        assert img.size == (1280, 720) and max(ImageStat.Stat(img).stddev) > 10
        return count, reduced(img)
    if visible is None:
        raise RuntimeError(f"{name}: no matching visible frame")
    result = dict(surfaces=count, startup_s=visible, **summarize(times))
    print(name, result, flush=True)
    return result


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("godot")
    parser.add_argument("bevy")
    parser.add_argument("folder", type=Path)
    parser.add_argument("--frames", type=int, default=100)
    parser.add_argument("--runs", type=int, default=3)
    args = parser.parse_args()
    folder = args.folder.resolve()
    folder.mkdir(exist_ok=True)
    programs = {"godot": [args.godot, "--audio-driver", "Dummy", "--disable-vsync"],
                "bevy": [args.bevy]}
    refs = {k: run(k, cmd, folder, 0) for k, cmd in programs.items()}
    assert refs["godot"][0] == refs["bevy"][0]
    error = difference(refs["godot"][1], refs["bevy"][1])
    print("Mean RGB difference (80x45):", error, flush=True)
    if error > 6:
        raise RuntimeError("inspect mismatched renders before comparing")
    results = {k: [] for k in programs}
    for i in range(args.runs):
        for k in list(programs)[::(-1)**i]:
            sample = run(f"{k}-{i}", programs[k], folder, args.frames, refs[k][1])
            assert sample["surfaces"] == refs[k][0]
            results[k].append(sample)
            (folder/"results.json").write_text(json.dumps(results, indent=2))
    for k, samples in results.items():
        print(k, {field: median(s[field] for s in samples) for field in samples[0]})


if __name__ == "__main__":
    main()
