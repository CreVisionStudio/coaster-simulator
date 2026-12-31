from io import BytesIO
from pathlib import Path
from struct import pack
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch
from zipfile import ZipFile

from check_data import check_archive, check_lamps


class DataTest(unittest.TestCase):
    def test_lamp_pairs(self):
        def park(pairs):
            data = b'CV03'
            for car, seat in pairs:
                data += pack('<6I', 2, car, 0, seat << 16, 3, 3) + bytes(3 * 27 + 12)
            return BytesIO(data + bytes(4))

        check_lamps(park([(1, 2), (1, 1)]), 2)
        for pairs in ([], [(1, 1)], [(1, 1), (1, 1)], [(1, 1), (2, 2)]):
            with self.assertRaises(ValueError):
                check_lamps(park(pairs), 2)

    @patch('check_data.runtime_files', return_value=[Path('park.bin')])
    def test_rejects_stale_bytes_even_with_same_size(self, _):
        with TemporaryDirectory() as tmp:
            data = Path(tmp)
            (data / 'park.bin').write_bytes(b'new')
            for suffix, folder in [('.apk', 'assets'), ('.zip', 'MochiCoasterOperator')]:
                path = data / ('test' + suffix)
                for content in [b'new', b'old']:
                    with ZipFile(path, 'w') as archive:
                        archive.writestr(folder + '/data/park.bin', content)
                    if content == b'new':
                        check_archive(path, data)
                    else:
                        with self.assertRaises(ValueError):
                            check_archive(path, data)
