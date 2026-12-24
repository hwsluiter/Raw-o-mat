# Alte Fotos: SW-Scans verbessern und reparieren

Eingescannte alte Schwarzweißfotos sind oft flau, vergilbt, staubig oder geknickt. Im Bereich **Anpassungen** gibt es dafür im Abschnitt **Alte Fotos** (unter **Effekte**) zwei Gruppen: **SW-Scan verbessern** und **Reparatur**. In der englischen Oberfläche heißen sie **Old photos**, **Improve B&W scan** und **Repair**. Der Farbstich alter Farbabzüge steht im selben Abschnitt, siehe [Rotstich entfernen](#rotstich).

Alles hier ist für Scans gedacht (JPG, TIFF, PNG). Die Originaldatei bleibt unverändert, wie bei jeder Bearbeitung in Raw-o-mat.

## SW-Scan verbessern

- **Belichtung + Kontrast**: ein Klick stellt Helligkeit und Kontrast automatisch ein. Raw-o-mat sucht zuerst das eigentliche Foto auf dem Scan. Die weiße Scannerfläche und der Papierrand werden nicht mitgemessen, sonst würde das Papierweiß die Messung verfälschen. Dann zieht es den dunkelsten Bildton fast auf Schwarz und den hellsten fast auf Weiß, bringt die Mitteltöne auf eine mittlere Helligkeit und gibt etwas Kontrast dazu. Die Tönung des Bildes bleibt.
- **Schärfe**: schärft die Kanten. Vorher wird das Papierkorn gemessen. Geschärft wird nur, wo echte Kanten sind, damit Korn und Staub nicht mit verstärkt werden.
- Nach dem Klick erscheint je ein Regler **Stärke** (0 bis 100). Ein zweiter Klick auf den Knopf schaltet wieder aus.
- **Original**, **Neutral**, **Sepia** wählen die Tönung. **Neutral** macht reines Schwarzweiß und nimmt dafür überwiegend den roten Farbkanal, in dem Vergilbung, Stockflecken und rosa oder rote Flecken am schwächsten sind. **Sepia** legt einen einheitlichen Braunton darüber. Der Regler **Tönung Stärke** mischt zwischen dem Scan und der gewählten Tönung.

## Reparatur

- **Rand + Schiefstand**: sucht das Foto auf dem Scan, richtet es gerade und schneidet Scannerfläche und Papierrand weg. Das Ergebnis steht danach ganz normal in **Zuschneiden** (Crop) und lässt sich dort ändern. Raw-o-mat erkennt das Foto daran, dass es dunkler ist als Scannerfläche und Papierrand. Hebt es sich nicht deutlich ab, meldet Raw-o-mat, dass kein Rand gefunden wurde. Reicht ein weißer Himmel oder eine weiße Wand bis an den Bildrand, kann der Zuschnitt dort zu eng werden, dann in **Zuschneiden** nachziehen. Schief liegende Fotos werden nur gerade gerichtet, wenn mindestens zwei Kanten klar erkennbar sind.
- **Staub und Kratzer**: entfernt kleine helle und dunkle Punkte und füllt sie aus der Umgebung.
- **Risse und Knicke**: sucht dünne helle Linien, an denen die Bildschicht gebrochen ist, und füllt sie aus der Umgebung.
- **Papierstruktur glätten**: nimmt Papierkorn, Seidenraster und Scannerrauschen aus den Flächen, Kanten bleiben stehen.
- **Helligkeit ausgleichen**: gleicht aus, wenn das Bild zu einer Seite oder zum Rand hin heller oder dunkler geworden ist.
- **Alles reparieren** schaltet die vier Regler mit mittlerer Stärke ein (Staub 50, Risse 50, Papierstruktur 30, Helligkeit 50). Jeder Regler steht bei 0 auf aus.

Das Auge neben **SW-Scan verbessern** und **Reparatur** schaltet die jeweilige Gruppe aus und wieder ein. Zum Aufrechtdrehen um 90 Grad gibt es in **Zuschneiden** die Knöpfe **Links drehen** und **Rechts drehen** (englisch **Rotate Left**, **Rotate Right**).

## Gesichter (KI)

Der Knopf **Gesichter verbessern** lässt große Gesichter von einer KI nachzeichnen (GFPGAN 1.4). Unscharfe, körnige oder zerkratzte Gesichter werden glatt und scharf. Mit dem Regler **Gesichter Stärke** mischst du zwischen dem Abzug (0) und dem nachgezeichneten Gesicht (100); nach dem Klick steht er auf 70. Mit dem Auge an der Gruppe schaltest du die Gesichter getrennt von allem anderen ein und aus.

- Die KI erfindet, was sie nicht sieht. Augen, Zähne und Haut sehen danach moderner aus als auf dem Abzug, und kleine Merkmale können sich ändern.
- Nachgezeichnet werden nur Gesichter, die im Scan mindestens etwa 150 Pixel breit sind. Kleine Gesichter in Gruppenbildern bleiben unverändert, weil die KI dort fremde Gesichter malt.
- Das Bild muss vorher aufrecht gedreht sein (**Links drehen** oder **Rechts drehen** beim Zuschnitt). Liegende oder kopfstehende Gesichter bleiben unverändert.
- Übernommen wird nur die Helligkeit. Die Tönung des Abzugs bleibt.
- Der erste Durchlauf dauert je Gesicht einige Sekunden und läuft im Hintergrund; solange steht in der Gruppe **Gesichter werden nachgezeichnet** mit dem Fortschritt. Danach ist das Ergebnis für dieses Bild gespeichert, und der Regler wirkt sofort.
- Die beiden Modelldateien `gfpgan_1.4.onnx` und `retinaface_mobile025_640.onnx` werden nicht aus dem Netz geladen. Sie müssen im Modellordner des Programms liegen. Fehlen sie, steht ein Hinweis in der Gruppe, und das Bild bleibt unverändert.

## Reihenfolge

Die Werkzeuge rechnen auf dem geladenen Bild, vor allen anderen Reglern: erst Helligkeit ausgleichen, dann Staub und Risse, dann Glätten, dann Tönung, Belichtung + Kontrast und Schärfe. Belichtung, Kurven, Bildstile und der Export arbeiten danach auf dem verbesserten Bild.

## Wo es an Grenzen kommt

- **Risse und Knicke** erkennt nur helle, dünne, lange Linien. Feine Risse mit wenig Kontrast bleiben, breite Fehlstellen und abgerissene Ecken auch. Umgekehrt hält die Suche auch dünne helle Linien im Motiv für Risse, zum Beispiel eine Halskette, eine Paspel an der Uniform oder einen Zaun. Wenn so etwas verschwindet, den Regler zurücknehmen.
- **Staub und Kratzer** kann sehr kleine echte Einzelheiten mitnehmen, etwa Glanzlichter in den Augen. Bei Porträts eher niedrig einstellen und die Augen bei 100 % ansehen.
- **Helligkeit ausgleichen** kann nicht wissen, ob ein Helligkeitsverlauf vom Ausbleichen kommt oder zum Motiv gehört (heller Himmel oben, dunkler Boden unten). Bei sehr hellen Bildern schaltet es sich selbst ab.
- **Belichtung + Kontrast** ändert ein schon kontrastreiches Bild kaum. Sehr dunkle Bilder werden nur begrenzt heller, dafür danach den normalen Regler **Schatten** nehmen.
- Kontrast und Schärfe machen Knicke und Kratzer, die nicht repariert wurden, etwas sichtbarer.
- Die Reparaturen rechnen bei jedem neuen Reglerwert das ganze Bild neu. Bei großen Scans dauert das einige Sekunden.
- Abgestimmt sind die Werte an Abzügen, die mit 600 dpi gescannt wurden.
- **Gesichter (KI)** erfindet Details. Das Ergebnis sieht schärfer aus, zeigt aber nicht mehr genau das, was auf dem Abzug war. Für Bilder, bei denen es auf Echtheit ankommt, lass es aus.
- Für mehrere Bilder auf einmal geht es über Kopieren und Einfügen (Gruppe **Alte Fotos: SW-Scan, Reparatur, Gesichter**). Belichtung und Kontrast werden dabei für jedes Bild neu gemessen, weil nur die Stärke gespeichert wird.
