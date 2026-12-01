# `currency__conto_eur_itl` — misura dall'originale

Prima di questa misura il cambio `1936.27` era un **input asserito** della prova: il nostro
engine convertiva a quel valore, ma nessuno aveva verificato che fosse il valore
dell'archivio. Ora è letto dall'originale, con l'archivio aperto dal motore vero.

## Comando

```
tools/money_oracle.exe ../Money2000_Portable/msofd.dll 1 openmny \
    0 "{9F3B4F91-C71E-11D0-BA6A-00C04FD700C0}" \
    fixtures/valuta_estera.mny \
    ../Money2000_Portable/mscofd.dll ../Money2000_Portable/ofdutil.dll
```

## Uscita

```
apertura hr=00000000 IOfdFile=012c9dec
COfdFile=29e28aa0 vtable=012c9dec
InitFromOFD eseguita
dnmid=0000002b
valido=1
dnmidBase=00000018
cambio EUR->base=0.0005164568991  base->EUR=1936.27  EUR->EUR=1
```

## Lettura della misura

- `dnmid=0x2b` è l'euro (`DnmidEuro`), `dnmidBase=0x18` è la valuta di base dell'archivio
  italiano, la lira. Entrambi accettati da `FIsValidDnmid` (= 1).
- `DExchangeCrncRate(lira, euro)` = **1936.27** — il cambio memorizzato nell'archivio.
- `DExchangeCrncRate(euro, lira)` = **0.0005164568991** = 1 / 1936.27 (verificato:
  `1 / 0.0005164568991 = 1936.2699999…`).
- `DExchangeCrncRate(euro, euro)` = 1 (identità, come deve essere).

Nessuno dei tre valori è un default: con `s_di` non inizializzato la stessa funzione
rispondeva `1` su ogni coppia. Il `1936.27` è quindi il cambio reale del file.

## Confronto con il nostro engine

`src/engine/currency.rs::convert_with_rates(Money(-100_000), 1.0, 1936.27)`:

- `from = scale_decimal(1.0, 9) = 1_000_000_000`
- `to = scale_decimal(1936.27, 9) = 1_936_270_000_000`
- `-100_000 * 1_936_270_000_000 / 1_000_000_000 = -193_627_000` centesimi
- → **−1.936.270,00 ITL**, che è il numero scritto nella nota della voce.

Il ritorno indietro con lo stesso cambio dà `-1.936.270 × 1 / 1936.27 = -1.000,00 EUR`
(`-100_000` centesimi), quindi la conversione non perde unità — anche questo combacia con
la prova già registrata.

## Esito

La voce resta `provata+collegata`, ma non è più circolare: l'unico dato che veniva
assunto (il cambio) ora è **misurato** dall'originale, e l'uscita del nostro engine
coincide con quella dell'originale.

## Anche il saldo è misurato, non assunto

Con la stessa apertura si scorrono i conti dell'archivio (firma `conti`,
separata da `openmny` che resta il solo percorso di misura del cambio):

```
tools/money_oracle.exe ../Money2000_Portable/msofd.dll 1 conti     0 "{9F3B4F91-C71E-11D0-BA6A-00C04FD700C0}" fixtures/valuta_estera.mny     ../Money2000_Portable/mscofd.dll ../Money2000_Portable/ofdutil.dll
```

```
conto  0..9: hcrnc=24 ...            (lira)
conto 10:   hcrnc=43 cy=-10000000    (-1000.0000)
```

`hcrnc=43` è `0x2b`, lo stesso `_Dnmid` dell'euro letto con `DnmidEuro`; il saldo
`cy=-10000000` è in diecimillesimi, quindi **−1.000,00 EUR**. È il conto della fixture,
letto dal motore, non ricopiato dalla nota.

Quindi ora sono misurati **tutti e tre** i dati della prova: il saldo (−1.000,00 EUR), il
cambio (1936.27) e il risultato (−1.936.270 ITL).

### Convenzioni, lette nel decompilato (non provate a tentativi)

- `PoolAcctOpen`, `ListAcctCreate`, `AcctCurGet`, `CyCurGet` restituiscono per valore:
  il chiamante passa un buffer nascosto come **primo argomento di stack** (`in_stack_00000004`
  nei decompilati, cioè `[esp+4]`), quindi va spinto per ultimo, dopo gli eventuali altri
  argomenti; `this` resta in `ECX`.
- `COfdCurrency` è `{0, CY.Lo, CY.Hi, hcrnc}` — 16 byte, come scrive il costruttore
  `0x29e06071`: `*(u32)this = 0`, `this+4 = Lo`, `this+8 = Hi`, `this+0xc = hcrnc`.
  Il valore è `(Hi << 32) | Lo`.
- Per scorrere i conti: `COfdList::MoveFirst` (`0x29e04062`) e `MoveNext` (`0x29e040c2`);
  oltre l'ultimo conto `ObjCurGet` solleva un'eccezione C++ (`0xE06D7363`), quindi la
  scansione si chiude con un `__try` per iterazione.

## Il saldo, originale e nostro, uno accanto all'altro

Originale, firma `conti` sull'archivio:

```
conto 10: hcrnc=43 saldo=-10000000 (-1000.0000)
```

Nostro engine, `Db::balance` dopo `mny::import_mny` della stessa fixture:

```
fixture estero: conto Corrente EUR, saldo Money(-100000), patrimonio Money(-193627000)
```

Confronto:

| lato | valore | unità |
|---|---|---|
| originale | `-10.000.000` | diecimillesimi → −1.000,00 EUR → **−100.000 centesimi** |
| nostro engine | `Money(-100000)` | **−100.000 centesimi** |

`-10.000.000 / 10.000 = -1.000,00 EUR`, e `-1.000,00 EUR = -100.000` centesimi: i due lati
danno lo stesso numero, senza conversioni di comodo. Coerente anche il patrimonio:
`Money(-193627000)` = −1.936.270,00 ITL, cioè il saldo convertito al cambio `1936.27`
misurato sopra.

Quindi la voce non si chiude solo sul cambio: il **saldo** che alimenta la conversione è
letto dall'archivio dall'originale e coincide con quello che il nostro engine ricava
importando lo stesso file. `hcrnc=43` (`0x2b`) è l'euro, e il nostro import chiama quel
conto «Corrente» in EUR: stessa posizione, stesso importo.
