# -*- coding: utf-8 -*-
"""orig_reports.py — apre l'originale sui rendiconti e cattura ogni passo.

Perché esiste: i totali di conto economico, patrimonio e flusso di cassa non
esistono in nessuna esportazione del repository. L'unico modo per ottenerli è
leggerli dall'originale. Questo strumento apre `msmoney.exe` (i binari del
riferimento congelato) su una **copia usa e getta** dell'archivio, naviga come
un utente e salva un PNG per ogni passo: prima del clic e dopo.

Non tocca `.parity/reference.mny`: la copia vive in `%TEMP%\\money_orig_live\\`
e viene riscritta dall'originale alla chiusura, come fa sempre.

Uso:
    python tools/orig_reports.py probe
    python tools/orig_reports.py interval
    python tools/orig_reports.py harvest flusso --tag flusso-2026
    python tools/orig_reports.py tree

Le catture finiscono in `screenshots/orig/` con un JSON accanto che registra
archivio, SHA-256 dei binari, elenco dei passi e coordinate dei clic, così ogni
importo resta tracciabile all'immagine che lo mostra.
"""
from __future__ import annotations

import argparse
import ctypes
import hashlib
import json
import shutil
import subprocess
import sys
import tempfile
import time
from datetime import datetime, timezone
from pathlib import Path

from PIL import ImageGrab

sys.path.insert(0, str(Path(__file__).resolve().parent))
import golden  # noqa: E402  (riuso delle primitive già verificate)

ROOT = golden.ROOT
OUT = golden.OUT
ROOT_ARCHIVE = ROOT / ".parity" / "reference.mny"
LIVE_DIR = Path(tempfile.gettempdir()) / "money_orig_live"
LIVE = LIVE_DIR / "rendiconti_live.mny"
WM_COMMAND = golden.WM_COMMAND
WM_CLOSE = golden.WM_CLOSE

# Barra laterale del selettore «Rendiconti»: i gruppi misurati sulla cattura
# `rendiconti.png` (x 70; passo 19 px). Non sono controlli finestra: sono
# collegamenti HTML, quindi si clicca la coordinata e si controlla il risultato.
GROUPS = {
    "spese": ("Spese personali", 84),
    "disponibilita": ("Disponibilità", 103),
    "impegni": ("Impegni di spesa", 122),
    "investimenti": ("Investimenti", 141),
    "imposte": ("Imposte", 160),
    # Gli ultimi due nomi stanno una riga più in basso degli altri: la
    # cattura li vuole a 186 e 207 (il clic a 179 cadeva nel vuoto e il gruppo
    # non cambiava: il rendiconto aperto era quello del gruppo precedente).
    "mensili": ("Rendiconti mensili", 190),
    "preferiti": ("Preferiti", 211),
}

# Rendiconti della prima riga utili al confronto con reports.rs. La riga 0 è a
# y=106 e le voci distano 40 px, come già documentato in golden.py.
REPORTS = {
    "destinazioni": ("spese", 0, "Destinazioni di spesa"),
    "suddivisione": ("spese", 1, "Suddivisione spese"),
    "flusso": ("spese", 2, "Flusso di cassa mensile"),
    "categorie": ("spese", 3, "Spese suddivise per categoria"),
    "beneficiario": ("spese", 4, "Spese suddivise per beneficiario"),
    "operazioni": ("spese", 5, "Operazioni conto"),
    "incassi": ("spese", 6, "Incassi e spese"),
    "budget": ("spese", 7, "Budget personale"),
    "scostamenti": ("spese", 8, "Scostamenti dal budget"),
    # Gruppo «Disponibilità»: patrimonio e saldi per conto.
    "patrimonio": ("disponibilita", 0, "Patrimonio netto"),
    "patrimonio_tempo": ("disponibilita", 1, "Patrimonio netto nel tempo"),
    "saldo": ("disponibilita", 2, "Saldo conti"),
    "dettagli": ("disponibilita", 4, "Dettagli conto"),
    # Gli altri cinque gruppi del selettore: un rendiconto per gruppo, così
    # ogni gruppo ha un riferimento aperto e non solo l'elenco.
    "scadenzario": ("impegni", 0, "Scadenzario"),
    "carte": ("impegni", 2, "Situazione carte di credito"),
    "valore_conto": ("investimenti", 0, "Valore portaf. per conto investimenti"),
    "valore_tipo": ("investimenti", 1, "Valore portaf. per tipo di investimento"),
    "imposte_operazioni": ("imposte", 0, "Operazioni inerenti le imposte"),
    "mensile": ("mensili", 0, "Rendiconto relativo a ottobre 2026 (in corso)"),
    "mensile_marzo": ("mensili", 7, "Rendiconto relativo a marzo 2026"),
}
ROW_TOP = 106
ROW_H = 40
# «Rendiconti mensili» non ha titolo e descrizione: una riga per mese, alta 19.
COMPACT = {"mensili": (88, 19)}
GO_BUTTON = (208, 708)
INTERVAL_BOX = (450, 674)


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def prepare_live(source: Path) -> tuple[Path, str]:
    """Copia l'archivio in una cartella temporanea e restituisce (copia, sha)."""
    source_hash = sha256(source)
    LIVE_DIR.mkdir(parents=True, exist_ok=True)
    if not LIVE.is_file() or sha256(LIVE) != source_hash:
        shutil.copy2(source, LIVE)
    return LIVE, source_hash


