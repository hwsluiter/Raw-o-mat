# Ablagearten

Die Ablageart sagt, in welchen Hauptordner ein Bild kommt.

| Taste | Ablageart | Zielordner |
|---|---|---|
| S | Standard (gilt ohne Markierung) | `<Zeitablage>\<Jahr>\<JJJJ-MM>` |
| E | Event | `<Zeitablage>\<Jahr>\<JJJJ-MM>-<Name>` |
| P | Projekt | `<Projekte>\<Projekt>` |

Die Tasten S, E und P wirken in der Bibliothek (Culling- und Sortieren-Ansicht) auf alle markierten Bilder, ohne Markierung auf das aktive Bild. Im Editor behalten sie ihre bisherige Bedeutung (S = Zuschneiden, E = Export, P = Presets). Die Ablageart steht in der `.rrdata`-Begleitdatei, nicht im Bild.

## Event

Beim ersten E fragt Raw-o-mat nach dem Namen. Danach erscheint ein Menü der gemerkten Namen: Auswahl mit 1 bis 9, 0 = neuer Name, Esc = abbrechen. Höchstens neun Namen werden über Neustarts gemerkt. Beim zehnten fällt der am längsten nicht genutzte aus dem Menü. Die Liste siehst und bereinigst du unter Einstellungen → Workflow → Ablagearten.

Ein Event landet komplett im Monat seines ersten Bildes. Gibt es denselben Namen schon in einem anderen Monat, fragt der Umzug, ob dieser Ordner gemeint ist.

## Projekt

Menü der in den Einstellungen angelegten Projekte, Auswahl mit 1 bis 9. Ab zehn Projekten gibt es eine zweite Seite, wieder mit 1 bis 9. Mit Tab oder den Pfeiltasten wechselst du die Seite. Welches Projekt auf welche Seite kommt, legst du in den Einstellungen fest.

Bei Projekten liegen Backlog, Final und Final RAW als Unterordner im Projektordner, in langer Form: `M:\Projekte\Portale\Portale Backlog`.
