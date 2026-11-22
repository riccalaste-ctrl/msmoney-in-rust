"""fattura_sfondo.py — legge l'area Fatturazione di Money dalla pagina vera.

Uso:
    python tools/fattura_sfondo.py ARCHIVIO.mny [testo-dal-cliccare ...]

Apre l'archivio fuori dallo schermo (secondo piano: il computer resta
utilizzabile), manda `WM_COMMAND 155` (area Fatturazione) e stampa i testi che
UI Automation legge nella pagina. Per ogni testo indicato apre il collegamento
con l'azione predefinita di automazione (`LegacyIAccessible`, l'unica
disponibile: `Invoke` non c'è) e rilegge la pagina, riprovando finché la pagina
cambia davvero.

Chiude rispondendo ai dialoghi di Money con `WM_COMMAND`: nessun mouse, nessun
primo piano.

In fondo stampa una riga sola, `ESITO: ...`, con quello che ha trovato:

    ESITO: MODULI   la pagina «Elenco moduli» è aperta
    ESITO: ERRORE   Money mostra «impossibile accedere al database delle fatture»
    ESITO: ALTRO    la pagina è cambiata ma non è l'elenco dei moduli
    ESITO: CHIUSO   Money non ha aperto la finestra
"""

from __future__ import annotations

import sys
import time
from pathlib import Path

sys.path.insert(0, "tools")

import ctypes

import comtypes.client
import win32api
import win32gui

import money_sfondo

comtypes.client.GetModule("UIAutomationCore.dll")
from comtypes.gen import UIAutomationClient as UIA  # noqa: E402

try:
    ctypes.windll.user32.SetProcessDPIAware()
except Exception:
    pass

auto = comtypes.client.CreateObject(UIA.CUIAutomation, interface=UIA.IUIAutomation)
WM_COMMAND = 0x0111

# Le parole con cui si riconosce la pagina dell'elenco dei moduli e l'errore.
MODULI = ("elenco moduli", "fatture e moduli", "moduli")
ERRORE = "impossibile accedere al database delle fatture"


def frame() -> int:
    trovati: list[int] = []

    def cb(h, _):
        if win32gui.IsWindowVisible(h) and win32gui.GetClassName(h) == "MSMoney Frame":
            trovati.append(h)
        return True

    win32gui.EnumWindows(cb, None)
    return trovati[0] if trovati else 0


def testi(root, filtro=None):
    if root is None:
        return []
    els = root.FindAll(UIA.TreeScope_Descendants, auto.CreateTrueCondition())
    out = []
    for i in range(els.Length):
        e = els.GetElement(i)
        try:
            nome = (e.CurrentName or "").strip()
            r = e.CurrentBoundingRectangle
        except Exception:
            continue
        if len(nome) < 3:
            continue
        if filtro and filtro.lower() not in nome.lower():
            continue
        voce = (nome, (r.left, r.top, r.right, r.bottom))
        if voce not in out:
            out.append(voce)
    return out


def radice():
    """L'albero di automazione della sola finestra di Money."""
    h = frame()
    return auto.ElementFromHandle(h) if h else None


def normalizza(testo: str) -> str:
    return " ".join(testo.replace("\u00a0", " ").split()).lower()


def scegli(nome):
    """L'elemento di automazione con questo nome nella sola finestra di Money.

    Il confronto ignora maiuscole e spazi doppi: i nomi letti da UI Automation
    contengono a volte spazi rigidi o finali che l'occhio non vede.
    """
    root = radice()
    if root is None:
        return None
    cercato = normalizza(nome)
    candidati = []
    els = root.FindAll(UIA.TreeScope_Descendants, auto.CreateTrueCondition())
    for i in range(els.Length):
        e = els.GetElement(i)
        try:
            etichetta = normalizza(e.CurrentName or "")
        except Exception:
            continue
        if etichetta == cercato:
            return e
        if etichetta and (cercato in etichetta or etichetta in cercato):
            candidati.append(e)
    return candidati[0] if candidati else None


