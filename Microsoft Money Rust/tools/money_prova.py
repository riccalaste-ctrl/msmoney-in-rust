"""money_prova.py - apre un .mny con l'originale, lo chiude e riferisce gli avvisi.

Uso:
    python tools/money_prova.py <file.mny> [--giri=N] [--atteso=NOME]

Stampa una riga JSON con:
  aperto           titolo della finestra Money dopo l'apertura (vuoto = non aperto)
  avvisi_apertura  testi dei dialoghi comparsi durante l'apertura
  avvisi_chiusura  testi dei dialoghi comparsi durante o dopo la chiusura
  finestre_progresso  finestre di lavoro di Money viste (es. «Compressione
                   file in corso...»): non sono avvisi, si riportano a parte
  caricamento      prova che Money ha davvero aperto **il nostro** file:
                   file_atteso, finestra_comparsa, titoli visti, titolo_col_file,
                   campioni_con_finestra, osservazione_ms, processo_vivo, mostrato
  risalvato        True se il file è stato riscritto da Money (dimensione o mtime)
  finestre_residue titoli delle finestre Money rimaste
  processo_residuo True se il processo avviato è ancora in esecuzione
  processi_residui pid di ogni msmoney.exe ancora vivo
  orfani           True se resta una finestra o un processo Money
  esito            "pulito", "avvisi", "caricamento non provato", "Money gia' aperto"
  campioni         quante volte sono state lette le finestre
  durata_ms        durata della prova

Il verdetto ha **due** condizioni, non una: nessun avviso/orfano *e* la prova
che Money ha caricato il file. Senza la seconda, un avvio che non arriva mai a
mostrare l'archivio (o che mostra una finestra con un altro nome) passerebbe
per «pulito»: è il buco che questa versione chiude.

Lettura deterministica: le finestre non si guardano in due istanti fissi ma si
campionano ogni `POLL` secondi per tutta la vita del processo, e ogni dialogo
visto viene registrato con il suo testo. La finestra di osservazione è
dichiarata (`OSSERVAZIONE`) e la prova di caricamento chiede che la finestra
principale resti a schermo, col nome del file nel titolo e col processo vivo,
per quasi tutti i campioni di quella finestra.

Nessuna tastiera, nessun primo piano: solo PostMessage(WM_CLOSE) sulla finestra
e BM_CLICK sul pulsante del dialogo, come in tools/money_importa.py.
"""

import json
import os
import re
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
# gli avvisi di apertura qualche istante dopo e cambia titolo quando ha finito
# di caricare, quindi la finestra di osservazione è ampia e ripetuta.
OSSERVAZIONE = 10.0
# Quanto si aspetta la chiusura dopo WM_CLOSE.
ATTESA_CHIUSURA = 45.0
# Quota minima della finestra di osservazione in cui la finestra principale
# deve restare a schermo col processo vivo: 80% (il resto copre i primissimi
# campioni, in cui Windows deve ancora creare la finestra).
QUOTA_STABILE = 0.8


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
    lavoro**: Money mostra «Compressione file in corso...» durante il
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


