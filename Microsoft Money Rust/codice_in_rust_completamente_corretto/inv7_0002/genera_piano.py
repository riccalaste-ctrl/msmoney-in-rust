#!/usr/bin/env python3
"""Genera PIANO_500.md e PIANO_500.json per il batch inv7_0002.

I dati vengono dal batch P-Code, dal corpus Ghidra e dagli override esistenti.
Non modifica il codice né gli override.
"""
from __future__ import annotations

import hashlib
import json
import re
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BATCH = ROOT / "corpus" / "pcode_bench" / "massive" / "batches" / "batch_inv7_0002.raw.jsonl"
GEN = ROOT / "codice_in_rust_completamente_corretto" / "inv7_0002" / "grezzo" / "generated.rs"
OUT_JSON = ROOT / "codice_in_rust_completamente_corretto" / "inv7_0002" / "PIANO_500.json"
OUT_MD = ROOT / "codice_in_rust_completamente_corretto" / "inv7_0002" / "PIANO_500.md"

INFO = {}
for line in BATCH.open(encoding="utf-8"):
    row = json.loads(line)
    if row.get("type") == "function":
        INFO[row["entry"]] = row

ROWS = {}
for line in (ROOT / "corpus" / "functions" / "inv7.jsonl").open(encoding="utf-8"):
    row = json.loads(line)
    if row.get("address") in INFO:
        ROWS[row["address"]] = row

OVERRIDES = json.loads((ROOT / "tools" / "functions_overrides.json").read_text(encoding="utf-8"))
DONE = {}
for key, value in OVERRIDES.items():
    if not key.startswith("inv7:"):
        continue
    address = key.split(":", 1)[1]
    if address in INFO and value.get("stato") == "compila":
        DONE[address] = value

INDIRECT = re.compile(r"\(code \*\*|\(code \*\)|vtable|\*\*\(int \*\)this|\*\(int \*\)this")
GLOBAL = re.compile(r"\b(DAT_|PTR_|___real_|__arr_|s_[A-Za-z0-9_]+_exref|g_[A-Za-z0-9_]+|_vftable_|__vftable)")
UI = re.compile(r"HWND|HDC|HINSTANCE|HMENU|HFONT|HBRUSH|HBITMAP|DialogBox|SendMessage|PostMessage|WM_|GetWindowLong|SetWindowLong|GetDlgItem|EnableWindow|ShowWindow")
COM = re.compile(r"__stdcall|IUnknown|IDispatch|IOle|HRESULT|VARIANT|BSTR|SAFEARRAY|CoCreate|Ole|CCom|IPersist|IStream|IStorage")

GEN_TEXT = GEN.read_text(encoding="utf-8", errors="replace")
PARTS = re.split(r"(?=/// Raw P-Code di .*? a [0-9a-f]{8}\.)", GEN_TEXT)
TAIL = {}
for part in PARTS:
    match = re.search(r"fn_([0-9a-f]{8})\(", part)
    if match and "call_tail(" in part:
        TAIL[match.group(1)] = part.count("call_tail(")

