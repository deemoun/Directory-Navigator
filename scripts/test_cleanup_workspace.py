import json
from pathlib import Path
import os
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import cleanup_workspace as cleanup


class CleanupTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="dn-cleanup-test-")
        self.addCleanup(self.temp.cleanup)
        self.base = Path(self.temp.name).resolve()
        self.root = self.base / "workspace with spaces Ё"
        self.root.mkdir()
        (self.root / "Cargo.toml").write_text('[package]\nname="directory-navigator"\n')
        self.target = self.root / "target"
        self.release = self.target / "release"
        self.release.mkdir(parents=True)
        self.keep = self.release / cleanup.BINARY
        self.keep.write_bytes(b"current executable fixture")
        self.keep.chmod(0o755)
        for name in ("debug", "audio-validation", "release/deps"):
            path = self.target / name
            path.mkdir(parents=True)
            (path / "old.bin").write_bytes(b"old build")
        (self.root / "original-dn").mkdir()
        (self.root / "original-dn/DN.DOC").write_bytes(b"reference")
        self.trashed = self.base / "private fake Trash"
        self.trashed.mkdir()

    def execute(self, snapshot=None, trash=None, idle=lambda root: None):
        return cleanup.apply(snapshot or cleanup.plan(self.root), trash=trash or self.move_to_fake_trash,
                             verify=lambda path: "Directory Navigator 1.1.22", idle=idle)

    def move_to_fake_trash(self, stage):
        destination = self.trashed / stage.name
        stage.rename(destination)
        return destination

    def test_preview_does_not_move_anything(self):
        snapshot = cleanup.plan(self.root)
        names = {str(p.relative_to(self.target)) for p, _ in snapshot["candidates"]}
        self.assertEqual(names, {"debug", "audio-validation", str(Path("release/deps"))})
        self.assertEqual(list(self.trashed.iterdir()), [])
        self.assertTrue((self.target / "debug/old.bin").exists())

    def test_one_recoverable_bundle_keeps_binary_and_reference_sources(self):
        before = cleanup.fingerprint(self.keep)
        destination, version = self.execute()
        self.assertEqual(version, "Directory Navigator 1.1.22")
        self.assertEqual(cleanup.fingerprint(self.keep), before)
        self.assertEqual(list(self.target.iterdir()), [self.release])
        self.assertEqual(list(self.release.iterdir()), [self.keep])
        self.assertEqual((destination / "debug/old.bin").read_bytes(), b"old build")
        self.assertEqual((destination / "release/deps/old.bin").read_bytes(), b"old build")
        receipt = json.loads((destination / cleanup.RECEIPT).read_text())
        self.assertEqual(receipt["kept_sha256"], before[0])
        self.assertEqual((self.root / "original-dn/DN.DOC").read_bytes(), b"reference")

    def test_trash_failure_rolls_back_without_permanent_deletion(self):
        def fail(stage):
            raise OSError("Trash unavailable")
        with self.assertRaisesRegex(OSError, "Trash unavailable"):
            self.execute(trash=fail)
        self.assertEqual((self.target / "debug/old.bin").read_bytes(), b"old build")
        self.assertEqual((self.release / "deps/old.bin").read_bytes(), b"old build")
        self.assertFalse(list(self.target.glob(cleanup.PREFIX + "*")))

    def test_rollback_preserves_concurrent_outputs_and_staged_originals(self):
        def collision(stage):
            (self.target / "debug").mkdir()
            (self.target / "debug/new.bin").write_bytes(b"new output")
            raise OSError("Trash unavailable")
        with self.assertRaises(OSError):
            self.execute(trash=collision)
        self.assertEqual((self.target / "debug/new.bin").read_bytes(), b"new output")
        bundle, = self.target.glob(cleanup.PREFIX + "*")
        self.assertEqual((bundle / "debug/old.bin").read_bytes(), b"old build")
        with self.assertRaisesRegex(ValueError, "earlier cleanup"):
            cleanup.plan(self.root)

    def test_unconfirmed_native_result_is_not_replayed(self):
        calls = []
        def unconfirmed(stage):
            calls.append(stage)
            self.move_to_fake_trash(stage)
            raise subprocess.TimeoutExpired("native Trash", 60)
        with self.assertRaises(subprocess.TimeoutExpired):
            self.execute(trash=unconfirmed)
        self.assertEqual(len(calls), 1)
        self.assertEqual(len(list(self.trashed.iterdir())), 1)
        self.assertTrue(self.keep.exists())

    def test_changed_binary_or_candidate_stops_before_staging(self):
        snapshot = cleanup.plan(self.root)
        self.keep.write_bytes(b"new executable")
        with self.assertRaisesRegex(ValueError, "executable changed"):
            self.execute(snapshot=snapshot)
        self.assertTrue((self.target / "debug/old.bin").exists())
        snapshot = cleanup.plan(self.root)
        (self.target / "debug").rename(self.target / "elsewhere")
        with self.assertRaises(FileNotFoundError):
            self.execute(snapshot=snapshot)

    def test_busy_build_stops_without_moving_outputs(self):
        def busy(root):
            raise ValueError("Stop build")
        with self.assertRaisesRegex(ValueError, "Stop build"):
            self.execute(idle=busy)
        self.assertTrue((self.target / "debug/old.bin").exists())

    def test_second_cleanup_has_no_outputs_and_does_not_call_trash(self):
        self.execute()
        with patch.object(cleanup, "trash_macos", side_effect=AssertionError("must not run")):
            destination, _ = self.execute(trash=lambda stage: self.fail("Nothing should be trashed"))
        self.assertIsNone(destination)

    def test_wrong_project_missing_binary_and_reserved_receipt_are_refused(self):
        (self.root / "Cargo.toml").write_text('[package]\nname="other"\n')
        with self.assertRaises(ValueError):
            cleanup.plan(self.root)
        (self.root / "Cargo.toml").write_text('[package]\nname="directory-navigator"\n')
        (self.target / cleanup.RECEIPT).write_text("existing")
        with self.assertRaisesRegex(ValueError, "receipt"):
            cleanup.plan(self.root)
        (self.target / cleanup.RECEIPT).unlink()
        self.keep.unlink()
        with self.assertRaises(FileNotFoundError):
            cleanup.plan(self.root)

    @unittest.skipUnless(os.name == "posix", "Private symlink fixtures use Unix symlink permissions")
    def test_links_are_not_followed_and_linked_target_or_binary_is_refused(self):
        outside = self.base / "outside"
        outside.mkdir()
        (outside / "keep").write_bytes(b"unrelated")
        (self.target / "linked-output").symlink_to(outside, target_is_directory=True)
        destination, _ = self.execute()
        self.assertTrue((destination / "linked-output").is_symlink())
        self.assertEqual((outside / "keep").read_bytes(), b"unrelated")
        self.keep.unlink()
        self.keep.symlink_to(outside / "keep")
        with self.assertRaises(ValueError):
            cleanup.plan(self.root)
        self.release.rename(self.target / "saved-release")
        self.release.symlink_to(self.target / "saved-release", target_is_directory=True)
        with self.assertRaises(ValueError):
            cleanup.plan(self.root)

    def test_process_check_detects_builds_and_allows_preserved_dn(self):
        from types import SimpleNamespace
        kept = f"123 dn {self.keep}\n"
        with patch.object(cleanup.subprocess, "run", return_value=SimpleNamespace(stdout=kept)):
            cleanup.check_idle(self.root)
        for row in ["42 rustc rustc --crate-name example", f"43 python3 python3 {self.root}/scripts/package_ppa.py", f"44 tests {self.target}/debug/tests"]:
            with patch.object(cleanup.subprocess, "run", return_value=SimpleNamespace(stdout=row)):
                with self.assertRaisesRegex(ValueError, "Stop build/test"):
                    cleanup.check_idle(self.root)

    def test_native_backend_uses_literal_paths_bounded_child_and_validated_receipt(self):
        from types import SimpleNamespace
        source = self.root / "quotes ' and \" and Ё"
        destination = self.trashed / "bundle"
        with patch.object(cleanup.sys, "platform", "darwin"), patch.object(
            cleanup.subprocess, "run", return_value=SimpleNamespace(stdout=json.dumps({"path": str(destination)}))
        ) as run:
            self.assertEqual(cleanup.trash_macos(source), destination)
            self.assertEqual(run.call_args.args[0][-1], str(source))
            self.assertEqual(run.call_args.kwargs["timeout"], 60)
            self.assertNotIn("shell", run.call_args.kwargs)
        with patch.object(cleanup.sys, "platform", "darwin"), patch.object(
            cleanup.subprocess, "run", return_value=SimpleNamespace(stdout='{"path":"relative"}')
        ):
            with self.assertRaisesRegex(ValueError, "absolute destination"):
                cleanup.trash_macos(source)
        with patch.object(cleanup.sys, "platform", "linux"), patch.object(cleanup.subprocess, "run") as run:
            with self.assertRaises(ValueError):
                cleanup.trash_macos(source)
            run.assert_not_called()


if __name__ == "__main__":
    unittest.main()