def kill_money() -> None:
    """Chiude ogni istanza e aspetta che sparisca davvero.

    L'originale ha un solo processo per volta: se il precedente è ancora vivo
    (sta scrivendo l'archivio) il nuovo mostra «Microsoft Money è già in
    esecuzione.» e resta fermo su quel messaggio, con la finestra che sembra
    pronta ma non risponde ai comandi.
    """
    subprocess.run(["taskkill", "/IM", "msmoney.exe", "/F"], capture_output=True)
    for _ in range(40):
        out = subprocess.run(
            ["tasklist", "/FI", "IMAGENAME eq msmoney.exe", "/FO", "CSV", "/NH"],
            capture_output=True,
            text=True,
            errors="replace",
        ).stdout.lower()
        if "msmoney.exe" not in out:
            return
        time.sleep(0.5)
    raise SystemExit("msmoney.exe non si chiude: impossibile aprire una nuova sessione")


def binary_hashes() -> dict[str, str]:
    out = {}
    for name in ("msmoney.exe", "mnyob99.dll"):
        path = golden.EXE_DIR / name
        if path.is_file():
            out[name] = sha256(path)
    return out


def client_size(hwnd: int) -> list[int]:
    import ctypes.wintypes as wt

    rect = wt.RECT()
    ctypes.windll.user32.GetClientRect(hwnd, ctypes.byref(rect))
    return [rect.right, rect.bottom]


