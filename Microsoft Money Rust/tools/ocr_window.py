# -*- coding: utf-8 -*-
"""OCR della finestra catturata, con coordinate, per la verifica visiva.

Uso: python tools/ocr_window.py screenshots/home2.png
"""
import asyncio
import sys

from winsdk.windows.graphics.imaging import BitmapDecoder
from winsdk.windows.media.ocr import OcrEngine
from winsdk.windows.storage import FileAccessMode, StorageFile

path = sys.argv[1] if len(sys.argv) > 1 else "screenshots/home2.png"


async def run():
    file = await StorageFile.get_file_from_path_async(path)
    stream = await file.open_async(FileAccessMode.READ)
    decoder = await BitmapDecoder.create_async(stream)
    bitmap = await decoder.get_software_bitmap_async()
    engine = OcrEngine.try_create_from_user_profile_languages()
    if engine is None:
        print("motore OCR non disponibile")
        return
    result = await engine.recognize_async(bitmap)
    for line in result.lines:
        rect = line.words[0].bounding_rect
        print(f"{int(rect.x):4d},{int(rect.y):4d}  {line.text}")
    print("---", len(result.lines), "righe OCR")


asyncio.run(run())
