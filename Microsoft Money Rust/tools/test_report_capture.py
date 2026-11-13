# -*- coding: utf-8 -*-
"""Test offline di report_capture: nessun avvio di Money."""
from __future__ import annotations

import json
import shutil
import sys
import tempfile
import unittest
import ctypes
from unittest import mock
from pathlib import Path

from PIL import Image, ImageDraw

sys.path.insert(0, str(Path(__file__).resolve().parent))
import report_capture as rc  # noqa: E402


class SemanticTests(unittest.TestCase):
    def test_tutti_i_riferimenti_storici_passano(self) -> None:
        for spec in rc.SPECS:
            with self.subTest(page=spec.key):
                with Image.open(spec.reference) as image:
                    report = rc.validate_image(image.convert("RGB"), spec)
                self.assertTrue(report.ok, report.failures)
                self.assertEqual(report.size, rc.EXPECTED_SIZE)
                self.assertEqual(report.full_diff_pixels, 0)

    def test_data_errata_rifiutata(self) -> None:
        spec = rc.SPECS[0]
        with Image.open(spec.reference) as source:
            image = source.convert("RGB").copy()
        region = next(r for r in spec.regions if r.name == "date")
        ImageDraw.Draw(image).rectangle(region.bbox, fill=(255, 255, 255))
        report = rc.validate_image(image, spec)
        self.assertFalse(report.ok)
        self.assertIn("date", report.failures)

    def test_pagina_vuota_rifiutata(self) -> None:
        spec = rc.SPECS[0]
        image = Image.new("RGB", rc.EXPECTED_SIZE, (255, 255, 255))
        report = rc.validate_image(image, spec)
        self.assertFalse(report.ok)
        self.assertGreater(len(report.failures), 0)

    def test_intestazioni_mancanti_rifiutate(self) -> None:
        spec = rc.SPECS[1]
        with Image.open(spec.reference) as source:
            image = source.convert("RGB").copy()
        region = next(r for r in spec.regions if r.name == "headers")
        ImageDraw.Draw(image).rectangle(region.bbox, fill=(255, 255, 255))
        report = rc.validate_image(image, spec)
        self.assertFalse(report.ok)
        self.assertIn("headers", report.failures)

    def test_totali_mancanti_rifiutati(self) -> None:
        spec = rc.SPECS[3]
        with Image.open(spec.reference) as source:
            image = source.convert("RGB").copy()
        region = next(r for r in spec.regions if r.name == "totals")
        ImageDraw.Draw(image).rectangle(region.bbox, fill=(255, 255, 255))
        report = rc.validate_image(image, spec)
        self.assertFalse(report.ok)
        self.assertIn("totals", report.failures)

    def test_dimensioni_errate_rifiutate(self) -> None:
        spec = rc.SPECS[0]
        image = Image.new("RGB", (1200, 700), (255, 255, 255))
        report = rc.validate_image(image, spec)
        self.assertFalse(report.ok)
        self.assertTrue(any("dimensioni" in failure for failure in report.failures))

    def test_scadenzario_accetta_solo_assenza_di_righe(self) -> None:
        spec = next(s for s in rc.SPECS if "scadenzario" in s.key)
        with Image.open(spec.reference) as source:
            image = source.convert("RGB").copy()
        report = rc.validate_image(image, spec)
        self.assertTrue(report.ok, report.failures)
        # Una riga finta nel corpo deve rompere il gruppo.
        row = (30, 180, 900, 220)
        ImageDraw.Draw(image).rectangle(row, fill=(40, 40, 40))
        report = rc.validate_image(image, spec)
        self.assertFalse(report.ok)
        self.assertIn("empty_body", report.failures)

    def test_instabilita_rifiutata(self) -> None:
        spec = rc.SPECS[0]
        with Image.open(spec.reference) as source:
            good = source.convert("RGB").copy()
        bad = Image.new("RGB", rc.EXPECTED_SIZE, (255, 255, 255))
        ok, _, stable = rc.evaluate_sequence([good, good, bad, good], spec, required=3)
        self.assertFalse(ok)
        self.assertLess(stable, 3)

    def test_tre_frame_validi_sono_sufficienti_solo_se_semantici(self) -> None:
        spec = rc.SPECS[0]
        with Image.open(spec.reference) as source:
            good = source.convert("RGB").copy()
        ok, report, stable = rc.evaluate_sequence([good, good, good], spec, required=3)
        self.assertTrue(ok)
        self.assertTrue(report and report.ok)
        self.assertEqual(stable, 3)


    def test_regioni_omesse_in_precedenza_sono_rifiutate(self) -> None:
        cases = [(rc.SPECS[1], (10, 310, 270, 365)),
                 (rc.SPECS[2], (30, 610, 300, 645)),
                 (rc.SPECS[0], (155, 30, 450, 44))]
        for spec, box in cases:
            with self.subTest(page=spec.key):
                with Image.open(spec.reference) as source:
                    image = source.convert("RGB").copy()
                ImageDraw.Draw(image).rectangle(box, fill=(255, 254, 249))
                if spec == rc.SPECS[2]:
                    ImageDraw.Draw(image).text((35, 615), "RIGA", fill=(0, 0, 0))
                self.assertFalse(rc.validate_image(image, spec).ok)

    def test_input_size_nativo(self) -> None:
        self.assertEqual(ctypes.sizeof(rc.INPUT), 40 if ctypes.sizeof(ctypes.c_void_p) == 8 else 28)