class Session:
    """Una sessione sull'originale con la cronologia dei passi."""

    def __init__(self, archive: Path, source: Path, source_hash: str):
        self.archive = archive
        self.source = source
        self.source_hash = source_hash
        self.steps: list[dict] = []
        self.captured: list[str] = []
        self.proc = None
        self.hwnd = 0

    def open(self, wait: float = 6.0) -> None:
        kill_money()
        self.proc, self.hwnd = golden.open_money(self.archive, wait=wait)
        # L'originale ricorda la dimensione della finestra: una sessione
        # precedente può lasciarla a 680x396, e le coordinate misurate sulle
        # catture a 1360x725 non cadrebbero più sui pulsanti.
        ctypes.windll.user32.ShowWindow(self.hwnd, 3)  # SW_MAXIMIZE
        time.sleep(1.0)
        golden.foreground(self.hwnd)
        size = client_size(self.hwnd)
        for _ in range(20):  # la cornice può nascere con area 0x0 per un istante
            if size[0] > 0 and size[1] > 0:
                break
            time.sleep(0.3)
            size = client_size(self.hwnd)
        time.sleep(0.5)
        size = client_size(self.hwnd)
        self.steps.append({"action": "open", "archive": str(self.archive), "client": size})
        if size[0] < 1000 or size[1] < 600:
            raise SystemExit(f"finestra non massimizzata: {size}")

    def page_title(self, dlg: int) -> str:
        for row in self.tree(dlg):
            if row["class"] == "#32770" and row["text"]:
                return row["text"]
        return ""

    def date_fields(self, dlg: int) -> list[dict]:
        """Campi data della pagina attiva: Da/A oppure «Visualizza saldi in data».

        Si esclude il campo della percentuale (a destra) e il titolo (in alto).
        """
        return [
            row
            for row in self.tree(dlg)
            if row["class"] in ("ClassRegEdit", "Edit")
            and row["rect"][1] > 50
            and row["rect"][0] < 300
        ]

    def has_date_label(self, dlg: int) -> bool:
        return any(
            "data" in row["text"].lower()
            for row in self.tree(dlg)
            if row["class"] == "ClassMoneyStatic"
        )

    def select_tab(self, dlg: int, label: str) -> bool:
        """Sceglie la scheda col nome dato, senza saperne la posizione.

        I dialoghi hanno 4, 5 o 10 schede secondo il rendiconto, quindi la
        stessa x non cade sempre su «Data». Si scorre l'intestazione e si
        guarda quale pagina compare: la pagina attiva è un #32770 col nome
        della scheda.
        """
        def pages() -> list[str]:
            return [
                row["text"]
                for row in self.tree(dlg)
                if row["class"] == "#32770" and row["text"]
            ]

        if any(p.lower() == label.lower() for p in pages()):
            return True
        for y in (57, 78):
            for x in range(24, 480, 10):
                golden.click_client(dlg, x, y, delay=0.2)
                if any(p.lower() == label.lower() for p in pages()):
                    self.steps.append({"action": "select_tab", "label": label, "x": x, "y": y})
                    return True
        return False

    def radio(self, prefix: str, root: int | None = None) -> bool:
        """Seleziona il radiobutton il cui testo comincia con `prefix`."""
        for row in self.tree(root):
            if row["class"] != "ClassMoneyRadiobutton":
                continue
            label = row["text"].replace("&", "").strip().lower()
            if label.startswith(prefix.lower()):
                x0, y0, x1, y1 = row["rect"]
                golden.click_client(root or self.hwnd, (x0 + x1) // 2, (y0 + y1) // 2, delay=0.6)
                self.steps.append({"action": "radio", "label": prefix})
                return True
        return False

    def button(self, prefix: str, root: int | None = None) -> tuple[int, int] | None:
        """Centro del pulsante il cui testo comincia con `prefix`."""
        for row in self.tree(root):
            if row["class"] != "ClassMoneyPushbutton":
                continue
            label = row["text"].replace("&", "").strip().lower()
            if label.startswith(prefix.lower()):
                x0, y0, x1, y1 = row["rect"]
                return (x0 + x1) // 2, (y0 + y1) // 2
        return None

    def close(self) -> None:
        if not self.hwnd:
            return
        ctypes.windll.user32.PostMessageW(self.hwnd, WM_CLOSE, 0, 0)
        if self.proc:
            try:
                self.proc.wait(timeout=20)
            except subprocess.TimeoutExpired:
                self.proc.kill()
                self.proc.wait(timeout=10)
        time.sleep(0.8)
        self.hwnd = 0
        self.steps.append({"action": "close"})
        if sha256(self.source) != self.source_hash:
            raise SystemExit("l'archivio di riferimento è cambiato: non doveva succedere")

    def command(self, cmd: int, delay: float = 1.5) -> None:
        golden.command(self.hwnd, cmd, delay=delay)
        self.steps.append({"action": "command", "id": cmd})

    def click(self, x: int, y: int, delay: float = 1.5) -> None:
        golden.click_client(self.hwnd, x, y, delay=delay)
        self.steps.append({"action": "click", "x": x, "y": y})

    def click_html(self, x: int, y: int, delay: float = 1.5) -> None:
        golden.click_html(self.hwnd, x, y, delay=delay)
        self.steps.append({"action": "click_html", "x": x, "y": y})

    def shot(self, name: str, note: str = "", hwnd: int | None = None) -> Path:
        path = OUT / f"{name}.png"
        target = hwnd or self.hwnd
        for attempt in range(3):
            try:
                img = golden.capture_stable(target, path)
                break
            except RuntimeError as err:
                if "area cliente vuota" not in str(err) or attempt == 2:
                    raise
                time.sleep(1.0)
                if target == self.hwnd:
                    self.hwnd = golden.frame_of(self.proc.pid) or self.hwnd
                    target = self.hwnd
        manifest = {
            "tool": "orig_reports.py",
            "shot": name,
            "note": note,
            "archive": {"path": str(self.archive), "sha256": sha256(self.archive)},
            "source": {"path": str(self.source), "sha256": self.source_hash},
            "binaries": binary_hashes(),
            "money_system": golden.money_system(),
            "features": golden.features(),
            "dpi": ctypes.windll.user32.GetDpiForSystem()
            if hasattr(ctypes.windll.user32, "GetDpiForSystem")
            else 96,
            "screen": [
                ctypes.windll.user32.GetSystemMetrics(0),
                ctypes.windll.user32.GetSystemMetrics(1),
            ],
            "window": golden.title_of(target) if target else "",
            "client": [img.width, img.height],
            "steps": self.steps,
            "captured_at": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        }
        (OUT / f"{name}.json").write_text(
            json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
        )
        self.captured.append(name)
        self.steps.append({"action": "shot", "name": name})
        print(f"  {name}: {img.width}x{img.height}")
        return path

    def screen(self, name: str, note: str = "") -> Path:
        """Cattura lo schermo intero: include i menu a discesa, che sono
        finestre popup fuori dall'area cliente della cornice."""
        path = OUT / f"{name}.png"
        img = ImageGrab.grab()
        img.save(path)
        manifest = {
            "tool": "orig_reports.py",
            "shot": name,
            "kind": "screen",
            "note": note,
            "archive": {"path": str(self.archive), "sha256": sha256(self.archive)},
            "source": {"path": str(self.source), "sha256": self.source_hash},
            "binaries": binary_hashes(),
            "screen": [img.width, img.height],
            "steps": self.steps,
            "captured_at": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        }
        (OUT / f"{name}.json").write_text(
            json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
        )
        self.captured.append(name)
        self.steps.append({"action": "screen", "name": name})
        print(f"  {name}: schermo {img.width}x{img.height}")
        return path

    def click_at(self, hwnd: int, x: int, y: int, delay: float = 1.2) -> None:
        """Clic su una finestra diversa dalla cornice (un dialogo)."""
        golden.click_client(hwnd, x, y, delay=delay)
        self.steps.append({"action": "click", "window": golden.title_of(hwnd), "x": x, "y": y})

    def key(self, vk: int) -> None:
        u = ctypes.windll.user32
        u.keybd_event(vk, 0, 0, 0)
        time.sleep(0.05)
        u.keybd_event(vk, 0, 2, 0)
        time.sleep(0.4)
        self.steps.append({"action": "key", "vk": vk})

    def select_all(self) -> None:
        u = ctypes.windll.user32
        u.keybd_event(0x11, 0, 0, 0)  # Ctrl
        u.keybd_event(0x41, 0, 0, 0)  # A
        u.keybd_event(0x41, 0, 2, 0)
        u.keybd_event(0x11, 0, 2, 0)
        time.sleep(0.1)
        self.steps.append({"action": "select_all"})

    def type_text(self, text: str) -> None:
        """Digita i caratteri veri (KEYEVENTF_UNICODE).

        Con i codici virtuali la barra segue la tastiera italiana: VK_OEM_2
        produce «ù», non «/», e la data diventava «01ù01ù2026». Il carattere
        unicode arriva al campo com'è, indipendentemente dal layout.
        """
        u = ctypes.windll.user32
        for ch in text:
            code = ord(ch)
            u.keybd_event(0, code, 0x0004, 0)  # KEYEVENTF_UNICODE
            u.keybd_event(0, code, 0x0004 | 0x0002, 0)
            time.sleep(0.03)
        time.sleep(0.3)
        self.steps.append({"action": "type", "text": text})

    def clear_field(self, presses: int = 14) -> None:
        """Svuota un campo custom: Ctrl+A non è gestito, Backspace sì."""
        u = ctypes.windll.user32
        u.keybd_event(0x23, 0, 0, 0)  # End
        u.keybd_event(0x23, 0, 2, 0)
        for _ in range(presses):
            u.keybd_event(0x08, 0, 0, 0)  # Backspace
            u.keybd_event(0x08, 0, 2, 0)
            time.sleep(0.02)
        time.sleep(0.1)
        self.steps.append({"action": "clear_field", "presses": presses})

    def set_date(self, dlg: int, x: int, y: int, text: str) -> None:
        golden.click_client(dlg, x, y, delay=0.4)
        self.clear_field()
        self.type_text(text)
        self.steps.append({"action": "set_date", "x": x, "y": y, "text": text})

    def dialog(self, title: str, delay: float = 1.5) -> int:
        """Attende la finestra di primo livello del processo con quel titolo."""
        pid = self.proc.pid
        for _ in range(20):
            for hwnd in golden.windows_of(pid):
                if title.lower() in golden.title_of(hwnd).lower():
                    time.sleep(delay)
                    return hwnd
            time.sleep(0.5)
        return 0

    def tree(self, root: int | None = None) -> list[dict]:
        """Albero dei controlli visibili: classe, testo e rettangolo relativo."""
        import ctypes.wintypes as wt

        hwnd = root or self.hwnd
        rows: list[dict] = []

        @ctypes.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)
        def cb(child, _lparam):
            if not ctypes.windll.user32.IsWindowVisible(child):
                return True
            r = wt.RECT()
            ctypes.windll.user32.GetWindowRect(child, ctypes.byref(r))
            tl = wt.POINT(r.left, r.top)
            br = wt.POINT(r.right, r.bottom)
            ctypes.windll.user32.ScreenToClient(hwnd, ctypes.byref(tl))
            ctypes.windll.user32.ScreenToClient(hwnd, ctypes.byref(br))
            rows.append(
                {
                    "class": golden.class_of(child),
                    "text": golden.title_of(child),
                    "rect": [tl.x, tl.y, br.x, br.y],
                }
            )
            return True

        ctypes.windll.user32.EnumChildWindows(hwnd, cb, 0)
        return rows


