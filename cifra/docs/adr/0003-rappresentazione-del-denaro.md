# 0003 — Importi in unità minori intere; prezzi e quantità in Decimal
**Stato:** accettato
**Decisione:** `Money{amount_minor:i64, currency}`; `Decimal` (rust_decimal) per prezzi, quantità, tassi; salvataggio: INTEGER per importi, TEXT decimale canonico per il resto. Arrotondamento solo finale e con policy esplicita. Mai float per valori contabili.
**Alternative scartate:** tutto Decimal in TEXT (somme SQL lente); f64 (errori di arrotondamento).
**Conseguenze:** conversioni esplicite tra valute; scala per valuta (es. 2 decimali EUR); quantità cripto fino a 18 decimali fuori da `Money`.
