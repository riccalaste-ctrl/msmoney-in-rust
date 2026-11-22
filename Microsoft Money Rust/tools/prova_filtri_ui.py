"""prova_filtri_ui.py - apre il dataset in Money e fotografa la finestra.

Serve alla verifica a occhio dell'elenco dei filtri e dei layout fatture:
apre Money su un file, lascia il processo vivo e salva l'handle della finestra
principale, cosi' i passi successivi possono mandare tasti e catturare lo
schermo senza riaprire il programma.

Uso:
    python tools/prova_filtri_ui.py apri <file.mny>
    python tools/prova_filtri_ui.py scatta <out.png>
    python tools/prova_filtri_ui.py tasti <sequenza>   # es. "{ESC}abc{VK_DOWN}"
    python tools/prova_filtri_ui.py finestre           # elenca le finestre di Money
    python tools/prova_filtri_ui.py chiudi
"""

import json
import os
import subprocess
import sys
import time

import ctypes

import win32api
import win32con
import win32gui

# Senza questo Windows scala le coordinate: il clic finirebbe in un altro punto
# dello schermo (e `GetWindowRect` restituirebbe misure in pixel logici).
try:
    ctypes.windll.user32.SetProcessDPIAware()
except Exception:
    pass

STATO = os.path.join(os.path.dirname(os.path.abspath(__file__)), ".ui_stato.json")
MONEY = r"C:\Money2000\System\msmoney.exe"


def pids_money():
    out = subprocess.run(
        ["tasklist", "/FI", "IMAGENAME eq msmoney.exe", "/FO", "CSV", "/NH"],
        capture_output=True,
        text=True,
    ).stdout
    pids = []
    for riga in out.splitlines():
        parti = [p.strip('"') for p in riga.split('","')]
        if len(parti) > 1 and parti[0].lower() == "msmoney.exe":
            try:
                pids.append(int(parti[1]))
            except ValueError:
                pass
    return pids


def chiudi(attesa=2.0):
    for _ in range(8):
        pids = pids_money()
        if not pids:
            return True
        for pid in pids:
            subprocess.run(["taskkill", "/PID", str(pid), "/F"], capture_output=True)
        time.sleep(attesa)
    return not pids_money()


def finestre_money():
    trovate = []

    def cb(hwnd, _):
        if not win32gui.IsWindowVisible(hwnd):
            return True
        titolo = win32gui.GetWindowText(hwnd)
        classe = win32gui.GetClassName(hwnd)
        if "Money" in titolo or "Money" in classe:
            trovate.append({"hwnd": hwnd, "titolo": titolo, "classe": classe})
        return True

    win32gui.EnumWindows(cb, 0)
    return trovate


def apri(percorso):
    chiudi()
    # Money resta vivo: `subprocess.run` aspetterebbe la sua uscita.
    subprocess.Popen([MONEY, os.path.abspath(percorso)], close_fds=True)
    principale = None
    for _ in range(60):
        time.sleep(0.5)
        for f in finestre_money():
            if "Money" in f["titolo"]:
                principale = f
                break
        if principale:
            break
    time.sleep(3.0)
    stato = {"file": os.path.abspath(percorso), "finestra": principale}
    with open(STATO, "w", encoding="utf-8") as f:
        json.dump(stato, f)
    print(json.dumps(stato, ensure_ascii=False))


def scatta(out):
    with open(STATO, encoding="utf-8") as f:
        stato = json.load(f)
    hwnd = stato["finestra"]["hwnd"]
    os.makedirs(os.path.dirname(os.path.abspath(out)) or ".", exist_ok=True)
    subprocess.run(
        [sys.executable, os.path.join(os.path.dirname(__file__), "capture_hwnd.py"), out, stato["finestra"]["titolo"]],
        check=False,
    )


TASTI = {
    "{ESC}": win32con.VK_ESCAPE,
    "{ENTER}": win32con.VK_RETURN,
    "{TAB}": win32con.VK_TAB,
    "{DOWN}": win32con.VK_DOWN,
    "{UP}": win32con.VK_UP,
    "{LEFT}": win32con.VK_LEFT,
    "{RIGHT}": win32con.VK_RIGHT,
    "{F10}": win32con.VK_F10,
}