class ControlSelectionTests(unittest.TestCase):
    def test_data_precede_percentuale_piu_piccola(self) -> None:
        label = rc.Control(1, 0, 0, 'ClassMoneyStatic', 'Visualizza saldi in data:', (10, 80, 135, 100), 0)
        date = rc.Control(2, 0, 1, 'Edit', '', (145, 80, 212, 100), 0)
        percent = rc.Control(3, 0, 2, 'Edit', '', (370, 80, 412, 100), 0)
        self.assertEqual(rc.match_date_controls([label, percent, date])[0].hwnd, 2)

    def test_campi_da_a_ordinati_per_significato(self) -> None:
        def ctrl(hwnd, cls, text, rect):
            return rc.Control(hwnd, 0, hwnd, cls, text, rect, 0)
        controls = [ctrl(1, 'ClassMoneyStatic', 'Da:', (10, 100, 35, 120)),
                    ctrl(2, 'ClassRegEdit', '', (40, 100, 120, 120)),
                    ctrl(3, 'ClassMoneyStatic', 'A:', (10, 130, 35, 150)),
                    ctrl(4, 'ClassRegEdit', '', (40, 130, 120, 150))]
        self.assertEqual([c.hwnd for c in rc.match_date_controls(controls)], [2, 4])


class PublishTests(unittest.TestCase):
    def _stage(self, staging: Path, ok: bool) -> None:
        staging.mkdir(parents=True, exist_ok=True)
        for spec in rc.SPECS:
            with Image.open(spec.reference) as image:
                image.convert("RGB").save(staging / f"{spec.output}.png")
            (staging / f"{spec.output}.json").write_text(
                json.dumps({"validation": {"ok": ok}}), encoding="utf-8"
            )

    def test_quarta_pagina_fallita_non_pubblica_nulla(self) -> None:
        with tempfile.TemporaryDirectory(dir=rc.ROOT / ".parity") as directory:
            root = Path(directory)
            staging = root / "staging"
            target = root / "target"
            target.mkdir()
            sentinel = target / "sentinel.txt"
            sentinel.write_text("non toccare", encoding="utf-8")
            self._stage(staging, ok=True)
            fourth = rc.SPECS[3]
            (staging / f"{fourth.output}.json").write_text(
                json.dumps({"validation": {"ok": False}}), encoding="utf-8"
            )
            before = sorted(p.name for p in target.iterdir())
            with self.assertRaises(rc.CaptureError):
                rc.publish_group(staging, target, [s.output for s in rc.SPECS])
            after = sorted(p.name for p in target.iterdir())
            self.assertEqual(before, after)
            self.assertFalse((target / f"{fourth.output}.png").exists())
            self.assertEqual(sentinel.read_text(encoding="utf-8"), "non toccare")

    def test_gruppo_valido_pubblica_tutti_i_file(self) -> None:
        with tempfile.TemporaryDirectory(dir=rc.ROOT / ".parity") as directory:
            root = Path(directory)
            staging = root / "staging"
            target = root / "target"
            self._stage(staging, ok=True)
            rc.publish_group(staging, target, [s.output for s in rc.SPECS])
            pointer = json.loads((target / "report_group.json").read_text(encoding="utf-8"))
            directory = target / "report_groups" / pointer["group"]
            for spec in rc.SPECS:
                self.assertTrue((directory / f"{spec.output}.png").is_file())
                self.assertTrue((directory / f"{spec.output}.json").is_file())

    def test_errore_rename_lascia_puntatore_precedente(self) -> None:
        with tempfile.TemporaryDirectory(dir=rc.ROOT / ".parity") as directory:
            root = Path(directory)
            staging, target = root / "staging", root / "target"
            self._stage(staging, ok=True)
            rc.publish_group(staging, target, [s.output for s in rc.SPECS])
            pointer = target / "report_group.json"
            before = pointer.read_bytes()
            with mock.patch.object(rc.os, "replace", side_effect=OSError("errore simulato")):
                with self.assertRaises(rc.CaptureError):
                    rc.publish_group(staging, target, [s.output for s in rc.SPECS])
            self.assertEqual(pointer.read_bytes(), before)

    def test_parity_carica_un_gruppo_e_rifiuta_manomissioni(self) -> None:
        import parity
        with tempfile.TemporaryDirectory(dir=rc.ROOT / ".parity") as directory:
            root = Path(directory)
            staging, target = root / "staging", root / "target"
            self._stage(staging, ok=True)
            with mock.patch.object(parity, "ORIG_VERIFIED", target):
                self.assertEqual(parity.active_report_group(), {})
                rc.publish_group(staging, target, [s.output for s in rc.SPECS])
                group = parity.active_report_group()
                self.assertEqual(len(group), 4)
                self.assertEqual(parity.reference_files(rc.SPECS[0].output, group), group[rc.SPECS[0].output])
                rc.publish_group(staging, target, [s.output for s in rc.SPECS])
                newer = parity.active_report_group()
                self.assertNotEqual(group[rc.SPECS[0].output], newer[rc.SPECS[0].output])
                self.assertTrue(all(pair[0].is_file() for pair in group.values()))
                newer[rc.SPECS[0].output][0].write_bytes(b"alterato")
                with self.assertRaises(RuntimeError):
                    parity.active_report_group()


