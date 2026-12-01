# -*- coding: utf-8 -*-
"""mny_layout.py — ispeziona le pagine di un archivio .mny (lettura, nessuna scrittura).

Stampa, per una tabella: pagina TDEF, numero di righe dichiarato, pagine di dati,
e per ogni riga gli offset e i byte grezzi, così il writer può essere scritto
contro la struttura reale invece che contro un'ipotesi.

Uso:
    python tools/mny_layout.py dataset/mny/archivio_completo.mny ACCT
"""
from __future__ import annotations

import struct
import sys

PAGE = 4096


def carica(percorso):
    dati = open(percorso, "rb").read()
    return dati, len(dati) // PAGE


def schema(dati):
    """Ritorna {nome_tabella: {'tdef': n, 'rows': n, 'cols': [...], 'pages': [...]}}."""
    pagine = len(dati) // PAGE
    tdef = []
    datap = {}
    for pg in range(pagine):
        p = dati[pg * PAGE:(pg + 1) * PAGE]
        if p[1] != 0x01:
            continue
        if p[0] == 0x02:
            tdef.append(pg)
        elif p[0] == 0x01:
            datap.setdefault(struct.unpack_from("<I", p, 4)[0], []).append(pg)
    tabelle = {}
    for pg in tdef:
        p = dati[pg * PAGE:(pg + 1) * PAGE]
        off = 8
        if pg * PAGE + 64 > len(dati):
            continue
        righe = struct.unpack_from("<I", p, off + 8)[0]
        n_cols = struct.unpack_from("<H", p, off + 37)[0]
        n_idx = struct.unpack_from("<I", p, off + 43)[0]
        off += 55 + n_idx * 12
        if off + n_cols * 25 > PAGE:
            continue
        cols = []
        for _ in range(n_cols):
            tipo = p[off]
            num, off_v = struct.unpack_from("<HH", p, off + 5)
            cols.append({"tipo": tipo, "num": num, "off_v": off_v})
            off += 25
        nomi = []
        for _ in range(n_cols):
            if off + 2 > PAGE - 1:
                break
            nlen = struct.unpack_from("<H", p, off)[0]
            off += 2
            if off + nlen > PAGE:
                break
            nomi.append(p[off:off + nlen].decode("utf-16-le", "replace"))
            off += nlen
        for i, nome in enumerate(nomi):
            if i < len(cols):
                cols[i]["nome"] = nome
        nome_tabella = nomi[0] if nomi else f"tbl_{pg}"
        tabelle[nome_tabella] = {
            "tdef": pg, "rows": righe, "cols": cols, "pages": datap.get(pg, []),
            "n_idx": n_idx,
        }
    return tabelle


def righe_pagina(dati, pg):
    p = dati[pg * PAGE:(pg + 1) * PAGE]
    n = struct.unpack_from("<H", p, 12)[0]
    slots = [struct.unpack_from("<H", p, 14 + i * 2)[0] for i in range(n)]
    return p, n, slots


def main() -> int:
    if len(sys.argv) < 3:
        print(__doc__)
        return 2
    dati, pagine = carica(sys.argv[1])
    tabella = sys.argv[2]
    tabelle = schema(dati)
    info = tabelle.get(tabella)
    if not info:
        print("tabelle:", sorted(tabelle)[:40])
        return 1
    print(f"tabella {tabella}: TDEF pagina {info['tdef']}, righe dichiarate {info['rows']}, "
          f"indici {info['n_idx']}, pagine dati {info['pages']}")
    for c in info["cols"]:
        print(f"   col {c['num']:>3} tipo {c['tipo']:>2} off_v {c['off_v']:>3} {c['nome']}")
    for pg in info["pages"]:
        p, n, slots = righe_pagina(dati, pg)
        print(f"--- pagina dati {pg}: slot {n}")
        print("    header:", " ".join(f"{b:02x}" for b in p[:20]))
        for i, s in enumerate(slots[:6]):
            canc = bool(s & 0x8000)
            off = s & 0x1FFF
            print(f"    slot {i}: 0x{s:04x} cancellato={canc} offset={off}")
            print("      byte:", " ".join(f"{b:02x}" for b in p[off:off + 48]))
        # dove finisce lo spazio usato?
        usati = [s & 0x1FFF for s in slots if not (s & 0x8000)]
        if usati:
            print("    primo offset", min(usati), "ultimo", max(usati))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
