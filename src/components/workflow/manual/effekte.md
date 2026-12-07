# Effekt-Stile

Effekt-Stile sind Vorgaben, die das Bild bewusst ins Extreme ziehen: Fehlfarben, alte Laborverfahren, Pop-Art. Sie stehen im Vorgaben-Panel der rechten Leiste im Ordner **Effekte**.

## Anwenden

1. Bild in der Bearbeitung öffnen.
2. Rechts das Vorgaben-Panel öffnen und den Ordner **Effekte** aufklappen.
3. Auf einen Effekt klicken. Bleibst du mit der Maus darüber, siehst du vorher eine Vorschau.
4. Mit dem Regler **Stärke** an der Vorgabe mischst du den Effekt mit dem unveränderten Bild.

Ein Effekt-Stil setzt nur eine Farbtabelle (LUT). Belichtung, Weißabgleich, Kontrast und deine [Bildstile](#bildstile) bleiben erhalten. Du kannst also zuerst einen Bildstil der Kamera wählen und danach einen Effekt darüberlegen. Ein neuer Effekt ersetzt den vorigen.

## Die Effekte

| Effekt | Wirkung |
|---|---|
| Posterisation | Wenige harte Farbstufen wie auf einem Siebdruck-Plakat. |
| Teilfarbe Rot, Gelb, Grün, Blau | Nur diese eine Farbe bleibt, der Rest wird schwarzweiß. |
| Spielzeugkamera | Knallige Farben, harter Kontrast, dunkle Ecken. Setzt zusätzlich die Vignette. |
| Cross-Processing | Diafilm im falschen Entwickler: gelbgrüne Lichter, blaue Schatten. |
| Bleach Bypass | Entsättigt und hart mit tiefem Schwarz. Setzt zusätzlich Körnung. |
| Aerochrome-Look | Laub und Gras werden rot bis pink. |
| Purple (Grün wird Violett) | Grün wird violett, Blau wird grün, Gelb wird pink, Rot bleibt. |
| Redscale | Alles in Rot, Orange und Gelb. |
| Zweifarben-Film | Nur Rotorange und Blaugrün, wie frühe Farbfilme. |
| Wärmebild | Helligkeit als Palette von Schwarz über Violett und Orange bis Weiß. |
| Cyanotypie | Einfarbig in Preußischblau. |
| Solarisation | Helle Bereiche kippen ins Negativ, schwarzweiß. |
| Pop-Art 1 bis 4 | Vier flache Knallfarben je nach Helligkeit, in vier Farbkombinationen. |

## Was du wissen solltest

- **Aerochrome-Look ist eine Nachahmung.** Der echte Film zeichnet Infrarot auf, das steckt in einem normalen Foto nicht. Grüne Autos oder grüne Jacken werden deshalb auch rot.
- **Wärmebild zeigt Helligkeit**, keine Temperatur.
- **Harte Kanten sind etwas weicher als bei echten Verfahren.** Eine Farbtabelle rechnet zwischen ihren Stützpunkten weich. Das betrifft Posterisation, Teilfarbe und Pop-Art.
- **Pop-Art ist eine einzelne Kachel.** Das Raster aus mehreren Farbvarianten nebeneinander gibt es noch nicht.
- Alle Farbwerte sind von Hand abgestimmt und nicht an echtem Film eingemessen.

## Effekt wieder entfernen

- Im Vorgaben-Panel die Stärke des Effekts auf 0 ziehen, oder
- im Bereich **Effekte** der Regler die gewählte **LUT** wieder entfernen.

## Die Dateien dahinter

Raw-o-mat erzeugt die Farbtabellen beim Start selbst und legt sie als `.cube`-Dateien in deinen LUT-Ordner. Sie heißen `Effekt …` und erscheinen auch in der LUT-Auswahl unter deinen eigenen LUTs. Löschst du eine davon, legt Raw-o-mat sie beim nächsten Start wieder an. Die Dateien lassen sich auch in anderen Programmen verwenden, die `.cube` lesen.

## Was noch kommt

Stile, die mehr als eine Farbtabelle brauchen, sind noch nicht eingebaut: Game Boy, CGA, EGA und Hercules mit Raster, Halbton-Raster, Röhrenmonitor, Glitch, Ölfarbe, Light Leak und Datumsstempel, 1-Bit-Dithering und Pixel Sorting. Die Maler-Stile per KI sind zurückgestellt.
