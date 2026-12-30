import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import package


class PackageTest(unittest.TestCase):
    def test_windows_launchers(self):
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp) / "Coaster (test) & Space"
            binary = Path(temp) / "coaster-operator.exe"
            binary.write_bytes(b"stub")
            with patch.object(shutil, "copy2"), patch.object(shutil, "copytree"):
                package.stage(binary, folder)
            for name in ("start.cmd", "start-dx12.cmd", "start-compat.cmd"):
                script = (folder / name).read_bytes()
                self.assertEqual(script.replace(b"\r\n", b"").count(b"\n"), 0)
                self.assertIn(b'pushd "%~dp0"', script)
                self.assertIn(b"WGPU_BACKEND=dx12", script)
                compat = script.split(b'=="start-compat" (', 1)[1].split(b"\r\n)", 1)[0]
                self.assertIn(b'WGPU_BACKEND=dx12', compat)
                self.assertIn(b'COASTER_COMPAT=1', compat)
                self.assertIn(b"pause", script)
            if os.name == "nt":
                cmd = ["cmd.exe", "/d", "/c", "start.cmd"]
                missing = subprocess.run(cmd, cwd=folder, input=b"x", capture_output=True, timeout=10)
                self.assertEqual(missing.returncode, 2)
                for asset in ("park.bin", "font.otf"):
                    (folder / "data" / asset).touch()
                shutil.copy2(Path(os.environ["SystemRoot"]) / "System32" / "whoami.exe",
                             folder / binary.name)
                for name in ("start.cmd", "start-dx12.cmd", "start-compat.cmd"):
                    subprocess.run(cmd[:-1] + [name], cwd=folder, check=True, timeout=10)
