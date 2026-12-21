"""Windows regression tests for isolated, collision-safe physical sessions."""

from __future__ import annotations

import concurrent.futures
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import unittest


REPOSITORY_ROOT = Path(__file__).resolve().parents[3]
LAUNCHER = REPOSITORY_ROOT / "tools" / "audio-validation" / "launch_physical_session.ps1"
POWERSHELL = shutil.which("powershell.exe") or shutil.which("powershell")


@unittest.skipUnless(os.name == "nt" and POWERSHELL, "requires Windows PowerShell")
class PhysicalSessionLauncherTests(unittest.TestCase):
    def test_parallel_prepare_sessions_reserve_unique_paths_without_shared_files(self) -> None:
        with tempfile.TemporaryDirectory(prefix="SAYT-Parallel-Physical-") as temporary_directory:
            session_parent = Path(temporary_directory) / "sessions"
            session_parent.mkdir()

            def prepare_session(_: int) -> tuple[str, Path]:
                result = subprocess.run(
                    [
                        POWERSHELL,
                        "-NoLogo",
                        "-NoProfile",
                        "-NonInteractive",
                        "-ExecutionPolicy",
                        "Bypass",
                        "-File",
                        str(LAUNCHER),
                        "-PrepareOnly",
                        "-ApplicationPath",
                        str(session_parent / "test-only-no-application.exe"),
                        "-SessionRootParent",
                        str(session_parent),
                    ],
                    check=False,
                    capture_output=True,
                    text=True,
                    timeout=180,
                )
                self.assertEqual(
                    result.returncode,
                    0,
                    msg=f"Launcher failed. stdout:\n{result.stdout}\nstderr:\n{result.stderr}",
                )
                match = re.search(
                    r"Prepared physical acceptance session:\s*(.+)", result.stdout
                )
                self.assertIsNotNone(match, msg=result.stdout)
                return result.stdout, Path(match.group(1).strip())

            with concurrent.futures.ThreadPoolExecutor(max_workers=3) as executor:
                sessions = list(executor.map(prepare_session, range(3)))

            roots = [session_root.resolve() for _, session_root in sessions]
            self.assertEqual(len(set(roots)), len(roots), "sessions must have distinct roots")
            self.assertEqual(
                list(session_parent.glob("*.reserve")),
                [],
                "successful reservation files must be released",
            )

            all_session_files: set[Path] = set()
            expected_head: str | None = None
            for _, session_root in sessions:
                self.assertTrue(session_root.is_dir())
                metadata_path = session_root / "session.json"
                metadata = json.loads(metadata_path.read_text(encoding="utf-8-sig"))
                self.assertEqual(metadata["fixtureVerification"], "ALL CHECKS PASSED")
                self.assertRegex(metadata["applicationSourceTreeHash"], r"^[0-9a-f]{64}$")
                self.assertEqual(metadata["fixtureDirectory"], str(session_root / "fixtures"))
                manifest_path = Path(metadata["fixtureManifestPath"])
                self.assertEqual(manifest_path.parent, session_root / "fixtures")
                self.assertTrue(manifest_path.is_file())
                self.assertTrue(Path(metadata["stdoutLog"]).is_relative_to(session_root))
                self.assertTrue(Path(metadata["stderrLog"]).is_relative_to(session_root))
                if expected_head is None:
                    expected_head = metadata["gitHeadSha"]
                self.assertEqual(metadata["gitHeadSha"], expected_head)

                current_session_files = {path.resolve() for path in session_root.rglob("*") if path.is_file()}
                self.assertTrue(current_session_files.isdisjoint(all_session_files))
                all_session_files.update(current_session_files)

            self.assertEqual(len(list(session_parent.glob("SAYT-M1-Physical-*"))), 3)


if __name__ == "__main__":
    unittest.main()
