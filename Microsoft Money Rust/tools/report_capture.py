# -*- coding: utf-8 -*-
"""Cattura validata dei quattro rendiconti dell'originale.

Il modulo separa tre cose:

* navigazione e input (solo dopo ``--execute --confirm-original-session``);
* controllo semantico della pagina contro i riferimenti storici;
* pubblicazione atomica del gruppo di quattro PNG/JSON.

La sessione originale non apre mai l'archivio sorgente: ne crea una copia in
una directory temporanea e apre quella. Il modulo non viene eseguito
dall'import e i test offline non chiamano ``run_session``.

Nota su ClassRegEdit: nel progetto disponibile (``src/ui/template_dialog.rs``
e ``src/ui/shell/template.rs``) ``classregedit`` è trattato come un campo di
testo editabile. Non è documentato un handler che aggiorni il modello del
dialogo tramite notifiche artificiali. Per questo il percorso diretto invia
solo messaggi di input al controllo (WM_SETFOCUS, EM_SETSEL, WM_CHAR,
WM_KEYDOWN/UP) e non invia EN_CHANGE, EN_KILLFOCUS o WM_COMMAND al dialogo.
Il percorso alternativo è tastiera reale, attivata solo dopo aver verificato
che il fuoco sia sulla finestra e sul controllo attesi.
"""
from __future__ import annotations

import argparse
import ctypes
import ctypes.wintypes as wt
import hashlib
import json
import os
import shutil
import sys
import tempfile
import time
import uuid
from dataclasses import dataclass, field
from datetime import datetime, timezone
from pathlib import Path
from typing import Callable

from PIL import Image, ImageChops, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / ".parity" / "reference_aggiornato.mny"
SOURCE_SHA = "370e22840704db6d8d56039ac2384d4844e168ede5124f279503338f19487155"
TARGET = ROOT / "screenshots" / "orig_money_aggiornato"
OLD = ROOT / "screenshots" / "orig"
STAGING_PARENT = ROOT / ".parity"
EXPECTED_SIZE = (1360, 725)
WM_SETFOCUS = 0x0007
WM_KEYDOWN = 0x0100
WM_KEYUP = 0x0101
WM_CHAR = 0x0102
WM_CLEAR = 0x0303
EM_SETSEL = 0x00B1
BM_CLICK = 0x00F5
VK_END = 0x23
VK_BACK = 0x08
VK_TAB = 0x09
DTM_SETSYSTEMTIME = 0x1002
GDT_VALID = 0
CB_GETCOUNT = 0x0146
CB_GETLBTEXT = 0x0148
CB_SETCURSEL = 0x014E
CB_GETCURSEL = 0x0147
WM_GETTEXT = 0x000D
WM_GETTEXTLENGTH = 0x000E
GWL_STYLE = -16
WS_VISIBLE = 0x10000000

u = ctypes.windll.user32
u.SendMessageW.argtypes = [wt.HWND, wt.UINT, wt.WPARAM, wt.LPARAM]
u.SendMessageW.restype = ctypes.c_ssize_t
u.GetWindowTextW.argtypes = [wt.HWND, wt.LPWSTR, ctypes.c_int]
u.GetWindowTextW.restype = ctypes.c_int
u.GetWindowTextLengthW.argtypes = [wt.HWND]
u.GetWindowTextLengthW.restype = ctypes.c_int
u.GetDlgCtrlID.argtypes = [wt.HWND]
u.GetDlgCtrlID.restype = ctypes.c_int
u.GetParent.argtypes = [wt.HWND]
u.GetParent.restype = wt.HWND
u.IsWindowVisible.argtypes = [wt.HWND]
u.IsWindowVisible.restype = wt.BOOL
u.GetWindowRect.argtypes = [wt.HWND, ctypes.POINTER(wt.RECT)]
u.GetWindowRect.restype = wt.BOOL
u.ScreenToClient.argtypes = [wt.HWND, ctypes.POINTER(wt.POINT)]
u.ScreenToClient.restype = wt.BOOL
u.GetForegroundWindow.restype = wt.HWND
u.SetForegroundWindow.argtypes = [wt.HWND]
u.SetForegroundWindow.restype = wt.BOOL
u.SetFocus.argtypes = [wt.HWND]
u.SetFocus.restype = wt.HWND
u.GetWindowThreadProcessId.argtypes = [wt.HWND, ctypes.POINTER(wt.DWORD)]
u.GetWindowThreadProcessId.restype = wt.DWORD
u.GetGUIThreadInfo.argtypes = [wt.DWORD, ctypes.c_void_p]
u.GetGUIThreadInfo.restype = wt.BOOL
u.IsChild.argtypes = [wt.HWND, wt.HWND]
u.IsChild.restype = wt.BOOL
u.GetComboBoxInfo.argtypes = [wt.HWND, ctypes.c_void_p]
u.GetComboBoxInfo.restype = wt.BOOL


class CaptureError(RuntimeError):
    """Errore bloccante: nessuna immagine deve essere pubblicata."""


