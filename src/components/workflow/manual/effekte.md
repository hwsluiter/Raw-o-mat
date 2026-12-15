# Effekt-Stile

Effekt-Stile sind Vorgaben, die das Bild bewusst ins Extreme ziehen: Fehlfarben, alte Laborverfahren, Pop-Art. Sie stehen im Vorgaben-Panel der rechten Leiste im Ordner **Effekte**.

## Anwenden

1. Bild in der Bearbeitung öffnen.
2. Rechts das Vorgaben-Panel öffnen und den Ordner **Effekte** aufklappen.
3. Auf einen Effekt klicken. Bleibst du mit der Maus darüber, siehst du vorher eine Vorschau.
4. Mit dem Regler **Stärke** an der Vorgabe mischst du den Effekt mit dem unveränderten Bild.

Die Farb-Effekte setzen nur eine Farbtabelle (LUT). Belichtung, Weißabgleich, Kontrast und deine [Bildstile](#bildstile) bleiben erhalten. Du kannst also zuerst einen Bildstil der Kamera wählen und danach einen Effekt darüberlegen. Ein neuer Effekt ersetzt den vorigen.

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

## Retro-Paletten, Raster und Bild-Effekte

Diese Vorgaben stehen im selben Ordner. Sie zerlegen das Bild in grobe Kästchen und geben jedem Kästchen eine Farbe aus der festen Palette des alten Geräts. Zwischentöne entstehen durch ein Punktraster aus zwei Nachbarfarben, so wie früher auf dem Bildschirm.

| Vorgabe | Palette | Kästchen an der langen Kante |
|---|---|---|
| Game Boy grün | 4 Grüntöne des ersten Game Boy | 160 |
| Game Boy grau | 4 Graustufen | 160 |
| CGA Palette 1 hell, dunkel | Schwarz, Cyan, Magenta, Weiß (dunkel: Hellgrau) | 320 |
| CGA Palette 0 hell, dunkel | Schwarz, Grün, Rot, Gelb (dunkel: Braun) | 320 |
| CGA Modus 5 hell, dunkel | Schwarz, Cyan, Rot, Weiß (dunkel: Hellgrau) | 320 |
| EGA 16 Farben | Die 16 Standardfarben der EGA-Karte | 320 |
| Hercules grün, bernstein, weiß | Nur zwei Farben, wie auf einem Monochrom-Monitor | 360 |
| 1 Bit schwarzweiß | Reines Schwarz und Weiß | 320 |
| Halbton schwarzweiß | Schwarze Druckpunkte auf Papierweiß, je dunkler desto größer, wie im Zeitungsdruck | 120 |
| Halbton farbig | Druckpunkte in der Farbe der Bildstelle auf Papierweiß, wie im Comic-Druck | 120 |
| Röhrenmonitor | Rote, grüne und blaue Leuchtstreifen und dunkle Zeilen wie auf einem alten Fernseher | 240 |
| Pop-Art-Raster | Das Bild viermal nebeneinander, jede Kachel in vier anderen Knallfarben | ohne |
| Glitch | Zeilenbänder rutschen seitlich weg, Rot und Blau laufen auseinander, wie bei einer kaputten Bilddatei | ohne |
| Ölfarbe | Flächen werden zu ruhigen Farbflecken mit klaren Kanten, wie mit dem Pinsel gesetzt | ohne |
| Light Leak | Warmer orangeroter Lichteinfall vom linken Bildrand, wie bei einer undichten Kamera | ohne |
| Atkinson-Raster | Reines Schwarz und Weiß in dem lockeren, körnigen Punktmuster der ersten Macintosh-Rechner | 320 |
| Pixel Sorting | Helle Bildstellen zerfließen zeilenweise zu waagerechten Streifen, von dunkel nach hell sortiert | ohne |
| Datumsstempel | Aufnahmedatum unten rechts in orangen Leuchtziffern, siehe Abschnitt Datumsstempel | ohne |

Feiner einstellen kannst du das bei den Reglern im Bereich **Effekte**, Abschnitt **Verpixeln**:

- **Retro-Palette oder Raster**: Auswahl der Palette oder des Rasters, **Aus** schaltet den Effekt ab.
- **Auflösung (Kästchen)**: Zahl der Kästchen an der langen Bildkante, 40 bis 720. Kleine Werte geben grobe Klötze, große ein feines Raster. Das Ergebnis sieht in der Vorschau und im exportierten Bild gleich grob aus, egal wie groß du exportierst.
- **Raster-Stärke**: Bei den Paletten die Stärke des Punktrasters, bei 0 gibt es nur harte Flächen. Bei Halbton und Röhrenmonitor mischt der Regler den Effekt mit dem verpixelten Bild.
- **Datumsstempel**: Schalter für den Stempel mit dem Aufnahmedatum. Er ist von der Retro-Palette unabhängig.

Hinweise dazu:

- Solange eine Retro-Palette gewählt ist, bestimmt die **Auflösung** die Kästchengröße. Der Regler **Stärke** von Verpixeln wirkt dann nicht auf das ganze Bild.
- Die Vorgaben schalten Körnung und eine gewählte LUT ab, weil beides das Raster stört. Schärfe und Klarheit lässt du am besten auf 0, sonst fransen die Kästchen an Kanten leicht aus.
- Kontrast und Belichtung wirken vor der Palette. Mit ihnen steuerst du, welche Flächen welche Farbe bekommen.
- Der Regler **Stärke** an der Vorgabe ist hier nicht sinnvoll, weil sich Paletten nicht mischen lassen. Zum Entfernen die Retro-Palette auf **Aus** stellen.
- Bei Pop-Art-Raster, Glitch, Ölfarbe, Light Leak und Pixel Sorting gibt es keine Kästchen, der Regler Auflösung ist dort ausgeblendet. **Raster-Stärke** regelt die Stärke des Effekts: bei Glitch den Versatz, bei Ölfarbe die Pinselgröße, bei Light Leak die Helligkeit.
- Glitch verschiebt immer dieselben Zeilen, das Muster ist nicht zufällig. So sieht der Export genauso aus wie die Vorschau.
- Light Leak kommt immer von links. Für eine andere Seite das Bild vorher drehen oder spiegeln.
- Die Halbton-Punkte stehen in einem geraden Gitter, nicht im gedrehten Winkel wie im echten Druck. Der Röhrenmonitor wird im Export sehr dunkel, wenn die Kästchen kleiner als drei Bildpunkte werden. Nimm dann eine kleinere Auflösung.
- Die echten Geräte hatten andere Seitenverhältnisse und nicht quadratische Bildpunkte (Game Boy 160 × 144, CGA 320 × 200, Hercules 720 × 348). Raw-o-mat behält dein Bildformat und nimmt quadratische Kästchen.
- Die Farbwerte sind die üblichen Tabellenwerte für diese Geräte. Die Grüntöne des Game Boy und die Monitorfarben von Hercules sind Näherungen, echte Geräte fielen unterschiedlich aus.
- Noch nicht auf deinem Rechner erprobt: Dieser Teil wurde bisher nur rechnerisch geprüft.

## Atkinson-Raster

Das Atkinson-Raster kennt wie **1 Bit schwarzweiß** nur Schwarz und Weiß. Der Unterschied liegt im Muster: Statt eines festen Punktgitters verteilt es den Fehler jedes Kästchens auf seine Nachbarn. Das gibt ein unregelmäßiges, lebendiges Korn, helle und dunkle Flächen werden etwas härter. So sahen Bilder auf den ersten Macintosh-Rechnern aus.

- **Auflösung (Kästchen)** bestimmt die Größe der Punkte, wie bei den Paletten.
- **Raster-Stärke** regelt, wie viel Fehler weitergegeben wird. Bei 100 entsteht das volle Muster, bei 0 bleibt eine harte Schwelle ohne Zwischentöne.
- **Belichtung** und **Kontrast** steuern, wie viel Weiß und Schwarz entsteht. Das Muster wird vor der übrigen Entwicklung berechnet. Alle anderen Regler (Lichter, Schatten, Kurven, Farbe, Bildstile, LUT) haben deshalb auf dieses Raster keine Wirkung.
- Bei RAW-Bildern rechnet das Raster mit der Standard-Tonkurve von Raw-o-mat. Ist in den Einstellungen ein anderer Tonemapper gewählt, kann die Helligkeit des Rasters leicht von der normalen Ansicht abweichen.
- Das Bild wird in Blöcken von 32 × 32 Kästchen gerastert. Übergänge zwischen den Blöcken sind in den Testbildern nicht zu sehen, in sehr gleichmäßigen Flächen wie Himmel können sie aber als feine Unregelmäßigkeit auftreten.

## Pixel Sorting

Pixel Sorting sucht in jeder Bildzeile zusammenhängende helle Strecken und sortiert deren Bildpunkte von dunkel (links) nach hell (rechts). Dunkle Stellen bleiben, wie sie sind, und begrenzen die Streifen.

- **Raster-Stärke** legt fest, ab welcher Helligkeit sortiert wird. Niedrige Werte erfassen nur Lichter wie Himmel und Reflexe, hohe Werte fast das ganze Bild.
- Die Belichtung verschiebt mit, welche Stellen als hell gelten. Kontrast und Kurven wirken erst danach auf die fertigen Streifen.
- Die Streifen laufen immer waagerecht. Für senkrechte Streifen das Bild vorher drehen.
- Lange Streifen werden nicht Bildpunkt für Bildpunkt sortiert, sondern aus bis zu 64 Proben der Strecke aufgebaut. Das sieht gleich aus, ist aber keine mathematisch exakte Sortierung. Sehr schmale dunkle Lücken (unter einem halben Prozent der Bildbreite) können übersprungen werden.
- Der Effekt braucht bei großen Bildern spürbar Rechenzeit, vor allem beim Export. Gemessen ist das auf deinem Rechner noch nicht.

## Datumsstempel

Der Datumsstempel setzt das Aufnahmedatum unten rechts ins Bild, in orangen Leuchtziffern mit leichtem Schein, so wie es Kompaktkameras mit Datenrückwand auf den Film belichtet haben. Das Format ist Jahr, Monat, Tag mit Apostroph vor dem Jahr, zum Beispiel `'98 12 25`.

- Einschalten über die Vorgabe **Datumsstempel** im Ordner **Effekte** oder über den Schalter **Datumsstempel** im Bereich **Effekte**, Abschnitt **Verpixeln**. Ausschalten über denselben Schalter.
- Das Datum kommt aus den Aufnahmedaten jedes einzelnen Bildes. Eine Vorgabe mit Stempel setzt also auf jedes Bild sein eigenes Datum. Hat ein Bild kein Aufnahmedatum, nimmt Raw-o-mat das Dateidatum.
- Der Stempel liegt über allem anderen und lässt sich mit jedem Effekt und jedem Bildstil kombinieren, zum Beispiel mit Light Leak.
- Größe und Abstand richten sich nach der kurzen Bildkante. Der Stempel sitzt in der Ecke des beschnittenen Bildes, nicht der ursprünglichen Aufnahme.
- Position, Farbe und Format lassen sich noch nicht einstellen.
- Der Stempel erscheint in Vorschau, Miniaturen und Export. In der Größenschätzung des Exports und in Videos ist er nicht berücksichtigt.

## Was du wissen solltest

- **Aerochrome-Look ist eine Nachahmung.** Der echte Film zeichnet Infrarot auf, das steckt in einem normalen Foto nicht. Grüne Autos oder grüne Jacken werden deshalb auch rot.
- **Wärmebild zeigt Helligkeit**, keine Temperatur.
- **Harte Kanten sind etwas weicher als bei echten Verfahren.** Eine Farbtabelle rechnet zwischen ihren Stützpunkten weich. Das betrifft Posterisation, Teilfarbe und Pop-Art.
- **Pop-Art 1 bis 4 ist je eine einzelne Kachel.** Alle vier nebeneinander liefert die Vorgabe Pop-Art-Raster, siehe unten.
- Alle Farbwerte sind von Hand abgestimmt und nicht an echtem Film eingemessen.

## Effekt wieder entfernen

- Im Vorgaben-Panel die Stärke des Effekts auf 0 ziehen, oder
- im Bereich **Effekte** der Regler die gewählte **LUT** wieder entfernen.

## Die Dateien dahinter

Raw-o-mat erzeugt die Farbtabellen beim Start selbst und legt sie als `.cube`-Dateien in deinen LUT-Ordner. Sie heißen `Effekt …` und erscheinen auch in der LUT-Auswahl unter deinen eigenen LUTs. Löschst du eine davon, legt Raw-o-mat sie beim nächsten Start wieder an. Die Dateien lassen sich auch in anderen Programmen verwenden, die `.cube` lesen.

## Was noch kommt

Die Maler-Stile gibt es als eigenen Abschnitt, siehe [Malstil nach Vorlage](#malstil).
