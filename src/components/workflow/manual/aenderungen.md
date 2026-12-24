# Stand des Handbuchs

Dieses Handbuch wird mit jeder Änderung an Raw-o-mat nachgeführt. Hier steht, was sich wann geändert hat.

## 24.12.2026, Export: 300 dpi als Standard

- Im Export ist jetzt 300 dpi voreingestellt statt 96. Die Zahl ist nur ein Vermerk in der Datei für Druck- und Layoutprogramme, Pixelzahl und Qualität ändern sich dadurch nicht.
- Hat sich Raw-o-mat deine letzte Export-Einstellung mit 96 gemerkt, steht dort weiter 96. Trage einmal 300 ein, danach bleibt es dabei.

## 24.12.2026, Grafikkarte fällt aus: von selbst zurück

- Steigt die Grafikkarte im Betrieb aus, rechnete Raw-o-mat bisher bis zum Neustart auf einem langsamen Software-Ersatz von Windows weiter. Export und Vorschau dauerten dann ein Vielfaches. Raw-o-mat sucht die Grafikkarte jetzt von selbst wieder, sechsmal mit wachsenden Pausen ab fünf Sekunden.
- Kapitel [Fragen und Fehler](#fehler) um den Abschnitt „Export und Vorschau sind plötzlich sehr langsam“ ergänzt.

## 24.12.2026, Bildstile: Rahmen und Vorschaubilder

- Der angewendete Bildstil ist im Vorgaben-Panel jetzt umrahmt, auch nach dem erneuten Öffnen des Bildes. Ein Klick auf den umrahmten Bildstil nimmt ihn wieder weg.
- Die kleinen Vorschaubilder blieben manchmal als Ladekreis stehen, wenn das Bild noch lud. Raw-o-mat versucht es jetzt von selbst weiter.
- Neues Bild-Symbol oben im Vorgaben-Panel: Vorschaubilder aus- und einschalten.
- Kapitel [Bildstile](#bildstile) ergänzt.
- **Sprache**: Raw-o-mat startet jetzt auf Deutsch. Beim ersten Start des neuen Baus wird die Oberfläche einmalig auf Deutsch umgestellt. Stellst du danach unter **Einstellungen** eine andere Sprache ein, bleibt sie erhalten.
- **Deutsche Texte**: Englische Reste sind übersetzt, zum Beispiel Farbabstimmung (vorher Color Grading), Tonwertabbildung (vorher Tonemapper), Vorgabe statt Preset und der Reiter **Arbeitsablauf** in den Einstellungen. Tasten heißen wie auf der deutschen Tastatur: Strg, Umschalt, Leertaste, Entf. Die Anrede ist überall „du“.
- In Titelzeile und Startseite steht jetzt **Raw-o-mat**. Der Hinweis auf neue Versionen ist abgeschaltet, weil er auf das Original RapidRAW zeigte und dessen Installation Raw-o-mat ersetzt hätte.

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
