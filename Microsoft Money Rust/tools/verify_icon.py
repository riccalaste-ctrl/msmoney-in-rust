#!/usr/bin/env python3
"""Verifica che gli EXE contengano un gruppo RT_GROUP_ICON non vuoto."""
from __future__ import annotations

import sys
from pathlib import Path

import pefile


def main(paths: list[str]) -> int:
    bad = 0
    for raw in paths:
        path = Path(raw)
        if not path.is_file():
            print(f"MANCA {path}")
            bad += 1
            continue
        pe = pefile.PE(str(path))
        groups = []
        for entry in pe.DIRECTORY_ENTRY_RESOURCE.entries:
            if entry.id != pefile.RESOURCE_TYPE["RT_GROUP_ICON"]:
                continue
            for name in entry.directory.entries:
                for lang in name.directory.entries:
                    if lang.data is None:
                        continue
                    data = pe.get_data(lang.data.struct.OffsetToData, lang.data.struct.Size)
                    if len(data) >= 6:
                        count = int.from_bytes(data[4:6], "little")
                        groups.append((name.id, count))
        if not groups:
            print(f"NO ICON {path}")
            bad += 1
        else:
            print(f"OK {path}: " + ", ".join(f"gruppo {gid} ({n} immagini)" for gid, n in groups))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