def clic_su(nome) -> bool:
    """Apre il collegamento con l'azione predefinita di automazione."""
    e = scegli(nome)
    if e is None:
        return False
    try:
        q = e.GetCurrentPattern(UIA.UIA_LegacyIAccessiblePatternId).QueryInterface(
            UIA.IUIAutomationLegacyIAccessiblePattern
        )
        q.DoDefaultAction()
        return True
    except Exception:
        return False


def dump(filtro=None) -> list[tuple[str, tuple]]:
    voci = testi(radice(), filtro)
    for nome, r in voci:
        print(f"   {r} | {nome.encode('ascii', 'replace').decode()}")
    return voci


def firma(voci) -> str:
    return "|".join(n for n, _ in voci)


def pagina(attesa=12) -> list[tuple[str, tuple]]:
    """Aspetta che la pagina si stabilizzi e ne restituisce i testi."""
    prima = None
    for _ in range(attesa):
        voci = testi(radice())
        f = firma(voci)
        if f and f == prima:
            return voci
        prima = f
        time.sleep(1)
    return testi(radice())


def aspetta_contenuto(secondi=25) -> list[tuple[str, tuple]]:
    """Aspetta che la pagina mostri qualcosa di riconoscibile.

    Money disegna l'area Fatturazione e solo dopo apre il database delle
    fatture: l'errore arriva con qualche secondo di ritardo, quindi misurare
    appena la pagina si stabilizza direbbe «area aperta» anche quando il
    modulo sta per fallire.
    """
    voci = []
    for _ in range(secondi):
        time.sleep(1)
        voci = testi(radice())
        testo = " ".join(n for n, _ in voci).lower()
        if ERRORE in testo:
            return voci
    return pagina()


def esito(voci) -> str:
    testo = " ".join(n for n, _ in voci).lower()
    if ERRORE in testo:
        return "ERRORE"
    if "elenco moduli" in testo:
        return "MODULI"
    return "ALTRO"


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    archivio = Path(sys.argv[1]).resolve()
    nomi = sys.argv[2:]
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
        print("ESITO: CHIUSO")
        return 1
    # La pagina si disegna dopo la finestra: si aspetta che ci sia.
    for _ in range(10):
        if testi(radice()):
            break
        time.sleep(1)
    win32api.PostMessage(h, WM_COMMAND, 155, 0)
    time.sleep(2)
    money_sfondo.in_sfondo(frame())
    print("== pagina dopo WM_COMMAND 155")
    voci = aspetta_contenuto(25)
    dump()
    print(f"ESITO-AREA: {esito(voci)}", flush=True)
    # L'errore del modulo arriva a volte qualche secondo dopo che l'area si è
    # disegnata: si resta in ascolto finché non compare, così l'esito finale è
    # quello stabilizzato e non quello della prima schermata.
    for _ in range(15):
        time.sleep(1)
        voci = testi(radice())
        if ERRORE in " ".join(n for n, _ in voci).lower():
            break
    for nome in nomi:
        precedente = firma(voci)
        fatto = False
        # Il collegamento può non esserci ancora: si riprova per qualche secondo.
        for _ in range(6):
            if scegli(nome) is not None:
                break
            time.sleep(1)
        for tentativo in range(3):
            if not clic_su(nome):
                break
            fatto = True
            for _ in range(8):
                time.sleep(1)
                money_sfondo.in_sfondo(frame())
                voci = testi(radice())
                if firma(voci) and firma(voci) != precedente:
                    break
            if firma(voci) != precedente:
                break
            time.sleep(2)
        print(f"== azione su «{nome}»:", "fatto" if fatto else "elemento non trovato")
        print("== pagina dopo l'azione")
        dump()
    # L'esito si stampa prima di chiudere: se la chiusura si impunta su un
    # dialogo, la misura è già stata data.
    print(f"ESITO: {esito(voci)}", flush=True)
    money_sfondo.premi_con_comando("chiudi")
    money_sfondo.chiudi(pid)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
