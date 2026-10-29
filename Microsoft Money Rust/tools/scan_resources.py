# -*- coding: utf-8 -*-
"""Inventario delle risorse grafiche (bitmap, icone, cursor) nei PE di Money 2000."""
import glob
import os
import sys

import pefile

TYPES = {2: "BITMAP", 3: "ICON", 14: "GROUP_ICON", 1: "CURSOR", 12: "GROUP_CURSOR"}


def scan(path):
    try:
        pe = pefile.PE(path, fast_load=True)
        pe.parse_data_directories(
            directories=[pefile.DIRECTORY_ENTRY["IMAGE_DIRECTORY_ENTRY_RESOURCE"]]
        )
    except Exception as exc:  # noqa: BLE001
        print("skip", path, exc)
        return
    if not hasattr(pe, "DIRECTORY_ENTRY_RESOURCE"):
        return
    found = {}
    for entry in pe.DIRECTORY_ENTRY_RESOURCE.entries:
        rid = entry.id if entry.id is not None else -1
        name = TYPES.get(rid, str(rid))
        count = len(entry.directory.entries) if hasattr(entry, "directory") else 0
        if name in TYPES.values() and count:
            found[name] = count
    if found:
        print(os.path.basename(path), found)


if __name__ == "__main__":
    root = sys.argv[1] if len(sys.argv) > 1 else "."
    for pattern in ("*.exe", "*.dll", "*.ocx"):
        for path in glob.glob(os.path.join(root, pattern)):
            scan(path)
