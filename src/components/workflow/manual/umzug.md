# Umzug

Der Umzug kopiert bewertete Gruppen aus dem geöffneten Ordner an ihr Ziel und legt danach die Originale in den Papierkorb. Quelle ist meist der Eingang, es kann aber jeder Archivordner sein, zum Beispiel ein Backlog nach dem Nachbewerten. Sind mehrere Bilder markiert, nimmt er nur diese, sonst den ganzen Ordner.

## Ablauf

1. **Plan**: Zählung je Zielordner in Paaren (1 Paar = RAW + JPG + XMPs), dann Bestätigung.
2. **Kopieren** mit Zähler. Jede Kopie wird Byte für Byte geprüft. Nur fehlerfreie Paare zählen als fertig.
3. **Ergebnis**: kopiert, Kollisionen, Final-Ersetzungen, Kopierfehler. Bei Kopierfehlern bleiben die Originale der Gruppe im Eingang.
4. **Papierkorb**: kopierte Originale, Abgelehntes, aussortierte JPGs oder RAWs, Final-Verlierer und Kollisionsreste kommen nach `<Papierkorb>\<Jahr>\<JJJJ-MM>`.
5. **Schlussmeldung**: Unbewertete und 0-Sterne-Bilder bleiben im Eingang, fremde Dateien werden genannt.

## Regeltabelle (Voreinstellung)

| Bewertung | RAW | JPG |
|---|---|---|
| 5 | `<Ziel> Final RAW` | `<Ziel> Final` |
| 4 | Hauptordner | Hauptordner |
| 3 | Hauptordner | Papierkorb |
| 2 | Papierkorb | Hauptordner |
| 1 | `<Ziel> Backlog` | `<Ziel> Backlog` |
| Abgelehnt | Papierkorb | Papierkorb |
| 0 / unbewertet | bleibt im Eingang | bleibt im Eingang |

`<Ziel>` ist der Ordner der Ablageart. Die Unterordner liegen im Zielordner, zum Beispiel `M:\2026\2026-12\2026-12 Backlog`.

- **Partner fehlt**: Bei 3 Sternen ohne RAW kommt das JPG in den Hauptordner, bei 2 Sternen ohne JPG das RAW.
- Bei 2 Sternen gilt „RAW immer behalten“ bewusst nicht.
- Die Tabelle änderst du unter Einstellungen → Workflow → Regeln.

## Kollisionen

| Ort | gleicher Inhalt | anderer Inhalt |
|---|---|---|
| Hauptordner, Backlog | überspringen, Eingangskopie in den Papierkorb | neue Datei mit Zusatz `_2` behalten, melden |
| Final, Final RAW | überspringen | neuere Datei gewinnt, ältere samt XMP in den Papierkorb |

## Bild schon im Archiv

Kennt das Importbuch dasselbe Bild schon an einer anderen Stelle im selben Bereich des Archivs, gilt: Ist die Eingangskopie höher bewertet, steigt die Archivkopie in den neuen Zielordner auf (samt Begleitdateien, mit der höheren Bewertung). Ist sie niedriger oder gleich bewertet, bleibt das Archiv, wie es ist, die Eingangskopie geht in den Papierkorb. Es gibt keinen Abstieg. Damit das greift, müssen die Bestände initialisiert sein (siehe Bestand und Duplikate).

Die Zeitablage und jedes Projekt sind dabei getrennte Bereiche, wie bei der Duplikatsuche. Liegt ein Bild schon in einem Projekt und du ziehst es mit Ablageart Standard um, wird es zusätzlich in die Zeitablage kopiert, und umgekehrt. Raw-o-mat verlässt sich auch nicht allein auf das Importbuch: Die Archivkopie zählt nur, wenn sie Byte für Byte mit der Eingangskopie übereinstimmt.

## Bearbeitetes Bild schon im Archiv

Hast du die Eingangskopie in Raw-o-mat bearbeitet und das Bild liegt schon im Archiv, geht die Bearbeitung nicht verloren: Sie wandert zur Archivkopie, samt den Bearbeitungen virtueller Kopien. Die doppelte Eingangsdatei kommt wie immer in den Papierkorb. Die Archivkopie behält die höhere der beiden Bewertungen. Das Ergebnis führt diese Bilder unter „Bearbeitung zur Archivkopie übernommen“ auf.

Ist die Archivkopie selbst schon bearbeitet, entscheidet Raw-o-mat nicht allein. Das Bild bleibt im Eingang, und das Ergebnis zeigt es unter „In Eingang und Archiv bearbeitet“ mit zwei Knöpfen:

- **Bearbeitung aus dem Eingang übernehmen**: Die bisherige Bearbeitung der Archivkopie kommt in den Papierkorb, die aus dem Eingang gilt.
- **Bearbeitung im Archiv behalten**: Das Archiv bleibt, wie es ist, die Bearbeitung aus dem Eingang geht mit der Eingangsdatei in den Papierkorb.

Der Knopf gilt für alle aufgeführten Bilder dieses Umzugs. Willst du es je Bild anders, markiere die Bilder einzeln und ziehe sie getrennt um. Was im Papierkorb liegt, lässt sich bis zum Ablauf der Frist zurückholen.

Als bearbeitet zählt ein Bild, sobald Raw-o-mat Entwicklungseinstellungen dafür gespeichert hat. Eine Bewertung oder Farbmarkierung allein ist keine Bearbeitung.

## Begleitdateien

XMP-, `.rrdata`- und `.rrexif`-Dateien ziehen mit ihrem Bild um, auch die Bearbeitungen virtueller Kopien. Im Papierkorb liegen Bild und Begleitdateien einer Gruppe im selben Ordner. Mehr dazu im Kapitel [Dateien von Raw-o-mat](#dateien).
