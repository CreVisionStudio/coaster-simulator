"""Check the final ZIP or signed APK against the runtime files used to build it."""
from pathlib import Path
from struct import unpack
import sys
from zipfile import ZipFile

from package import root, runtime_files


def check_lamps(stream, count):
    """Read only CV03 headers. Skip texture and geometry payloads."""
    def number():
        return unpack('<I', stream.read(4))[0]

    def texture():
        w, h, levels = unpack('<3I', stream.read(12))
        if not 1 <= levels <= max(w, h).bit_length():
            raise ValueError('Invalid mip count')
        stream.seek(sum(max(1, w >> i) * max(1, h >> i) * 4 for i in range(levels)), 1)

    if stream.read(4) != b'CV03':
        raise ValueError('Expected CV03 park')
    strides = [27]
    lamps = []
    while tag := number():
        if tag == 1:
            texture()
            flags = number()
            if flags > 3:
                raise ValueError('Invalid texture flags')
            strides.append(31 if flags & 1 else 27)
            for _ in range(flags.bit_count()):
                texture()
        elif tag == 2:
            part, tex, surface, vertices, indices = unpack('<5I', stream.read(20))
            if surface >> 16:
                if not vertices or not indices:
                    raise ValueError('Empty lamp mesh')
                lamps.append((part, surface >> 16))
            stream.seek(vertices * strides[tex] + indices * 4, 1)
        else:
            raise ValueError(f'Unexpected CV03 record {tag}')
    expected = [(i // 2 + 1, i + 1) for i in range(count)]
    if sorted(lamps) != expected:
        raise ValueError(f'Expected {expected}, found {lamps}')


def check_archive(path, data):
    prefix = 'assets/data/' if path.suffix.lower() == '.apk' else 'MochiCoasterOperator/data/'
    files = runtime_files(data)
    with ZipFile(path) as archive:
        names = archive.namelist()
        for relative in files:
            name = prefix + relative.as_posix()
            source = data / relative
            if names.count(name) != 1 or archive.getinfo(name).file_size != source.stat().st_size:
                raise ValueError(f'Missing, duplicate or wrong size: {name}')
            with archive.open(name) as actual, source.open('rb') as expected:
                while chunk := expected.read(1024 * 1024):
                    if actual.read(len(chunk)) != chunk:
                        raise ValueError(f'Content mismatch: {name}')
    print(f'Checked {len(files)} runtime files in {path.name}')


if __name__ == '__main__':
    data = root / 'data'
    for filename, count in [('park.bin', 12), ('park6.bin', 8)]:
        with (data / filename).open('rb') as stream:
            check_lamps(stream, count)
    check_archive(Path(sys.argv[1]), data)