@dataclass(frozen=True)
class Region:
    name: str
    bbox: tuple[int, int, int, int]
    kind: str = "exact"
    description: str = ""

    def __post_init__(self) -> None:
        if self.kind not in ("exact", "blank"):
            raise ValueError(f"tipo regione sconosciuto: {self.kind}")


@dataclass(frozen=True)
class PageSpec:
    key: str
    group: str
    row: int
    radio: str | None
    from_date: str
    to_date: str
    reference: Path
    title: str
    regions: tuple[Region, ...]
    expected: tuple[str, ...] = ()

    @property
    def output(self) -> str:
        return f"orig_r_{self.key}"


COMMON_TITLE = Region("title", (150, 22, 800, 59), "exact", "titolo del rendiconto")
COMMON_DATE = Region("date", (40, 100, 400, 138), "exact", "data o periodo effettivo")
COMMON_HEADERS = Region("headers", (0, 140, 1100, 164), "exact", "intestazioni delle colonne")

SPECS: tuple[PageSpec, ...] = (
    PageSpec(
        key="patrimonio-20261231-conti-frozen_07_personalizzato",
        group="Disponibilità",
        row=0,
        radio="Conti",
        from_date="01/01/2026",
        to_date="31/12/2026",
        reference=OLD / "orig_r_patrimonio-20261231-conti-frozen_07_personalizzato.png",
        title="Patrimonio netto al 31/12/2026, dettaglio Conti",
        regions=(
            COMMON_TITLE,
            COMMON_DATE,
            COMMON_HEADERS,
            Region("content", (1, 140, 1359, 689), "exact", "struttura, conti e totali completi"),
            Region("totals", (10, 310, 300, 365), "exact", "totale patrimonio netto"),
        ),
        expected=("31/12/2026", "Patrimonio netto", "Conti bancari e cassa", "1.001,30"),
    ),
    PageSpec(
        key="saldo-2026_07_personalizzato",
        group="Disponibilità",
        row=2,
        radio=None,
        from_date="01/01/2026",
        to_date="31/12/2026",
        reference=OLD / "orig_r_saldo-2026_07_personalizzato.png",
        title="Saldo conti al 31/12/2026",
        regions=(
            COMMON_TITLE,
            COMMON_DATE,
            COMMON_HEADERS,
            Region("content", (1, 140, 1359, 689), "exact", "struttura, conti e totali completi"),
            Region("totals", (10, 310, 300, 365), "exact", "totale patrimonio netto"),
        ),
        expected=("31/12/2026", "Saldo conti", "Fineco Corrente", "1.001,30"),
    ),
    PageSpec(
        key="scadenzario-2026_07_personalizzato",
        group="Impegni di spesa",
        row=0,
        radio=None,
        from_date="01/01/2026",
        to_date="31/12/2026",
        reference=OLD / "orig_r_scadenzario-2026_07_personalizzato.png",
        title="Scadenzario 01/01/2026-31/12/2026",
        regions=(
            COMMON_TITLE,
            COMMON_DATE,
            Region("headers", (0, 140, 500, 164), "exact", "intestazioni Data/Frequenza/Beneficiario/Importo"),
            # Il riferimento storico valido NON ha righe: il corpo deve restare
            # vuoto. Questo controllo fallisce se compare una riga o un totale.
            Region("empty_body", (1, 170, 1359, 689), "exact", "assenza di righe nell'intero corpo, come nel riferimento"),
        ),
        expected=("01/01/2026", "31/12/2026", "Scadenzario", "Data", "Beneficiario"),
    ),
    PageSpec(
        key="valore_conto-2026_07_personalizzato",
        group="Investimenti",
        row=0,
        radio=None,
        from_date="01/01/2026",
        to_date="31/12/2026",
        reference=OLD / "orig_r_valore_conto-2026_07_personalizzato.png",
        title="Valore portafoglio per conto investimenti al 31/12/2026",
        regions=(
            COMMON_TITLE,
            COMMON_DATE,
            COMMON_HEADERS,
            Region("content", (1, 140, 1359, 689), "exact", "tabella investimenti e totale"),
            Region("totals", (10, 200, 850, 225), "exact", "totale generale"),
        ),
        expected=("31/12/2026", "Valore portaf. per conto investimenti", "Totale generale", "0,00"),
    ),
)


@dataclass
class ValidationReport:
    page: str
    ok: bool
    failures: list[str] = field(default_factory=list)
    full_diff_pixels: int = 0
    full_diff_pct: float = 0.0
    regions: dict[str, dict] = field(default_factory=dict)
    size: tuple[int, int] = (0, 0)

    def to_dict(self) -> dict:
        return {
            "page": self.page,
            "ok": self.ok,
            "failures": self.failures,
            "full_diff_pixels": self.full_diff_pixels,
            "full_diff_pct": round(self.full_diff_pct, 6),
            "regions": self.regions,
            "size": list(self.size),
        }


@dataclass(frozen=True)
class Control:
    hwnd: int
    parent: int
    ctrl_id: int
    class_name: str
    text: str
    rect: tuple[int, int, int, int]
    style: int


