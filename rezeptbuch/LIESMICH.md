# Rezeptbuch

Film-Looks für einen ganzen Ordner, vorerst für die Pentax K20D. Die Anleitung steht im
Handbuch von Raw-o-mat, Kapitel „Rezeptbuch“
(`src/components/workflow/manual/rezeptbuch.md`).

Am einfachsten: Doppelklick auf `Rezeptbuch starten.cmd`. Es öffnet sich ein kleines
Fenster, in dem du Ordner, Film und Jahrzehnt auswählst.

Oder in der PowerShell:

    .\Rezeptbuch.ps1 -Liste
    .\Rezeptbuch.ps1 -Ordner "D:\DCIM" -Film negativ-warm
    .\Rezeptbuch.ps1 -Ordner "D:\DCIM" -Film negativ-warm -Jahrzehnt 1970er-verblasst

## Dateien

| Pfad | Inhalt |
| --- | --- |
| `Rezeptbuch starten.cmd`, `Rezeptbuch-Start.ps1` | Fenster zur Auswahl von Ordner, Film und Jahrzehnt, startet den Stapellauf |
| `Rezeptbuch.ps1` | Stapellauf: Ordner einlesen, Rezept anwenden, Ergebnis nach `GRADED` |
| `rezepte/` | fertige Rezeptdateien, erzeugt von `bauen.py` |
| `luts-jpeg/` | Farbtabellen für fertige Kamera-JPEGs, erzeugt von `bauen.py` aus den Film-LUTs von RapidRAW und der `jpegKurve` der Kamera-Datei |
| `quellen/kameras/` | Kamera-Basis, eine Datei je Kamera |
| `quellen/filme/` | Film-Schicht |
| `quellen/jahrzehnte/` | Jahrzehnt-Schicht |
| `bauen.py` | mischt die Schichten zu `rezepte/`, baut `luts-jpeg/` und schreibt `CREDITS.md` |
| `CREDITS.md` | Herkunft und Lizenzen |

## Ein Rezept ändern oder hinzufügen

1. Datei in `quellen/` ändern oder eine neue anlegen. Der Block `regler` enthält die
   Einstellungen von Raw-o-mat mit ihren internen Namen.
2. `python3 bauen.py` ausführen.
3. Das Kapitel im Handbuch anpassen.

Rezept- und Produktnamen enthalten keine Markennamen. Die Herkunft einer LUT wird in
`CREDITS.md` sachlich genannt.
