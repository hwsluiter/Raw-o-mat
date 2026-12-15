# Stand des Handbuchs

Dieses Handbuch wird mit jeder Änderung an Raw-o-mat nachgeführt. Hier steht, was sich wann geändert hat.

## 15.12.2026, Abgleich mit RapidRAW

- Raw-o-mat beruht jetzt auf dem RapidRAW-Stand vom 15.12.2026 (vorher 30.11.2026). Neu vom Original sind unter anderem ein Verlauf-Menü und die Fotobibliothek mit Alben und Schlagworten.
- **XMP-Dateien**: Die Benennung wie bei darktable (`P1040001.RW2.xmp`) macht das Original jetzt selbst. Die eigene Raw-o-mat-Regel dafür ist entfallen.
- **Ablageart**: steht jetzt als eigener Eintrag in der `.rrdata`-Datei statt als Schlagwort, siehe „Dateien von Raw-o-mat“.
- **Velvia** und die mitgelieferten Bildstile arbeiten wie bisher, sind im Programmcode aber in eigene Dateien ausgelagert, damit künftige Abgleiche leichter werden.

## 07.12.2026, Korrekturen nach der Code-Prüfung

- **Papierkorb leeren** löscht nur noch Dateien, deren Frist nachweislich abgelaufen ist. Dateien, die Raw-o-mat nicht selbst in den Papierkorb gelegt hat, bekommen ihre Frist ab dem ersten Sehen.
- **Umzug**: Zeitablage und Projekte gelten als getrennte Bereiche. Ein Bild, das schon in einem Projekt liegt, wird trotzdem in die Zeitablage kopiert und umgekehrt. „Bild schon im Archiv“ greift nur, wenn die Archivkopie wirklich Byte für Byte gleich ist.
- **Umzug**: Bearbeitungen virtueller Kopien ziehen mit ihrem Bild um. Bild und Begleitdateien landen im selben Papierkorb-Ordner.
- **Import**: Ein von Hand angehaktes Bild wird immer kopiert. Endgültig gelöschte Bilder lassen sich wieder importieren.
- **Bestände initialisieren** bricht ab, wenn ein Scan-Ordner nicht erreichbar ist.
- **Duplikate**: Vor dem Aussortieren wird noch einmal geprüft, ob die Dateien identisch sind.
- Neue Kapitel: Erster Testlauf, Tasten, Dateien von Raw-o-mat, Fragen und Fehler.

## 07.12.2026, erste Fassung

Import, Bewerten, Ablagearten, Umzug, Papierkorb, Bestand und Duplikate, Einstellungen, Profile.
