# Rotstich entfernen

Farbabzüge und Dias aus den 70er und 80er Jahren verblassen ungleichmäßig. Meist geht zuerst der blaugrüne Farbstoff verloren. Das Bild wird dann rötlich oder magenta, flau, und die Schatten sind eher rotbraun als schwarz. Ein Weißabgleich allein hilft dabei wenig, weil der Stich in Schatten, Mitten und Lichtern verschieden stark ist.

Der Knopf **Rotstich entfernen** steht im Bereich **Anpassungen** im Abschnitt **Alte Fotos**, dort unter **Farbstich**. Der Abschnitt liegt unter **Effekte**. In der englischen Oberfläche heißt der Weg **Adjustments**, **Old photos**, **Colour cast**, Knopf **Remove red cast**. Er ist für eingescannte oder abfotografierte Abzüge und Dias gedacht, also für JPG, TIFF, PNG und auch für RAW-Dateien von abfotografierten Bildern.

## So gehst du vor

- Bild öffnen und auf **Rotstich entfernen** klicken. Raw-o-mat misst das Bild einmal und rechnet den Stich heraus.
- Mit **Rotstich-Korrektur Stärke** (0 bis 100) nimmst du die Korrektur zurück, wenn sie zu weit geht. Bei 0 ist sie aus, ein Doppelklick auf den Regler stellt 0 ein.
- **Rotstich-Korrektur Mitteltöne** (0 bis 100, Standard 70) regelt nur den Ausgleich in den mittleren Helligkeiten. Höher macht das Bild kühler und neutraler, niedriger wärmer. Stell ihn herunter, wenn Haut blass wirkt oder das Bild ins Grüne oder Blaue kippt, und herauf, wenn noch ein Rotschleier bleibt.
- Das Auge neben **Farbstich** schaltet die Korrektur aus und wieder ein, ohne die Messwerte zu verlieren.
- Danach wie gewohnt weiterarbeiten: Weißabgleich, Belichtung, Kontrast und Bildstile wirken auf das schon entstichte Bild.

Die beiden Regler erscheinen erst nach dem ersten Klick. Ein weiterer Klick misst neu und stellt die Stärke wieder auf 100 und die Mitteltöne auf 70.

## Was gemessen wird

Für Rot, Grün und Blau sucht Raw-o-mat je den dunkelsten und den hellsten Wert im Bild und zieht jeden Farbkanal für sich auf den vollen Bereich. Dadurch werden die Schatten wieder schwarz und die Lichter weiß, und das Bild bekommt nebenbei mehr Kontrast. Zusätzlich gleicht es die drei Farben in den Mitteltönen aneinander an.

Die Messung lässt außen einen Rand von 5 % der Bildbreite und Bildhöhe weg, damit Scannerdeckel, weißer Abzugsrand oder Diarahmen sie nicht verfälschen. Ist der Rand breiter, schneide das Bild vorher nicht zu, sondern scanne enger oder nimm die Stärke zurück: Die Messung sieht immer das ganze Bild, nicht den Ausschnitt.

Die neun Messwerte werden mit der Bearbeitung gespeichert. Die Vorschau, die Miniaturen und der Export rechnen damit gleich.

## Wo es an Grenzen kommt

- Das Verfahren nimmt an, dass im Bild etwas fast Schwarzes und etwas fast Weißes vorkommt und dass die Mitteltöne im Schnitt neutral sind. Bei einem Sonnenuntergang, einer roten Wand oder einer grünen Wiese über das ganze Bild stimmt das nicht. Dann die Mitteltöne oder die Stärke zurücknehmen.
- Farben, die ganz verschwunden sind, kommen nicht zurück. Stark verblasste Bilder bleiben blasser als das Original war und zeigen nach der Korrektur mehr Korn und Rauschen.
- Flecken, ungleichmäßiges Ausbleichen (etwa ein heller Rand) und Kratzer bleiben. Die Korrektur gilt für das ganze Bild gleich.
- Kopieren und Einfügen überträgt die Messwerte auf andere Bilder (Gruppe **Rotstich-Korrektur**). Das passt nur für Bilder vom selben Film oder aus demselben Album, die gleich verblasst sind. Sonst lieber je Bild neu messen.
- Für mehrere Bilder auf einmal und für den X-Touch Mini gibt es die Funktion noch nicht.
- In Masken gibt es den Abschnitt **Alte Fotos** nicht, weil die Messung immer das ganze Bild betrifft.
