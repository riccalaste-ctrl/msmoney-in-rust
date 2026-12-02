"""Confronta le catture del guscio con la baseline e scrive le immagini di diff.

Serve a far dire al verde qualcosa in più: che i comandi sono usciti puliti e
che le finestre sono ancora quelle di riferimento. Il confronto perde di
proposito il rumore dei caratteri: un pixel conta come diverso solo se un canale
si scosta oltre `--tolerance`, e il file passa se i pixel diversi restano sotto
`--threshold` per cento.

Uso:
    python tools/diff_shots.py --base=tests/baseline --new=ci-shots --out=ci-diff

Esce con 0 se tutto è entro soglia, 1 se una finestra è cambiata o ha
cambiato misura, 2 se non c'è nulla da confrontare. Il «non posso» è un
errore, non un verde: un confronto saltato e un confronto riuscito devono
distinguersi, altrimenti il verde torna a dire solo che il comando è uscito
pulito. Il riepilogo finisce sempre in `<out>/riepilogo.txt`.
"""

import argparse
import os
import shutil
import sys
from pathlib import Path

from PIL import Image, ImageChops


def maschera_differenze(vecchia: Image.Image, nuova: Image.Image, tolleranza: int) -> Image.Image:
    """Pixel diversi: bianco dove un canale si scosta oltre la tolleranza."""
    scarto = ImageChops.difference(vecchia, nuova)
    massimo = scarto.split()[0]
    for canale in scarto.split()[1:]:
        massimo = ImageChops.lighter(massimo, canale)
    return massimo.point(lambda valore: 255 if valore > tolleranza else 0)


def immagine_diff(vecchia: Image.Image, maschera: Image.Image) -> Image.Image:
    """Base sbiadita con i pixel diversi in rosso: si vede dove e non solo quanto."""
    sbiadita = Image.blend(vecchia, Image.new("RGB", vecchia.size, "white"), 0.75)
    rossa = Image.new("RGB", vecchia.size, (220, 0, 0))
    return Image.composite(rossa, sbiadita, maschera)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--base", required=True, help="cartella della baseline")
    parser.add_argument("--new", required=True, help="cartella delle catture di oggi")
    parser.add_argument("--out", required=True, help="cartella delle immagini di diff")
    parser.add_argument("--threshold", type=float, default=0.5, help="percento massimo di pixel diversi")
    parser.add_argument("--tolerance", type=int, default=24, help="scarto per canale sotto il quale è rumore")
    parser.add_argument("--write-baseline", action="store_true", help="copia le catture nella baseline")
    args = parser.parse_args()

    base = Path(args.base)
    nuova = Path(args.new)
    uscita = Path(args.out)
    uscita.mkdir(parents=True, exist_ok=True)
    
    def annota(righe: list[str]) -> None:
        """Il riepilogo viaggia con l'artefatto: dice cosa è stato confrontato."""
        testo = "\n".join(righe)
        (uscita / "riepilogo.txt").write_text(testo + "\n", encoding="utf-8")
        riepilogo = Path(os.environ.get("GITHUB_STEP_SUMMARY", uscita / "riepilogo.md"))
        if riepilogo.parent.exists():
            riepilogo.write_text("```\n" + testo + "\n```\n", encoding="utf-8")

    immagini = sorted(nuova.glob("*.png")) if nuova.is_dir() else []
    if not immagini:
        messaggio = f"nessuna cattura in {nuova}: niente da confrontare (fallisce di proposito)"
        print(messaggio)
        annota([messaggio])
        return 2

    if args.write_baseline:
        base.mkdir(parents=True, exist_ok=True)
        for percorso in immagini:
            shutil.copy2(percorso, base / percorso.name)
        messaggio = f"baseline scritta in {base}: {len(immagini)} immagini"
        print(messaggio)
        annota([messaggio])
        return 0

    mancanti = sorted(p.name for p in base.glob("*.png")) if base.is_dir() else []
    if not mancanti:
        messaggio = (
            f"baseline assente in {base}: confronto impossibile (fallisce di proposito); "
            "creala con --write-baseline sulle catture di riferimento"
        )
        print(messaggio)
        annota([messaggio])
        return 2

    fallimenti = []
    presenti = {p.name for p in immagini}
    report: list[str] = []
    for nome in mancanti:
        if nome not in presenti:
            riga = f"{nome:26} assente dalle catture di oggi"
            print(riga)
            report.append(riga)
            fallimenti.append(nome)

    for percorso in immagini:
        riferimento = base / percorso.name
        if not riferimento.exists():
            print(f"{percorso.name:26} nuovo, non è nella baseline")
            continue
        vecchia = Image.open(riferimento).convert("RGB")
        nuova_immagine = Image.open(percorso).convert("RGB")
        if vecchia.size != nuova_immagine.size:
            riga = (
                f"{percorso.name:26} misura diversa: "
                f"{nuova_immagine.size} invece di {vecchia.size}"
            )
            print(riga)
            report.append(riga)
            fallimenti.append(percorso.name)
            continue
        maschera = maschera_differenze(vecchia, nuova_immagine, args.tolerance)
        diversi = maschera.histogram()[255]
        totale = nuova_immagine.size[0] * nuova_immagine.size[1]
        quota = 100.0 * diversi / totale
        stato = "ok" if quota <= args.threshold else "OLTRE SOGLIA"
        riga = f"{percorso.name:26} {quota:6.3f}% ({diversi:6} px) {stato}"
        print(riga)
        report.append(riga)
        if quota > args.threshold:
            fallimenti.append(percorso.name)
        if diversi:
            immagine_diff(vecchia, maschera).save(uscita / f"diff_{percorso.name}")

    if fallimenti:
        coda = (
            f"{len(fallimenti)} finestre cambiate: {', '.join(fallimenti)} "
            f"(soglia {args.threshold}%, tolleranza {args.tolerance} per canale)"
        )
        print(f"\n{coda}")
        annota(report + ["", coda])
        return 1
    coda = f"tutte le finestre entro la soglia del {args.threshold}% (tolleranza {args.tolerance})"
    print(f"\n{coda}")
    annota(report + ["", coda])
    return 0


if __name__ == "__main__":
    sys.exit(main())
