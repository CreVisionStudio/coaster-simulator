import unittest
from PIL import Image
from startup import park_visible


class StartupTest(unittest.TestCase):
    def test_tutorial_on_black_target_does_not_count(self):
        frame = Image.new("RGB", (1280, 720))
        frame.putpixel((880, 80), (255, 255, 255))
        for i in range(400):
            frame.putpixel((100 + i, 570), (i % 256, i // 256, 0))
        self.assertFalse(park_visible(frame))
        for i in range(400):
            frame.putpixel((100 + i, 270), (i % 256, i // 256, 0))
        self.assertTrue(park_visible(frame))
