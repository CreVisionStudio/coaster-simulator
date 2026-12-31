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

    @patch('package.runtime_files', return_value=[])
    def test_desktop_executables_and_launchers(self, _):
        import package
        from check_data import check_desktop
        import os
        for suffix in (('.exe',) if os.name == 'nt' else ('.exe', '')):
            with TemporaryDirectory() as tmp:
                binary = Path(tmp) / ('coaster-operator' + suffix)
                binary.write_bytes(b'new')
                binary.chmod(0o755)
                folder = Path(tmp) / 'MochiCoasterOperator'
                package.stage(binary, folder)
                script = folder / ('start.cmd' if suffix else 'start.sh')

                def verify(conflict=False):
                    with ZipFile(Path(tmp) / 'test.zip', 'w') as archive:
                        for f in folder.iterdir():
                            if f.is_file():
                                archive.write(f, folder.name + '/' + f.name)
                        if conflict:
                            archive.writestr(folder.name + '/' + binary.name.upper(), b'old')
                    with ZipFile(Path(tmp) / 'test.zip') as archive:
                        check_desktop(archive, binary)

                verify()
                if suffix:
                    with self.assertRaisesRegex(ValueError, 'Conflicting'):
                        verify(conflict=True)
                else:
                    script.chmod(0o644)
                    with self.assertRaisesRegex(ValueError, 'permission'):
                        verify()
                    script.chmod(0o755)
                staged = folder / binary.name
                staged.write_bytes(b'old')
                with self.assertRaisesRegex(ValueError, 'Content mismatch'):
                    verify()
                staged.unlink()
                with self.assertRaisesRegex(ValueError, 'Missing'):
                    verify()
                staged.write_bytes(b'new')
                staged.chmod(0o755)
                script.unlink()
                with self.assertRaisesRegex(ValueError, 'launcher'):
                    verify()