@dataclass(frozen=True)
class DateControl:
    label: str
    hwnd: int
    class_name: str
    rect: tuple[int, int, int, int]
    value: str

    def as_dict(self) -> dict:
        return {
            "label": self.label,
            "hwnd": int(self.hwnd),
            "class": self.class_name,
            "rect": list(self.rect),
            "value": self.value,
        }


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def image_hash(image: Image.Image) -> str:
    return hashlib.sha256(image.tobytes()).hexdigest()


def _diff_count(a: Image.Image, b: Image.Image) -> int:
    if a.size != b.size:
        return a.width * a.height
    diff = ImageChops.difference(a.convert("RGB"), b.convert("RGB"))
    r, g, bl = diff.split()
    mask = ImageChops.lighter(ImageChops.lighter(r, g), bl).point(lambda v: 255 if v else 0)
    return mask.histogram()[255]


def _ink_count(image: Image.Image) -> int:
    """Pixel che differiscono dal fondo dominante della regione.

    Il fondo dei rendiconti non è bianco puro (è beige/crema): contare i
    pixel diversi da (255,255,255) renderebbe “piena” anche una pagina vuota.
    Si usa quindi il colore più frequente e si contano solo testo, linee e
    contenuto.
    """
    colors = image.getcolors(image.width * image.height) or []
    if not colors:
        return 0
    background = max(colors, key=lambda item: item[0])[1]
    return sum(
        count
        for count, color in colors
        if max(abs(color[i] - background[i]) for i in range(3)) > 8
    )


def _check_region(image: Image.Image, reference: Image.Image, region: Region) -> tuple[bool, dict]:
    bbox = region.bbox
    a = image.crop(bbox)
    b = reference.crop(bbox)
    diff = _diff_count(a, b)
    ink = _ink_count(a)
    ref_ink = _ink_count(b)
    passed = diff == 0
    if region.kind == "blank":
        passed = passed and ink == 0
    elif region.name in ("content", "totals", "headers", "date", "title"):
        # Il riferimento deve avere contenuto semantico, non solo il fondo
        # beige: questo evita che una regione vuota venga accettata come
        # “intestazione” o “totale”.
        passed = passed and ref_ink > 0
    return passed, {
        "kind": region.kind,
        "bbox": list(bbox),
        "description": region.description,
        "diff_pixels": diff,
        "ink_pixels": ink,
        "reference_ink_pixels": ref_ink,
    }


def validate_image(image: Image.Image, spec: PageSpec) -> ValidationReport:
    """Confronta una pagina con il riferimento storico valido.

    L'accettazione non usa la soglia dello 0,5%: ogni regione semantica deve
    combaciare esattamente. La differenza globale è registrata solo come
    diagnostica.
    """
    report = ValidationReport(page=spec.key, ok=False, size=image.size)
    if image.size != EXPECTED_SIZE:
        report.failures.append(f"dimensioni {image.size}, attese {EXPECTED_SIZE}")
        return report
    reference = Image.open(spec.reference).convert("RGB")
    if reference.size != EXPECTED_SIZE:
        report.failures.append(f"riferimento {spec.reference.name}: dimensioni {reference.size}")
        return report
    total = image.width * image.height
    report.full_diff_pixels = _diff_count(image, reference)
    report.full_diff_pct = report.full_diff_pixels / total * 100 if total else 100.0
    for region in spec.regions:
        passed, info = _check_region(image, reference, region)
        report.regions[region.name] = info
        if not passed:
            report.failures.append(region.name)
    report.ok = not report.failures
    return report


def evaluate_sequence(
    frames: list[Image.Image],
    spec: PageSpec,
    required: int = 3,
) -> tuple[bool, ValidationReport | None, int]:
    """Tre frame identici e semanticamente validi consecutivi."""
    previous = None
    stable = 0
    last_report = None
    for image in frames:
        report = validate_image(image, spec)
        digest = image_hash(image)
        if report.ok and digest == previous:
            stable += 1
        else:
            stable = 1 if report.ok else 0
        previous = digest
        last_report = report
    return stable >= required, last_report, stable


def _control_text(hwnd: int) -> str:
    length = u.GetWindowTextLengthW(hwnd)
    buffer = ctypes.create_unicode_buffer(length + 1)
    u.GetWindowTextW(hwnd, buffer, length + 1)
    return buffer.value


def enum_controls(root: int) -> list[Control]:
    rows: list[Control] = []

    @ctypes.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)
    def callback(hwnd, _lparam):
        if not u.IsWindowVisible(hwnd):
            return True
        rect = wt.RECT()
        u.GetWindowRect(hwnd, ctypes.byref(rect))
        top_left = wt.POINT(rect.left, rect.top)
        bottom_right = wt.POINT(rect.right, rect.bottom)
        u.ScreenToClient(root, ctypes.byref(top_left))
        u.ScreenToClient(root, ctypes.byref(bottom_right))
        rows.append(
            Control(
                hwnd=hwnd,
                parent=u.GetParent(hwnd),
                ctrl_id=u.GetDlgCtrlID(hwnd),
                class_name=__import__("golden").class_of(hwnd),
                text=_control_text(hwnd),
                rect=(top_left.x, top_left.y, bottom_right.x, bottom_right.y),
                style=u.GetWindowLongW(hwnd, GWL_STYLE),
            )
        )
        return True

    u.EnumChildWindows(root, callback, 0)
    return rows


