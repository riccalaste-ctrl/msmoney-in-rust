import argparse
import contextlib
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock

import translate_batch as batch


class PilotTests(unittest.TestCase):
    def record(self, address="2a1b49c6"):
        return {
            "address": address, "name": "FUN_" + address, "callees": [],
            "decompiled": f"void __thiscall FUN_{address}(void *this,undefined4 *param_1)\n"
                "{ *param_1 = *(undefined4 *)((int)this + 0x40); "
                "param_1[1] = *(undefined4 *)((int)this + 0x44); return; }",
        }

    def test_matching_requires_exact_signature_and_body(self):
        record = self.record()
        self.assertEqual(batch.copy_pair_spec(record), (0x40, 0x44))
        for fragment in ("param_1[1]", "__thiscall", "return;"):
            altered = dict(record, decompiled=record["decompiled"].replace(fragment, "unexpected"))
            self.assertIsNone(batch.copy_pair_spec(altered))
        self.assertIsNone(batch.copy_pair_spec(dict(record, callees=["12345678"])))
        self.assertIsNone(batch.copy_pair_spec(dict(record, name="Unwind_" + record["address"])))
        self.assertIsNone(batch.copy_pair_spec(dict(record, thunk=True)))
        self.assertIsNone(batch.copy_pair_spec(dict(record, address="00000000")))
        self.assertIsNone(batch.copy_pair_spec(dict(record, decompiled=record["decompiled"].replace("0x40", "0x1001"))))

    def test_scalar_patterns_match_only_exact_signatures(self):
        address = "12345678"
        def candidate(text):
            return {"address": address, "name": "FUN_" + address, "callees": [], "decompiled": text}
        getter = candidate("undefined4 __fastcall FUN_12345678(int param_1) { return *(undefined4 *)(param_1 + 0x6b); }")
        setter = candidate("void __thiscall FUN_12345678(void *this,undefined4 param_1) { *(undefined4 *)((int)this + 0xcc) = param_1; return; }")
        constant = candidate("undefined4 FUN_12345678(void) { return 0xffffffff; }")
        self.assertEqual(batch.scalar_spec(getter), ("getter", 0x6b))
        self.assertEqual(batch.scalar_spec(setter), ("setter", 0xcc))
        self.assertEqual(batch.scalar_spec(constant), ("constant", 0xffffffff))
        self.assertIsNone(batch.scalar_spec(dict(getter, decompiled=getter["decompiled"].replace("undefined4 *)(param_1", "short *)(param_1"))))
        self.assertIsNone(batch.scalar_spec(dict(setter, callees=["12345678"])))
        self.assertIsNone(batch.scalar_spec(dict(constant, decompiled=constant["decompiled"].replace("0xffffffff", "0x100000000"))))

    def test_pair_setter_requires_exact_body_and_valid_offsets(self):
        address = "2a1b4ab8"
        text = ("void __thiscall FUN_2a1b4ab8(void *this,undefined4 param_1,undefined4 param_2) "
                "{ *(undefined4 *)((int)this + 0x70) = param_1; "
                "*(undefined4 *)((int)this + 0x74) = param_2; return; }")
        record = {"address": address, "name": "FUN_" + address, "callees": [], "decompiled": text}
        self.assertEqual(batch.write_pair_spec(record), (0x70, 0x74))
        self.assertIsNone(batch.write_pair_spec(dict(record, decompiled=text.replace("param_2; return", "param_1; return"))))
        self.assertIsNone(batch.write_pair_spec(dict(record, decompiled=text.replace("0x74", "0x1000"))))
        self.assertIsNone(batch.write_pair_spec(dict(record, callees=["00000001"])))
        self.assertIsNone(batch.write_pair_spec(dict(record, name="Catch_" + address)))

    def test_pilot_does_not_touch_existing_outputs_or_overrides(self):
        with tempfile.TemporaryDirectory(dir=batch.ROOT / ".parity") as folder:
            base = Path(folder)
            corpus = base / "functions"
            corpus.mkdir()
            (corpus / "test.jsonl").write_text(json.dumps(self.record()) + "\n", encoding="utf-8")
            overrides = base / "overrides.json"
            overrides.write_text("{}", encoding="utf-8")
            out = base / "output"
            out.mkdir()
            sentinel = out / "existing.txt"
            sentinel.write_text("preserve", encoding="utf-8")
            args = argparse.Namespace(module="test", output=out, rustc="rustc")
            with mock.patch.object(batch, "FUNCTIONS", corpus), mock.patch.object(batch, "OVERRIDES", overrides), \
                 mock.patch.object(batch.subprocess, "run", side_effect=[
                     mock.Mock(returncode=0, stdout="", stderr=""),
                     mock.Mock(returncode=0, stdout="test result: ok", stderr=""),
                 ]), contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(batch.cmd_pilot(args), 0)
            self.assertEqual(sentinel.read_text(encoding="utf-8"), "preserve")
            self.assertEqual(overrides.read_text(encoding="utf-8"), "{}")
            run = next(p for p in out.iterdir() if p.is_dir())
            report = json.loads((run / "report.json").read_text(encoding="utf-8"))
            self.assertEqual((report["generated"], report["compiled"], report["tested"]), (1, 1, 1))
            self.assertEqual(report["equivalence_proven"], 0)

    def test_all_reports_compilation_failures(self):
        args = argparse.Namespace(output=batch.ROOT / ".parity", rustc="rustc")
        record = self.record()
        with mock.patch.object(batch, "load_module", return_value=[record]), \
             mock.patch.object(batch, "OVERRIDES") as override, \
             mock.patch.object(batch, "FUNCTIONS") as functions, \
             mock.patch.object(batch, "cmd_pilot", side_effect=lambda _: (print(json.dumps({"generated": 1, "compiled": 0, "tested": 0})), 1)[1]), contextlib.redirect_stdout(io.StringIO()):
            override.read_text.return_value = "{}"
            functions.glob.return_value = [Path("first.jsonl")]
            self.assertEqual(batch.cmd_pilot_all(args), 1)

    def test_pilot_rejects_output_outside_parity_directory(self):
        args = argparse.Namespace(module="test", output=batch.ROOT / "src", rustc="rustc")
        with self.assertRaisesRegex(SystemExit, "output consentito"):
            batch.cmd_pilot(args)

    def test_pilot_rejects_module_path_traversal(self):
        args = argparse.Namespace(module="../test", output=batch.ROOT / ".parity", rustc="rustc")
        with self.assertRaisesRegex(SystemExit, "nome modulo non valido"):
            batch.cmd_pilot(args)

    def test_compile_failure_is_not_reported_as_success(self):
        with tempfile.TemporaryDirectory(dir=batch.ROOT / ".parity") as folder:
            base = Path(folder)
            corpus = base / "functions"
            corpus.mkdir()
            (corpus / "test.jsonl").write_text(json.dumps(self.record()) + "\n", encoding="utf-8")
            overrides = base / "overrides.json"
            overrides.write_text("{}", encoding="utf-8")
            args = argparse.Namespace(module="test", output=base / "output", rustc="rustc")
            with mock.patch.object(batch, "FUNCTIONS", corpus), mock.patch.object(batch, "OVERRIDES", overrides), \
                 mock.patch.object(batch.subprocess, "run", return_value=mock.Mock(returncode=1, stdout="", stderr="error")), \
                 contextlib.redirect_stdout(io.StringIO()):
                self.assertNotEqual(batch.cmd_pilot(args), 0)
            report = json.loads(next((base / "output").glob("*/report.json")).read_text(encoding="utf-8"))
            self.assertEqual(report["compiled"], 0)
            self.assertEqual(report["tested"], 0)


if __name__ == "__main__":
    unittest.main()
