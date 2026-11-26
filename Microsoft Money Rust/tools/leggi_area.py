# -*- coding: utf-8 -*-
"""leggi_area.py — cosa si vede in un'area di Money, letto dallo schermo.

Alcune pagine (Investimenti, Fatturazione) espongono a UI Automation solo il
titolo: il contenuto e' un controllo che disegna l'HTML e non porta il testo nel
nome degli elementi. Questo strumento apre l'archivio in secondo piano, manda
l'indirizzo all'area (`money://area/Investments`) o il comando di menu, cattura
la finestra con `PrintWindow` e ne legge il testo con l'OCR di Windows.

Uso:
    python tools/leggi_area.py ARCHIVIO INDIRIZZO|COMANDO [attesa] [png]

Stampa una riga per riga di testo riconosciuta, con la coordinata verticale,
cosi' si vede anche l'ordine delle voci.
"""

from __future__ import annotations

import asyncio
import subprocess
import sys
import time
from pathlib import Path

sys.path.insert(0, "tools")

import win32api
import winsdk.windows.graphics.imaging  # noqa: F401  (carica il runtime OCR)
from winsdk.windows.graphics.imaging import BitmapDecoder
from winsdk.windows.media.ocr import OcrEngine
from winsdk.windows.storage import FileAccessMode, StorageFile

import golden
import money_sfondo
import nav

WM_COMMAND = 0x0111


async def ocr(percorso: Path) -> list[str]:
    file = await StorageFile.get_file_from_path_async(str(percorso))
    stream = await file.open_async(FileAccessMode.READ)
    decoder = await BitmapDecoder.create_async(stream)
    bitmap = await decoder.get_software_bitmap_async()
    engine = OcrEngine.try_create_from_user_profile_languages()
    if engine is None:
        return ["motore OCR non disponibile"]
    result = await engine.recognize_async(bitmap)
    return [f"{int(line.words[0].bounding_rect.y):4d}  {line.text}" for line in result.lines]


def frame() -> int:
    import win32gui

    trovati: list[int] = []

    def cb(h, _):
        if win32gui.IsWindowVisible(h) and win32gui.GetClassName(h) == "MSMoney Frame":
            trovati.append(h)
        return True

    win32gui.EnumWindows(cb, None)
    return trovati[0] if trovati else 0


def main() -> int:
    if len(sys.argv) < 3:
        print(__doc__)
        return 2
    archivio = Path(sys.argv[1]).resolve()
    area = sys.argv[2].strip()
    attesa = int(sys.argv[3]) if len(sys.argv) > 3 else 25
    png = Path(sys.argv[4]) if len(sys.argv) > 4 else Path("screenshots/area.png")
    png.parent.mkdir(parents=True, exist_ok=True)
    golden.ensure_no_money()
    pid = money_sfondo.apri(archivio)
    h = 0
    for _ in range(15):
        time.sleep(2)
        h = frame()
        if h:
            break
    if not h:
        print("Money non ha aperto la finestra")
        money_sfondo.chiudi(pid)
        return 1
    if area == "-":
        # Nessuna navigazione: si legge la pagina su cui Money si apre.
        pass
    elif area.startswith("money://"):
        # Più indirizzi separati da `|` si mandano in fila: alcune pagine si
        # aprono solo dall'area che le contiene (`money://navigate/Portfolio/`
        # dopo `money://area/Investments`), da sole tornano alla pagina
        # principale.
        # Money accetta gli indirizzi solo a caricamento finito: su un archivio
        # grande il primo tentativo cade nel vuoto.
        time.sleep(12)
        for indirizzo in area.split("|"):
            indirizzo = indirizzo.strip()
            esito = False
            for _ in range(4):
                esito = nav.dde(indirizzo)
                if esito:
                    break
                time.sleep(4)
            print(f"DDE: {indirizzo} {'ok' if esito else 'fallito'}")
            time.sleep(3)
    elif area.isdigit():
        win32api.PostMessage(h, WM_COMMAND, int(area), 0)
    time.sleep(attesa)
    money_sfondo.in_sfondo(frame())
    golden.capture(h, png)
    for riga in asyncio.run(ocr(png)):
        print(riga)
    print(f"--- immagine {png}")
    money_sfondo.premi_con_comando("chiudi")
    money_sfondo.chiudi(pid)
    subprocess.run(
        ["powershell", "-NoProfile", "-Command", "Stop-Process -Name msmoney -Force"],
        capture_output=True,
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
