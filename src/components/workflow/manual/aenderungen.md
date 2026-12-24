# Stand des Handbuchs

Dieses Handbuch wird mit jeder Änderung an Raw-o-mat nachgeführt. Hier steht, was sich wann geändert hat.

## 24.12.2026, Alte Fotos: Gesichter (KI)

- Neue Gruppe **Gesichter (KI)** im Abschnitt **Alte Fotos**: Knopf **Gesichter verbessern**, Regler **Gesichter Stärke**, eigenes Auge zum Ein- und Ausschalten.
- Nur für große, aufrecht stehende Gesichter (ab etwa 150 Pixel Breite). Die KI erfindet Details.
- Die Modelldateien werden nicht geladen, sie müssen im Modellordner liegen.
- Geprüft an den zehn Scans mit dem Rechenteil des Programms, im Programm unter Windows noch nicht getestet.
- Kapitel [Alte Fotos](#alte-fotos) ergänzt.

## 24.12.2026, Alte Fotos: SW-Scans verbessern und reparieren

- Neue Gruppe **SW-Scan verbessern** im Abschnitt **Alte Fotos**: Knopf **Belichtung + Kontrast**, Knopf **Schärfe**, Tönung **Original**, **Neutral** oder **Sepia**.
- Neue Gruppe **Reparatur**: **Rand + Schiefstand**, **Staub und Kratzer**, **Risse und Knicke**, **Papierstruktur glätten**, **Helligkeit ausgleichen**, dazu **Alles reparieren**.
- Abgestimmt an zehn gescannten Schwarzweißfotos. Im Programm unter Windows noch nicht getestet.
- Neues Kapitel: [Alte Fotos](#alte-fotos).

## 20.12.2026, Rotstich entfernen

- Neuer Knopf **Rotstich entfernen** für verblasste Abzüge und Dias aus den 70er und 80er Jahren. Er misst das Bild und rechnet den Farbstich je Farbkanal heraus. Dazu zwei Regler: Stärke und Mitteltöne.
- 24.12.2026: An drei echten Abzügen geprüft. Der volle Mittelton-Ausgleich machte sie zu kühl, deshalb steht der Regler Mitteltöne nach dem Klick jetzt auf 70 statt 100.
- 24.12.2026: Der Knopf ist aus **Farbe**, **Weißabgleich** in einen eigenen Abschnitt **Alte Fotos** (unter **Effekte**) umgezogen. Dort sollen auch weitere Werkzeuge für alte Scans ihren Platz bekommen.
- Im Programm unter Windows ist der Knopf an einem normalen JPG getestet, der neue Abschnitt noch nicht.
- Neues Kapitel: [Rotstich entfernen](#rotstich).

## 15.12.2026, Abgleich mit RapidRAW

- Raw-o-mat beruht jetzt auf dem RapidRAW-Stand vom 15.12.2026 (vorher 30.11.2026). Neu vom Original sind unter anderem ein Verlauf-Menü und die Fotobibliothek mit Alben und Schlagworten.
- **XMP-Dateien**: Die Benennung wie bei darktable (`P1040001.RW2.xmp`) macht das Original jetzt selbst. Die eigene Raw-o-mat-Regel dafür ist entfallen.
- **Ablageart**: steht jetzt als eigener Eintrag in der `.rrdata`-Datei statt als Schlagwort, siehe „Dateien von Raw-o-mat“.
- **Velvia** und die mitgelieferten Bildstile arbeiten wie bisher, sind im Programmcode aber in eigene Dateien ausgelagert, damit künftige Abgleiche leichter werden.

## 15.12.2026, Bearbeitung zieht zur Archivkopie, Doppel-Import-Schutz nachgeprüft

- **Umzug**: Ist ein Bild im Eingang bearbeitet und liegt schon im Archiv, wandert die Bearbeitung zur Archivkopie. Bisher ging sie mit der Eingangsdatei in den Papierkorb. Sind beide bearbeitet, fragt Raw-o-mat nach dem Umzug, welche Bearbeitung gelten soll. Siehe [Umzug](#umzug).
- **darktable**: Mit eingeschaltetem XMP-Sync werden jetzt auch die Farbmarkierungen aus darktable-XMPs gelesen. Das macht seit dem Abgleich das Original selbst. Siehe [Dateien von Raw-o-mat](#dateien).
- **Papierkorb**: Liegt dort schon eine Datei gleichen Namens, bekommen Bild und Begleitdateien jetzt dieselbe Nummer (`P1_2.DNG` und `P1_2.DNG.rrdata`). So passt die Bearbeitung beim Zurückholen von Hand zum Bild.
- **Import**: Besteht ein Import nur aus schon bekannten Bildern, steht im Prüfbericht „Nichts kopiert“ statt „0 von 0 Dateien fehlerfrei“.
- **Umzug**: Steigt eine Archivkopie auf, ziehen jetzt auch die Bearbeitungen ihrer virtuellen Kopien mit.

- **Import**: Ein Bild, dessen Inhalt das Importbuch schon kennt, wird gar nicht erst kopiert. Bisher wurde es kopiert und gleich wieder entfernt. Das spart Zeit, vor allem bei Karten mit vielen alten Bildern.
- Der Schutz ist jetzt mit festen Testläufen abgesichert: zweiter Import derselben Karte, umbenannte Datei mit bekanntem Inhalt, zwei gleiche Dateien auf einer Karte, Bild schon ins Archiv umgezogen, Bild im Papierkorb, abgebrochener Import.

## 15.12.2026, Malstil nach Vorlage

- Neuer Abschnitt **Malstil nach Vorlage** im Bereich **Effekte**: Ein KI-Modell auf deinem Rechner malt das Foto mit den Pinselstrichen eines Vorlagenbildes. Regler: Stärke, Farben Gemälde ↔ Foto, Strichgröße, Ausschnittgröße, Motivtreue.
- Die Modelldatei (rund 93 MB) lädt Raw-o-mat beim ersten Benutzen herunter.
- Neues Kapitel: [Malstil nach Vorlage](#malstil).

## 10.12.2026, Objektivdatenbank

- **Alle Objektive durchsuchen**: Textsuche über die ganze Objektivdatenbank in den Einstellungen unter „Meine Objektive“, Treffer lassen sich mit einem Klick übernehmen.
- **Objektivdatenbank aktualisieren**: holt den aktuellen Stand von Lensfun und zeigt die neuen Objektive und Kameras. Ohne Neustart.
- Neues Kapitel: [Objektivkorrektur](#objektivkorrektur).

## 09.12.2026, Rezeptbuch im Programm

- **Rückgängig**: Schnelle Änderungen an einem Regler werden weiter zu einem Schritt zusammengefasst. Ein anderer Regler beginnt jetzt aber immer einen neuen Schritt.
- **Bibliothek**: Esc im Menü der Ansichtsoptionen schließt nur das Menü und springt nicht mehr zum Startbildschirm.
- **Bildstile und Effekte**: Ein Bildstil entfernt jetzt Effekt-Farbtabelle und Retro-Palette, ein Effekt entfernt Vignette, Korn und Schwarzweiß des vorherigen Effekts. Die mitgelieferten Vorgaben werden beim ersten Start einmal auf diesen Stand gebracht; gelöschte bleiben gelöscht.
- **Farbe**: „Zurücksetzen“ setzt auch die Velvia-Regler zurück. Velvia wird jetzt auch beim Kopieren und in eigenen Vorgaben mitgenommen.
- **Effekte**: Der Regler „Stärke“ einer Vorgabe ändert bei Retro-Paletten, Halbton und Raster nicht mehr die Art des Effekts. „Aerochrome-Look“ färbt jetzt auch gelbgrünes Laub rot, „Solarisation“ kehrt schon ab hellem Mittelgrau um.
- **Rezeptbuch**: Ergebnisse aus Kamera-JPEGs liegen jetzt in einem eigenen Ordner `<Rezept>_aus-jpeg`. „Abbrechen“ meldet sich als abgebrochen statt als Fehler. Nach einem Lauf verschwindet die Fertig-Meldung, sobald du etwas anderes wählst.
- **Rezeptbuch**: Eigener Abschnitt im Culling-Menü mit Fenster für Ordner, Film, Jahrzehnt, Quelle und Belichtung. Zeigt vorher, wie viele Bilder zu entwickeln sind, und rechnet ohne Skript.
- **Rezeptbuch**: Neues Startfenster (Doppelklick auf `Rezeptbuch starten.cmd`) für Ordner, Film und Jahrzehnt. Die drei Farbnegativ-Filme unterscheiden sich deutlicher, die Jahrzehnte 1960er, 1970er, 1980er und 1990er sind nachgestellt.

## 08.12.2026, Rezeptbuch

- Neuer Ordner `rezeptbuch` im Quellordner: fünf Film-Rezepte und sechs Jahrzehnt-Looks für die Pentax K20D, dazu das Skript `Rezeptbuch.ps1`. Es rechnet einen ganzen Ordner und legt die Ergebnisse in **GRADED** ab.
- Am Programm selbst ändert sich nichts.
- Neues Kapitel: [Rezeptbuch](#rezeptbuch).

## 08.12.2026, Retro-Paletten

- 20 neue Vorgaben im Ordner **Effekte**: Pop-Art-Raster, Glitch, Ölfarbe, Light Leak sowie Game Boy grün und grau, alle sechs CGA-Paletten, EGA mit 16 Farben, Hercules in grün, bernstein und weiß, 1 Bit schwarzweiß, Halbton schwarzweiß und farbig, Röhrenmonitor.
- Neue Regler im Bereich **Effekte**, Abschnitt **Verpixeln**: Retro-Palette oder Raster, Auflösung (Kästchen), Raster-Stärke.
- Kapitel [Effekt-Stile](#effekte) um den Abschnitt Retro-Paletten ergänzt.

## 08.12.2026, Effekt-Stile

- Neuer Ordner **Effekte** im Vorgaben-Panel mit 19 Effekt-Stilen: Posterisation, Teilfarbe in vier Farben, Spielzeugkamera, Cross-Processing, Bleach Bypass, Aerochrome-Look, Purple, Redscale, Zweifarben-Film, Wärmebild, Cyanotypie, Solarisation und Pop-Art in vier Varianten.
- Die Farbtabellen dazu erzeugt Raw-o-mat beim Start selbst im LUT-Ordner.
- Neues Kapitel: [Effekt-Stile](#effekte).

## 07.12.2026, Korrekturen nach der Code-Prüfung

- **Papierkorb leeren** löscht nur noch Dateien, deren Frist nachweislich abgelaufen ist. Dateien, die Raw-o-mat nicht selbst in den Papierkorb gelegt hat, bekommen ihre Frist ab dem ersten Sehen.
- **Umzug**: Zeitablage und Projekte gelten als getrennte Bereiche. Ein Bild, das schon in einem Projekt liegt, wird trotzdem in die Zeitablage kopiert und umgekehrt. „Bild schon im Archiv“ greift nur, wenn die Archivkopie wirklich Byte für Byte gleich ist.
- **Umzug**: Bearbeitungen virtueller Kopien ziehen mit ihrem Bild um. Bild und Begleitdateien landen im selben Papierkorb-Ordner.
- **Import**: Ein von Hand angehaktes Bild wird immer kopiert. Endgültig gelöschte Bilder lassen sich wieder importieren.
- **Bestände initialisieren** bricht ab, wenn ein Scan-Ordner nicht erreichbar ist.
- **Duplikate**: Vor dem Aussortieren wird noch einmal geprüft, ob die Dateien identisch sind.
- Neue Kapitel: Erster Testlauf, Tasten, Dateien von Raw-o-mat, Fragen und Fehler.

## 07.12.2026, erste Fassung

Import, Bewerten, Ablagearten, Umzug, Papierkorb, Bestand und Duplikate, Einstellungen, Profile.
