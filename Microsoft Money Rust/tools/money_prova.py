"""money_prova.py - apre un .mny con l'originale, lo chiude e riferisce gli avvisi.

Uso:
    python tools/money_prova.py <file.mny> [--giri N]

Stampa una riga JSON con:
  aperto           titolo della finestra Money dopo l'apertura (vuoto = non aperto)
  avvisi_apertura  testi dei dialoghi comparsi durante l'apertura
  avvisi_chiusura  testi dei dialoghi comparsi durante o dopo la chiusura
  finestre_progresso  finestre di lavoro di Money viste (es. «Compressione
                   file in corso...»): non sono avvisi, si riportano a parte
  risalvato        True se il file è stato riscritto da Money (dimensione o mtime)
  finestre_residue titoli delle finestre Money rimaste
  processo_residuo True se il processo avviato è ancora in esecuzione
  processi_residui pid di ogni msmoney.exe ancora vivo
  orfani           True se resta una finestra o un processo Money
  campioni         quante volte sono state lette le finestre
  durata_ms        durata della prova

Lettura deterministica: le finestre non si guardano in due istanti fissi ma si
campionano ogni `POLL` secondi per tutta la vita del processo, e ogni dialogo
visto viene registrato con il suo testo. Il verdetto non dipende quindi da
quando si guarda: un dialogo che compare a 2 s o a 20 s finisce comunque nel
registro, e uno che compare e sparisce fra due campioni viene intercettato dai
`POLL` stretti (200 ms), non da una singola fotografia.

Nessuna tastiera, nessun primo piano: solo PostMessage(WM_CLOSE) sulla finestra
e BM_CLICK sul pulsante del dialogo, come in tools/money_importa.py.
"""

import json
import os
import subprocess
import sys
import time

import win32api
import win32con
import win32gui
import win32process

MONEY = r"C:\Money2000\System\msmoney.exe"

# Passo di campionamento: 200 ms bastano a non perdere un dialogo modale, che
# resta a schermo finché non lo si chiude.
POLL = 0.2
# Quanto si aspetta la comparsa della finestra principale.
ATTESA_APERTURA = 60.0
# Quanto si continua a osservare dopo che la finestra è comparsa: Money mostra
# gli avvisi di apertura un paio di secondi dopo, e alcuni solo dopo aver
# caricato il file, quindi la finestra di osservazione è ampia e ripetuta.
OSSERVAZIONE = 10.0
# Quanto si aspetta la chiusura dopo WM_CLOSE.
ATTESA_CHIUSURA = 45.0


def pids_money():
    """Ogni msmoney.exe in esecuzione, letti da tasklist (niente nomi a caso)."""
    try:
        out = subprocess.run(
            ["tasklist", "/FI", "IMAGENAME eq msmoney.exe", "/FO", "CSV", "/NH"],
            capture_output=True,
            text=True,
        ).stdout
    except Exception:
        return []
    pids = []
    for riga in out.splitlines():
        campi = [c.strip('"') for c in riga.split('","')]
        if len(campi) >= 2 and campi[0].lower().startswith("msmoney.exe"):
            try:
                pids.append(int(campi[1]))
            except ValueError:
                pass
    return pids


def processo_vivo(pid):
    """Vero solo se il processo è ancora in esecuzione.

    `OpenProcess` da solo non basta: riesce anche su un processo terminato il
    cui oggetto vive ancora perché `Popen` ne tiene un handle. Si chiede il
    codice di uscita: `STILL_ACTIVE` (259) è l'unica risposta che dice «sta
    girando».
    """
    try:
        handle = win32api.OpenProcess(win32con.PROCESS_QUERY_LIMITED_INFORMATION, False, pid)
    except Exception:
        return False
    try:
        return win32process.GetExitCodeProcess(handle) == win32con.STILL_ACTIVE
    except Exception:
        return False
    finally:
        win32api.CloseHandle(handle)