def tasti(sequenza):
    with open(STATO, encoding="utf-8") as f:
        stato = json.load(f)
    hwnd = stato["finestra"]["hwnd"]
    win32gui.SetForegroundWindow(hwnd)
    time.sleep(0.4)
    i = 0
    while i < len(sequenza):
        if sequenza[i] == "{":
            fine = sequenza.index("}", i)
            token = sequenza[i : fine + 1]
            codice = TASTI[token.upper()]
            win32api.keybd_event(codice, 0, 0, 0)
            win32api.keybd_event(codice, 0, win32con.KEYEVENTF_KEYUP, 0)
            i = fine + 1
        else:
            carattere = sequenza[i]
            codice = win32api.VkKeyScan(carattere) & 0xFF
            win32api.keybd_event(codice, 0, 0, 0)
            win32api.keybd_event(codice, 0, win32con.KEYEVENTF_KEYUP, 0)
            i += 1
        time.sleep(0.08)
    print(json.dumps({"inviato": sequenza, "hwnd": hwnd}))


def posiziona():
    """Porta la finestra in alto a sinistra: se capita su un monitor virtuale
    non collegato, i clic finirebbero fuori dallo schermo."""
    with open(STATO, encoding="utf-8") as f:
        stato = json.load(f)
    hwnd = stato["finestra"]["hwnd"]
    win32gui.ShowWindow(hwnd, win32con.SW_RESTORE)
    win32gui.SetWindowPos(
        hwnd, win32con.HWND_TOP, 0, 0, 0, 0, win32con.SWP_NOSIZE | win32con.SWP_SHOWWINDOW
    )
    time.sleep(0.5)
    print(json.dumps({"posizionata": list(win32gui.GetWindowRect(hwnd))}))


def dimensione(larghezza, altezza):
    with open(STATO, encoding="utf-8") as f:
        stato = json.load(f)
    hwnd = stato["finestra"]["hwnd"]
    win32gui.SetWindowPos(
        hwnd, win32con.HWND_TOP, 0, 0, int(larghezza), int(altezza), win32con.SWP_SHOWWINDOW
    )
    time.sleep(0.5)
    print(json.dumps({"ridimensionata": list(win32gui.GetWindowRect(hwnd))}))


def rettangolo():
    with open(STATO, encoding="utf-8") as f:
        stato = json.load(f)
    hwnd = stato["finestra"]["hwnd"]
    rect = win32gui.GetWindowRect(hwnd)
    print(json.dumps({"rettangolo": list(rect), "hwnd": hwnd}))
    return rect


def clicca(x, y):
    # Coordinate relative alla finestra: `scatta` fotografa la finestra, non lo
    # schermo, quindi il punto (x, y) della foto va spostato della posizione
    # della finestra sullo schermo.
    with open(STATO, encoding="utf-8") as f:
        stato = json.load(f)
    win32gui.SetForegroundWindow(stato["finestra"]["hwnd"])
    time.sleep(0.5)
    rect = rettangolo()
    x = int(x) + rect[0]
    y = int(y) + rect[1]
    win32api.SetCursorPos((int(x), int(y)))
    time.sleep(0.2)
    win32api.mouse_event(win32con.MOUSEEVENTF_LEFTDOWN, 0, 0, 0, 0)
    win32api.mouse_event(win32con.MOUSEEVENTF_LEFTUP, 0, 0, 0, 0)
    print(json.dumps({"cliccato": [int(x), int(y)]}))


def rotella(passi, x=700, y=500):
    """Scorre la pagina sotto il cursore: le pagine della guida sono più alte
    della finestra e i pulsanti in fondo restano fuori dallo schermo."""
    with open(STATO, encoding="utf-8") as f:
        stato = json.load(f)
    win32api.SetCursorPos((int(x), int(y)))
    time.sleep(0.2)
    for _ in range(abs(int(passi))):
        delta = -120 if int(passi) > 0 else 120
        win32api.mouse_event(win32con.MOUSEEVENTF_WHEEL, 0, 0, delta, 0)
        time.sleep(0.1)
    print(json.dumps({"rotella": int(passi)}))


def main():
    comando = sys.argv[1] if len(sys.argv) > 1 else "finestre"
    if comando == "rotella":
        rotella(sys.argv[2])
    if comando == "clicca":
        clicca(sys.argv[2], sys.argv[3])
    elif comando == "rettangolo":
        rettangolo()
    elif comando == "posiziona":
        posiziona()
    elif comando == "dimensione":
        dimensione(sys.argv[2], sys.argv[3])
    elif comando == "apri":
        apri(sys.argv[2])
    elif comando == "scatta":
        scatta(sys.argv[2] if len(sys.argv) > 2 else "screenshots/ui.png")
    elif comando == "tasti":
        tasti(sys.argv[2])
    elif comando == "finestre":
        print(json.dumps(finestre_money(), ensure_ascii=False))
    elif comando == "chiudi":
        print(json.dumps({"chiuso": chiudi()}))
    else:
        print(__doc__)


if __name__ == "__main__":
    main()
