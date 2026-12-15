#!/usr/bin/env python3
"""Rezeptbuch: baut aus den Schichten in quellen/ die fertigen Rezeptdateien in rezepte/.

Ein Rezept = Kamera-Basis + Film + (wahlweise) Jahrzehnt. Jede Schicht ist eine JSON-Datei
mit dem Block "regler" (Teilmenge der Raw-o-mat-Einstellungen). Zahlen aus der Liste ADDITIV
werden zusammengezaehlt, alles andere ueberschreibt die Schicht davor.

Die fertigen Dateien nennen die LUT als "@@FILM_LUT@@<Datei>". Rezeptbuch.ps1 setzt dort
den echten Pfad auf dem Rechner ein.

Fuer fertige Kamera-JPEGs entsteht je Film mit LUT eine zweite Farbtabelle in luts-jpeg/.
Die Film-LUTs erwarten Helligkeiten wie aus dem RAW. Ein Kamera-JPEG hat schon die
Kontrastkurve der Kamera. Die JPEG-Tabelle nimmt diese Kurve zuerst zurueck ("jpegKurve"
in der Kamera-Datei) und wendet dann die unveraenderte Film-LUT an.

Aufruf:  python3 bauen.py            schreibt rezepte/ und CREDITS.md
         python3 bauen.py --pruefen  prueft nur, ob rezepte/ aktuell ist
"""
import json
import math
import sys
from pathlib import Path

HIER = Path(__file__).resolve().parent
QUELLEN = HIER / "quellen"
ZIEL = HIER / "rezepte"
LUT_MARKE = "@@FILM_LUT@@"
FILM_LUTS = HIER.parent / "src-tauri" / "resources" / "film_luts"
JPEG_LUT_ORDNER = "luts-jpeg"
JPEG_LUT_GROESSE = 33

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


def cube_lesen(pfad):
    """Liest eine .cube-Datei. Rueckgabe: Kantenlaenge und Werte (Rot laeuft am schnellsten)."""
    groesse, werte = None, []
    for zeile in pfad.read_text(encoding="utf-8").splitlines():
        zeile = zeile.strip()
        if not zeile or zeile.startswith("#"):
            continue
        if zeile.startswith("LUT_3D_SIZE"):
            groesse = int(zeile.split()[1])
        elif zeile[0].isdigit() or zeile[0] in "-.":
            werte.append(tuple(float(x) for x in zeile.split()))
    if not groesse or len(werte) != groesse ** 3:
        raise SystemExit(f"LUT nicht lesbar: {pfad}")
    return groesse, werte


def cube_abfragen(groesse, werte, r, g, b):
    """Trilineare Abfrage, Eingang 0..1."""
    def stelle(x):
        x = min(max(x, 0.0), 1.0) * (groesse - 1)
        i = min(int(x), groesse - 2)
        return i, x - i
    (ri, rf), (gi, gf), (bi, bf) = stelle(r), stelle(g), stelle(b)
    aus = [0.0, 0.0, 0.0]
    for db, wb in ((0, 1 - bf), (1, bf)):
        for dg, wg in ((0, 1 - gf), (1, gf)):
            for dr, wr in ((0, 1 - rf), (1, rf)):
                gewicht = wb * wg * wr
                if gewicht:
                    punkt = werte[(ri + dr) + groesse * ((gi + dg) + groesse * (bi + db))]
                    for k in range(3):
                        aus[k] += gewicht * punkt[k]
    return aus


def vlog(x):
    """Linear nach V-Log, genau wie linear_to_vlog im Shader von Raw-o-mat."""
    x = max(x, 0.0)
    return 5.6 * x + 0.125 if x <= 0.01 else 0.241514 * math.log10(x + 0.00873) + 0.598206


def vlog_zurueck(v):
    return max((v - 0.125) / 5.6, 0.0) if v <= 0.181 else 10 ** ((v - 0.598206) / 0.241514) - 0.00873


def srgb_linear(v):
    return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4


def linear_srgb(v):
    v = min(max(v, 0.0), 1.0)
    return v * 12.92 if v <= 0.0031308 else 1.055 * v ** (1 / 2.4) - 0.055


def jpeg_entzerren(x, kurve):
    """Kamera-JPEG (linear, 0..1) -> geschaetzte Szenenhelligkeit, wie sie die Film-LUT erwartet.

    Schatten: x^g * (x+s)^(1-g) hebt die von der Kamera abgesenkten Tiefen wieder an.
    Lichter:  (1 + c * x^q) dehnt die von der Kamera gestauchten Lichter.
    """
    if x <= 0:
        return 0.0
    g, s = kurve["gamma"], kurve["uebergang"]
    wert = kurve["faktor"] * x ** g * (x + s) ** (1 - g)
    return wert * (1 + kurve["lichter"] * min(x, 1.5) ** kurve["lichterHaerte"])


