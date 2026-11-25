"""fattura_stato.py — una sola lettura dell'area Fatturazione, dopo un'attesa fissa.

Uso:
    python tools/fattura_stato.py ARCHIVIO.mny [secondi]

Apre l'archivio fuori schermo (secondo piano), manda `WM_COMMAND 155`, aspetta
`secondi` (30 se non indicato, perché l'errore del modulo arriva con qualche
secondo di ritardo) e legge **una volta** i testi della pagina. Stampa:

    STATO: ERRORE|MODULI|AREA|VUOTO
    TESTI: <le voci della pagina separate da « | »>

e chiude Money con `WM_CLOSE`, senza mouse e senza primo piano. Non ci sono
cicli di attesa: una sola misura, uguale in ogni esecuzione.
"""

from __future__ import annotations

import subprocess
import sys
import time
from pathlib import Path

sys.path.insert(0, "tools")

import comtypes.client
import win32api
import win32gui

import money_sfondo

comtypes.client.GetModule("UIAutomationCore.dll")
from comtypes.gen import UIAutomationClient as UIA  # noqa: E402

auto = comtypes.client.CreateObject(UIA.CUIAutomation, interface=UIA.IUIAutomation)
WM_COMMAND = 0x0111
ERRORE = "impossibile accedere al database delle fatture"


def frame() -> int:
    trovati: list[int] = []

    def cb(h, _):
        if win32gui.IsWindowVisible(h) and win32gui.GetClassName(h) == "MSMoney Frame":
            trovati.append(h)
        return True

    win32gui.EnumWindows(cb, None)
    return trovati[0] if trovati else 0


def dialogo_verifica() -> bool:
    """Risponde Sì al dialogo «il file non è stato chiuso prima di uscire».

    Un archivio che porta quel segno fa aprire a Money un dialogo modale
    *prima* della finestra principale: senza risposta nessuna pagina si apre e
    la misura direbbe soltanto «Money non ha aperto la finestra». La risposta
    arriva come `WM_COMMAND IDYES`, quindi senza mouse e senza primo piano.
    """
    trovati: list[int] = []

    def cb(h, _):
        if win32gui.GetClassName(h) == "#32770":
            figli = []
            win32gui.EnumChildWindows(h, lambda c, _: figli.append(c), None)
            testo = " ".join(win32gui.GetWindowText(c) for c in figli).lower()
            if "non \u00e8 stato chiuso" in testo:
                trovati.append(h)
        return True

    win32gui.EnumWindows(cb, None)
    for h in trovati:
        win32api.PostMessage(h, WM_COMMAND, 6, 0)  # IDYES
    return bool(trovati)


def dialogo_aperto() -> list[int]:
    """Le finestre di dialogo visibili, per leggere il motivo del rifiuto."""
    trovati: list[int] = []

    def cb(h, _):
        if win32gui.IsWindowVisible(h) and win32gui.GetClassName(h) == "#32770":
            trovati.append(h)
        return True

    win32gui.EnumWindows(cb, None)
    return trovati


def testi(h) -> list[str]:
    root = auto.ElementFromHandle(h)
    els = root.FindAll(UIA.TreeScope_Descendants, auto.CreateTrueCondition())
    fuori = []
    for i in range(els.Length):
        e = els.GetElement(i)
        try:
            nome = (e.CurrentName or "").strip()
        except Exception:
            continue
        if len(nome) > 2 and nome not in fuori:
            fuori.append(nome)
    return fuori


def _elementi(h):
    root = auto.ElementFromHandle(h)
    els = root.FindAll(UIA.TreeScope_Descendants, auto.CreateTrueCondition())
    return [els.GetElement(i) for i in range(els.Length)]


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    archivio = Path(sys.argv[1]).resolve()
    attesa = int(sys.argv[2]) if len(sys.argv) > 2 else 30
    # Quinto argomento: il comando di menu dell'area da aprire (155 Fatturazione,
    # 153 Conti, 157 Investimenti) oppure un indirizzo `money://...` da mandare
    # al server DDE di Money (es. `money://area/Accounts`): le aree si aprono
    # con l'indirizzo, il comando di menu non le cambia da tutte le pagine.
    area = sys.argv[4].strip() if len(sys.argv) > 4 else "155"
    comando = int(area) if area.isdigit() else 0
    indirizzo = area if area.startswith("money://") else ""
    pid = money_sfondo.apri(archivio)
    h = 0
    for _ in range(15):
        time.sleep(2)
        if dialogo_verifica():
            print("DIALOGO: verificato (S\u00ec)", flush=True)
        h = frame()
        if h:
            break
    if not h:
        # Senza finestra principale si legge qualunque dialogo sia rimasto
        # aperto: è lì che Money dice perché non ha aperto il file.
        voci_dialogo: list[str] = []
        for finestra in dialogo_aperto():
            voci_dialogo.extend(testi(finestra))
        print("STATO: VUOTO")
        if voci_dialogo:
            print("TESTI: " + " | ".join(voci_dialogo[:25]))
        else:
            print("TESTI: Money non ha aperto la finestra")
        money_sfondo.chiudi(pid)
        return 1
    if comando:
        win32api.PostMessage(h, WM_COMMAND, comando, 0)
    if indirizzo:
        import nav

        print(f"DDE: {indirizzo} {'ok' if nav.dde(indirizzo) else 'fallito'}", flush=True)
    time.sleep(attesa)
    money_sfondo.in_sfondo(frame())
    voci = testi(h)
    # Quarto argomento: un collegamento da aprire (azione predefinita di
    # automazione, l'unica disponibile sulla pagina) e si rilegge dopo.
    if len(sys.argv) > 3 and sys.argv[3].strip():
        bersaglio = " ".join(sys.argv[3].split()).lower()
        for e in _elementi(h):
            try:
                etichetta = " ".join((e.CurrentName or "").split()).lower()
                if etichetta != bersaglio:
                    continue
                q = e.GetCurrentPattern(
                    UIA.UIA_LegacyIAccessiblePatternId
                ).QueryInterface(UIA.IUIAutomationLegacyIAccessiblePattern)
                q.DoDefaultAction()
                print(f"CLIC: {sys.argv[3]}", flush=True)
                break
            except Exception:
                continue
        time.sleep(12)
        money_sfondo.in_sfondo(frame())
        voci = testi(h)
    testo = " ".join(voci).lower()
    if "danneggiato" in testo or "impossibile aprire il file" in testo:
        stato = "DANNEGGIATO"
    elif ERRORE in testo:
        stato = "ERRORE"
    elif "elenco moduli" in testo:
        stato = "MODULI"
    elif "fatture e moduli" in testo or "aliquote iva" in testo:
        stato = "AREA"
    else:
        stato = "VUOTO"
    print(f"STATO: {stato}", flush=True)
    print("TESTI: " + " | ".join(voci[:40]), flush=True)
    money_sfondo.premi_con_comando("chiudi")
    money_sfondo.chiudi(pid)
    if frame():
        subprocess.run(
            ["powershell", "-NoProfile", "-Command", "Stop-Process -Name msmoney -Force"],
            capture_output=True,
        )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
