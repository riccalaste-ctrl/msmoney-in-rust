# -*- coding: utf-8 -*-
"""Estrae i dialoghi RT_DIALOG(5) dai binari originali in un JSON completo.

Uso:
    python tools/extract_dialog_resources.py [cartella_bin] [uscita]

A differenza dei dump testuali, qui si leggono i byte del template: ogni
controllo porta con sé stile ed exstyle esatti, help ID, posizione in DLU e
testo Unicode. È la fonte che serve al motore a template per distinguere un
pulsante da una casella, un group box da un pulsante owner-draw, e per
conoscere l'ordine di tabulazione (WS_TABSTOP).

Il formato gestisce sia DLGTEMPLATE (senza testa estesa) sia DLGTEMPLATEEX,
con menu, classe, titolo, DS_SETFONT e controlli allineati a 4 byte.
"""
from __future__ import annotations

import json
import os
import struct
import sys


# ---------------------------------------------------------------- PE/rsrc ---

def _u16z(data: bytes, off: int) -> tuple[str, int]:
    end = off
    while end + 1 < len(data) and not (data[end] == 0 and data[end + 1] == 0):
        end += 2
    return data[off:end].decode("utf-16-le", errors="replace"), end + 2


def _sections(data: bytes):
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    n_sec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
    opt_size = struct.unpack_from("<H", data, e_lfanew + 20)[0]
    sec_off = e_lfanew + 24 + opt_size
    sections = []
    rsrc_va = None
    for i in range(n_sec):
        name, vsz, vaddr, rawsz, rawptr = struct.unpack_from("<8s4I", data, sec_off + i * 40)[:5]
        sections.append((vaddr, vsz, rawptr, rawsz))
        if name.rstrip(b"\x00") == b".rsrc":
            rsrc_va = vaddr
    return sections, rsrc_va


def _entries(data: bytes, off: int, n: int):
    return [struct.unpack_from("<2I", data, off + 16 + i * 8) for i in range(n)]


def _dirs(data: bytes, off: int) -> int:
    n_named, n_id = struct.unpack_from("<2H", data, off + 12)
    return n_named + n_id


def _resources(path: str, rtype: int):
    """Restituisce (id, lang, bytes) per ogni risorsa del tipo richiesto."""
    data = open(path, "rb").read()
    sections, rsrc_va = _sections(data)
    if rsrc_va is None:
        return []

    def raw(rva: int):
        for vaddr, vsz, rawptr, rawsz in sections:
            if vaddr <= rva < vaddr + max(vsz, rawsz):
                return rawptr + (rva - vaddr)
        return None

    base = raw(rsrc_va)
    out = []
    for name, val in _entries(data, base, _dirs(data, base)):
        if (name & 0x7FFFFFFF) != rtype or (name & 0x80000000) or not (val & 0x80000000):
            continue
        d2 = base + (val & 0x7FFFFFFF)
        for iname, ival in _entries(data, d2, _dirs(data, d2)):
            if ival & 0x80000000:
                d3 = base + (ival & 0x7FFFFFFF)
                for liname, lval in _entries(data, d3, _dirs(data, d3)):
                    if not (lval & 0x80000000):
                        rva, size = struct.unpack_from("<2I", data, base + (lval & 0x7FFFFFFF))
                        off = raw(rva)
                        out.append((iname & 0xFFFF, liname & 0xFFFF, data[off:off + size]))
    return out


# ------------------------------------------------------------- templates ---

def _align(off: int, n: int = 4) -> int:
    return (off + n - 1) // n * n


ATOMS = {
    0x80: "BUTTON",
    0x81: "EDIT",
    0x82: "STATIC",
    0x83: "LISTBOX",
    0x84: "SCROLLBAR",
    0x85: "COMBOBOX",
}


def _var_str(data: bytes, off: int) -> tuple[str, int]:
    word = struct.unpack_from("<H", data, off)[0]
    if word == 0:
        return "", off + 2
    if word == 0xFFFF:
        return "", off + 4
    return _u16z(data, off)


def _class_at(data: bytes, off: int) -> tuple[str, int]:
    word = struct.unpack_from("<H", data, off)[0]
    if word == 0:
        return "", off + 2
    if word == 0xFFFF:
        atom = struct.unpack_from("<H", data, off + 2)[0]
        return ATOMS.get(atom, "atom:%d" % atom), off + 4
    return _u16z(data, off)


