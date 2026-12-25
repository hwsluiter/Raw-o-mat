# Velvia-Regler

Unter **Farbe** gibt es den eigenen Abschnitt **Velvia** mit zwei Reglern, die so rechnen wie das darktable-Modul „Velvia“. Sie sind ein Werkzeug, kein Bildstil: Du stellst sie je Bild ein. Der Abschnitt hat wie jeder andere ein Auge zum Aus- und Einschalten und lässt sich über das Menü der Abschnitte ausblenden oder verschieben.

- **Stärke** (0 bis 100) hebt die Sättigung an, bei blassen Farben stärker als bei schon kräftigen. Satte Farben übersteuern dadurch später als beim normalen Sättigungsregler. Bei 0 ist der Regler aus.
- **Mittenbetonung** (0 bis 100, Standard 100) schont Schatten und Lichter. Bei 100 wirkt die Stärke vor allem in den Mitteltönen, bei 0 überall gleich. In darktable heißt der Regler „Mittenbetonung“ und läuft von 0 bis 1; 100 hier entspricht 1,0 dort.

## Velvia und Schwarzweiß

Velvia hat mit Schwarzweiß nichts zu tun. Der Knopf **S/W** steht im Kopf des Abschnitts **Dynamik und Sättigung** (früher „Präsenz“) und ist ein Schalter: Er wandelt das Bild in Schwarzweiß um, der Abschnitt heißt dann **Schwarzweiß** und zeigt die Schwarzweiß-Regler. Ein zweiter Klick schaltet zurück auf Farbe.

Solange Schwarzweiß eingeschaltet ist, ist der Abschnitt **Velvia** ausgeblendet, weil er dann keine Wirkung hat. Die eingestellten Werte bleiben erhalten.

## Am X-Touch Mini

Die Taste **Velvia** (Layer A, untere Reihe, Taste 2) wählt den Abschnitt Velvia und legt Stärke auf Drehregler 1 und Mittenbetonung auf Drehregler 2. Ist kein Modul gewählt, liegt die Velvia-Stärke auf Drehregler 7.

## Unterschied zu darktable

Die Formel ist dieselbe wie in darktable (Quelldatei `src/iop/velvia.c`). Zwei Dinge sind anders:

- darktables Standardwert für die Stärke ist 25, hier ist der Regler anfangs auf 0.
- darktable rechnet Velvia nach der Tonwertkurve und begrenzt das Ergebnis auf den Bereich 0 bis 1. Raw-o-mat rechnet vor der Tonwertkurve und begrenzt nicht nach oben. Gleiche Zahlen ergeben deshalb ein ähnliches, aber kein identisches Bild.
