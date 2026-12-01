# -*- coding: utf-8 -*-
"""prepara_conto.py — porta i nostri conti e i nostri titoli dentro un archivio
che le aree di Money sanno leggere.

Il builder (`mny_dataset`) scrive un archivio completo con le sue tabelle e le
sue pagine, ma Money elenca conti e titoli passando dagli indici `ACCT` e
`SEC`, che vivono solo nell'archivio di partenza: le pagine accodate in fondo a
un file non sono visibili (misurato). Questo passo prende l'archivio di
riferimento (`assets/sample.mny`, che ha gli indici) e ci scrive sopra:

1. i nostri conti (`hacct`), **dentro gli slot che l'indice già conosce**,
   ognuno con la chiave dello slot che prende il posto (`u32` a offset 2 della
   testata riga), dopo averli compattati (`MnyWrite::compatta`: niente testi
   facoltativi tranne il nome, niente celle a zero). Così stanno in una pagina
   esistente accanto a quelle di Money: 327-429 byte contro i 395-427 delle
   sue, mentre la riga completa ne occupa 1001-1137;
2. i nostri titoli (`hsec`) negli slot 58..62, le cinque chiavi che il
   Portafoglio mostra davvero (1..57 sono gli indici di mercato);
3. le **operazioni di borsa** del template (chiavi 3, 4, 5, 1124, 1125),
   ritoccate **dentro le righe esistenti** con `mny_ritocca`: titolo, conto,
   data, importo, quote, prezzo. Money non legge le posizioni da `hsoq` e
   `hlot`, le ricalcola da `htrn` + `htrn_2`; riscrivere quelle pagine fa
   scattare la verifica all'apertura, il ritocco in place no.

Ultimo passo, obbligatorio: il contatore di chiusura pulita a pagina 0 offset
3586. Money considera «non chiuso prima di uscire» ogni archivio che lo porta
a un valore basso (misurato: `1` → avviso anche su `sample.mny`; `0x7FFF` →
nessun avviso) e senza di esso apre una pagina bianca. Il valore si scrive
dopo tutte le modifiche.

Uso:
    python tools/prepara_conto.py [uscita]

Uscita predefinita: `dataset/mny/dataset_conto.mny`.
"""

from __future__ import annotations

import os
import subprocess
import sys
from pathlib import Path

RADICE = Path(__file__).resolve().parents[1]
BASE = RADICE / "assets" / "sample.mny"
NOSTRO = RADICE / "dataset" / "mny" / "dataset_nostro.mny"
# Donatore con le giacenze vere: da qui `mny_ritocca` legge prezzi, date dei
# lotti e quote delle posizioni. Il file si riusa se c'è, altrimenti si
# ricostruisce con `mny_dataset --giacenza`.
FONTE = RADICE / "dataset" / "mny" / "dataset_fonte.mny"
USCITA = RADICE / "dataset" / "mny" / "dataset_conto.mny"

# Conti e titoli: quante righe nostre entrano e da quale chiave del donatore.
CONTIA = ("1", "7")
TITOLI_DA = ("58", "5")

# Contatore di chiusura pulita (pagina 0, offset 3586): Money lo incrementa a
# ogni sessione; un valore basso è la firma di un archivio lasciato aperto.
CHIUSURA_PULITA = (0xFF, 0x7F)


def esegui(eseguibile: Path, argomenti: list[str], ambiente: dict | None = None) -> int:
    esito = subprocess.run(
        [str(eseguibile), *argomenti],
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        env={**os.environ, **(ambiente or {})},
    )
    sys.stdout.write(esito.stdout)
    if esito.returncode != 0:
        sys.stderr.write(esito.stderr)
    return esito.returncode


def binario(nome: str) -> Path | None:
    for suffisso in (".exe", ""):
        percorso = RADICE / "target" / "debug" / f"{nome}{suffisso}"
        if percorso.exists():
            return percorso
    return None


def segna_chiusura_pulita(percorso: Path) -> None:
    """Scrive il contatore di sessione che Money legge come «chiuso bene»."""
    dati = bytearray(percorso.read_bytes())
    if len(dati) < 3588:
        raise SystemExit(f"{percorso}: troppo corto per la testata")
    dati[3586], dati[3587] = CHIUSURA_PULITA
    percorso.write_bytes(dati)