def parse_dialog(data: bytes) -> dict:
    extended = len(data) >= 4 and struct.unpack_from("<HH", data, 0) == (1, 0xFFFF)
    if extended:
        dlg_ver, signature, help_id, ex_style, style, count = struct.unpack_from(
            "<HHIIIH", data, 0
        )
        x, y, cx, cy = struct.unpack_from("<4h", data, 18)
        off = 26
    else:
        style, ex_style, count, x, y, cx, cy = struct.unpack_from("<IIH4h", data, 0)
        help_id = 0
        off = 18

    _menu, off = _var_str(data, off)
    _window_class, off = _var_str(data, off)
    title, off = _var_str(data, off)

    font = None
    if style & 0x40:  # DS_SETFONT
        if extended:
            points, weight = struct.unpack_from("<HH", data, off)
            off += 4
            italic, charset = data[off], data[off + 1]
            off += 2
            face, off = _u16z(data, off)
        else:
            points = struct.unpack_from("<H", data, off)[0]
            off += 2
            weight, italic, charset = 400, 0, 0
            face, off = _u16z(data, off)
        font = {
            "name": face,
            "size": points,
            "weight": weight,
            "italic": bool(italic),
            "charset": charset,
        }

    controls = []
    for _ in range(count):
        off = _align(off)
        if extended:
            control_help, control_ex, control_style = struct.unpack_from("<III", data, off)
            x0, y0, w0, h0 = struct.unpack_from("<4h", data, off + 12)
            control_id = struct.unpack_from("<I", data, off + 20)[0] & 0xFFFF
            off += 24
        else:
            control_style, control_ex = struct.unpack_from("<II", data, off)
            control_help = 0
            x0, y0, w0, h0 = struct.unpack_from("<4h", data, off + 8)
            control_id = struct.unpack_from("<H", data, off + 16)[0]
            off += 18
        control_class, off = _class_at(data, off)
        text, off = _var_str(data, off)
        extra = struct.unpack_from("<H", data, off)[0]
        off += 2 + extra
        controls.append(
            {
                "id": control_id,
                "class": control_class,
                "style": control_style,
                "ex_style": control_ex,
                "help_id": control_help,
                "x": x0,
                "y": y0,
                "w": w0,
                "h": h0,
                "text": text,
            }
        )

    return {
        "help_id": help_id,
        "style": style,
        "ex_style": ex_style,
        "x": x,
        "y": y,
        "w": cx,
        "h": cy,
        "title": title,
        "font": font,
        "controls": controls,
        "extended": extended,
    }


# ------------------------------------------------------------------ main ---

MODULES = ["mnyob99.dll", "mnyagent.exe", "mnyui.dll", "mpport.dll", "planui.dll"]


def main() -> int:
    src = sys.argv[1] if len(sys.argv) > 1 else "../verifica-2026-10-18/bin"
    out = sys.argv[2] if len(sys.argv) > 2 else "assets/dialogs.json"
    templates = []
    for module_file in MODULES:
        path = os.path.join(src, module_file)
        if not os.path.exists(path):
            print(f"salto {path}: non trovato")
            continue
        module = os.path.splitext(module_file)[0]
        # Preferisce l'italiano (1040); altrimenti la prima lingua disponibile.
        by_id: dict[int, list[tuple[int, bytes]]] = {}
        for dialog_id, lang, data in _resources(path, 5):
            by_id.setdefault(dialog_id, []).append((lang, data))
        for dialog_id in sorted(by_id):
            versions = by_id[dialog_id]
            lang, data = next(((l, b) for l, b in versions if l == 1040), versions[0])
            try:
                parsed = parse_dialog(data)
            except Exception as exc:  # un template corrotto non deve fermare gli altri
                print(f"errore {module}:{dialog_id}: {exc}")
                continue
            font = parsed["font"] or {"name": "Tahoma", "size": 8, "weight": 400, "italic": False, "charset": 0}
            templates.append(
                {
                    "module": module,
                    "id": dialog_id,
                    "lang": lang,
                    "help_id": parsed["help_id"],
                    "style": parsed["style"],
                    "ex_style": parsed["ex_style"],
                    "x": parsed["x"],
                    "y": parsed["y"],
                    "w": parsed["w"],
                    "h": parsed["h"],
                    "title": parsed["title"],
                    "font": font["name"],
                    "font_size": font["size"],
                    "font_weight": font["weight"],
                    "font_italic": font["italic"],
                    "font_charset": font["charset"],
                    "controls": parsed["controls"],
                }
            )
    os.makedirs(os.path.dirname(out) or ".", exist_ok=True)
    with open(out, "w", encoding="utf-8") as fh:
        json.dump({"templates": templates}, fh, ensure_ascii=False, separators=(",", ":"))
    controls = sum(len(t["controls"]) for t in templates)
    titles = {t["title"] for t in templates if t["title"].strip()}
    empty = sum(1 for t in templates if not t["controls"])
    print(
        f"{len(templates)} template, {controls} controlli, {len(titles)} titoli, "
        f"{empty} senza controlli -> {out}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
