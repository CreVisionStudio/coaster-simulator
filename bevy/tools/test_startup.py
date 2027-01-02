import unittest
from PIL import Image, ImageDraw
from startup import park_visible


class StartupTest(unittest.TestCase):
    def test_opening_requires_both_ui_and_rendered_park(self):
        for w, h in [(960, 540), (1280, 720)]:
            with self.subTest(width=w):
                frame = Image.new("RGB", (w, h))
                draw = ImageDraw.Draw(frame)
                draw.rectangle((w-365, 75, w-25, 380), fill="#faf3e7")
                draw.rectangle((w-350, 280, w-40, 314), fill="#086558")
                draw.rectangle((w//2-80, 26, w//2+80, 33), fill="white")
                for i in range(400):
                    frame.putpixel((50+i, h-60), (i % 256, i // 256, 0))
                self.assertFalse(park_visible(frame))
                for i in range(400):
                    frame.putpixel((w//10+i%200, h//3+i//200), (i % 256, i // 256, 0))
                self.assertTrue(park_visible(frame))
                draw.rectangle((0, 0, w, 50), fill="black")
                self.assertFalse(park_visible(frame))
