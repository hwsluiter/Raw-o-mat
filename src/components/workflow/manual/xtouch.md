# X-Touch Mini

Mit dem Behringer X-Touch Mini stellst du die Regler von Raw-o-mat mit der Hand, ohne die Maus. Die Belegung folgt deiner darktable-Einrichtung: **Layer A** ist zum Bearbeiten, **Layer B** zum Sichten und Bewerten. Zwischen den Layern wechselst du mit den Tasten A und B am Gerät.

## Anschließen

- Das Gerät läuft im Standard-Modus, so wie es ab Werk eingestellt ist. Du musst nichts einrichten.
- Raw-o-mat sucht alle drei Sekunden nach einem MIDI-Gerät, dessen Name „X-TOUCH“ enthält. Du kannst es also auch nach dem Programmstart anstecken.
- Schließe vorher darktable und andere MIDI-Programme, sonst bekommt Raw-o-mat unter Windows keine Signale.
- Reagiert nichts, hilft das Kapitel [Fragen und Fehler](#fehler).

Layer A wirkt nur, wenn ein Bild in der Bearbeitung offen ist und kein Dialog und keine Einstellungen davor liegen. Die Regler selbst beschreibt das Kapitel [Bearbeiten](#bearbeiten).

## Layer A: Tasten

| Taste | Obere Reihe | Untere Reihe |
|---|---|---|
| 1 | Belichtung | Schwarzweiß ein oder aus |
| 2 | Schatten und Lichter | Velvia |
| 3 | Weißabgleich | Objektivkorrektur ein oder aus |
| 4 | Drehen und Perspektive | Dunstentfernung |
| 5 | Zuschneiden | Schärfen |
| 6 | Lokaler Kontrast | Vignettierung |
| 7 | Tonwerte | Schnell: Drehen wirkt zehnfach, solange du die Taste hältst |
| 8 | nicht belegt | Langsam: Drehen wirkt mit einem Zehntel, solange du die Taste hältst |

- Die Tasten **Schwarzweiß** und **Objektivkorrektur** schalten nur um. Sie wählen kein Modul, die Drehregler bleiben beim vorigen Modul.
- Die Objektivkorrektur schaltet zwischen „aus“ und der automatischen Korrektur um.
- Taste 7 der oberen Reihe ist in darktable „Sigmoid“. In Raw-o-mat liegen dort die Tonwerte. Den Tonemapper (Standard oder AgX) wählst du mit der Maus im Block Belichtung.
- Taste 8 der oberen Reihe ist in darktable die Farbkurve. Dafür gibt es in Raw-o-mat noch keine Belegung.
- Beim Wählen eines Moduls blendet Raw-o-mat kurz dessen Namen ein, bei einem ausgeschalteten Modul mit dem Zusatz „(aus)“.

## Layer A: Drehregler je Modul

Die acht Drehregler stellen die Werte des gewählten Moduls. Die Namen sind die der Regler im Programm.

| Modul | 1 | 2 | 3 | 4 |
|---|---|---|---|---|
| Belichtung | Belichtung | Schwarz | Helligkeit | |
| Schatten und Lichter | Tiefen | Lichter | Weiß | Schwarz |
| Weißabgleich | Temperatur | Tonung | | |
| Drehen und Perspektive | Drehung | Perspektive vertikal | Perspektive horizontal | |
| Zuschneiden | Kante links | Kante rechts | Kante oben | Kante unten |
| Lokaler Kontrast | Klarheit | Struktur | | |
| Tonwerte | Kontrast | Helligkeit | Weiß | Schwarz |
| Velvia | Velvia Stärke | Velvia Mittenbetonung | | |
| Dunstentfernung | Dunst entfernen | | | |
| Schärfen | Schärfe | Schwellenwert | | |
| Vignettierung | Stärke | Mittelpunkt | Rundheit | Weiche Kante |

Die Drehregler 5 bis 8 sind bei allen Modulen ohne Funktion.

Solange du noch kein Modul gewählt hast, gilt diese Belegung:

| Drehregler | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| Wert | Belichtung | Schwarz | Temperatur | Tiefen | Lichter | Kontrast | Velvia Stärke | Schärfe |

Sobald du ein Modul gewählt hast, bleibt immer eines gewählt. Zu dieser Grundbelegung kommst du erst nach einem Neustart des Programms zurück.

**Schrittweiten:** Belichtung und Helligkeit ändern sich je Rastung um 0,05, die Drehung um 0,1°, die Zuschnitt-Kanten um 0,25 % der Bildseite, alle anderen Werte um 1. Mit der Taste Schnell ist es das Zehnfache, mit der Taste Langsam ein Zehntel.

Zwei Eigenheiten: Im Modul Belichtung liegt auf Drehregler 2 der Regler **Schwarz**. Er gehört im Programm zur Gruppe „Schatten und Lichter“ und wird mit ihr aus- und eingeschaltet, nicht mit der Belichtung. Die Taste Tonwerte schaltet beim zweiten Druck nur die Gruppe **Kontrast** aus und ein.

## Module wählen, ein- und ausschalten

Wie in darktable lässt sich jedes Modul einzeln ausschalten. Ein ausgeschaltetes Modul wird nicht mitgerechnet, seine Werte bleiben aber erhalten.

| Bedienung | Wirkung |
|---|---|
| Taste eines anderen Moduls | Wählt das Modul. Es klappt im Bearbeiten-Panel auf und wird ganz sichtbar, das vorige Modul klappt zu. Ein- oder ausgeschaltet bleibt jedes Modul, wie es war. |
| Taste des gewählten Moduls | Schaltet das Modul aus oder wieder ein. |
| Drehregler drücken | Setzt genau diesen Wert auf den Vorschlag von RapidRAW zurück, wie ein Doppelklick auf den Regler. Bei Zuschnitt-Kanten passiert nichts. |
| LED der Taste | Leuchtet beim gewählten Modul, alle anderen sind aus. |
| LED-Ring am Drehregler | Zeigt, wo der Regler steht. Halber Ring = Mitte. |

Ob ein Modul an oder aus ist, siehst du im Bearbeiten-Panel am Auge neben dem Namen. Ist das Auge durchgestrichen, ist das Modul aus: Der Name ist dann blass und kursiv, die Regler sind ebenfalls blass. Ein Klick auf das Auge schaltet ebenfalls um.

Der frühere Block „Basic“ ist dafür in drei Gruppen geteilt, die sich einzeln ausschalten lassen: **Belichtung** (Belichtung, Helligkeit), **Kontrast** und **Schatten und Lichter** (Lichter, Tiefen, Weiß, Schwarz). Lokaler Kontrast (Taste 6) und Dunstentfernung teilen sich in RapidRAW das Werkzeug „Präsenz“ unter Details und schalten deshalb nur gemeinsam. Die Velvia-Regler gehören zum Werkzeug „Präsenz“ unter Farbe: Die Taste Velvia schaltet deshalb Sättigung und Dynamik mit aus. Drehen und Zuschneiden haben keinen Ausschalter.

Schalten Windows und das X-Touch nichts durch, sieh unter „Fragen und Fehler“ nach.

## Drehen und Perspektive (obere Reihe, Taste 4)

Die Taste öffnet zugleich das Zuschneiden-Panel.

| Drehregler | Wirkung |
|---|---|
| 1 | Drehung in Schritten von 0,1°, von −45° bis +45°. Der Zuschnitt wird dabei automatisch nachgeführt. |
| 2 | Perspektive vertikal |
| 3 | Perspektive horizontal |

Die Scherung aus darktable (Drehregler 4) hat in Raw-o-mat kein Gegenstück.

## Zuschneiden (obere Reihe, Taste 5)

Die Taste öffnet zugleich das Zuschneiden-Panel.

| Drehregler | Kante |
|---|---|
| 1 | links |
| 2 | rechts |
| 3 | oben |
| 4 | unten |

- Ein Schritt verschiebt die Kante um 0,25 % der Bildseite.
- Das Seitenverhältnis wird dabei auf „frei“ gestellt.
- Ist das Bild gedreht, lässt sich eine Kante nicht in die leeren Ecken schieben. Der Regler bleibt dann stehen.

## Weißabgleich (obere Reihe, Taste 3)

| Drehregler | Wirkung |
|---|---|
| 1 | Temperatur |
| 2 | Tönung |

Im **Kelvin-Modus** (Schalter am Weißabgleich unter Farbe) stellt Drehregler 1 die Farbtemperatur in Kelvin: 50 K je Schritt, mit der Langsam-Taste 5 K, mit der Schnell-Taste 500 K. Ohne Kelvin-Modus arbeitet der Regler relativ von −100 bis +100. Ist kein Modul gewählt, liegt die Temperatur auf Drehregler 3 und verhält sich genauso.

## Layer B: Sichten und Bewerten

| Taste | Obere Reihe | Untere Reihe |
|---|---|---|
| 1 | 1 Stern | Rot |
| 2 | 2 Sterne | Gelb |
| 3 | 3 Sterne | Grün |
| 4 | 4 Sterne | Blau |
| 5 | 5 Sterne | Lila |
| 6 | Sterne entfernen | Farbmarkierung entfernen |
| 7 | Ablehnen | nicht belegt |
| 8 | nicht belegt | nicht belegt |

- **Drehregler 1 drehen:** ein Bild zurück oder weiter.
- **Drehregler 1 drücken:** öffnet in der Bibliothek das aktive Bild in der Bearbeitung.
- Die Tasten machen dasselbe wie die Tasten 1 bis 5, 0 und X auf der Tastatur, siehe [Tasten](#tasten) und [Bewerten](#bewerten).
- Die Drehregler 2 bis 8 sind in Layer B nicht belegt.

## Nicht belegt

Der Schieberegler rechts am Gerät hat in Raw-o-mat keine Funktion.