def main() -> int:
    uscita = Path(sys.argv[1]) if len(sys.argv) > 1 else USCITA
    for ingresso in (BASE, NOSTRO):
        if not ingresso.exists():
            print(f"manca {ingresso}: lancia prima prepara_dataset.py e mny_dataset")
            return 1
    viste = binario("mny_viste_prova")
    ritocco = binario("mny_ritocca")
    if viste is None or ritocco is None:
        print("mancano i binari: cargo build --bin mny_viste_prova --bin mny_ritocca")
        return 1
    intermedio = uscita.with_name(uscita.stem + "_conti.mny")
    titoli = uscita.with_name(uscita.stem + "_titoli.mny")
    for percorso in (intermedio, titoli, uscita):
        percorso.unlink(missing_ok=True)

    donatore = NOSTRO
    if not FONTE.exists():
        costruttore = binario("mny_dataset")
        if costruttore is not None:
            print(f"costruisco {FONTE.name} con le giacenze vere")
            esegui(costruttore, ["--giacenza", str(FONTE)])
    if FONTE.exists():
        donatore = FONTE

    # 1. I conti: le nostre righe negli slot che l'indice `ACCT` conosce, senza
    #    cancellare il resto della tabella. `--cancella-resto` qui spezza la
    #    catena dei conti che Money percorre per il Portafoglio: le posizioni
    #    dei conti successivi alla settima spariscono (misurato: con la
    #    cancellazione il Portafoglio elenca 2 titoli su 5, senza ne elenca 5).
    esito = esegui(
        viste,
        ["--slot", "--chiavi", str(BASE), str(donatore), str(intermedio), "hacct"],
        {
            "MNY_DA_CHIAVE": CONTIA[0],
            "MNY_MAX_RIGHE": CONTIA[1],
            # Il file trapiantato non porta i nostri movimenti: il saldo del
            # motore va scritto nell'apertura, altrimenti i conti che vivono di
            # operazioni mostrano 0,00 (o «## err ##» quando la cella manca).
            "MNY_SALDO_IN_APERTURA": "1",
            # Le celle a zero restano: sono i flag che l'archivio di Money scrive
            # sempre (`fAutobalance`, `grfAdvice`, `uat`) e che l'area Conti e la
            # Pianificazione leggono. Senza, le nostre righe avevano 32 celle
            # contro le 43-48 delle sue.
            "MNY_TIENI_ZERO": "amtOpen,at,grfAdvice,fAutobalance,uat,lCB,olatHint",
        },
    )
    if esito != 0:
        return esito

    # 2. I titoli: chiavi 58..62, gli slot che il Portafoglio mostra.
    esito = esegui(
        viste,
        # **Senza `--cancella-resto`**: i titoli 1..57 sono gli indici di mercato
        # che l'archivio si porta dietro, e marcarli cancellati faceva comparire
        # «## err ##» nel saldo di tre conti su sette (misurato: il file con i
        # soli conti non ha un errore, lo stesso file piu' i titoli cancellati
        # ne ha tre). I nostri cinque entrano negli slot 58..62 e gli altri
        # restano dove sono.
        [
            "--slot",
            "--chiavi",
            str(intermedio),
            str(donatore),
            str(titoli),
            "hsec",
        ],
        # I titoli entrano compatti: la riga intera del donatore (700-760 byte)
        # non sta negli slot di Money e il file non si apre più (misurato).
        {
            "MNY_DA_CHIAVE": TITOLI_DA[0],
            "MNY_MAX_RIGHE": TITOLI_DA[1],
            "MNY_TIENI": "szFull,szSymbol,szExchg",
        },
    )
    if esito != 0:
        return esito

    # 3. Le operazioni di borsa, ritoccate in place (titolo, conto, data,
    #    importo, quote, prezzo, lotto e quotazione).
    esito = esegui(ritocco, [str(titoli), str(donatore)])
    if esito != 0:
        return esito

    # 3b. Le giacenze del template rimaste sui conti 1..3. Sono posizioni su
    #     titoli che stanno su conti non di investimento: Money prova a
    #     sommarle al saldo del conto e il conto finisce in «## err ##»
    #     (misurato: restava solo il Conto corrente, l'unico con due giacenze
    #     addosso). Si marcano cancellati i loro slot; le posizioni vere stanno
    #     sulle operazioni di borsa dei conti 6 e 7.
    posizioni = uscita.with_name(uscita.stem + "_posizioni.mny")
    posizioni.unlink(missing_ok=True)
    esito = esegui(
        viste,
        ["--slot", "--chiavi", "--cancella-campo", str(titoli), str(titoli), str(posizioni), "hsoq"],
        {"MNY_CANCELLA_CAMPO": "hacct", "MNY_CANCELLA_VALORI": "1,2,3"},
    )
    if esito != 0:
        return esito
    titoli.unlink(missing_ok=True)

    # 4. I movimenti del template sui conti che abbiamo appena riempito. Money
    #    calcola il saldo di un conto come `amtOpen` piu' la somma dei movimenti
    #    che citano quel conto: le operazioni del template che vivono sui nostri
    #    stessi id (1, 2, 3) portavano la somma fuori dal formato e l'area Conti
    #    mostrava «## err ##» su Conto corrente, Risparmio e Carta di credito.
    #    Si tolgono **marcando cancellati** i loro slot — la pagina non si
    #    riscrive, gli offset e lo spazio libero restano quelli di MSISAM — e
    #    solo per i conti che abbiamo riempito: le posizioni dei conti 6 e 7
    #    (gli acquisti che il Portafoglio legge) restano intatte.
    registro = uscita.with_name(uscita.stem + "_registro.mny")
    registro.unlink(missing_ok=True)
    esito = esegui(
        viste,
        ["--slot", "--chiavi", "--cancella-campo", str(posizioni), str(posizioni), str(registro), "htrn"],
        {
            "MNY_CANCELLA_CAMPO": "hacct",
            "MNY_CANCELLA_VALORI": "1,2,3",
        },
    )
    if esito != 0:
        return esito
    posizioni.unlink(missing_ok=True)

    # 4b. Il conto 1 è di Money. «Monitoraggio investimenti» è un conto
    #     speciale: l'indice `ACCT` non lo tratta come una banca e qualunque
    #     riga messa al suo posto mostra «## err ##» nel saldo, anche con i
    #     dati di un conto che funziona (misurato: scrivendo la riga di
    #     «Risparmio» nello slot 1 l'errore resta sul primo slot). I nostri
    #     sette conti passano quindi negli slot 2..8 con le chiavi 2..8, i
    #     riferimenti delle altre tabelle si spostano di uno, e lo slot 1
    #     torna alla riga di `sample.mny`, che Money sa leggere.
    spostati = uscita.with_name(uscita.stem + "_spostati.mny")
    spostati.unlink(missing_ok=True)
    esito = esegui(
        viste,
        ["--slot", "--chiavi", str(registro), str(BASE), str(spostati), "hacct"],
        {"MNY_DA_CHIAVE": "1", "MNY_MAX_RIGHE": "1"},
    )
    if esito != 0:
        return esito
    esito = esegui(
        viste,
        ["--slot", "--chiavi", str(spostati), str(NOSTRO), str(registro), "hacct"],
        {
            "MNY_DA_CHIAVE": "2",
            "MNY_MAX_RIGHE": "7",
            "MNY_SALDO_IN_APERTURA": "1",
        },
    )
    if esito != 0:
        return esito
    # I riferimenti ai conti viaggiano con le chiavi: si spostano dal più alto
    # al più basso, altrimenti 7→8 verrebbe poi riletto come 6→7 e così via.
    spostamento = ",".join(f"hacct={n}:{n + 1}" for n in range(7, 0, -1))
    for tabella in ("htrn", "hlot", "hsoq"):
        esito = esegui(
            viste,
            ["--sostituisci", str(registro), str(registro), str(spostati), tabella],
            {"MNY_SOSTITUISCI": spostamento},
        )
        if esito != 0:
            return esito
        spostati.replace(registro)
    esito = esegui(
        viste,
        ["--slot", "--chiavi", str(registro), str(NOSTRO), str(spostati), "hacct_2"],
        {"MNY_DA_CHIAVE": "2", "MNY_MAX_RIGHE": "7", "MNY_TIENI": "szIdMost"},
    )
    if esito != 0:
        return esito

    # 5. Il contatore di chiusura pulita, per ultimo.
    segna_chiusura_pulita(spostati)
    spostati.replace(uscita)
    registro.unlink(missing_ok=True)
    intermedio.unlink(missing_ok=True)
    print(f"scritto {uscita}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
