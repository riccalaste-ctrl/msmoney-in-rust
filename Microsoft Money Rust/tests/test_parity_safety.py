import contextlib
import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import golden
import parity_runner


class OriginalProcessSafetyTests(unittest.TestCase):
    def test_existing_money_is_never_terminated(self):
        result = subprocess.CompletedProcess([], 0, '"msmoney.exe","4321","Console","1","1 K"\n', '')
        with mock.patch.object(golden.subprocess, "run", return_value=result), \
             mock.patch.object(golden.subprocess, "Popen") as start:
            with self.assertRaisesRegex(RuntimeError, "già aperto"):
                golden.open_money(Path("unused.mny"))
            start.assert_not_called()

    def test_process_listing_failure_fails_closed(self):
        with mock.patch.object(golden.subprocess, "run", side_effect=subprocess.CalledProcessError(1, "tasklist")):
            with self.assertRaises(subprocess.CalledProcessError):
                golden.ensure_no_money()

    def test_cleanup_kills_only_owned_process_after_timeout(self):
        proc = mock.Mock()
        proc.poll.return_value = None
        proc.wait.side_effect = [subprocess.TimeoutExpired("money", 5), 0]
        with mock.patch.object(golden.u, "PostMessageW") as post:
            golden.cleanup(proc, 123)
        post.assert_called_once_with(123, golden.WM_CLOSE, 0, 0)
        proc.kill.assert_called_once_with()
        self.assertEqual(proc.wait.call_count, 2)

    def test_archive_copy_does_not_modify_source_or_mirror(self):
        with tempfile.TemporaryDirectory(dir=ROOT / ".parity") as folder:
            base = Path(folder)
            source = base / "reference.mny"
            source.write_bytes(b"source")
            pristine = base / "pristine.mny"
            pristine.write_bytes(b"pristine")
            workdir = base / "work"
            workdir.mkdir()
            with mock.patch.object(golden, "MIRROR", source), \
                 mock.patch.object(golden, "PRISTINE", pristine), \
                 mock.patch.object(golden, "REFERENCE_SHA", golden.sha256_file(pristine)):
                with self.assertRaises(SystemExit):
                    golden.prepare_archive(source, workdir)
                self.assertEqual(source.read_bytes(), b"source")
                copy, digest = golden.prepare_archive(pristine, workdir)
                copy.write_bytes(b"changed by Money")
                self.assertEqual(pristine.read_bytes(), b"pristine")
                self.assertEqual(digest, golden.sha256_file(pristine))

    def test_single_rgb_channel_difference_is_counted(self):
        with tempfile.TemporaryDirectory(dir=ROOT / ".parity") as folder:
            a, b = Path(folder) / "a.png", Path(folder) / "b.png"
            Image.new("RGB", (10, 10), (0, 0, 0)).save(a)
            img = Image.new("RGB", (10, 10), (0, 0, 0))
            img.putpixel((3, 4), (0, 0, 1))
            img.save(b)
            self.assertEqual(golden.image_diff_stats(a, b), (1, 1.0, (3, 4, 4, 5)))


class ParityEvidenceTests(unittest.TestCase):
    def test_l1_rejects_missing_control_identity_or_state(self):
        partial = {"elements": [{"type": "Button", "name": "OK"}]}
        self.assertEqual(parity_runner.tree_signature(partial), [])
        complete = {"elements": [{"type": "Button", "id": 1, "name": "OK",
                                   "rect": [1, 2, 3, 4], "enabled": True}]}
        self.assertTrue(parity_runner.tree_diff(complete, complete)["pass"])
        self.assertEqual(parity_runner.tree_signature({"elements": []}), [])

    def test_l2_rejects_empty_snapshot(self):
        with tempfile.TemporaryDirectory(dir=ROOT / ".parity") as folder:
            replica = Path(folder) / "replica.json"
            replica.write_text('{"persisted": {}}', encoding="utf-8")
            self.assertEqual(parity_runner.compare_state({"persisted": {}}, replica)["status"], "blocked")

    def test_full_comparison_rejects_different_image_sizes(self):
        with tempfile.TemporaryDirectory(dir=ROOT / ".parity") as folder:
            base = Path(folder)
            ref, runs = base / "ref", base / "runs"
            record = ref / "demo__1"
            record.mkdir(parents=True)
            (record / "state.json").write_text(json.dumps({"reachable": True, "persisted": {"id": 1}}), encoding="utf-8")
            (record / "steps.json").write_text("{}", encoding="utf-8")
            tree = {"source": "uia-live", "elements": [{"type": "Button", "id": 1, "name": "OK", "rect": [1, 2, 3, 4], "enabled": True}]}
            (record / "tree.json").write_text(json.dumps(tree), encoding="utf-8")
            replica_tree, replica_state, replica_shot = base / "tree.json", base / "state.json", base / "replica.png"
            replica_tree.write_text(json.dumps(tree), encoding="utf-8")
            replica_state.write_text(json.dumps({"persisted": {"id": 1}}), encoding="utf-8")
            Image.new("RGB", (10, 10), "white").save(record / "shot.png")
            Image.new("RGB", (11, 10), "white").save(replica_shot)
            with mock.patch.object(parity_runner, "REF", ref), mock.patch.object(parity_runner, "RUNS", runs), contextlib.redirect_stdout(io.StringIO()):
                for invalid in (100.0, -1.0, float("nan"), float("inf")):
                    self.assertEqual(parity_runner.compare("demo:1", replica_shot, replica_tree, replica_state, invalid), 2)
                self.assertEqual(parity_runner.compare("demo:1", replica_shot, replica_tree, replica_state, 0.5), 1)
                report = json.loads((runs / "demo__1-parity.json").read_text(encoding="utf-8"))
                self.assertEqual(report["layers"]["L3"]["status"], "fail")
                Image.new("RGB", (10, 10), "white").save(replica_shot)
                self.assertEqual(parity_runner.compare("demo:1", replica_shot, replica_tree, replica_state, 0.5), 0)
                self.assertTrue(parity_runner.complete_report("demo:1", record))
                report_path = runs / "demo__1-parity.json"
                report = json.loads(report_path.read_text(encoding="utf-8"))
                for threshold, percent in [(100.0, 0.0), (0.5, 0.6), (float("nan"), 0.0), (0.5, float("nan"))]:
                    with self.subTest(threshold=threshold, percent=percent):
                        altered = json.loads(json.dumps(report))
                        altered["threshold"] = threshold
                        altered["layers"]["L3"]["percent"] = percent
                        report_path.write_text(json.dumps(altered), encoding="utf-8")
                        self.assertFalse(parity_runner.complete_report("demo:1", record))
                report_path.write_text(json.dumps(report), encoding="utf-8")
                replica_state.write_text(json.dumps({"persisted": {"id": 2}}), encoding="utf-8")
                self.assertFalse(parity_runner.complete_report("demo:1", record))


if __name__ == "__main__":
    unittest.main()
