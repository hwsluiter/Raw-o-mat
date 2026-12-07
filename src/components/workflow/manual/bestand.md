# Bestand und Duplikate

**Bestände initialisieren** (Einstellungen → Workflow → Bestand und Duplikate) liest den Altbestand ins Importbuch ein. Danach gelten diese Bilder als importiert, und der Umzug erkennt „Bild schon im Archiv“.

- Welche Ordner gescannt werden, stellst du ein. Der Papierkorb wird nie gescannt.
- Der Scan läuft in Paketen zu 500 Dateien und speichert nach jedem Paket ins Importbuch. Bricht er ab (Abbrechen-Knopf, Absturz, Platte ab), setzt ein neuer Start beim letzten Paket wieder an.
- Spätere Läufe prüfen nur neue oder geänderte Dateien.
- Ist ein Scan-Ordner nicht erreichbar (Laufwerk nicht angeschlossen), bricht der Scan mit „Ordner nicht erreichbar“ ab. So gelten die Bilder dort nicht fälschlich als verschwunden.

## Duplikate finden

**Duplikate suchen** zeigt drei Stufen:

| Stufe | Merkmal | Umgang |
|---|---|---|
| Sicher gleich | identische Prüfsumme, Byte für Byte gleich | Behalten-Regel greift |
| Verdacht | gleiche Aufnahmezeit, Kamera und Originalname, anderer Inhalt | nebeneinander zeigen, du entscheidest |
| Kein Duplikat | Exporte in `… Final` | bleibt unberührt |

- **Bereiche getrennt**: Zeitablage und jedes Projekt werden je für sich geprüft. Dasselbe Bild darf in der Zeitablage und in mehreren Projekten liegen.
- **Behalten-Regel**: Die Kopie im wichtigsten Ordner bleibt (Rangfolge einstellbar, Voreinstellung Final, Hauptordner, Backlog, Eingang). Die bleibende Kopie übernimmt die höchste Bewertung, die anderen gehen in den Papierkorb.
- **Je Lauf wählbar**: Die Liste wird immer erst angezeigt. Du kannst einzelne Gruppen abwählen und bei jeder Gruppe die bleibende Kopie ändern. Erst „Regeln anwenden“ verschiebt etwas. Verdachtsfälle haben keine Vorauswahl.
- **Letzte Prüfung**: Bei „Sicher gleich“ vergleicht Raw-o-mat unmittelbar vor dem Aussortieren noch einmal Byte für Byte. Stimmt eine Datei nicht mehr überein, bleibt sie liegen und wird gemeldet.