def prova(percorso, atteso=None):
    percorso = os.path.abspath(percorso)
    if atteso is None:
        atteso = os.path.basename(percorso)
    prima = (os.path.getsize(percorso), os.path.getmtime(percorso)) if os.path.exists(percorso) else None
    inizio = time.time()
    campioni = 0

    if finestre_money() or pids_money():
        return {"errore": "Money era già aperto", "esito": "Money gia' aperto", "processi": pids_money()}

    avvio = subprocess.Popen([MONEY, percorso])
    avvisi_apertura = []
    avvisi_chiusura = []
    progresso = []
    titoli = []
    aperto = ""
    comparsa = None
    campioni_finestra = 0
    campioni_stabili = 0
    # Money intitola la finestra con il nome dell'archivio **senza estensione**
    # («dataset_nostro - Microsoft Money»), quindi si accettano entrambe le
    # forme; il confronto resta sul nome del file, non su una parola qualsiasi.
    radice, _ = os.path.splitext(atteso)
    attesi = [a.lower() for a in {atteso, radice} if a]

    def titolo_col_nostro_file(titolo):
        # Il nome deve comparire intero: «dataset_nostro» non deve valere per
        # «dataset_nostro_risalvato - Microsoft Money».
        minuscolo = titolo.lower()
        for a in attesi:
            if re.search(r"(?<![0-9a-z_])%s(?![0-9a-z_])" % re.escape(a), minuscolo):
                return True
        return False

    def scegli_titolo(handle):
        titolo = win32gui.GetWindowText(handle)
        if titolo and titolo not in titoli:
            titoli.append(titolo)
        return titolo

    # --- apertura: si campiona fino a OSSERVAZIONE secondi dopo la comparsa ---
    pids_extra = []
    while time.time() - inizio < ATTESA_APERTURA:
        # `tasklist` costa: si rilegge ogni cinque campioni, la stabilità del
        # processo la dice `processo_vivo` a ogni giro.
        if campioni % 5 == 0:
            pids_extra = pids_money()
        pids = set(pids_extra) | {avvio.pid}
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
            titolo = scegli_titolo(frames[0][0])
            if not aperto or titolo_col_nostro_file(titolo):
                aperto = titolo or aperto
            campioni_finestra += 1
            if processo_vivo(avvio.pid):
                campioni_stabili += 1
            if time.time() - comparsa >= OSSERVAZIONE:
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

    # Prova di caricamento: la finestra principale deve essere comparsa, aver
    # portato almeno una volta il nome del nostro file nel titolo, essere
    # rimasta a schermo col processo vivo per quasi tutta la finestra di
    # osservazione dichiarata, e i campioni devono essere coerenti con quella
    # durata.
    osservazione_s = (time.time() - comparsa) if comparsa else 0.0
    # Campioni previsti: almeno un campione al secondo per ogni secondo di
    # osservazione (il ciclo ne fa due o più), così la soglia misura che Money
    # è rimasto a schermo e non la velocità della macchina.
    previsti = max(8, int(osservazione_s))
    titolo_col_file = any(titolo_col_nostro_file(t) for t in titoli)
    caricamento = {
        "file_atteso": atteso,
        "finestra_comparsa": comparsa is not None,
        "titoli": titoli,
        "titolo_col_file": titolo_col_file,
        "campioni_con_finestra": campioni_finestra,
        "campioni_stabili": campioni_stabili,
        "campioni_previsti": previsti,
        "osservazione_ms": int(osservazione_s * 1000),
        "processo_vivo": processo_vivo(avvio.pid),
    }
    caricamento["mostrato"] = bool(
        caricamento["finestra_comparsa"]
        and titolo_col_file
        and campioni_finestra >= previsti
        and campioni_stabili >= 0.9 * campioni_finestra
        and campioni >= previsti
    )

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
        # finestra di lavoro non si tocca, sta lavorando.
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

    dopo = (os.path.getsize(percorso), os.path.getmtime(percorso)) if os.path.exists(percorso) else None
    residui = pids_money()
    finestre = [win32gui.GetWindowText(h) for h, _ in finestre_money()]
    vivo = processo_vivo(avvio.pid)
    if avvisi_apertura or avvisi_chiusura or finestre or vivo or residui:
        esito = "avvisi"
    elif not caricamento["mostrato"]:
        esito = "caricamento non provato"
    else:
        esito = "pulito"
    return {
        "aperto": aperto,
        "avvisi_apertura": avvisi_apertura,
        "avvisi_chiusura": avvisi_chiusura,
        "finestre_progresso": progresso,
        "caricamento": caricamento,
        "risalvato": (prima is not None and dopo is not None and dopo != prima),
        "dimensione": (dopo or prima or (0, 0))[0],
        "finestre_residue": finestre,
        "processo_residuo": vivo,
        "processi_residui": residui,
        "orfani": bool(finestre) or vivo or bool(residui),
        "esito": esito,
        "campioni": campioni,
        "durata_ms": int((time.time() - inizio) * 1000),
    }


def main():
    argomenti = []
    giri = 1
    atteso = None
    for a in sys.argv[1:]:
        if a.startswith("--giri"):
            giri = int(a.split("=", 1)[1]) if "=" in a else giri
        elif a.startswith("--atteso="):
            atteso = a.split("=", 1)[1]
        elif a == "--atteso":
            atteso = None  # il nome si legge dal file
        else:
            argomenti.append(a)
    if not argomenti:
        print("uso: money_prova.py <file.mny> [--giri=N] [--atteso=NOME]")
        return 2

    uscita = 0
    for indice in range(giri):
        esito = prova(argomenti[0], atteso)
        esito["giro"] = indice + 1
        print(json.dumps(esito, ensure_ascii=False), flush=True)
        if esito.get("errore") or esito.get("orfani") or esito.get("avvisi_apertura") or esito.get("avvisi_chiusura"):
            uscita = 1
        elif esito.get("esito") != "pulito":
            uscita = 1
        if esito.get("errore"):
            break
    return uscita


if __name__ == "__main__":
    sys.exit(main())
