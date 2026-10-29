# -*- coding: utf-8 -*-
"""Estrae RT_BITMAP e RT_GROUP_ICON da una DLL/EXE di Money 2000 in PNG.

Le risorse sono lette in sola lettura dal file originale; l'output è una
cartella di PNG usata poi dall'interfaccia Rust.
"""
import io
import os
import struct
import sys

import pefile
from PIL import Image

RT_BITMAP = 2
RT_ICON = 3
RT_GROUP_ICON = 14


def bitmap_to_image(data):
    header = struct.unpack_from("<IiiHHIIiiII", data, 0)
    size, width, height, planes, bpp = header[0], header[1], header[2], header[3], header[4]
    colors = header[8] or (1 << bpp if bpp <= 8 else 0)
    offset = size + colors * 4
    file_header = struct.pack("<2sIHHI", b"BM", 14 + len(data), 0, 0, 14 + offset)
    bmp = file_header + data
    img = Image.open(io.BytesIO(bmp))
    img.load()
    return img.convert("RGBA")


def icon_group_to_ico(pe, group_id, icon_dir):
    for entry in pe.DIRECTORY_ENTRY_RESOURCE.entries:
        if entry.id != RT_GROUP_ICON:
            continue
        for item in entry.directory.entries:
            if item.id != group_id:
                continue
            blob = item.directory.entries[0].data.struct
            data = pe.get_data(blob.OffsetToData, blob.Size)
            count = struct.unpack_from("<H", data, 4)[0]
            images = []
            for i in range(count):
                w, h, cc, res, planes, bpp, size, icon_id = struct.unpack_from(
                    "<BBBBHHIH", data, 6 + i * 14
                )
                raw = None
                for e2 in pe.DIRECTORY_ENTRY_RESOURCE.entries:
                    if e2.id != RT_ICON:
                        continue
                    for it2 in e2.directory.entries:
                        if it2.id == icon_id:
                            b2 = it2.directory.entries[0].data.struct
                            raw = pe.get_data(b2.OffsetToData, b2.Size)
                if raw is None:
                    continue
                images.append((w, h, bpp, raw))
            if not images:
                return None
            out = io.BytesIO()
            out.write(struct.pack("<HHH", 0, 1, len(images)))
            offset = 6 + 16 * len(images)
            for w, h, bpp, raw in images:
                out.write(
                    struct.pack(
                        "<BBBBHHII",
                        w if w < 256 else 0,
                        h if h < 256 else 0,
                        0,
                        0,
                        1,
                        bpp,
                        len(raw),
                        offset,
                    )
                )
                offset += len(raw)
            for _, _, _, raw in images:
                out.write(raw)
            out.seek(0)
            try:
                img = Image.open(out)
                img.load()
                return img.convert("RGBA")
            except Exception:  # noqa: BLE001
                return None
    return None


def label(item):
    if item.id is not None:
        return "%04d" % item.id
    try:
        raw = item.name.string
        if isinstance(raw, bytes):
            return raw.decode("utf-8", "replace").strip("\x00") or "unnamed"
        return str(raw)
    except Exception:  # noqa: BLE001
        return "unnamed"


def dump(path, out_dir):
    pe = pefile.PE(path, fast_load=True)
    pe.parse_data_directories(
        directories=[pefile.DIRECTORY_ENTRY["IMAGE_DIRECTORY_ENTRY_RESOURCE"]]
    )
    os.makedirs(out_dir, exist_ok=True)
    bitmaps = 0
    icons = 0
    for entry in getattr(pe, "DIRECTORY_ENTRY_RESOURCE", []).entries:
        if entry.id == RT_BITMAP:
            for item in entry.directory.entries:
                blob = item.directory.entries[0].data.struct
                data = pe.get_data(blob.OffsetToData, blob.Size)
                try:
                    img = bitmap_to_image(data)
                except Exception as exc:  # noqa: BLE001
                    print("bitmap", label(item), "fallito:", exc)
                    continue
                img.save(os.path.join(out_dir, "bmp_%s.png" % label(item)))
                bitmaps += 1
        elif entry.id == RT_GROUP_ICON:
            for item in entry.directory.entries:
                img = icon_group_to_ico(pe, item.id, out_dir)
                if img is not None:
                    img.save(os.path.join(out_dir, "ico_%s.png" % label(item)))
                    icons += 1
    print("%s: %d bitmap, %d icone" % (os.path.basename(path), bitmaps, icons))


if __name__ == "__main__":
    dump(sys.argv[1], sys.argv[2])
