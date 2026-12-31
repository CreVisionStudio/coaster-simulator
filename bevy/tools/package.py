"""Stage a standalone desktop distribution. Only ship known runtime files."""
import argparse
import shutil
from pathlib import Path

root = Path(__file__).resolve().parents[1]


LINUX_START = '#!/bin/sh\nset -eu\ncd "$(dirname "$0")"\nexec ./coaster-operator "$@"\n'


def runtime_files(data):
    paths = ['font.otf', 'parts.txt','temple.txt','park.bin',
             'people/female.pose','people/male.pose']
    paths += [f'park{i}.bin' for i in range(1,8)]
    paths += [f'{kind}{i}.txt' for kind in ('speed','track') for i in range(1,6)]
    paths += [f'people/{i}.skin' for i in range(30)]
    clips = sorted((data/'sound').glob('*.wav'))
    if not clips:
        raise FileNotFoundError('No audio files in data/sound')
    paths += [p.relative_to(data) for p in clips]
    return [Path(name) for name in paths]


def stage(binary, output):
    windows = binary.suffix.lower() == '.exe'
    data = root/'data'
    output.mkdir(parents=True, exist_ok=False)
    for name in runtime_files(data):
        dest = output/'data'/name
        dest.parent.mkdir(parents=True, exist_ok=True)
        # Tracks without speed zones still require an empty table.
        if not (data/name).stat().st_size and not Path(name).match("speed[1-5].txt"):
            raise ValueError(f'Empty asset: {name}')
        shutil.copy2(data/name,dest)
    shutil.copy2(binary,output/binary.name)
    shutil.copytree(root.parent/'third_party/licenses',output/'third_party/licenses')
    for doc in (root/'README.md', root.parent/'THIRD_PARTY.md', root.parent/'LICENSE-OFL.txt'):
        shutil.copy2(doc,output/doc.name)
    if windows:
        launcher = (root/'start.cmd').read_text(encoding='ascii')
        for name in ('start.cmd', 'start-dx12.cmd', 'start-compat.cmd'):
            (output/name).write_text(launcher, encoding='ascii', newline='\r\n')
    else:
        start = output/'start.sh'
        start.write_text(LINUX_START, encoding="ascii", newline="\n")
        start.chmod(0o755)


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('binary', type=Path)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    stage(args.binary, args.output)
