#!/usr/bin/env python3
"""Genera il corpus sintetico del fuzz target `mny`.

I seed non derivano da archivi reali: sono pagine MSISAM minime costruite
secondo il layout documentato dal parser (header, TDEF e una pagina dati).
Eseguire da `Microsoft Money Rust/fuzz`:

    python tools/generate_corpus.py
"""

from pathlib import Path

PAGE = 4096
OUT = Path(__file__).resolve().parent.parent / "seeds" / "mny"


def page() -> bytearray:
    return bytearray(PAGE)


def header(data: bytearray) -> None:
    data[0:2] = b"\x00\x01"
    data[4:19] = b"MSISAM Database"


def table_seed(rows: int = 1) -> bytes:
    data = bytearray(PAGE * 3)
    header(data)

    # Pagina 1: TDEF con una colonna testo chiamata `htrn`.
    # memoryview: le slice di bytearray sono copie, non viste.
    view = memoryview(data)
    tdef = view[PAGE : PAGE * 2]
    tdef[0:2] = b"\x02\x01"
    tdef[16:20] = rows.to_bytes(4, "little")
    tdef[45:47] = (1).to_bytes(2, "little")  # n_cols
    tdef[51:55] = (0).to_bytes(4, "little")  # n_real_idx
    columns = 8 + 55
    tdef[columns] = 10  # JET_TEXT
    tdef[columns + 5 : columns + 7] = (0).to_bytes(2, "little")
    tdef[columns + 7 : columns + 9] = (0).to_bytes(2, "little")
    names = columns + 25
    name = "htrn".encode("utf-16le")
    tdef[names : names + 2] = len(name).to_bytes(2, "little")
    tdef[names + 2 : names + 2 + len(name)] = name

    # Pagina 2: pagina dati collegata alla TDEF. Ogni slot punta a una riga
    # con una colonna e una coda di offset variabili valida.
    rows_page = view[PAGE * 2 : PAGE * 3]
    rows_page[0:2] = b"\x01\x01"
    rows_page[4:8] = (1).to_bytes(4, "little")
    rows_page[12:14] = rows.to_bytes(2, "little")
    slot = 40
    for index in range(rows):
        offset = 64 + index * 64
        rows_page[14 + index * 2 : 16 + index * 2] = offset.to_bytes(2, "little")
        rows_page[offset : offset + 2] = b"\x01\x00"
    return bytes(data)


def header_seed() -> bytes:
    data = bytearray(PAGE)
    header(data)
    return bytes(data)


def page_mix_seed() -> bytes:
    data = bytearray(PAGE * 5)
    header(data)
    data[PAGE : PAGE + 2] = b"\x02\x01"
    data[PAGE * 2 : PAGE * 2 + 2] = b"\x01\x01"
    data[PAGE * 2 + 4 : PAGE * 2 + 8] = (1).to_bytes(4, "little")
    data[PAGE * 3 : PAGE * 3 + 2] = b"\x04\x01"
    data[PAGE * 4 : PAGE * 4 + 2] = b"\x00\x00"
    return bytes(data)


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "00_header.mny").write_bytes(header_seed())
    (OUT / "01_table_one_row.mny").write_bytes(table_seed(1))
    (OUT / "02_table_many_rows.mny").write_bytes(table_seed(8))
    (OUT / "03_page_mix.mny").write_bytes(page_mix_seed())
    for path in sorted(OUT.iterdir()):
        print(f"{path.name}: {path.stat().st_size} byte")


if __name__ == "__main__":
    main()