def jpeg_lut(kamera, film_id, film):
    """Baut die Farbtabelle fuer Kamera-JPEGs: erst Kamerakurve zuruecknehmen, dann Film-LUT."""
    kurve = kamera["jpegKurve"]
    lut = film["lut"]
    groesse, werte = cube_lesen(FILM_LUTS / lut["datei"])
    n = JPEG_LUT_GROESSE
    neutral = kurve.get("schattenNeutral", 0)
    grenze = kurve.get("schattenBis", 0.05)
    achse = [vlog(jpeg_entzerren(vlog_zurueck(i / (n - 1)), kurve)) for i in range(n)]
    linear = [vlog_zurueck(i / (n - 1)) for i in range(n)]
    z = [
        "# Raw-o-mat Rezeptbuch: Farbtabelle fuer fertige Kamera-JPEGs",
        f"# Kamera: {kamera['name']}   Film: {film['name']} ({film_id})",
        f"# Abgeleitet aus \"{lut['datei']}\" (Profil {lut['profil']}),",
        "# spektrafilm LUT by Andrea Volpato, https://github.com/andreavolpato/spektrafilm,",
        "# licensed under CC BY-SA 4.0. Diese abgeleitete Datei steht ebenfalls unter CC BY-SA 4.0.",
        "# Aenderung durch Raw-o-mat (bauen.py): vor der unveraenderten Film-LUT wird die",
        "# Kontrastkurve des Kamera-JPEGs zurueckgenommen; die tiefsten Schatten werden",
        "# teilweise entfaerbt. Die Original-LUT ist unveraendert geblieben.",
        "# Input:  Panasonic V-Log des linearen JPEG-Werts   Output: sRGB",
        f'TITLE "rezeptbuch_{kamera_kurz(kamera)}_{film_id}_jpeg"',
        "DOMAIN_MIN 0 0 0",
        "DOMAIN_MAX 1 1 1",
        f"LUT_3D_SIZE {n}",
    ]
    for b in range(n):
        for g in range(n):
            for r in range(n):
                aus = cube_abfragen(groesse, werte, achse[r], achse[g], achse[b])
                hell = max(linear[r], linear[g], linear[b])
                if neutral and hell < grenze:
                    t = 1 - hell / grenze
                    anteil = neutral * t * t * (3 - 2 * t)
                    lin = [srgb_linear(v) for v in aus]
                    grau = 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2]
                    aus = [linear_srgb(v + (grau - v) * anteil) for v in lin]
                z.append("%.6f %.6f %.6f" % tuple(aus))
    return "\n".join(z) + "\n"


def kamera_kurz(kamera):
    return kamera["kurz"]


def rezept(kamera, film, jahrzehnt, jpeg_lut_datei=None):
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
    # Eigene Farbtabelle fuer Kamera-JPEGs (liegt in luts-jpeg/), siehe jpeg_lut().
    if jpeg_lut_datei:
        regler["rezeptbuchJpegLut"] = jpeg_lut_datei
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
    kamera["kurz"] = kamera_id
    dateien = {}
    for film_id, film in filme.items():
        jpeg_datei = None
        if film.get("lut") and kamera.get("jpegKurve"):
            jpeg_datei = f"{kamera_id}_{film_id}.cube"
            dateien[f"{JPEG_LUT_ORDNER}/{jpeg_datei}"] = jpeg_lut(kamera, film_id, film)
        for jahr_id, jahrzehnt in [(None, None), *jahrzehnte.items()]:
            name = f"{kamera_id}_{film_id}" + (f"_{jahr_id}" if jahr_id else "")
            text = json.dumps(rezept(kamera, film, jahrzehnt, jpeg_datei), ensure_ascii=True, indent=1) + "\n"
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
        "## Farbtabellen für Kamera-JPEGs",
        "",
        "Die Dateien im Ordner luts-jpeg sind von Raw-o-mat aus den oben genannten LUTs",
        "abgeleitet (spektrafilm by Andrea Volpato, https://github.com/andreavolpato/spektrafilm)",
        "und stehen wie diese unter CC BY-SA 4.0. Änderung: Vor der unveränderten Film-LUT wird",
        "die Kontrastkurve des Kamera-JPEGs zurückgenommen, und die tiefsten Schatten werden",
        "teilweise entfärbt. Die Werte dazu stehen in der Kamera-Datei unter jpegKurve.",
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
        print(f"{sum(n.startswith('rezepte/') for n in dateien)} Rezepte sind aktuell.")
        return
    ZIEL.mkdir(exist_ok=True)
    (HIER / JPEG_LUT_ORDNER).mkdir(exist_ok=True)
    for alt in ZIEL.glob("*.json"):
        alt.unlink()
    for name, text in dateien.items():
        (HIER / name).write_text(text, encoding="utf-8")
    print(f"{sum(n.startswith('rezepte/') for n in dateien)} Rezepte geschrieben.")


if __name__ == "__main__":
    main()