def figli(h):
    """Testi e classi dei figli di una finestra.

    Le classi servono a distinguere un **avviso** da una **finestra di
    progresso**: Money mostra «Compressione file in corso...» durante il
    salvataggio, è un `#32770` con dentro una barra `msctls_progress32` e non
    chiede niente. Contarla fra gli avvisi renderebbe il verdetto dipendente
    da quando si guarda, che è esattamente ciò che questa prova deve evitare.
    """
    testi = []
    classi = []

    def kk(x, _):
        classe = win32gui.GetClassName(x)
        classi.append(classe)
        t = win32gui.GetWindowText(x).strip()
        if t:
            testi.append(t[:200])
        return True

    win32gui.EnumChildWindows(h, kk, None)
    return testi, classi


def e_progresso(classi):
    """Vero per una finestra di lavoro, falso per un avviso.

    Due segni, entrambi strutturali: la barra di avanzamento
    (`msctls_progress32`) oppure l'assenza di qualunque pulsante. Un avviso
    di Money chiede sempre qualcosa (OK, Annulla) e ha un pulsante; la
    finestra «Compressione file in corso...» mostra solo lo stato e sparisce
    da sola, quindi non va contata fra gli avvisi.
    """
    if any(c == "msctls_progress32" for c in classi):
        return True
    pulsanti = ("Button", "ClassMoneyPushbutton")
    return not any(c in pulsanti for c in classi)


def finestre_money():
    """Finestre principali di Money, con il loro pid."""
    trovate = []

    def cb(h, _):
        if win32gui.IsWindowVisible(h) and win32gui.GetClassName(h) == "MSMoney Frame":
            trovate.append((h, win32process.GetWindowThreadProcessId(h)[1]))
        return True

    win32gui.EnumWindows(cb, None)
    return trovate


def dialoghi(pids):
    """Dialoghi aperti, di Money o che parlano di Money.

    Non si filtra sul titolo (che Money lascia a volte vuoto): si prende ogni
    finestra di classe `#32770` visibile che appartenga a un processo Money
    oppure che porti nel testo una parola di Money. Così un avviso non sfugge
    solo perché la finestra ha un titolo inatteso.
    """
    voci = []

    def cb(h, _):
        if win32gui.IsWindowVisible(h) and win32gui.GetClassName(h) == "#32770":
            titolo = win32gui.GetWindowText(h)
            figli_testo, classi = figli(h)
            pid = win32process.GetWindowThreadProcessId(h)[1]
            parla_di_money = any("money" in t.lower() for t in [titolo] + figli_testo)
            if pid in pids or parla_di_money:
                voci.append((h, titolo, figli_testo, e_progresso(classi)))
        return True

    win32gui.EnumWindows(cb, None)
    return voci


def registra(registro, titolo, figli_testo):
    testo = " | ".join(([titolo] if titolo else []) + figli_testo).strip()
    if testo and testo not in registro:
        registro.append(testo)


def premi_pulsante(h):
    """Chiude un dialogo con il suo pulsante, non con la X."""
    pulsanti = []

    def kc(x, _):
        classe = win32gui.GetClassName(x)
        if classe == "ClassMoneyPushbutton" or classe == "Button":
            pulsanti.append(x)
        return True

    win32gui.EnumChildWindows(h, kc, None)
    for p in pulsanti:
        win32gui.PostMessage(p, win32con.BM_CLICK, 0, 0)
        return True
    win32gui.PostMessage(h, win32con.WM_COMMAND, win32con.IDOK, 0)
    return False


