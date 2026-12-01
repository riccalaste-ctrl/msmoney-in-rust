# Font dei dialoghi — misura

Generato da `tools/dialog_reports.py`; i valori LOGFONT provengono da `tools/inspect_dialog_font.py` eseguito sull'originale con `WM_GETFONT` + `GetObjectW`.

| Controllo originale | Faccia | Height | Weight | Charset | Quality |
|---|---|---:|---:|---:|---:|
| `ClassMoneyRadiobutton` 1208/1209 | Tahoma | -11 | 400 | 0 | 0 |
| `ClassMoneyHtmlLite` 1230 (disclaimer) | Tahoma | -11 | 400 | 0 | 0 |
| `ClassMoneyStatic` titolo 1204 | Tahoma | -15 | 700 | 1 | 0 |

Il corpo usa Tahoma 9 GDI; la radio usa GDI+ ClearTypeGridFit, contrasto 2, con Tahoma 11,1 px (riga 1), 10,9 px (radio corto) e 10,75 px (riga 2), perché queste sono le advances e la tavolozza di frangia misurate sull'inchiostro originale. Il titolo usa Tahoma 15/700.

## Esito misurato della run

| Firma | L3 | Pixel diversi |
|---|---:|---:|
| `mnyagent:130` | esatto | 0 |
| `mnyob99:12000` | differente | 16327 |
| `mnyob99:12042` | differente | 6088 |
| `mnyob99:12072` | differente | 11817 |
| `mnyob99:12233` | differente | 6826 |
| `mnyob99:12289` | differente | 14115 |
| `mnyob99:12324` | differente | 4087 |
| `mnyob99:12345` | differente | 7414 |
| `mnyob99:12346` | differente | 7325 |
| `mnyob99:12347` | differente | 5273 |
| `mnyob99:12348` | differente | 4008 |
| `mnyob99:12454` | differente | 29704 |
| `mnyob99:130` | differente | 4258 |
| `mnyob99:16168` | differente | 4490 |

Nella run corrente **1/14** firme sono a 0 px con L1/L2 esatti; le righe sopra sono il conteggio misurato dei pixel diversi, non una stima.
