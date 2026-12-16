#!/usr/bin/env python3
"""Rezeptbuch: baut aus den Schichten in quellen/ die fertigen Rezeptdateien in rezepte/.

Ein Rezept = Kamera-Basis + Film + (wahlweise) Jahrzehnt. Jede Schicht ist eine JSON-Datei
mit dem Block "regler" (Teilmenge der Raw-o-mat-Einstellungen). Zahlen aus der Liste ADDITIV
werden zusammengezaehlt, alles andere ueberschreibt die Schicht davor.

Die fertigen Dateien nennen die LUT als "@@FILM_LUT@@<Datei>". Rezeptbuch.ps1 setzt dort
den echten Pfad auf dem Rechner ein.

Aufruf:  python3 bauen.py            schreibt rezepte/ und CREDITS.md
         python3 bauen.py --pruefen  prueft nur, ob rezepte/ aktuell ist
"""
import json
import sys
from pathlib import Path

HIER = Path(__file__).resolve().parent
QUELLEN = HIER / "quellen"
ZIEL = HIER / "rezepte"
LUT_MARKE = "@@FILM_LUT@@"

ADDITIV = {
    "exposure": 5, "brightness": 100, "contrast": 100, "highlights": 100, "shadows": 100,
    "whites": 100, "blacks": 100, "saturation": 100, "vibrance": 100, "temperature": 100,
    "tint": 100, "clarity": 100, "sharpness": 100, "grainAmount": 100,
    "vignetteAmount": 100, "glowAmount": 100, "halationAmount": 100,
}


def lesen(pfad):
    return json.loads(pfad.read_text(encoding="utf-8"))


def mischen(unten, oben):
    aus = dict(unten)
    for schluessel, wert in oben.items():
        alt = aus.get(schluessel)
        if schluessel in ADDITIV and isinstance(alt, (int, float)) and not isinstance(alt, bool):
            grenze = ADDITIV[schluessel]
            aus[schluessel] = max(-grenze, min(grenze, alt + wert))
        elif isinstance(wert, dict) and isinstance(alt, dict):
            aus[schluessel] = mischen(alt, wert)
        else:
            aus[schluessel] = wert
    return aus


def rezept(kamera, film, jahrzehnt):
    regler = mischen(kamera["regler"], film["regler"])
    lut = film.get("lut")
    if lut:
        name = lut["datei"].rsplit(".", 1)[0]
        regler = mischen(regler, {
            "lutPath": LUT_MARKE + lut["datei"],
            "lutName": name,
            "lutSize": 25,
            "lutIntensity": lut.get("staerke", 100),
            "lutIsSceneReferred": True,
        })
    if jahrzehnt:
        regler = mischen(regler, jahrzehnt["regler"])
    # immer vorhanden, damit Rezeptbuch.ps1 mit -Belichtung dort einen Wert aufschlagen kann
    regler = {"exposure": round(regler.get("exposure", 0), 2), **regler}
    # Belichtung fuer fertige Kamera-JPEGs: ohne den RAW-Aufschlag der Kamera-Basis.
    # Die App kennt diesen Eintrag nicht und uebergeht ihn; Rezeptbuch.ps1 liest ihn.
    jpeg = film.get("belichtungJpeg", film["regler"].get("exposure", 0))
    if jahrzehnt:
        jpeg += jahrzehnt["regler"].get("exposure", 0)
    regler["rezeptbuchJpegBelichtung"] = round(jpeg, 2)
    if "curves" in regler:
        # die Oberflaeche zeigt die Punktkurve aus "pointCurves", gerechnet wird mit "curves"
        regler["pointCurves"] = regler["curves"]
        regler["curveMode"] = "point"
    return regler