WAVES = {i: [] for i in range(8)}
for address, function in INFO.items():
    row = ROWS.get(address, {})
    code = row.get("decompiled") or ""
    size = function.get("size", 0) or 0
    ops = (function.get("stats") or {}).get("ops", 0) or 0
    calls = len(function.get("calls") or [])
    signature = function.get("signature") or row.get("signature") or ""
    flags = {
        "indirect": bool(INDIRECT.search(code)),
        "global": bool(GLOBAL.search(code)),
        "ui": bool(UI.search(code) or UI.search(signature)),
        "com": bool(COM.search(code) or COM.search(signature)),
        "large": size >= 1000,
        "calls": calls > 0 or address in TAIL,
    }
    if address in DONE:
        wave = 0
        reason = "già compilata nel lotto " + DONE[address].get("lotto", "precedente")
    elif flags["large"]:
        wave = 7
        reason = "grande (>=1000 byte): serve scomposizione"
    elif flags["indirect"]:
        wave = 5
        reason = "chiamata indiretta/virtuale: serve vtable e modello oggetto"
    elif flags["global"]:
        wave = 4
        reason = "dati globali/vftable: serve estrazione dal binario"
    elif flags["ui"] or flags["com"]:
        wave = 6
        reason = "confine UI/Win32/COM: serve harness di piattaforma"
    elif flags["calls"]:
        wave = 3
        reason = "chiamate dirette: dipende da funzioni già corrette"
    elif size <= 500 and ops <= 80:
        wave = 1
        reason = "leaf semplice: nessuna chiamata/globale/indiretta"
    else:
        wave = 2
        reason = "leaf puro oltre la soglia semplice"

    WAVES[wave].append({
        "address": address,
        "name": function.get("name", ""),
        "size": size,
        "ops": ops,
        "params": len(function.get("params") or []),
        "calls": calls,
        "tail_calls": TAIL.get(address, 0),
        "signature": signature,
        "flags": flags,
        "wave": wave,
        "reason": reason,
        "previous_lotto": DONE.get(address, {}).get("lotto", "") if wave == 0 else "",
    })

for wave in WAVES:
    WAVES[wave].sort(key=lambda item: (item["size"], item["address"]))

SUMMARY = {str(k): len(v) for k, v in WAVES.items()}
TAIL_LIST = [{"address": a, "count": c} for a, c in sorted(TAIL.items())]
BATCH_SHA = hashlib.sha256(BATCH.read_bytes()).hexdigest()
GEN_SHA = hashlib.sha256(GEN.read_bytes()).hexdigest()