def probe(args) -> int:
    source = Path(args.archive) if args.archive else ROOT_ARCHIVE
    if not source.is_file():
        print(f"archivio inesistente: {source}")
        return 2
    archive, source_hash = prepare_live(source)
    session = Session(archive, source, source_hash)
    try:
        session.open()
        session.shot("orig_report_00_avvio", "avvio dell'originale sull'archivio di riferimento")
        session.command(159)
        session.shot("orig_report_01_selettore", "area Rendiconti, gruppo «Spese personali»")
        # Il gruppo del patrimonio: è l'unico che serve alla documentazione,
        # perché gli altri rendiconti catturano il proprio gruppo da soli.
        label, y = GROUPS["disponibilita"]
        session.click_html(70, y)
        session.shot("orig_report_02_gruppo_disponibilita", f"gruppo «{label}»")
    finally:
        session.close()
    return 0


def tree(args) -> int:
    source = Path(args.archive) if args.archive else ROOT_ARCHIVE
    archive, source_hash = prepare_live(source)
    session = Session(archive, source, source_hash)
    try:
        session.open()
        session.command(159)
        for row in session.tree():
            print(f"{row['class']:<24} {row['rect']!s:<26} {row['text'][:70]}")
        for key, (label, y) in GROUPS.items():
            session.click_html(70, y)
            print(f"\n== gruppo {label} (y={y}) ==")
            for row in session.tree():
                if row["class"] in ("ClassMoneyHtmlLite", "ClassMoneyStatic"):
                    print(f"{row['class']:<24} {row['rect']!s:<26} {row['text'][:70]}")
    finally:
        session.close()
    return 0