def alles():
    kamera_id = "k20d"
    kamera = lesen(QUELLEN / "kameras" / f"{kamera_id}.json")
    filme = {p.stem: lesen(p) for p in sorted((QUELLEN / "filme").glob("*.json"))}
    jahrzehnte = {p.stem: lesen(p) for p in sorted((QUELLEN / "jahrzehnte").glob("*.json"))}
    dateien = {}
    for film_id, film in filme.items():
        for jahr_id, jahrzehnt in [(None, None), *jahrzehnte.items()]:
            name = f"{kamera_id}_{film_id}" + (f"_{jahr_id}" if jahr_id else "")
            text = json.dumps(rezept(kamera, film, jahrzehnt), ensure_ascii=True, indent=1) + "\n"
            dateien[f"rezepte/{name}.json"] = text
    dateien["CREDITS.md"] = credits(kamera, filme, jahrzehnte)
    # Eine Datei mit allem: wird fest in Raw-o-mat eingebaut (Bereich "Rezeptbuch" in der App).
    def eintraege(schicht):
        return [{"id": i, "name": d["name"], "description": d["beschreibung"]} for i, d in schicht.items()]
    paket = {
        "camera": kamera_id,
        "cameraName": kamera["name"],
        "films": eintraege(filme),
        "decades": eintraege(jahrzehnte),
        "recipes": {n[len("rezepte/"):-len(".json")]: json.loads(t) for n, t in dateien.items() if n.startswith("rezepte/")},
    }
    dateien["rezeptbuch.json"] = json.dumps(paket, ensure_ascii=True, indent=1) + "\n"
    return dateien


def credits(kamera, filme, jahrzehnte):
    z = [
        "# Rezeptbuch: Herkunft und Lizenzen",
        "",
        "Diese Datei wird von bauen.py erzeugt. Bitte nicht von Hand ändern.",
        "",
        "Das Rezeptbuch gehört zu Raw-o-mat, einer inoffiziellen Abwandlung von",
        "[RapidRAW](https://github.com/CyberTimon/RapidRAW) von Timon Käch (AGPL-3.0).",
        "",
        f"Kamera-Basis: {kamera['name']}. {kamera['beschreibung']}",
        "",
        "## Filme",
        "",
        "| Rezept | LUT-Datei | Herkunft | Lizenz |",
        "| --- | --- | --- | --- |",
    ]
    for film in filme.values():
        lut = film.get("lut")
        if lut:
            z.append(
                f"| {film['name']} | {lut['datei']} (unverändert, aus RapidRAW) | "
                f"spektrafilm by Andrea Volpato, {lut['quelle']}, Profil {lut['profil']} | {lut['lizenz']} |"
            )
        else:
            z.append(f"| {film['name']} | keine | {film['quelle']} | {film['lizenz']} |")
    z += [
        "",
        "Die LUT-Dateien selbst liegen nicht in diesem Ordner. Das Rezeptbuch benutzt die",
        "Dateien, die RapidRAW im Ordner resources/film_luts mitliefert, zusammen mit der",
        "dortigen Lizenzdatei SPEKTRAFILM_LICENSE.txt.",
        "",
        "## Jahrzehnt-Looks",
        "",
        "| Look | Herkunft | Lizenz |",
        "| --- | --- | --- |",
    ]
    for jahrzehnt in jahrzehnte.values():
        z.append(f"| {jahrzehnt['name']} | {jahrzehnt['quelle']} | {jahrzehnt['lizenz']} |")
    z += [
        "",
        "Die Jahrzehnt-Looks sind freie Nachempfindungen einer Anmutung. Sie beruhen auf",
        "keinem bestimmten Foto und keiner Messung.",
        "",
    ]
    return "\n".join(z)


def main():
    dateien = alles()
    if "--pruefen" in sys.argv:
        alt = [n for n, t in dateien.items() if not (HIER / n).exists() or (HIER / n).read_text(encoding="utf-8") != t]
        fremd = [p.name for p in ZIEL.glob("*.json") if f"rezepte/{p.name}" not in dateien]
        if alt or fremd:
            print("Nicht aktuell:", ", ".join(alt + fremd))
            sys.exit(1)
        print(f"{len(dateien) - 2} Rezepte sind aktuell.")
        return
    ZIEL.mkdir(exist_ok=True)
    for alt in ZIEL.glob("*.json"):
        alt.unlink()
    for name, text in dateien.items():
        (HIER / name).write_text(text, encoding="utf-8")
    print(f"{len(dateien) - 2} Rezepte geschrieben.")


if __name__ == "__main__":
    main()
