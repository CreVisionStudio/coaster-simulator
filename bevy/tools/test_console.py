"""Check both the packaged texture and the generator against clipping."""
from pathlib import Path
import unittest

import numpy as np
from PIL import Image

from console import atlas


class ConsoleTest(unittest.TestCase):
    def test_readable_separate_cells(self):
        packed = Path(__file__).resolve().parents[1]/"src"/"console.png"
        with Image.open(packed) as saved:
            for sheet in (saved, atlas()):
                self.assertEqual(sheet.size, (2048, 2040))
                cells = np.asarray(sheet)[:, :, 1].reshape(17, 120, 4, 512)
                cells = cells.transpose(0, 2, 1, 3).reshape(68, 120, 512)
                ink = cells > 150
                self.assertTrue(ink.any(axis=(1, 2)).all())
                self.assertFalse(ink[:, [0, -1], :].any())
                self.assertFalse(ink[:, :, [0, -1]].any())
                self.assertEqual(len({tile.tobytes() for tile in ink}), 68)