class SafetyTests(unittest.TestCase):
    def test_copia_fuori_sandbox_rifiutata(self) -> None:
        with tempfile.TemporaryDirectory(dir=rc.ROOT / ".parity") as directory:
            root = Path(directory)
            source = root / "source.mny"
            source.write_bytes(b"source")
            sandbox = root / "sandbox"
            sandbox.mkdir()
            copy = sandbox / "session.mny"
            shutil.copy2(source, copy)
            rc.assert_copy_path(copy, source, sandbox)
            with self.assertRaises(rc.CaptureError):
                rc.assert_copy_path(source, source, sandbox)

    def test_archivio_sorgente_non_e_una_copia(self) -> None:
        with tempfile.TemporaryDirectory(dir=rc.ROOT / ".parity") as directory:
            sandbox = Path(directory)
            with self.assertRaises(rc.CaptureError):
                rc.assert_copy_path(rc.SOURCE, rc.SOURCE, sandbox)

    def test_hardlink_alla_sorgente_rifiutato(self) -> None:
        with tempfile.TemporaryDirectory(dir=rc.ROOT / ".parity") as directory:
            root = Path(directory)
            source = root / "source.mny"
            source.write_bytes(b"source")
            sandbox = root / "sandbox"
            sandbox.mkdir()
            link = sandbox / "session.mny"
            import os
            os.link(source, link)
            with self.assertRaises(rc.CaptureError):
                rc.assert_copy_path(link, source, sandbox)

    def test_esecuzione_senza_conferma_esplicita_rifiutata(self) -> None:
        with self.assertRaises(SystemExit):
            rc.main(["--execute"])


if __name__ == "__main__":
    unittest.main(verbosity=2)
