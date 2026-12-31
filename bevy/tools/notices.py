"""Check local asset notices and the final desktop archive. No network needed."""
import re
import sys
from pathlib import Path
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[2]


def check_ui_literals(src, cmap):
    """Screen ordinary single-line Rust literals for missing non-ASCII glyphs."""
    tokens = re.compile(r'//.*|"(?:[^"\\]|\\.)*"')
    for path in sorted(src.rglob('*.rs')):
        for number, line in enumerate(path.read_text(encoding='utf-8').splitlines(), 1):
            for token in tokens.findall(line):
                if token.startswith('//'):
                    break
                missing = sorted({c for c in token if ord(c) > 127 and ord(c) not in cmap})
                if missing:
                    raise ValueError(f'{path}:{number}: font.otf lacks {"".join(missing)}')


def check_sources(root):
    from fontTools.ttLib import TTFont

    ofl = (root / 'LICENSE-OFL.txt').read_text(encoding='utf-8')
    for name in ('font.otf', 'font_sign.otf'):
        with TTFont(root / name) as font:
            if name == 'font.otf':
                check_ui_literals(root / 'bevy/src', font.getBestCmap())
            copyright_text = font['name'].getDebugName(0)
            if not copyright_text or copyright_text not in ofl:
                raise ValueError(f'{name}: missing embedded copyright in LICENSE-OFL.txt')
    licenses = root / 'third_party/licenses'
    mit = (licenses / 'microsoft-rocketbox-LICENSE.txt').read_text(encoding='utf-8')
    for text in ('Copyright (c) 2020 Microsoft', 'Permission is hereby granted',
                 'THE SOFTWARE IS PROVIDED "AS IS"'):
        if text not in mit:
            raise ValueError(f'Incomplete Rocketbox notice: {text}')
    links = re.compile(r'https://ambientcg\.com/a/[A-Za-z0-9]+')
    listed = set(links.findall((root / 'THIRD_PARTY.md').read_text(encoding='utf-8')))
    documented = set()
    for path in licenses.glob('ambientcg-*.txt'):
        documented.update(links.findall(path.read_text(encoding='utf-8')))
    if not listed or listed != documented:
        raise ValueError(f'ambientCG source mismatch: {sorted(listed ^ documented)}')


def check_archive(root, path):
    sources = [root / 'LICENSE-OFL.txt', root / 'THIRD_PARTY.md',
               *sorted((root / 'third_party/licenses').glob('*.txt'))]
    with ZipFile(path) as archive:
        for source in sources:
            member = 'MochiCoasterOperator/' + source.relative_to(root).as_posix()
            if archive.namelist().count(member) != 1 or archive.read(member) != source.read_bytes():
                raise ValueError(f'Missing, duplicate or altered notice: {member}')


if __name__ == '__main__':
    if len(sys.argv) == 1:
        check_sources(ROOT)
    else:
        check_archive(ROOT, sys.argv[1])
