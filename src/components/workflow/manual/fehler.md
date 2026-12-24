# Fragen und Fehler

## Import

- **„Quelle nicht gefunden“**: Die Karte steckt nicht oder hat einen anderen Laufwerksbuchstaben. Wähle die Quelle über das Ordner-Symbol neu.
- **Im neuen Namen fehlt das Kamera-Kürzel**: Die Kamera ist noch unbekannt oder das Bild hat keinen Kameranamen in den EXIF-Daten. Trage in der Liste oben das Kürzel ein, der Name ändert sich sofort.
- **Datum `0000-00-00` im Namen**: Das Bild hat weder ein Aufnahmedatum noch ein lesbares Dateidatum. Importiere es einzeln und benenne es von Hand.
- **Ein Bild steht als „schon importiert“ da, ich will es aber noch einmal**: Setze das Häkchen von Hand. Ein angehaktes Bild wird immer kopiert.
- **„… Dateien mit gleichem Inhalt waren schon im Importbuch“**: Auf der Karte lag dasselbe Bild unter anderem Namen. Es wurde nicht doppelt abgelegt.
- **Rote Liste im Prüfbericht**: Die Kopie stimmt nicht mit der Karte überein oder ließ sich nicht schreiben. **Fehlerhafte neu kopieren** wiederholt nur diese Dateien. Bleibt es rot, prüfe Karte, Kartenleser und freien Platz.

## Bewerten und Ablageart

- **S, E oder P tun nichts**: Die Tasten gelten nur in der Bibliothek, und nur, wenn ein Bild aktiv oder markiert ist. Solange der Cursor in einem Textfeld steht oder ein Dialog offen ist, reagieren sie nicht.
- **Das Projekt-Menü ist leer**: Lege Projekte unter Einstellungen → Workflow → Ablagearten an.
- **Ein Event-Name fehlt im Menü**: Es werden höchstens neun gemerkt. Mit 0 gibst du ihn neu ein.
- **Der Tooltip am Stern zeigt etwas anderes als erwartet**: Er liest die Regeltabelle des aktiven Profils. Prüfe, welches Profil oben im Culling-Menü gewählt ist.

## Vorschaubilder

**Die Vorschaubilder laden langsam.** Für ein unbearbeitetes RAW nimmt Raw-o-mat das JPG, das die Kamera in die RAW-Datei eingebettet hat. Das geht schnell. Entwickelt wird das RAW für das Vorschaubild nur in diesen Fällen:

- Das Bild ist schon bearbeitet oder hat einen Bildstil.
- Unter Einstellungen → Verarbeitung ist **RAW für Vorschaubilder immer decodieren** eingeschaltet.
- In der Datei steckt gar kein brauchbares JPG.

**Das Vorschaubild sieht anders aus als das geöffnete Bild.** Das eingebettete JPG zeigt den Look der Kamera, zum Beispiel Schwarzweiß, wenn du so fotografiert hast. Sobald du das Bild bearbeitest, wird das Vorschaubild aus dem RAW neu erzeugt. Willst du das immer, schalte **RAW für Vorschaubilder immer decodieren** ein.

**Vorschaubilder der Sony A100 sind unscharf.** Die A100 bettet nur ein kleines JPG mit 640 × 480 Pixeln ein. Raw-o-mat nimmt es trotzdem, weil es viel schneller geht. Nach der ersten Bearbeitung ist das Vorschaubild scharf.

## Umzug

- **Der Knopf ist grau**: Öffne zuerst einen Ordner, meist den Monatsordner im Eingang. Alben lassen sich nicht umziehen.
- **„Nichts umzuziehen“**: Im Ordner oder in der Auswahl ist nichts bewertet.
- **„Umzug starten“ bleibt grau**: Oben steht noch eine Frage zu einem Event-Ordner. Wähle erst eine Antwort.
- **Bilder bleiben im Eingang**: Unbewertete Gruppen bleiben immer. Gruppen mit Kopierfehler bleiben ebenfalls, damit nichts verloren geht. Starte den Umzug einfach noch einmal, schon kopierte Dateien werden erkannt und übersprungen.
- **„Ziel existiert bereits“ oder „Kopie fehlerhaft“**: Raw-o-mat überschreibt nie und prüft jede Kopie. Die Gruppe bleibt im Eingang. Prüfe den freien Platz auf dem Ziellaufwerk und starte neu.
- **Ordner `_ohne_Datum`**: Das Bild hat kein Datum im Namen und keines in den EXIF-Daten. Raw-o-mat kann den Monat nicht bestimmen und sammelt solche Bilder dort.
- **Eine Datei heißt plötzlich `…_2`**: Im Ziel lag schon eine Datei mit demselben Namen, aber anderem Inhalt. Beide bleiben erhalten, das Ergebnis nennt sie.
- **„Fremde Dateien im Ordner“**: Videos, Textdateien und Ähnliches. Raw-o-mat lässt sie liegen.

## Papierkorb

- **„Endgültig löschen“ ist grau**: Keine Datei ist älter als die Frist.
- **Alte Dateien im Papierkorb werden nicht gelöscht**: Dateien, die nicht von Raw-o-mat in den Papierkorb gelegt wurden, kennt es erst ab dem Tag, an dem es sie zum ersten Mal sieht. Ab dann läuft ihre Frist.
- **Ich brauche ein Bild aus dem Papierkorb zurück**: Verschiebe es im Windows-Explorer samt Begleitdateien an seinen Platz. Bis zum Leeren geht nichts verloren.

## Bestand und Duplikate

- **„Ordner nicht erreichbar“**: Ein Scan-Ordner fehlt, meist ist das Laufwerk nicht angeschlossen. Raw-o-mat bricht dann lieber ab, als alle Bilder dieses Ordners für verschwunden zu halten.
- **„Scan läuft bereits“**: Warte, bis der laufende Scan fertig ist, oder brich ihn ab.
- **„Keine Duplikate gefunden“ direkt nach der Installation**: Lass zuerst die Bestände initialisieren.
- **„Nicht mehr identisch, behalten“**: Zwischen Suche und Anwenden hat sich eine der Dateien geändert. Raw-o-mat lässt sie liegen. Suche die Duplikate neu.

## Einstellungen

- **Alle Einstellungen sind auf dem Anfangsstand**: Die Datei `workflow.json` war unlesbar. Raw-o-mat hat sie als `workflow.json.defekt` aufbewahrt (siehe [Dateien von Raw-o-mat](#dateien)).
- **Änderungen wirken nicht**: Sie gelten erst nach **Speichern**, und nur für das aktive Profil.

## Das X-Touch reagiert nicht

Die LEDs am Gerät gehen an, aber in Raw-o-mat passiert nichts. Dann kommt meist schon in Windows nichts an. Auf diesem Rechner hat Windows 11 den neuen MIDI-Dienst (Windows MIDI Services). Prüfe:

1. Ist darktable oder ein anderes MIDI-Programm offen? Schließen.
2. X-Touch ab- und wieder anstecken, etwa 30 Sekunden warten.
3. In der Registry unter `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Drivers32` dürfen für MIDI nur `midi = wdmaud.drv` und `midi1 = wdmaud2.drv` stehen. Ein zusätzlicher Eintrag wie `midi7 = wdmaud.drv` kann die Eingabe stören. Vorher sichern, dann entfernen und neu starten.

Ob Raw-o-mat das Gerät gefunden hat, steht in der Protokolldatei `app.log` (Zeilen mit „MIDI“).