PLAN = {
    "batch": "batch_inv7_0002.raw",
    "source_file": "corpus/pcode_bench/massive/batches/batch_inv7_0002.raw.jsonl",
    "generated_file": "codice_in_rust_completamente_corretto/inv7_0002/grezzo/generated.rs",
    "sha256": {"batch": BATCH_SHA, "generated": GEN_SHA},
    "totals": {
        "functions": len(INFO),
        "compiled": len(DONE),
        "remaining": len(INFO) - len(DONE),
        "equivalence_proven": 0,
        "ops": sum((fn.get("stats") or {}).get("ops", 0) for fn in INFO.values()),
        "generated_lines": len(GEN_TEXT.splitlines()),
        "generated_bytes": GEN.stat().st_size,
        "tail_calls": sum(TAIL.values()),
    },
    "waves": [
        {
            "id": i,
            "name": [
                "baseline e audit",
                "accessor e predicati semplici",
                "helper leaf puri",
                "chiamate dirette",
                "dati globali e vftable",
                "chiamate indirette e virtuali",
                "confine UI/Win32/COM",
                "funzioni grandi",
            ][i],
            "count": len(WAVES[i]),
            "status": "baseline" if i == 0 else "da correggere",
            "functions": WAVES[i],
        }
        for i in range(8)
    ],
    "tail_call_functions": TAIL_LIST,
    "previous_lots": dict(Counter(v.get("lotto", "") for v in DONE.values())),
}
OUT_JSON.write_text(json.dumps(PLAN, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

LINES: list[str] = []
def add(text: str = "") -> None:
    LINES.append(text)

add("# Piano a ondate — `inv7_0002`")
add()
add("## Obiettivo")
add()
add("Portare tutte le **500 funzioni** del batch `batch_inv7_0002` a uno stato `compila` verificato, e solo dopo a `equivalenza provata`. Il piano non dichiara equivalenti le funzioni che compilano: la matrice distingue ancora i due stati.")
add()
add("## Stato di partenza")
add()
add("| Voce | Valore |")
add("|---|---:|")
add("| Funzioni nel batch | 500 |")
add(f"| Operazioni P-Code | {PLAN['totals']['ops']:,} |")
add(f"| Righe Rust generate | {PLAN['totals']['generated_lines']:,} |")
add(f"| Byte del file generato | {PLAN['totals']['generated_bytes']:,} |")
add("| `fully_supported` del generatore | 500 |")
add("| Già `compila` | **54** |")
add("| Di cui nel blocco nuovo `inv7_corretto_0002` | 43 |")
add("| Di cui in lotti precedenti (`1B-78`…`1B-83`) | 11 |")
add("| Restano da correggere | **446** |")
add("| `equivalenza provata` | **0** |")
add(f"| Chiamate di coda (`call_tail`) | {PLAN['totals']['tail_calls']} in {len(TAIL_LIST)} funzioni |")
add()
add("Il dato `fully_supported: 500` del generatore significa solo che ogni operazione P-Code ha una traduzione Rust di base. Non significa che la funzione sia tipizzata, che gli offset siano corretti o che il comportamento coincida con l’originale.")
add()
add("## Regole del piano")
add()
add("1. **Una funzione, un’onda.** Ogni riga del batch è assegnata a una sola onda; la priorità è: già compilata → grande → indiretta → globale → UI/COM → chiamate dirette → leaf semplice → leaf complessa.")
add("2. **Lotti piccoli.** Ogni onda è divisa in lotti da non più di 40–50 funzioni. Un lotto non si chiude finché non passa il gate.")
add("3. **Nessun dato sintetico.** Offset, tabelle, costanti e vtables vengono dal binario, dal corpus o da una fixture con provenienza e hash. Se manca un dato, la funzione si sposta all’onda successiva: non si inventa.")
add("4. **Stato solo con prova.** `compila` si aggiorna solo dopo test e `cargo check`; `equivalenza provata` solo dopo una prova differenziale registrata.")
add("5. **Nessun commit o push** durante le ondate. Ogni onda produce un resoconto separato.")
add()
add("### Definizione di “fatta” per una funzione")
add()
add("- sorgente annotato con `// inv7:ADDR` e con il nome originale;")
add("- firma, convenzione di chiamata e gestione di `this` esplicite;")
add("- nessun `todo!`, nessun placeholder, nessun offset “probabile”;")
add("- test unitario o test di gruppo che copra il ramo reale;")
add("- riga in `MAPPATURA.md` e voce in `tools/functions_overrides.json`;")
add("- `cargo test --lib` verde e, per il crate isolato, `cargo test --manifest-path …` verde;")
add("- revisione del diff, senza modifiche estranee.")
add()
add("## Onde")
add()
add("| Onda | Contenuto | Funzioni | Lotti | Dipende da | Gate |")
add("|---|---|---:|---|---|---|")
add("| **0** | Baseline e audit | 54 | 1 | — | 54 riconciliate; 43 funzioni con test già verdi; 11 da rivedere |")
add("| **1** | Accessor e predicati semplici | 18 | 1 | 0 | offset, flag e puntatori testati |")
add("| **2** | Helper leaf puri | 2 | 1 | 0 | vettori e confini testati |")
add("| **3** | Chiamate dirette | 108 | 3 × 36 | 1, 2 | chiusura delle chiamate |")
add("| **4** | Dati globali e vftable | 78 | 2 × 39 | 1–3 | tabelle estratte e hash |")
add("| **5** | Chiamate indirette/virtuali | 96 | 2 × 48 | 3, 4 | vtable e modello oggetto |")
add("| **6** | Confine UI/Win32/COM | 133 | 3 (44/44/45) | 3–5 | harness headless |")
add("| **7** | Funzioni grandi | 11 | 2 (9 + 2) | 3–6 | scomposizione e traccia |")
add("| **8** | Chiusura delle 500 | 0 | — | tutte | 500/500 con prova; equivalenza solo differenziale |")
add()
add("**Totale:** 54 + 18 + 2 + 108 + 78 + 96 + 133 + 11 = **500**.")
add()
add("## Criteri di verifica")
add()
add("### Gate comuni a ogni onda")
add()
add("```text")
add("cargo test --lib")
add("cargo test --manifest-path \"codice_in_rust_completamente_corretto/inv7_0002/corretto/Cargo.toml\"")
add("cargo check --all-targets")
add("git diff --check")
add("```")
add()
add("Oltre ai comandi: nessun `todo!`, nessun `unimplemented!`, nessuna costante senza provenienza, nessuna funzione marcata `equivalenza provata` senza traccia.")
add()
add("### Onda 0 — baseline e audit")
add()
add("- Rieseguire i 7 test di `inv7_corretto_0002` e la suite completa.")
add("- Rivedere le **11** funzioni già `compila` dei lotti `1B-78`…`1B-83`: ognuna deve avere annotazione dell’indirizzo e una prova; se la prova manca, resta `compila` ma viene segnata per la revisione finale.")
add("- Normalizzare alias, thunk e chiamate di coda: le **8** funzioni con `call_tail` e le **10** chiamate di coda entrano nel grafo delle dipendenze. I bersagli esterni al batch vanno dichiarati esterni, non inventati.")
add("- Congelare i layout e le tabelle già disponibili; ogni nuovo dato deve avere un hash o un riferimento al corpus.")
add("- Gate: 54/54 riconciliate, 446 residue classificate, grafo delle dipendenze generato.")
add()
add("### Onda 1 — 18 accessor e predicati semplici")
add()
add("- Test di layout (`size_of`, offset dei campi), accesso in lettura/scrittura, flag con tutti i bit, valori limite e puntatori restituiti.")
add("- Le viste `#[repr(C)]` non devono essere usate come oggetti completi: documentare che gli offset sono quelli originali a 32 bit e che i puntatori interni non sono replicati alla stessa larghezza.")
add("- Gate: 18/18 con test; nessun accesso fuori dai campi dichiarati.")
add()
add("### Onda 2 — 2 helper leaf puri")
add()
add("- Vettori deterministici per tutte le combinazioni di bit/indice; casi 0, 1, massimo e indice fuori intervallo; property test contro un modello Rust semplice.")
add("- Nessuno stato globale, nessuna allocazione non controllata, nessun indice non verificato.")
add("- Gate: 2/2 con test e nessuna differenza sui vettori.")
add()
add("### Onda 3 — 108 chiamate dirette")
add()
add("- Ordinare le funzioni per chiusura delle chiamate: una funzione entra nel lotto solo quando i suoi callee sono già corretti o dichiarati esterni con ABI.")
add("- Test con le dipendenze reali, non con stub che restituiscono valori inventati; per le API esterne usare un adapter dichiarato.")
add("- Ogni lotto da 36: rapporto con callee mancanti, test verdi, nessun simbolo irrisolto.")
add("- Gate: 108/108 e grafo delle chiamate senza buchi non dichiarati.")
add()
add("### Onda 4 — 78 dati globali e vftable")
add()
add("- Estrarre i byte reali da `inv7.ocx`/corpus; registrare offset, lunghezza e SHA-256 della tabella.")
add("- Test su **tutte** le entry, sui limiti e sui valori di default; vietato riempire una tabella con zeri “probabili”.")
add("- Per le vftable verificare ordine e slot; una vtable incompleta blocca la funzione e la sposta all’onda 5.")
add("- Gate: 78/78 con tabella tracciata; nessuna costante non documentata.")
add()
add("### Onda 5 — 96 chiamate indirette e virtuali")
add()
add("- Ricostruire vtable, offset di `this` e ordine degli slot; testare ogni slot usato, non solo il primo.")
add("- Test con un oggetto mock e, dove esiste, con l’oggetto reale; controllo di aliasing e lifetime dei puntatori.")
add("- Audit `unsafe`: ogni blocco deve avere una motivazione e un invariante.")
add("- Gate: 96/96 con vtable completa; nessuna chiamata indiretta non modellata.")
add()
add("### Onda 6 — 133 funzioni UI/Win32/COM")
add()
add("- Separare UI, Win32 e COM; usare handle finti e un adapter headless, senza aprire finestre reali e senza rete.")
add("- Testare messaggi, valori di ritorno, `HRESULT`, distruzione e casi di errore; le API non testabili vanno dichiarate esterne.")
add("- Compilare su Windows e verificare che il percorso headless non dipenda da un desktop interattivo.")
add("- Gate: 133/133 con harness; nessuna chiamata di rete o dipendenza da stato globale non isolato.")
add()
add("### Onda 7 — 11 funzioni grandi")
add()
add("- Scomporre in blocchi da non più di ~200 operazioni, con nomi che descrivono il blocco e test per ogni blocco.")
add("- Per `Save` e `LoadFromBuffer` usare fixture e tracce reali; per le altre usare il corpus come riferimento e una traccia registrata.")
add("- Nessuna dichiarazione di equivalenza senza confronto input/output; il codice può restare `compila` finché la traccia non è completa.")
add("- Gate: 11/11 scomposte, testate e con rapporto; i due file di persistenza hanno una prova dedicata.")
add()
add("### Onda 8 — chiusura")
add()
add("- 500/500 `compila` verificate; 446 nuove funzioni coperte; 54 baseline riconciliate.")
add("- Suite completa, crate isolato, matrice rigenerata e controllo degli stati.")
add("- `equivalenza provata` solo per le funzioni con prova differenziale; le altre restano `compila` e vengono elencate come debito esplicito.")
add()
add("## Ordine operativo")
add()
add("1. Preflight dell’onda 0 (alias, tail call, 54 baseline).")
add("2. Onde 1 e 2, che sbloccano i tipi e gli helper di base.")
add("3. Onda 3 in tre lotti, ordinati per dipendenze.")
add("4. Onda 4 in due lotti, con estrazione delle tabelle.")
add("5. Onda 5 in due lotti, dopo che vtables e oggetti sono stabili.")
add("6. Onda 6 in tre lotti, con l’harness di piattaforma.")
add("7. Onda 7 in due lotti, con le funzioni di persistenza per ultime.")
add("8. Onda 8: matrice, fixture e resoconto finale.")
add()
add("## Dettaglio delle 500 funzioni")
add()
add("La tabella seguente è generata dai dati del batch; il file JSON contiene gli stessi campi in forma macchina. `Byte` è la dimensione della funzione, `Ops` il numero di operazioni P-Code, `Ch.` le chiamate dirette e `Tail` le chiamate di coda.")
add()
for wave in range(8):
    add(f"### Onda {wave} — {PLAN['waves'][wave]['name']} ({len(WAVES[wave])})")
    add()
    add("| Indirizzo | Funzione | Byte | Ops | Ch. | Tail | Motivo |")
    add("|---|---|---:|---:|---:|---:|---|")
    for item in WAVES[wave]:
        add("| `{address}` | `{name}` | {size} | {ops} | {calls} | {tail_calls} | {reason} |".format(**item))
    add()
add("## Rischi e regole di stop")
add()
add("| Rischio | Regola |")
add("|---|---|")
add("| Alias/thunk o funzione sovrapposta | Verificare l’entry e il target prima di correggere; se ambiguo, onda 0. |")
add("| Tabella o vtable assente | Spostare a onda 4/5 e estrarre dal binario; non inventare. |")
add("| Puntatori a 32 bit in Rust a 64 bit | Usare viste e handle espliciti; non fingere che il layout sia identico. |")
add("| Return x87 a 80 bit | Modellare come `f64` solo con perdita dichiarata; prova differenziale con tolleranza. |")
add("| UI/COM non testabile in headless | Dichiarare il limite e non promuovere a equivalenza. |")
add("| Una correzione rompe la suite | Fermare l’onda, correggere la causa, non aggiornare lo stato. |")
add()
add("## File collegati")
add()
add("- `PIANO_500.json` — assegnazione completa, hash e metadati.")
add("- `MAPPATURA.md` — mappa delle funzioni già riscritte.")
add("- `../../src/translated/inv7_corretto_0002.rs` — modulo del primo blocco.")
add("- `../../tools/functions_overrides.json` — stato `compila`; nessuna equivalenza inventata.")
add()
OUT_MD.write_text("\n".join(LINES) + "\n", encoding="utf-8")

print("wrote", OUT_JSON, OUT_JSON.stat().st_size, "bytes")
print("wrote", OUT_MD, OUT_MD.stat().st_size, "bytes")
print("waves", SUMMARY)