def interval(args) -> int:
    """Cattura l'elenco degli intervalli del selettore.

    L'elenco è un popup, quindi non entra nella cattura dell'area cliente: si
    prende lo schermo intero.
    """
    source = Path(args.archive) if args.archive else ROOT_ARCHIVE
    archive, source_hash = prepare_live(source)
    session = Session(archive, source, source_hash)
    try:
        session.open()
        session.command(159)
        session.click(*INTERVAL_BOX)
        session.screen("orig_report_11_intervallo_elenco", "elenco degli intervalli aperto")
        session.key(0x1B)  # Esc: chiude l'elenco senza scegliere
    finally:
        session.close()
    return 0


def harvest(args) -> int:
    """Apre un rendiconto, imposta l'intervallo scelto e cattura ogni passo."""
    source = Path(args.archive) if args.archive else ROOT_ARCHIVE
    archive, source_hash = prepare_live(source)
    session = Session(archive, source, source_hash)
    name = args.name
    group, row, label = REPORTS[name]
    tag = args.tag or name
    prefix = f"orig_r_{tag}"
    try:
        session.open()
        session.command(159)
        session.shot(f"{prefix}_00_selettore", "area Rendiconti appena aperta")
        session.click_html(70, GROUPS[group][1])
        session.shot(f"{prefix}_01_gruppo", f"gruppo «{GROUPS[group][0]}»")
        row_top, row_h = COMPACT.get(group, (ROW_TOP, ROW_H))
        session.click(300, row_top + row * row_h)
        session.shot(f"{prefix}_02_riga", f"riga «{label}» scelta")
        session.click(*GO_BUTTON, delay=5.0)
        session.shot(f"{prefix}_03_predefinito", f"«{label}» con l'intervallo predefinito")
        spot = session.button("Personali")
        if not spot:
            raise SystemExit("pulsante «Personalizza...» non trovato nella pagina")
        session.click(*spot, delay=2.0)
        dlg = session.dialog("Personalizza")
        if not dlg:
            session.screen(f"{prefix}_04_dialogo_assente", "nessun dialogo dopo «Personalizza...»")
            raise SystemExit("dialogo Personalizza non trovato")
        session.shot(f"{prefix}_04_dialogo", "dialogo del rendiconto", hwnd=dlg)
        # I rendiconti per periodo hanno la data in una scheda «Data»; il
        # patrimonio ce l'ha già nella scheda iniziale. Non si scorre alla
        # cieca: una scheda sbagliata (Caratteri) ha due Edit e accetterebbe
        # le date nel campo del carattere.
        start_page = session.page_title(dlg)
        if not (session.date_fields(dlg) and session.has_date_label(dlg)):
            if not session.select_tab(dlg, "Data"):
                session.select_tab(dlg, start_page)
            time.sleep(0.6)
        session.shot(f"{prefix}_05_data_prima", "scheda Data prima delle date", hwnd=dlg)
        # I rendiconti per periodo hanno due campi (Da/A) «ClassRegEdit»; quelli
        # a una data (patrimonio) un «Edit» accanto a «Visualizza saldi in data».
        # L'altro Edit della scheda è la percentuale, a destra: si esclude.
        fields = session.date_fields(dlg)
        print("campi data:", [r["rect"] for r in fields])
        if fields:
            values = (
                (args.from_date, args.to_date) if len(fields) >= 2 else (args.to_date,)
            )
            for edit, text in zip(fields, values):
                x0, y0, x1, y1 = edit["rect"]
                session.set_date(dlg, (x0 + x1) // 2, (y0 + y1) // 2, text)
            session.shot(f"{prefix}_06_date_digitale", "date digitate nel dialogo", hwnd=dlg)
            if args.radio:
                if not session.radio(args.radio, dlg):
                    raise SystemExit(f"opzione «{args.radio}» non trovata nel dialogo")
                session.shot(
                    f"{prefix}_06b_dettaglio",
                    f"livello di dettaglio «{args.radio}»",
                    hwnd=dlg,
                )
            ok = session.button("OK", dlg)
            if not ok:
                raise SystemExit("pulsante OK non trovato nel dialogo")
            session.click_at(dlg, *ok)
            time.sleep(4.0)
            session.shot(f"{prefix}_07_personalizzato", f"«{label}» sulla data scelta")
        else:
            session.screen(f"{prefix}_06_senza_campi", "la scheda non ha campi data")
    finally:
        session.close()
    return 0


def main() -> int:
    global ROOT_ARCHIVE
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", type=Path, help="sorgente da copiare (default: .parity/reference.mny)")
    parser.add_argument("--app", type=Path, help="albero installato dell'originale")
    sub = parser.add_subparsers(dest="cmd", required=True)
    sub.add_parser("probe", help="avvio, selettore e gruppi della barra laterale")
    sub.add_parser("interval", help="cattura l'elenco degli intervalli")
    p_harvest = sub.add_parser("harvest", help="rendiconto con intervallo fisso e catture")
    p_harvest.add_argument("name", choices=sorted(REPORTS))
    p_harvest.add_argument("--from-date", default="01/01/2026")
    p_harvest.add_argument("--to-date", default="31/12/2026")
    p_harvest.add_argument("--tag", help="nomi dei file, es. incassi-2026")
    p_harvest.add_argument("--radio", help="opzione da selezionare, es. Conti")
    sub.add_parser("tree", help="stampa i controlli del selettore")
    args = parser.parse_args()
    if args.app:
        golden.APP = args.app
        golden.EXE_DIR = golden._exe_dir(args.app)
    if args.archive:
        ROOT_ARCHIVE = args.archive
    if args.cmd == "probe":
        return probe(args)
    if args.cmd == "tree":
        return tree(args)
    if args.cmd == "interval":
        return interval(args)
    return harvest(args)


if __name__ == "__main__":
    raise SystemExit(main())
