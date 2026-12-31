from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from zipfile import ZipFile

from notices import check_archive, check_ui_literals


class NoticeTest(unittest.TestCase):
    def test_archive_checks_contents_and_membership(self):
        with TemporaryDirectory() as temp:
            root = Path(temp)
            (root / 'third_party/licenses').mkdir(parents=True)
            docs = ['LICENSE-OFL.txt', 'THIRD_PARTY.md', 'third_party/licenses/demo.txt']
            for name in docs:
                (root / name).write_bytes(b'notice')
            archive = root / 'game.zip'
            for state in ('valid', 'missing', 'altered'):
                with ZipFile(archive, 'w') as z:
                    for name in docs:
                        data = b'notice'
                        if name == docs[-1]:
                            if state == 'missing':
                                continue
                            if state == 'altered':
                                data = b'truncated'
                        z.writestr('MochiCoasterOperator/' + name, data)
                if state == 'valid':
                    check_archive(root, archive)
                else:
                    with self.assertRaises(ValueError):
                        check_archive(root, archive)

    def test_ui_glyphs(self):
        with TemporaryDirectory() as temp:
            src = Path(temp)
            path = src / 'decor.rs'
            path.write_text('let label = "30度"; // "°"', encoding='utf-8')
            check_ui_literals(src, {ord('度')})
            path.write_text('let label = "30°";', encoding='utf-8')
            with self.assertRaisesRegex(ValueError, 'decor.rs:1: font.otf lacks °'):
                check_ui_literals(src, {ord('度')})
