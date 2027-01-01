import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


class VerifyApp(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.script = self.root / "verify-app.sh"
        source = Path(__file__).resolve().parents[1] / ".agents/skills/verify-weather-shift/scripts"
        shutil.copy(source / self.script.name, self.script)
        subprocess.run(["git", "init", "-q"], cwd=self.root, check=True)
        self.bin = self.root / "pg bin"
        self.bin.mkdir()
        self.env = dict(os.environ, PG_BIN=str(self.bin))

    def invoke(self, *args):
        return subprocess.run(["bash", self.script, *args], cwd=self.root, env=self.env,
                              capture_output=True, text=True, timeout=90)

    def test_cleanup_preserves_state_on_unknown_status(self):
        state = self.root / "target/verification/example/state"
        ctl = self.bin / "pg_ctl"
        for status in (127, 1, 4, 3):
            with self.subTest(status=status):
                (state / "pg").mkdir(parents=True, exist_ok=True)
                if status != 127:
                    ctl.write_text(f"#!/bin/sh\nexit {status}\n")
                    ctl.chmod(0o755)
                result = self.invoke("cleanup", "example")
                self.assertEqual(result.returncode == 0, status == 3, result.stderr)
                self.assertEqual(state.exists(), status != 3)
