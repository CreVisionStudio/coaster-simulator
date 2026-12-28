"""Linux/X11 smoke measurement. Run only on an isolated 1280x720 display."""
import os
import subprocess
import sys
import time
from PIL import ImageGrab

display = os.environ["DISPLAY"]
start = time.perf_counter()
with subprocess.Popen([sys.argv[1]], env=dict(os.environ, COASTER_SHOT=sys.argv[2])) as game:
    while game.poll() is None:
        screen = ImageGrab.grab(xdisplay=display)
        # Light menu panel, dark HUD and varied scenery. Ignore the clear frame.
        r,g,b = screen.getpixel((880,80))
        if r>210 and g>200 and b>175 and max(screen.getpixel((570,18)))<130 and screen.crop((100,200,740,640)).getcolors(256) is None:
            print("first HUD + park (s)",round(time.perf_counter()-start,3),flush=True)
            break
        time.sleep(0.03)
    else:
        raise RuntimeError("No complete frame observed")
    sys.exit(game.wait())
