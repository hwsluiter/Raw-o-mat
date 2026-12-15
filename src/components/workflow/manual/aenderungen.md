# Stand des Handbuchs

Dieses Handbuch wird mit jeder Änderung an Raw-o-mat nachgeführt. Hier steht, was sich wann geändert hat.

## 15.12.2026, Bearbeitung zieht zur Archivkopie, Doppel-Import-Schutz nachgeprüft

- **Umzug**: Ist ein Bild im Eingang bearbeitet und liegt schon im Archiv, wandert die Bearbeitung zur Archivkopie. Bisher ging sie mit der Eingangsdatei in den Papierkorb. Sind beide bearbeitet, fragt Raw-o-mat nach dem Umzug, welche Bearbeitung gelten soll. Siehe [Umzug](#umzug).
- **Umzug**: Steigt eine Archivkopie auf, ziehen jetzt auch die Bearbeitungen ihrer virtuellen Kopien mit.

- **Import**: Ein Bild, dessen Inhalt das Importbuch schon kennt, wird gar nicht erst kopiert. Bisher wurde es kopiert und gleich wieder entfernt. Das spart Zeit, vor allem bei Karten mit vielen alten Bildern.
- Der Schutz ist jetzt mit festen Testläufen abgesichert: zweiter Import derselben Karte, umbenannte Datei mit bekanntem Inhalt, zwei gleiche Dateien auf einer Karte, Bild schon ins Archiv umgezogen, Bild im Papierkorb, abgebrochener Import.

## 10.12.2026, Objektivdatenbank

- **Alle Objektive durchsuchen**: Textsuche über die ganze Objektivdatenbank in den Einstellungen unter „Meine Objektive“, Treffer lassen sich mit einem Klick übernehmen.
- **Objektivdatenbank aktualisieren**: holt den aktuellen Stand von Lensfun und zeigt die neuen Objektive und Kameras. Ohne Neustart.
- Neues Kapitel: [Objektivkorrektur](#objektivkorrektur).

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
