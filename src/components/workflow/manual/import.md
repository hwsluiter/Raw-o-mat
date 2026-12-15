# Import

Der Import übernimmt den FastStone-Dialog „Fotos und Videos importieren“ und läuft in zwei Klicks.

1. Culling-Menü → **Von Karte importieren …**
2. Quelle prüfen (zum Beispiel `D:\DCIM`), dann **Liste anzeigen**. Raw-o-mat liest alle RAW- und JPG-Dateien und zeigt je Datei alten und neuen Namen sowie den Status.
3. Häkchen setzen oder entfernen, dann **Importieren**.

## Neuer Dateiname

Schablone (in den Einstellungen änderbar): `{YYYY}-{MM}-{DD}_{hh}-{mm}-{ss}_{camera}_{original_filename}`. Beispiel: `2026-12-07_14-03-59_S5D_P1040001.RW2`. Die Endung bleibt unverändert. Datum und Uhrzeit stammen aus den EXIF-Daten, fehlen sie, aus dem Dateidatum.

## Kamera-Kürzel

Raw-o-mat liest den Kameranamen aus den EXIF-Daten. Kennt es den Namen noch nicht, ist das Feld gelb umrandet: Kürzel eintragen (oder aus der Liste wählen). Die Zuordnung wird gemerkt und gilt ab dann automatisch. Kürzel und EXIF-Namen kannst du unter Einstellungen → Workflow → Import ändern.

## Status in der Liste

- **neu**: wird importiert.
- **schon importiert am …**: steht im Importbuch, ist abgewählt.
- **im Papierkorb (Import am …)**: wurde schon importiert und später aussortiert oder endgültig gelöscht. Standardmäßig abgewählt (abschaltbar über „Papierkorb-Bilder nicht erneut importieren“).

Willst du ein bekanntes Bild doch noch einmal holen, setzt du das Häkchen von Hand. Ein angehaktes Bild wird immer kopiert.

## Importbuch

Raw-o-mat führt dauerhaft eine Liste aller importierten Dateien mit Prüfsumme, Aufnahmezeit, Kamera, Seriennummer und Originalname. Der Abgleich läuft gegen diese Liste, nicht gegen den Zielordner. So gilt ein Bild auch dann als importiert, wenn es längst im Archiv liegt. Jedes Profil hat sein eigenes Importbuch.

Zusätzlich vergleicht Raw-o-mat den Inhalt: Liegt ein als neu angezeigtes Bild mit gleicher Prüfsumme schon im Eingang, im Archiv oder (bei eingeschalteter Einstellung) im Papierkorb, wird es weder kopiert noch abgelegt. Das gilt auch, wenn die Datei auf der Karte inzwischen anders heißt oder zweimal auf der Karte liegt. Der Prüfbericht nennt die Anzahl.

## Prüfbericht

Nach dem Kopieren vergleicht Raw-o-mat jede Kopie Byte für Byte mit der Datei auf der Karte. Ergebnis: „143 von 143 Dateien fehlerfrei“ oder eine rote Liste, die du mit **Fehlerhafte neu kopieren** wiederholst. Danach formatierst du die Karte wie bisher in der Kamera.

## Filter und Datumsbereich

In den Einstellungen vorhanden, standardmäßig aus. Der Filter versteht `*` und `?`, ohne Platzhalter sucht er den Text im Dateinamen.
