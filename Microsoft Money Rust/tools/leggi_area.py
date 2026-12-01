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
    money_sfondo.spegni_tutto()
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
    # Più passi separati da `|` si mandano in fila, misti: alcune pagine si
    # aprono solo dall'area che le contiene, e la ricetta registrata nelle
    # catture originali è «WM_COMMAND 157 (menu Investimenti) + indirizzo
    # `money://navigate/Portfolio/`» — con il solo `money://area/Investments`
    # Money resta sulla pagina di benvenuto dell'area.
    azioni = [a.strip() for a in area.split("|") if a.strip()]

    def esegui(azione: str) -> bool:
        if azione.startswith("money://"):
            for _ in range(2):
                if nav.dde(azione):
                    return True
                time.sleep(4)
            return False
        if azione.isdigit():
            win32api.PostMessage(h, WM_COMMAND, int(azione), 0)
            return True
        return False

    if area != "-":
        # Money accetta gli indirizzi solo a caricamento finito: su un archivio
        # grande (o appena riscritto, che apre piu' lento) il primo tentativo
        # cade nel vuoto.
        time.sleep(12)
        for azione in azioni:
            print(f"naviga: {azione} {'ok' if esegui(azione) else 'fallito'}")
            time.sleep(4)
    time.sleep(attesa)

    def scatta() -> list[str]:
        money_sfondo.in_sfondo(frame())
        golden.capture(h, png)
        return asyncio.run(ocr(png))

    def attesa_ok(righe: list[str]) -> bool:
        """Vero se la pagina attesa si è davvero disegnata."""
        if area in ("-", ""):
            return len(righe) >= 6
        testo = " ".join(righe).lower()
        if "portfolio" in area.lower():
            # «Portafoglio» compare anche nella barra delle schede dell'area; la
            # pagina vera si riconosce dal piè di pagina col valore di mercato.
            return "valore di mercato" in testo
        if "accounts" in area.lower() or "conti" in area.lower():
            return "conto" in testo or "saldo" in testo
        return len(righe) >= 8

    righe = scatta()
    # La pagina HTML di Money a volte non si disegna al primo giro (finestra
    # tornata su «Principale» e area vuota): si rinaviga e si ricattura, invece
    # di riportare un falso «pagina bianca».
    # Nel ritentativo si rimanda **solo l'indirizzo**: il comando di menu
    # ricarica l'area da capo e annulla la navigazione appena chiesta.
    indirizzo_finale = next((a for a in reversed(azioni) if a.startswith("money://")), "")
    for _ in range(3):
        if attesa_ok(righe):
            break
        if indirizzo_finale:
            esegui(indirizzo_finale)
        time.sleep(max(10, attesa // 2))
        righe = scatta()
    for riga in righe:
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
