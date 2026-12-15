# Malstil nach Vorlage

Raw-o-mat kann ein Foto so umrechnen, als wäre es mit den Pinselstrichen eines Gemäldes gemalt. Du gibst dafür ein Bild als Vorlage, zum Beispiel das Foto eines Gemäldes. Die Rechnung macht ein kleines KI-Modell auf deinem eigenen Rechner, es wird nichts ins Internet geschickt.

## So geht es

1. Bild im Bearbeiten-Fenster öffnen.
2. Im Bereich **Effekte** den Abschnitt **Malstil nach Vorlage** aufklappen.
3. **Vorlage wählen …** anklicken und ein Bild aussuchen (JPG, PNG, TIFF, WebP oder BMP).
4. Raw-o-mat schaltet den Malstil ein und malt das Bild. Das dauert einige Sekunden, solange steht dort **Bild wird gemalt …**.
5. In die kleine Ansicht der Vorlage klicken, um den Ausschnitt zu verschieben.

Beim allerersten Benutzen lädt Raw-o-mat die Modelldatei herunter (rund 93 MB). Dafür brauchst du einmal Internet, danach nicht mehr.

## Der Ausschnitt ist das Wichtigste

Das Modell bekommt nicht das ganze Gemälde zu sehen, sondern nur den weiß umrandeten quadratischen Ausschnitt. Aus ihm nimmt es die Pinselstriche.

- Wähle eine Stelle, an der man die **Striche gut sieht** und möglichst **kein erkennbares Motiv** liegt, etwa ein Stück Himmel, Wiese oder Wand.
- Liegt ein Motiv im Ausschnitt (ein Stern, ein Gesicht, ein Fenster), wiederholt das Modell es als Muster im ganzen Bild. Dann den Ausschnitt verschieben oder kleiner machen.
- Mit **Ausschnittgröße** stellst du ein, wie viel von der Vorlage das Modell sieht. 100 ist das größtmögliche Quadrat.

## Die Regler

| Regler | Wirkung |
| --- | --- |
| **Stärke** | Mischt das gemalte Bild mit dem Foto. 100 ist ganz gemalt, 0 ist das Foto. |
| **Farben: Gemälde ↔ Foto** | Links (0) kommen die Farben aus der Vorlage. Zur Mitte hin (50) wandern sie zu den Farben deines Fotos. Rechts davon bis 100 setzt Raw-o-mat die Farben streng aus dem Foto ein und übernimmt vom Gemalten nur noch Hell und Dunkel der Striche. |
| **Strichgröße** | Kleine Werte geben feine Striche und mehr Einzelheiten, große Werte grobe, breite Striche. |
| **Ausschnittgröße** | Größe des Ausschnitts in der Vorlage, siehe oben. |
| **Motivtreue** | Legt die feinen Einzelheiten des Fotos wieder über die Striche. Hilfreich, wenn Gesichter oder Schrift erkennbar bleiben sollen. |

**Stärke**, **Motivtreue** und die rechte Hälfte von **Farben** wirken sofort. Die anderen Regler, der Ausschnitt und die linke Hälfte von **Farben** lassen das Bild neu malen, das dauert wieder einige Sekunden. Bis dahin bleibt das vorige Ergebnis stehen.

## Was du wissen solltest

- Das Modell überträgt **Pinselstrich, Textur und Farben**, nicht den Bildaufbau. Aus einem Foto wird kein echter Kandinsky mit Kreisen und Linien, es bekommt nur dessen Malweise.
- Gemalt wird zuerst, alle anderen Regler wirken danach. Belichtung, Kontrast, Farbe und Vorgaben arbeiten also auf dem gemalten Bild.
- Das Modell malt ein Bild mit 512 bis 1536 Bildpunkten an der langen Kante und Raw-o-mat vergrößert es auf dein Foto. In voller Größe wirkt das Ergebnis deshalb weich. Mit feiner **Strichgröße** und etwas **Motivtreue** wird es schärfer.
- In großen glatten Flächen wie einem wolkenlosen Himmel kann ein gleichmäßiges Schuppenmuster entstehen. Dagegen hilft ein anderer Ausschnitt, eine andere Strichgröße oder weniger Stärke.
- Die Vorlage wird mit ihrem Dateipfad gemerkt. Verschiebst oder löschst du die Datei, meldet Raw-o-mat **Vorlage nicht gefunden** und zeigt das Foto unverändert. Lege deine Vorlagen am besten in einen festen Ordner.
- Eine Vorgabe (Preset) kann den Malstil enthalten. Sie funktioniert nur auf Rechnern, auf denen die Vorlage am selben Ort liegt. Raw-o-mat liefert keine Gemälde mit.
- In der Bildübersicht erscheint das gemalte Bild erst, nachdem es einmal gerechnet wurde. Beim Export rechnet Raw-o-mat es bei Bedarf selbst.
- Bei Videos gibt es den Malstil nicht.
- Achte bei Vorlagen auf das Urheberrecht, wenn du die Ergebnisse veröffentlichst. Werke von Malern, die länger als 70 Jahre tot sind, sind in Deutschland in der Regel frei. Das ist ein Hinweis ohne Gewähr.
- Das Modell stammt von Google (Magenta, „Arbitrary Image Stylization“) und steht laut Anbieter unter der Lizenz Apache 2.0.
- Noch nicht auf deinem Rechner erprobt: Geprüft ist bisher die Rechnung selbst, nicht die Bedienung im Programm unter Windows.

## Malstil wieder entfernen

Den Schalter **Foto im Stil der Vorlage malen** ausschalten. Die Vorlage und die Regler bleiben gemerkt.
