# Rezeptbuch: Herkunft und Lizenzen

Diese Datei wird von bauen.py erzeugt. Bitte nicht von Hand ändern.

Das Rezeptbuch gehört zu Raw-o-mat, einer inoffiziellen Abwandlung von
[RapidRAW](https://github.com/CyberTimon/RapidRAW) von Timon Käch (AGPL-3.0).

Kamera-Basis: Pentax K20D. Kamera-Basis für RAW (DNG/PEF): Grundbelichtung der Kamera, AgX und +0,5 Blenden. Abgestimmt am 08.12.2026 auf die mittlere Helligkeit von sechs Kamera-JPGs.

## Filme

| Rezept | LUT-Datei | Herkunft | Lizenz |
| --- | --- | --- | --- |
| Dia kräftig | keine | eigene Reglerwerte, keine LUT | AGPL-3.0, wie Raw-o-mat |
| Negativ pastell | F-Pro 400H.cube (unverändert, aus RapidRAW) | spektrafilm by Andrea Volpato, https://github.com/andreavolpato/spektrafilm, Profil fujifilm_pro_400h / fujifilm_crystal_archive_typeii | CC BY-SA 4.0 |
| Negativ warm | K-Gold 200.cube (unverändert, aus RapidRAW) | spektrafilm by Andrea Volpato, https://github.com/andreavolpato/spektrafilm, Profil kodak_gold_200 / kodak_supra_endura | CC BY-SA 4.0 |
| Porträt weich | K-Portra 400.cube (unverändert, aus RapidRAW) | spektrafilm by Andrea Volpato, https://github.com/andreavolpato/spektrafilm, Profil kodak_portra_400 / kodak_portra_endura | CC BY-SA 4.0 |
| Schwarzweiß körnig | keine | eigene Reglerwerte, keine LUT | AGPL-3.0, wie Raw-o-mat |

Die LUT-Dateien selbst liegen nicht in diesem Ordner. Das Rezeptbuch benutzt die
Dateien, die RapidRAW im Ordner resources/film_luts mitliefert, zusammen mit der
dortigen Lizenzdatei SPEKTRAFILM_LICENSE.txt.

## Farbtabellen für Kamera-JPEGs

Die Dateien im Ordner luts-jpeg sind von Raw-o-mat aus den oben genannten LUTs
abgeleitet (spektrafilm by Andrea Volpato, https://github.com/andreavolpato/spektrafilm)
und stehen wie diese unter CC BY-SA 4.0. Änderung: Vor der unveränderten Film-LUT wird
die Kontrastkurve des Kamera-JPEGs zurückgenommen, und die tiefsten Schatten werden
teilweise entfärbt. Die Werte dazu stehen in der Kamera-Datei unter jpegKurve.

## Jahrzehnt-Looks

| Look | Herkunft | Lizenz |
| --- | --- | --- |
| 1930er Silber | eigene Reglerwerte, keine LUT | AGPL-3.0, wie Raw-o-mat |
| 1950er Abzug | eigene Reglerwerte, keine LUT | AGPL-3.0, wie Raw-o-mat |
| 1960er Dia | eigene Reglerwerte, keine LUT | AGPL-3.0, wie Raw-o-mat |
| 1970er verblasst | eigene Reglerwerte, keine LUT | AGPL-3.0, wie Raw-o-mat |
| 1980er Abzug | eigene Reglerwerte, keine LUT | AGPL-3.0, wie Raw-o-mat |
| 1990er Kompaktkamera | eigene Reglerwerte, keine LUT | AGPL-3.0, wie Raw-o-mat |

Die Jahrzehnt-Looks sind freie Nachempfindungen einer Anmutung. Sie beruhen auf
keinem bestimmten Foto und keiner Messung.
