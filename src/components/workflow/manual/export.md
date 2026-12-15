# Export

Der Export schreibt aus deinem bearbeiteten Bild eine fertige Datei, zum Beispiel ein JPG. Das Original bleibt unverändert. Du findest den Export rechts im Panel **Export** (Taste E in der Bearbeitung) oder per Rechtsklick auf ein Bild über **Bild exportieren**.

## Was exportiert wird

- In der Bearbeitung: das offene Bild. Hast du im Filmstreifen mehrere Bilder markiert, werden alle markierten exportiert.
- In der Bibliothek: alle markierten Bilder.

Der Knopf unten im Panel zeigt, wie viele Bilder es sind. Darüber steht die geschätzte Dateigröße.

## In vier Schritten

1. **Format** wählen und bei Bedarf die Qualität einstellen.
2. **Zielort** und **Dateibenennung** festlegen.
3. Bei Bedarf **Bildgröße**, **Metadaten** und **Wasserzeichen** einstellen.
4. Auf den Export-Knopf klicken.

Bei einem einzelnen Bild mit benutzerdefiniertem Ordner fragt Raw-o-mat dann nach Ordner und Dateiname. Bei mehreren Bildern wählst du nur den Ordner. Raw-o-mat merkt sich den zuletzt benutzten Ordner. Einen laufenden Export kannst du abbrechen.

## Format

| Format | Hinweis |
|---|---|
| JPEG | Der Normalfall zum Weitergeben. Qualität 1 bis 100, Voreinstellung 90. |
| PNG | Verlustfrei, große Dateien. |
| TIFF | Zum Weiterbearbeiten in anderen Programmen, wahlweise 8 Bit oder 16 Bit. |
| WebP | Für das Internet, mit Qualitätsregler. |
| JPEG XL | Mit Qualitätsregler. Bei Qualität 100 verlustfrei. |
| AVIF | Für das Internet. |
| CUBE LUT | Speichert kein Bild, sondern die Farbwirkung deiner Bearbeitung als LUT-Datei. |

## Zielort

| Auswahl | Wirkung |
|---|---|
| Benutzerdefinierter Ordner | Du wählst den Ordner beim Export. |
| Ursprungsordner des Bildes | Die Datei landet neben dem Original. Im Feld **Unterordner** kannst du einen Unterordner angeben, zum Beispiel `final`. |

## Dateibenennung

Der Name entsteht aus einer Schablone. Die Voreinstellung ist `{original_filename}_edited`, aus `P1040001.RW2` wird damit `P1040001_edited.jpg`. Die Platzhalter fügst du mit den Knöpfen unter dem Feld ein.

| Platzhalter | Bedeutung |
|---|---|
| `{original_filename}` | Name der Originaldatei ohne Endung |
| `{original_filename_number}` | Nur die Ziffern am Ende des Originalnamens, bei `P1040001` also `1040001` |
| `{sequence}` | Laufende Nummer innerhalb dieses Exports, mit führenden Nullen |
| `{YYYY}` `{MM}` `{DD}` | Jahr, Monat, Tag der Aufnahme |
| `{hh}` `{mm}` `{ss}` | Stunde, Minute, Sekunde der Aufnahme |

Bei mehreren Bildern sollte die Schablone einen der ersten drei Platzhalter enthalten, damit jede Datei einen eigenen Namen bekommt. Der Export einer virtuellen Kopie bekommt zusätzlich `_VC01`, `_VC02` und so weiter angehängt.

## Bildgröße

- **In Rahmen einpassen** verkleinert das Bild auf eine Pixelzahl für die lange Kante, die kurze Kante, die Breite oder die Höhe. **Nicht vergrößern** verhindert, dass kleine Bilder aufgeblasen werden.
- **Rahmen hinzufügen** legt einen farbigen Rand um das Bild, die Stärke in Prozent.
- **Auf Seitenverhältnis erweitern** füllt das Bild mit einer Hintergrundfarbe auf ein festes Seitenverhältnis auf, zum Beispiel 1:1, ohne etwas abzuschneiden.

## Metadaten und Wasserzeichen

- **Mit Metadaten speichern** schreibt Kameradaten und Aufnahmedatum in die Datei. Mit **GPS-Daten entfernen** bleibt der Aufnahmeort draußen.
- **Wasserzeichen hinzufügen** setzt ein Bild oder einen Text auf das Foto, mit Größe, Deckkraft und Rand.

## Erweitert

Unter **Erweitert** öffnet der Knopf **Exporteinstellungen** weitere Schalter:

| Einstellung | Wirkung |
|---|---|
| Farbraum | sRGB (Voreinstellung für fast alles), Display P3, Adobe RGB, ProPhoto RGB oder Rec. 2020 |
| Wenn Datei existiert | Beide behalten (_1, _2), Überschreiben, Überschreiben wenn geändert oder Überspringen |
| Ordnerstruktur beibehalten | Legt die Unterordner der Originale im Ziel nach |
| Dateizeitstempel aus EXIF-Aufnahmedatum setzen | Die Datei bekommt das Aufnahmedatum als Dateidatum |
| Original zusätzlich exportieren | Legt das Original dazu, wahlweise mit Zuschnitt und Belichtung |
| Masken als separate Dateien exportieren | Speichert jede Maske als eigene Datei |
| HDR-Ausgabe | Nur bei JPEG und JPEG XL, für HDR-Bildschirme |
| Auflösung (DPI) | Druckauflösung, die in die Datei geschrieben wird |

## Export-Vorgaben

Oben im Panel speicherst du deine Einstellungen als **Export-Vorgabe**, zum Beispiel „JPG voll“ und „JPG klein fürs Handy“. Mit den Knöpfen daneben legst du eine neue Vorgabe an, überschreibst die gewählte oder löschst sie. Die zuletzt benutzten Einstellungen merkt sich Raw-o-mat auch ohne Vorgabe.

## Abgrenzung zum Umzug

Der Export hat nichts mit dem [Umzug](#umzug) ins Archiv zu tun. Der Umzug kopiert deine Originale mit ihren Begleitdateien, der Export erzeugt neue, fertig gerechnete Bilder.
