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

    def test_launch_uses_current_build_and_remembers_pg_bin(self):
        (self.root / "Cargo.toml").write_text(
            '[package]\nname="weather-shift"\nversion="0.1.0"\nedition="2021"\n')
        (self.root / "src").mkdir()
        (self.root / "src/main.rs").write_text(
            'fn main() { println!("listening address=127.0.0.1:12345"); std::thread::sleep(std::time::Duration::from_millis(500)); }')
        subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=self.root, check=True)
        subprocess.run(["git", "-c", "user.name=test", "-c", "user.email=test@example.org",
                        "commit", "-qm", "fixture", "--allow-empty"], cwd=self.root, check=True)
        stale = self.root / "target/debug/weather-shift"
        stale.parent.mkdir(parents=True)
        stale.write_text("#!/bin/sh\necho listening address=127.0.0.1:9999\n")
        old = stale.read_bytes()
        stale.chmod(0o755)
        self.env["CARGO_TARGET_DIR"] = str(self.root / "other")
        for name, body in (("initdb", 'cp "$(dirname "$2")/weather-shift" launched; mkdir "$2"'), ("pg_ctl", 'echo "$*" >> calls')):
            tool = self.bin / name
            tool.write_text(f"#!/bin/sh\n{body}\n")
            tool.chmod(0o755)
        result = self.invoke("launch")
        self.assertNotEqual((self.root / "launched").read_bytes(), old)
        self.assertEqual(result.returncode, 0, result.stderr)
        run = result.stdout.splitlines()[0].split("=")[1]
        self.env["PG_BIN"] = str(self.root / "missing")
        cleanup = self.invoke("cleanup", run)
        self.assertEqual(cleanup.returncode, 0, cleanup.stderr)
        self.assertIn("url=http://127.0.0.1:12345", result.stdout)
        self.assertIn("fast stop", (self.root / "calls").read_text())
