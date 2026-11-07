#!/usr/bin/env python3
"""Estrae il gruppo icone di Microsoft Money in un .ico multi-immagine.

Legge il primo `RT_GROUP_ICON` con piu' immagini dall'EXE indicato e ricostruisce
un file ICO valido, con le immagini `RT_ICON` referenziate dal gruppo.
"""
from __future__ import annotations

import argparse
import struct
import sys
from pathlib import Path

import pefile


def group_entries(pe: pefile.PE, data: bytes) -> list[tuple[int, int, int, int, int, int, int]]:
    """(width, height, colors, planes, bit_count, bytes, icon_id)."""
    if len(data) < 6:
        return []
    reserved, kind, count = struct.unpack_from("<HHH", data, 0)
    if reserved != 0 or kind != 1:
        return []
    out = []
    offset = 6
    for _ in range(count):
        if offset + 14 > len(data):
            break
        w, h, colors, _reserved, planes, bits, size, icon_id = struct.unpack_from(
            "<BBBBHHIH", data, offset
        )
        out.append((w, h, colors, planes, bits, size, icon_id))
        offset += 14
    return out


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("exe", type=Path)
    parser.add_argument("out", type=Path)
    args = parser.parse_args()

    pe = pefile.PE(str(args.exe))
    groups = []
    icons: dict[int, bytes] = {}
    for entry in pe.DIRECTORY_ENTRY_RESOURCE.entries:
        if entry.id != pefile.RESOURCE_TYPE["RT_GROUP_ICON"]:
            continue
        for name in entry.directory.entries:
            for lang in name.directory.entries:
                if lang.data is None:
                    continue
                data = pe.get_data(lang.data.struct.OffsetToData, lang.data.struct.Size)
                entries = group_entries(pe, data)
                if entries:
                    groups.append((name.id, entries))
        # Le immagini RT_ICON hanno id numerici; le raccolgo una volta.
    for entry in pe.DIRECTORY_ENTRY_RESOURCE.entries:
        if entry.id != pefile.RESOURCE_TYPE["RT_ICON"]:
            continue
        for name in entry.directory.entries:
            for lang in name.directory.entries:
                if lang.data is None:
                    continue
                icons[name.id] = pe.get_data(
                    lang.data.struct.OffsetToData, lang.data.struct.Size
                )

    if not groups:
        raise SystemExit("nessun RT_GROUP_ICON nell'EXE")
    # Il gruppo con il maggior numero di immagini e' quello completo.
    _, entries = max(groups, key=lambda item: len(item[1]))
    payload = bytearray()
    dir_entries = bytearray()
    header = struct.pack("<HHH", 0, 1, len(entries))
    offset = 6 + 16 * len(entries)
    for w, h, colors, planes, bits, size, icon_id in entries:
        image = icons.get(icon_id)
        if image is None:
            raise SystemExit(f"RT_ICON {icon_id} non trovata")
        # Nel GRPICONDIR width/height 0 significa 256.
        dir_entries += struct.pack(
            "<BBBBHHII",
            w, h, colors, 0, planes, bits,
            len(image), offset,
        )
        payload += image
        offset += len(image)
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_bytes(header + dir_entries + payload)
    print(f"Scritte {len(entries)} immagini in {args.out} ({args.out.stat().st_size} byte)")
    for w, h, _colors, _planes, bits, size, icon_id in entries:
        print(f"  {w or 256}x{h or 256} {bits} bit id={icon_id} {size} byte")
    return 0


if __name__ == "__main__":
    sys.exit(main())
