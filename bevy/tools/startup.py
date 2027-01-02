"""Linux/X11 smoke measurement. Run only on an isolated landscape display."""
import os
import subprocess
import sys
import time
from PIL import ImageGrab


def park_visible(screen):
    # Look for the cream opening panel, its teal action and text on the
    # dark header. A single fixed pixel may land on a glyph at another DPI.
    w, h = screen.size
    if w < 800 or h < 480:
        return False
    panel = screen.crop((w-366, 70, w-24, min(390, h))).resize((48, 48))
    header = screen.crop((w//2-160, 12, w//2+160, 46)).resize((80, 12))
    def pixels(region):
        return list(region.convert("RGB").getdata())
    right = pixels(panel)
    top = pixels(header)
    return (
        sum(r > 215 and g > 205 and b > 175 for r,g,b in right) >= 400
        and sum(r < 45 and g > 65 and b > 55 for r,g,b in right) >= 55
        and sum(max(rgb) < 115 for rgb in top) >= 240
        and sum(min(rgb) > 140 for rgb in top) >= 12
        # Exclude HUD, tutorial, cursor, panel and crosshair.
        and screen.crop((w//10, h//5, w*4//10, h*3//5)).getcolors(256) is None
    )


def main():
    display = os.environ["DISPLAY"]
    start = time.perf_counter()
    with subprocess.Popen([sys.argv[1]], env=dict(os.environ, COASTER_SHOT=sys.argv[2])) as game:
        while game.poll() is None:
            if park_visible(ImageGrab.grab(xdisplay=display)):
                print("first HUD + park (s)", round(time.perf_counter() - start, 3), flush=True)
                break
            time.sleep(0.03)
        else:
            raise RuntimeError("No complete frame observed")
        sys.exit(game.wait())


if __name__ == "__main__":
    main()