def prova(percorso):
    percorso = os.path.abspath(percorso)
    prima = (os.path.getsize(percorso), os.path.getmtime(percorso))
    inizio = time.time()
    campioni = 0

    if finestre_money() or pids_money():
        return {"errore": "Money era già aperto", "processi": pids_money()}

    avvio = subprocess.Popen([MONEY, percorso])
    avvisi_apertura = []
    avvisi_chiusura = []
    progresso = []
    aperto = ""
    comparsa = None

    # --- apertura: si campiona fino a OSSERVAZIONE secondi dopo la comparsa ---
    while time.time() - inizio < ATTESA_APERTURA:
        pids = set(pids_money()) | {avvio.pid}
        for _, titolo, figli_testo, progresso_avviso in dialoghi(pids):
            if progresso_avviso:
                registra(progresso, titolo, figli_testo)
            else:
                registra(avvisi_apertura, titolo, figli_testo)
        campioni += 1
        frames = finestre_money()
        if frames:
            if comparsa is None:
                comparsa = time.time()
                aperto = win32gui.GetWindowText(frames[0][0])
            elif time.time() - comparsa >= OSSERVAZIONE:
                break
        elif comparsa is None and not processo_vivo(avvio.pid) and not pids_money():
            break
        time.sleep(POLL)

    # Ultimo controllo prima di chiudere: se un dialogo è ancora a schermo,
    # resta registrato e la chiusura lo ritroverà.
    pids = set(pids_money()) | {avvio.pid}
    for _, titolo, figli_testo, progresso_avviso in dialoghi(pids):
        if progresso_avviso:
            registra(progresso, titolo, figli_testo)
        else:
            registra(avvisi_apertura, titolo, figli_testo)

    # --- chiusura: WM_CLOSE sulla finestra, poi si campiona fino all'uscita ---
    for h, _ in finestre_money():
        win32gui.PostMessage(h, win32con.WM_CLOSE, 0, 0)

    scadenza = time.time() + ATTESA_CHIUSURA
    while time.time() < scadenza:
        pids = set(pids_money())
        if not pids and not finestre_money():
            break
        aperti = dialoghi(pids | {avvio.pid})
        for h, titolo, figli_testo, progresso_avviso in aperti:
            if progresso_avviso:
                registra(progresso, titolo, figli_testo)
            else:
                registra(avvisi_chiusura, titolo, figli_testo)
        # Un avviso in chiusura ferma il processo: si legge e si chiude. La
        # finestra di progresso non si tocca, sta lavorando.
        for h, _, _, progresso_avviso in aperti:
            if not progresso_avviso:
                premi_pulsante(h)
        campioni += 1
        time.sleep(POLL)

    # Il processo esce qualche istante dopo l'ultima finestra: si attende la
    # sua uscita (con tetto) prima di contare gli orfani.
    try:
        avvio.wait(timeout=20)
    except Exception:
        pass
    time.sleep(POLL)

    # Un ultimo giro di lettura: un dialogo comparso mentre il processo usciva
    # non va perso.
    for _, titolo, figli_testo, progresso_avviso in dialoghi(set(pids_money()) | {avvio.pid}):
        if progresso_avviso:
            registra(progresso, titolo, figli_testo)
        else:
            registra(avvisi_chiusura, titolo, figli_testo)

    dopo = (os.path.getsize(percorso), os.path.getmtime(percorso))
    residui = pids_money()
    finestre = [win32gui.GetWindowText(h) for h, _ in finestre_money()]
    vivo = processo_vivo(avvio.pid)
    return {
        "aperto": aperto,
        "avvisi_apertura": avvisi_apertura,
        "avvisi_chiusura": avvisi_chiusura,
        "finestre_progresso": progresso,
        "risalvato": dopo != prima,
        "dimensione": dopo[0],
        "finestre_residue": finestre,
        "processo_residuo": vivo,
        "processi_residui": residui,
        "orfani": bool(finestre) or vivo or bool(residui),
        "campioni": campioni,
        "durata_ms": int((time.time() - inizio) * 1000),
    }


def main():
    argomenti = [a for a in sys.argv[1:] if not a.startswith("--")]
    giri = 1
    for a in sys.argv[1:]:
        if a.startswith("--giri"):
            giri = int(a.split("=", 1)[1]) if "=" in a else giri
    if not argomenti:
        print("uso: money_prova.py <file.mny> [--giri=N]")
        return 2

    uscita = 0
    for indice in range(giri):
        esito = prova(argomenti[0])
        esito["giro"] = indice + 1
        print(json.dumps(esito, ensure_ascii=False), flush=True)
        if esito.get("errore") or esito.get("orfani") or esito.get("avvisi_apertura") or esito.get("avvisi_chiusura"):
            uscita = 1
        if esito.get("errore"):
            break
    return uscita


if __name__ == "__main__":
    sys.exit(main())