def _normal(text: str) -> str:
    return " ".join(text.replace("&", "").split()).lower()


def find_date_controls(dlg: int) -> list[DateControl]:
    """Trova i campi data per etichetta, non per sola coordinata."""
    return match_date_controls(enum_controls(dlg))


def match_date_controls(controls: list[Control]) -> list[DateControl]:
    labels = [
        c for c in controls
        if c.class_name.lower() in ("classmoneystatic", "static")
        and (
            "visualizza saldi" in _normal(c.text)
            or _normal(c.text) in ("da", "da:", "dal", "a", "a:", "al")
            or "in data" in _normal(c.text)
        )
    ]
    if not labels:
        raise CaptureError("nessuna etichetta data trovata nel dialogo")
    candidates = [
        c for c in controls
        if c.class_name.lower() in (
            "edit", "classregedit", "combobox", "classmoneycombo",
            "classmoneybasecombobox", "sysdatetimepick32",
        )
        and c.rect[3] > 50
        and c.rect[0] < 500
    ]
    selected: list[DateControl] = []
    for label in labels:
        label_center = (label.rect[1] + label.rect[3]) // 2
        same_row = [
            c for c in candidates
            if abs(((c.rect[1] + c.rect[3]) // 2) - label_center) <= 14
            and c.rect[2] >= label.rect[2] - 2
            and c.hwnd != label.hwnd
        ]
        if not same_row:
            continue
        # Un ComboBox può avere un Edit figlio: si prende il controllo esterno
        # con priorità, perché è quello che possiede lo stato del campo.
        priority = {
            "sysdatetimepick32": 0,
            "classmoneybasecombobox": 1,
            "classmoneycombo": 1,
            "combobox": 1,
            "classregedit": 2,
            "edit": 2,
        }
        same_row.sort(key=lambda c: (max(0, c.rect[0] - label.rect[2]), priority.get(c.class_name.lower(), 9), -(c.rect[2]-c.rect[0])*(c.rect[3]-c.rect[1])))
        chosen = same_row[0]
        selected.append(
            DateControl(
                label=label.text,
                hwnd=chosen.hwnd,
                class_name=chosen.class_name,
                rect=chosen.rect,
                value=chosen.text,
            )
        )
    if not selected:
        tree = "\n".join(f"{c.class_name} {c.ctrl_id} {c.text!r} {c.rect}" for c in controls)
        raise CaptureError(f"campi data non associabili alle etichette\n{tree}")
    if len(selected) > 2 or len({c.hwnd for c in selected}) != len(selected):
        raise CaptureError("campi data ambigui")
    if len(selected) == 2:
        starts = [c for c in selected if _normal(c.label).rstrip(':') in ('da', 'dal')]
        ends = [c for c in selected if _normal(c.label).rstrip(':') in ('a', 'al')]
        if len(starts) != 1 or len(ends) != 1:
            raise CaptureError("campi Da/A non identificati univocamente")
        selected = [starts[0], ends[0]]
    return selected


def _send(hwnd: int, message: int, wparam: int = 0, lparam: int = 0) -> None:
    u.SendMessageW(hwnd, message, wparam, lparam)


def _key(hwnd: int, vk: int) -> None:
    _send(hwnd, WM_KEYDOWN, vk, 1)
    _send(hwnd, WM_KEYUP, vk, 1)


def _clear_edit(hwnd: int) -> None:
    _send(hwnd, EM_SETSEL, 0, -1)
    _send(hwnd, WM_CLEAR)
    _key(hwnd, VK_END)
    for _ in range(14):
        _key(hwnd, VK_BACK)


def set_edit_direct(hwnd: int, text: str) -> None:
    """Input diretto sull'edit: nessuna notifica artificiale al parent."""
    _send(hwnd, WM_SETFOCUS)
    _clear_edit(hwnd)
    for char in text:
        _send(hwnd, WM_CHAR, ord(char), 1)
    _key(hwnd, VK_TAB)


def _parse_date(text: str) -> tuple[int, int, int]:
    day, month, year = (int(part) for part in text.split("/"))
    return year, month, day


def set_dtp_direct(hwnd: int, text: str) -> None:
    class SYSTEMTIME(ctypes.Structure):
        _fields_ = [
            ("wYear", wt.WORD), ("wMonth", wt.WORD), ("wDayOfWeek", wt.WORD),
            ("wDay", wt.WORD), ("wHour", wt.WORD), ("wMinute", wt.WORD),
            ("wSecond", wt.WORD), ("wMilliseconds", wt.WORD),
        ]

    year, month, day = _parse_date(text)
    value = SYSTEMTIME(wYear=year, wMonth=month, wDay=day)
    _send(hwnd, DTM_SETSYSTEMTIME, GDT_VALID, ctypes.addressof(value))


def _combo_edit(hwnd: int) -> int:
    class COMBOBOXINFO(ctypes.Structure):
        _fields_ = [
            ("cbSize", wt.DWORD), ("rcItem", wt.RECT), ("rcButton", wt.RECT),
            ("stateButton", wt.DWORD), ("hwndCombo", wt.HWND),
            ("hwndItem", wt.HWND), ("hwndList", wt.HWND),
        ]

    info = COMBOBOXINFO()
    info.cbSize = ctypes.sizeof(COMBOBOXINFO)
    if not u.GetComboBoxInfo(hwnd, ctypes.byref(info)) or not info.hwndItem:
        raise CaptureError("ComboBox senza controllo edit")
    return int(info.hwndItem)


def set_date_direct(control: DateControl, text: str) -> str:
    name = control.class_name.lower()
    if name == "sysdatetimepick32":
        raise CaptureError("DateTimePicker in altro processo: invio puntatore non sicuro")
    if "combo" in name:
        # Il valore è digitato nell'edit interno del combo; non si inviano
        # CBN_* artificiali. Il controllo deve elaborare l'input da solo.
        edit = _combo_edit(control.hwnd)
        set_edit_direct(edit, text)
        return "combo_edit_wm_char"
    set_edit_direct(control.hwnd, text)
    return "edit_wm_char"


# --- fallback tastiera reale ------------------------------------------------

class KEYBDINPUT(ctypes.Structure):
    _fields_ = [
        ("wVk", wt.WORD), ("wScan", wt.WORD), ("dwFlags", wt.DWORD),
        ("time", wt.DWORD), ("dwExtraInfo", ctypes.c_size_t),
    ]


class MOUSEINPUT(ctypes.Structure):
    _fields_ = [("dx", wt.LONG), ("dy", wt.LONG), ("mouseData", wt.DWORD),
                ("dwFlags", wt.DWORD), ("time", wt.DWORD), ("dwExtraInfo", ctypes.c_size_t)]


class _INPUTUNION(ctypes.Union):
    _fields_ = [("ki", KEYBDINPUT), ("mi", MOUSEINPUT)]


class INPUT(ctypes.Structure):
    _fields_ = [("type", wt.DWORD), ("union", _INPUTUNION)]


class GUITHREADINFO(ctypes.Structure):
    _fields_ = [
        ("cbSize", wt.DWORD), ("flags", wt.DWORD), ("hwndActive", wt.HWND),
        ("hwndFocus", wt.HWND), ("hwndCapture", wt.HWND),
        ("hwndMenuOwner", wt.HWND), ("hwndMoveSize", wt.HWND),
        ("hwndCaret", wt.HWND), ("rcCaret", wt.RECT),
    ]


def _verify_focus(dlg: int, control: int) -> None:
    if u.GetForegroundWindow() != dlg:
        raise CaptureError("fallback tastiera: il dialogo non è in primo piano")
    thread = u.GetWindowThreadProcessId(dlg, None)
    info = GUITHREADINFO()
    info.cbSize = ctypes.sizeof(GUITHREADINFO)
    if not u.GetGUIThreadInfo(thread, ctypes.byref(info)):
        raise CaptureError("fallback tastiera: GetGUIThreadInfo fallita")
    focus = int(info.hwndFocus)
    if focus != control and not u.IsChild(control, focus):
        raise CaptureError("fallback tastiera: il fuoco non è sul campo data")


def _send_unicode(text: str) -> None:
    inputs = (INPUT * (len(text) * 2))()
    index = 0
    for char in text:
        for flags in (0x0004, 0x0004 | 0x0002):  # KEYEVENTF_UNICODE, keyup
            inputs[index].type = 1
            inputs[index].union.ki = KEYBDINPUT(
                wVk=0, wScan=ord(char), dwFlags=flags, time=0, dwExtraInfo=0
            )
            index += 1
    u.SendInput.argtypes = [wt.UINT, ctypes.POINTER(INPUT), ctypes.c_int]
    u.SendInput.restype = wt.UINT
    sent = u.SendInput(len(inputs), inputs, ctypes.sizeof(INPUT))
    if sent != len(inputs):
        raise CaptureError("fallback tastiera: SendInput incompleto")


def _send_vk(vk: int) -> None:
    inputs = (INPUT * 2)()
    for index, flags in enumerate((0, 0x0002)):
        inputs[index].type = 1
        inputs[index].union.ki = KEYBDINPUT(
            wVk=vk, wScan=0, dwFlags=flags, time=0, dwExtraInfo=0
        )
    u.SendInput.argtypes = [wt.UINT, ctypes.POINTER(INPUT), ctypes.c_int]
    u.SendInput.restype = wt.UINT
    if u.SendInput(2, inputs, ctypes.sizeof(INPUT)) != 2:
        raise CaptureError("fallback tastiera: SendInput incompleto")


def set_edit_keyboard(dlg: int, hwnd: int, text: str) -> None:
    """Alternativa: eventi tastiera reali solo sul controllo verificato."""
    # SetFocus vale solo per la coda del thread chiamante: collega temporaneamente
    # la coda del dialogo e verifica il risultato prima di qualsiasi input.
    kernel = ctypes.windll.kernel32
    kernel.GetCurrentThreadId.restype = wt.DWORD
    u.AttachThreadInput.argtypes = [wt.DWORD, wt.DWORD, wt.BOOL]
    u.AttachThreadInput.restype = wt.BOOL
    ours, theirs = kernel.GetCurrentThreadId(), u.GetWindowThreadProcessId(dlg, None)
    if not theirs or not u.AttachThreadInput(ours, theirs, True):
        raise CaptureError("fallback tastiera: collegamento thread fallito")
    try:
        # Nessun SetForegroundWindow: la finestra resta fuori schermo e il
        # focus viene chiesto solo alla coda del dialogo, senza portarlo sopra
        # al lavoro dell'utente.
        u.SetFocus(hwnd)
        time.sleep(0.2)
        _verify_focus(dlg, hwnd)
    finally:
        u.AttachThreadInput(ours, theirs, False)
    _verify_focus(dlg, hwnd)
    _send_vk(VK_END)
    time.sleep(0.05)
    for _ in range(14):
        _verify_focus(dlg, hwnd)
        _send_vk(VK_BACK)
        time.sleep(0.03)
    for char in text:
        _verify_focus(dlg, hwnd)
        _send_unicode(char)
        time.sleep(0.05)
    # SendInput accoda i messaggi: dare al dialogo il tempo di elaborarli
    # prima che Tab o il pulsante OK possano applicare il valore precedente.
    time.sleep(0.4)
    _verify_focus(dlg, hwnd)
    _send_vk(VK_TAB)
    time.sleep(0.5)


# --- navigazione e sessione originale --------------------------------------


def _app_root(explicit: Path | None) -> Path:
    candidates = []
    if explicit:
        candidates.append(explicit)
    env = os.environ.get("MONEY_APP")
    if env:
        candidates.append(Path(env))
    candidates += [ROOT.parent.parent / "money aggiornato" / "work" / "payload"]
    for path in candidates:
        if (path / "System" / "msmoney.exe").is_file() or (path / "msmoney.exe").is_file():
            return path
    raise CaptureError("albero dell'originale non trovato: usare --app")


def assert_copy_path(path: Path, source: Path, sandbox: Path) -> None:
    """Rifiuta ogni archivio che non sia la copia usa-e-getta."""
    resolved = path.resolve()
    if resolved == source.resolve() or (resolved.exists() and source.exists() and os.path.samefile(resolved, source)):
        raise CaptureError("tentativo di aprire l'archivio sorgente, non una copia")
    try:
        resolved.relative_to(sandbox.resolve())
    except ValueError as exc:
        raise CaptureError(f"archivio fuori dalla sandbox: {resolved}") from exc
    if not resolved.is_file():
        raise CaptureError(f"copia inesistente: {resolved}")


def _set_client_size(hwnd: int, width: int = 1360, height: int = 725) -> None:
    import nav

    outer = wt.RECT()
    client = wt.RECT()
    u.GetWindowRect(hwnd, ctypes.byref(outer))
    u.GetClientRect(hwnd, ctypes.byref(client))
    extra_w = (outer.right - outer.left) - client.right
    extra_h = (outer.bottom - outer.top) - client.bottom
    u.SetWindowPos(hwnd, 0, 2000, 2000, width + extra_w, height + extra_h, 0x0004 | 0x0010)
    time.sleep(0.4)
    nav.park(hwnd)
    u.GetClientRect(hwnd, ctypes.byref(client))
    if (client.right, client.bottom) != (width, height):
        raise CaptureError(f"area cliente {client.right}x{client.bottom}, attesa {width}x{height}")


def _find_button_prefix(root: int, prefix: str) -> int:
    import nav

    normal = _normal(prefix)
    found = [
        c for c in enum_controls(root)
        if c.class_name.lower() == "classmoneypushbutton"
        and _normal(c.text).startswith(normal)
    ]
    if not found:
        return 0
    found.sort(key=lambda c: (c.rect[2] - c.rect[0]) * (c.rect[3] - c.rect[1]))
    return found[0].hwnd


def open_report(session, spec: PageSpec):
    import nav

    session.command(159, delay=1.2)
    group = nav.find_child(session.hwnd, "ClassMoneyRadiobutton", spec.group)
    if not nav.press(group, pause=1.0):
        raise CaptureError(f"{spec.output}: gruppo {spec.group!r} non trovato")
    time.sleep(0.5)
    listbox = nav.find_child(session.hwnd, "ListBox")
    go = nav.find_child(session.hwnd, "ClassMoneyPushbutton", "Vai a rendic./grafico")
    if not nav.select_item(listbox, spec.row) or not nav.press(go, pause=3.0):
        raise CaptureError(f"{spec.output}: selettore non usabile")
    deadline = time.monotonic() + 20
    while time.monotonic() < deadline:
        if _find_button_prefix(session.hwnd, "Personali"):
            return
        time.sleep(0.25)
    raise CaptureError(f"{spec.output}: pulsante Personalizza non comparso")


def open_personalizza(session) -> int:
    import nav

    button = _find_button_prefix(session.hwnd, "Personali")
    if not button or not nav.press(button, pause=1.2):
        raise CaptureError("pulsante Personalizza non premibile")
    dialog = session.dialog("Personalizza", delay=0.8)
    if not dialog:
        raise CaptureError("dialogo Personalizza non trovato")
    return dialog


def _select_radio(dlg: int, label: str) -> None:
    import nav

    button = nav.find_child(dlg, "ClassMoneyRadiobutton", label)
    if not button or not nav.press(button, pause=0.5):
        raise CaptureError(f"radio {label!r} non trovato")


def _click_ok(dlg: int) -> None:
    import nav

    button = nav.find_child(dlg, "ClassMoneyPushbutton", "OK")
    if not button:
        raise CaptureError("pulsante OK non trovato")
    nav.press(button, pause=0.8)
    deadline = time.monotonic() + 15
    while time.monotonic() < deadline:
        if not u.IsWindow(dlg):
            return
        time.sleep(0.25)
    raise CaptureError("il dialogo Personalizza non si è chiuso")


def wait_for_ready(
    hwnd: int,
    spec: PageSpec,
    staging_frame: Path,
    timeout: float = 30.0,
    required: int = 3,
) -> ValidationReport:
    import golden

    deadline = time.monotonic() + timeout
    previous = None
    stable = 0
    last = None
    while time.monotonic() < deadline:
        image = golden.capture(hwnd, staging_frame)
        report = validate_image(image, spec)
        digest = image_hash(image)
        if report.ok and digest == previous:
            stable += 1
        else:
            stable = 1 if report.ok else 0
        previous = digest
        last = report
        if stable >= required:
            return report
        time.sleep(0.25)
    if last is None:
        raise CaptureError(f"{spec.output}: nessun frame catturato")
    raise CaptureError(
        f"{spec.output}: pagina non pronta; stabilita={stable}; "
        f"errori={last.failures or 'nessuno'}; diff={last.full_diff_pct:.3f}%"
    )


def _set_date(dlg: int, control: DateControl, text: str, mode: str) -> str:
    if mode == "keyboard":
        set_edit_keyboard(dlg, control.hwnd, text)
        return "keyboard_sendinput"
    return set_date_direct(control, text)


def capture_one(session, spec: PageSpec, staging: Path, mode: str = "direct") -> dict:
    import golden

    open_report(session, spec)
    dialog = open_personalizza(session)
    try:
        if not (session.date_fields(dialog) and session.has_date_label(dialog)):
            if not session.select_tab(dialog, "Data"):
                raise CaptureError(f"{spec.output}: scheda Data non trovata")
        fields = find_date_controls(dialog)
        expected_count = 2 if spec.group == "Impegni di spesa" else 1
        if len(fields) != expected_count:
            raise CaptureError(f"{spec.output}: attesi {expected_count} campi data, trovati {len(fields)}")
        values = (spec.from_date, spec.to_date) if len(fields) >= 2 else (spec.to_date,)
        events = []
        for control, text in zip(fields, values):
            method = _set_date(dialog, control, text, mode)
            events.append({"control": control.as_dict(), "target": text, "method": method})
        if spec.radio:
            _select_radio(dialog, spec.radio)
        _click_ok(dialog)
    except Exception:
        if u.IsWindow(dialog):
            # Annulla, non OK: non si vuole applicare uno stato parziale.
            _send(dialog, 0x0010)  # WM_CLOSE
        raise

    frame_tmp = staging / f".{spec.output}.png"
    report = wait_for_ready(session.hwnd, spec, frame_tmp)
    image = Image.open(frame_tmp).convert("RGB")
    image.save(staging / f"{spec.output}.png")
    frame_tmp.unlink(missing_ok=True)
    manifest = {
        "tool": "report_capture.py",
        "shot": spec.output,
        "note": spec.title,
        "archive": {
            "path": str(session.archive),
            "sha256": sha256(session.archive),
        },
        "source": {"path": str(session.source), "sha256": session.source_hash},
        "binaries": __import__("orig_reports").binary_hashes(),
        "window": golden.title_of(session.hwnd),
        "client": list(image.size),
        "steps": session.steps + [{"action": "validated_capture", "page": spec.output}],
        "controls": events,
        "validation": report.to_dict(),
        "expected": list(spec.expected),
        "reference": {"path": str(spec.reference), "sha256": sha256(spec.reference)},
        "captured_at": datetime.now(timezone.utc).isoformat(timespec="seconds"),
    }
    (staging / f"{spec.output}.json").write_text(
        json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    return manifest


def publish_group(staging: Path, target: Path, names: list[str]) -> None:
    """Attiva con un solo rename un gruppo completo e immutabile."""
    specs = {spec.output: spec for spec in SPECS}
    if len(names) != len(specs) or set(names) != set(specs):
        raise CaptureError("elenco gruppo incompleto")
    for name in names:
        png, manifest = staging / f"{name}.png", staging / f"{name}.json"
        try:
            data = json.loads(manifest.read_text(encoding="utf-8"))
            with Image.open(png) as img:
                report = validate_image(img.convert("RGB"), specs[name])
        except (OSError, ValueError) as exc:
            raise CaptureError(f"gruppo incompleto: {name}") from exc
        if not data.get("validation", {}).get("ok") or not report.ok:
            raise CaptureError(f"gruppo non valido: {name}")
    target.mkdir(parents=True, exist_ok=True)
    groups = target / "report_groups"
    groups.mkdir(exist_ok=True)
    group_id = uuid.uuid4().hex
    directory = groups / group_id
    directory.mkdir()
    pointer_tmp = target / f".report_group-{group_id}.tmp"
    try:
        entries = {}
        for name in names:
            entries[name] = {}
            for suffix in ("png", "json"):
                src, dst = staging / f"{name}.{suffix}", directory / f"{name}.{suffix}"
                shutil.copyfile(src, dst)
                with open(dst, "rb+") as handle:
                    handle.flush()
                    os.fsync(handle.fileno())
                entries[name][suffix] = sha256(dst)
        with open(pointer_tmp, "x", encoding="utf-8") as handle:
            json.dump({"group": group_id, "files": entries}, handle, sort_keys=True)
            handle.flush()
            os.fsync(handle.fileno())
        # Questa è l'unica operazione che cambia la generazione visibile.
        os.replace(pointer_tmp, target / "report_group.json")
    except Exception as exc:
        pointer_tmp.unlink(missing_ok=True)
        # I gruppi precedenti non vengono mai toccati.
        shutil.rmtree(directory, ignore_errors=True)
        raise CaptureError(f"attivazione gruppo fallita: {exc}") from exc


def run_session(app: Path, mode: str, staging: Path) -> None:
    """Esegue la sessione originale. Non viene chiamata dai test offline."""
    import golden
    import nav
    import orig_reports

    if sha256(SOURCE) != SOURCE_SHA:
        raise CaptureError("archivio congelato non certificato")
    expected_app = (ROOT.parent.parent / "money aggiornato" / "work" / "payload").resolve()
    if app.resolve() != expected_app:
        raise CaptureError("albero originale diverso dal riferimento richiesto")
    golden.APP = app
    golden.EXE_DIR = golden._exe_dir(app)
    for filename, expected in {
        "msmoney.exe": "0bb3e0d292ee92eee499022a90390ec8e88b10b833c3760946e05f15210bc11d",
        "mnyob99.dll": "2e20ab92844719f96b76d434793485efcc16130965286ae000f45985581df3c5",
    }.items():
        if sha256(golden.EXE_DIR / filename) != expected:
            raise CaptureError(f"binario non certificato: {filename}")
    golden.ensure_no_money()
    source_hash = sha256(SOURCE)
    with tempfile.TemporaryDirectory(prefix="money_report_session_", dir=STAGING_PARENT) as directory:
        sandbox = Path(directory)
        copy = sandbox / "session.mny"
        shutil.copy2(SOURCE, copy)
        assert_copy_path(copy, SOURCE, sandbox)
        if sha256(copy) != source_hash:
            raise CaptureError("copia dell'archivio non corrispondente")
        session = orig_reports.Session(copy, SOURCE, source_hash)
        try:
            session.open(wait=6.0)
            golden.close_help_pane(session.hwnd)
            _set_client_size(session.hwnd)
            for spec in SPECS:
                print(f"  cattura {spec.output} ...", flush=True)
                capture_one(session, spec, staging, mode)
            session.close()
            session = None
            # Pubblicazione solo dopo la chiusura e la verifica della sorgente.
            if sha256(SOURCE) != source_hash:
                raise CaptureError("la sorgente è cambiata durante la sessione")
            for name in [spec.output for spec in SPECS]:
                if not (staging / f"{name}.json").is_file():
                    raise CaptureError(f"manca la validazione di {name}")
            publish_group(staging, TARGET, [spec.output for spec in SPECS])
        finally:
            if session is not None:
                session.close()


def offline_check() -> int:
    """Controllo offline: riferimenti, regioni e disponibilità degli asset."""
    errors = []
    for spec in SPECS:
        if not spec.reference.is_file():
            errors.append(f"riferimento mancante: {spec.reference}")
            continue
        with Image.open(spec.reference) as image:
            report = validate_image(image.convert("RGB"), spec)
        if not report.ok:
            errors.append(f"{spec.key}: {report.failures}")
    if errors:
        for error in errors:
            print("ERRORE:", error)
        return 1
    print(f"offline: {len(SPECS)} riferimenti validi, nessuna apertura di Money")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--execute", action="store_true", help="apre l'originale su una copia")
    parser.add_argument(
        "--confirm-original-session",
        action="store_true",
        help="seconda conferma esplicita per la sessione originale",
    )
    parser.add_argument("--input", choices=("direct", "keyboard"), default="direct")
    parser.add_argument("--app", type=Path, help="albero installato dell'originale")
    parser.add_argument(
        "--staging",
        type=Path,
        help="directory di staging (default: temporanea sotto .parity)",
    )
    args = parser.parse_args(argv)
    if not args.execute:
        return offline_check()
    if not args.confirm_original_session:
        raise SystemExit("serve --confirm-original-session oltre a --execute")
    app = _app_root(args.app)
    if args.staging:
        staging = args.staging
        staging.mkdir(parents=True, exist_ok=True)
        run_session(app, args.input, staging)
        return 0
    with tempfile.TemporaryDirectory(prefix="money_report_staging_", dir=STAGING_PARENT) as directory:
        run_session(app, args.input, Path(directory))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
