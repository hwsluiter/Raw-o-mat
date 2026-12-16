# Dateien von Raw-o-mat

Raw-o-mat ändert nie eine Bilddatei. Alles, was es sich merkt, steht in eigenen Dateien. Hier steht, welche das sind und wo sie liegen.

## Neben jedem Bild

| Datei | Inhalt |
|---|---|
| `P1040001.RW2.rrdata` | Bearbeitung, Sterne, Ablehnen, Farbmarkierung, Schlagworte und die Ablageart |
| `P1040001.RW2.a1b2c3.rrdata` | dasselbe für eine virtuelle Kopie des Bildes |
| `P1040001.RW2.xmp` | Sterne, Farbmarkierung und Schlagworte als XMP, benannt wie bei darktable. Wird nur mit der Einstellung „XMP-Metadaten-Sync“ (Einstellungen → Allgemein) geschrieben |
| `P1040001.RW2.rrexif` | zwischengespeicherte Aufnahmedaten |

Diese Begleitdateien wandern beim Umzug mit ihrem Bild mit und werden bei einer Umbenennung (`_2`) mit umbenannt. Eine ältere XMP-Datei ohne Endung des Bildes (`P1040001.xmp`) wird weiter gelesen und weiter benutzt, solange sie zu diesem Bild gehört, und zieht mit dem RAW um.

Die Ablageart steht in der `.rrdata`-Datei als eigener Eintrag `rawOMatFiling` (Art `E` für Event oder `P` für Projekt, dazu der Name). Ohne diesen Eintrag gilt Standard. Sie ist kein Schlagwort und wird nicht in die XMP-Datei geschrieben. Ältere Dateien, in denen die Ablageart noch als Schlagwort `ablage:E:<Name>` oder `ablage:P:<Name>` steht, werden weiter gelesen; beim nächsten Setzen der Ablageart wird das alte Schlagwort entfernt.

Der Umzug liest Sterne aus beiden Quellen und nimmt den höheren Wert. Sterne, die du in darktable vergeben hast, zählen also auch dann, wenn der XMP-Sync aus ist.

## Bewertungen aus darktable

Ist der „XMP-Metadaten-Sync“ eingeschaltet, übernimmt Raw-o-mat aus einer vorhandenen darktable-XMP die Sterne, die Ablehnung und die Farbmarkierung. darktable speichert Farben in einem eigenen Feld, das seit dem Abgleich mit RapidRAW vom 15.12.2026 das Original selbst liest: Rot, Gelb, Grün, Blau und Lila entsprechen einander. Hat ein Bild in darktable mehrere Farben, zählt die erste Farbe der Liste, weil Raw-o-mat nur eine Farbe je Bild kennt.

Die Bearbeitung aus darktable (Belichtung, Module, Masken) übernimmt Raw-o-mat nicht, die Bilder öffnen sich unbearbeitet.

Mit eingeschaltetem Sync schreibt Raw-o-mat geänderte Sterne und Farben auch in die XMP-Datei zurück. Enthält die XMP-Datei schon das Farbfeld von darktable, wird die Farbe auch dort eingetragen. Ob darktable die geänderte Datei dann neu einliest, hängt von dessen Einstellungen ab und ist hier nicht getestet.

## Im Papierkorb-Ordner

`_rawomat_papierkorb.jsonl` merkt sich, wann welche Datei in den Papierkorb kam. Danach richtet sich die Frist. Lösche diese Datei nicht. Fehlt sie, beginnt die Frist für alle Dateien im Papierkorb neu.

## Im Benutzerprofil von Windows

Im Ordner `%APPDATA%\io.github.CyberTimon.RapidRAW\workflow` liegen:

| Datei | Inhalt |
|---|---|
| `workflow.json` | alle Workflow-Einstellungen mit allen Profilen |
| `importbuch_<Profil>.jsonl` | das Importbuch des Profils |
| `workflow.json.defekt` | Kopie einer unlesbaren Einstellungsdatei, falls das je vorkam |

Der Ordnername stammt noch von RapidRAW. Sichere diesen Ordner mit, wenn du den Rechner wechselst. Ohne Importbuch kennt Raw-o-mat keine importierten Bilder mehr. Du kannst es dann über **Bestände initialisieren** neu aufbauen, aber Bilder, die schon endgültig gelöscht sind, gelten danach wieder als neu.

## Was Raw-o-mat nie anfasst

- Die Speicherkarte: Sie wird nur gelesen.
- Videos und alle Dateien, die weder Bild noch Begleitdatei sind. Der Umzug nennt sie als „fremde Dateien“ und lässt sie liegen.
