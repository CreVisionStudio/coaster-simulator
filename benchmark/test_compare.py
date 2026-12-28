import unittest
from compare import summarize


class TimingTests(unittest.TestCase):
    def test_outlier(self):
        result = summarize([10000] * 99 + [50000])
        self.assertAlmostEqual(result["fps"], 100/1.04)
        self.assertEqual(result["low"], 20)
        self.assertEqual(result["max_ms"], 50)

    def test_insufficient(self):
        with self.assertRaises(ValueError):
            summarize([1000] * 99)

    def test_uneven_frame_count(self):
        self.assertEqual(summarize([5000]*99+[10000,30000])["low"],50)
