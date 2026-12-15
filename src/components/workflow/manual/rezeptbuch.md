# Rezeptbuch

Das Rezeptbuch gibt einem ganzen Ordner oder einer SD-Karte in einem Durchgang einen Film-Look. Die Ergebnisse landen als JPEG im Unterordner **GRADED**, die Originale werden nur gelesen. Es ist für die Pentax K20D abgestimmt. Du startest es im Programm aus dem Culling-Menü oder ohne Programmfenster über das Startfenster `Rezeptbuch starten.cmd`.

## Aufbau eines Rezepts

Ein Rezept besteht aus bis zu drei Schichten:

| Schicht | Aufgabe | Vorhanden |
|---|---|---|
| Kamera-Basis | Gleicht die Kamera auf einen gemeinsamen Ausgangspunkt an. | Pentax K20D (noch neutral) |
| Film | Der eigentliche Look: Farbtabelle (LUT) oder Reglerwerte. | fünf Filme |
| Jahrzehnt | Legt darüber, wie ein Abzug aus der Zeit heute aussieht: Farbstich, flaue Schatten, Korn, dunkle Ecken. | sechs Jahrzehnte, wahlweise |

Für eine weitere Kamera braucht es nur eine neue Kamera-Basis. Filme und Jahrzehnte gelten für alle Kameras.

## Aufnehmen mit der K20D

Nimm **RAW+JPEG** auf. Das Rezept rechnet mit dem RAW, und das RAW ist vom Bildstil der Kamera unabhängig. Als feste Grundeinstellung passt der Bildstil **Natürlich** mit allen Reglern auf 0, gespeichert auf **USER**.

| Film | Wirkung | Bildstil an der K20D |
|---|---|---|
| `negativ-warm` | Warmes, weiches Farbnegativ. | Natürlich, alles 0 |
| `negativ-pastell` | Helle, kühle Pastelltöne. | Natürlich, alles 0 |
| `portraet-weich` | Sanfte Hauttöne, wenig Kontrast. | Natürlich oder Porträt |
| `dia-kraeftig` | Satte Farben, harter Kontrast. | Leuchtend, Sättigung +1, Kontrast +1 |
| `schwarzweiss-koernig` | Kontrastreiches Schwarzweiß mit Korn. | Monochrom, Filter Gelb oder Orange, Kontrast +1 |

Der Bildstil an der Kamera ändert nur das Kamera-JPEG und die Anzeige, nicht das Ergebnis des Rezepts.

## Die Jahrzehnte

| Jahrzehnt | Wirkung |
|---|---|
| `1930er-silber` | Schwarzweißabzug mit warmem Papierton, grobem Korn und dunklen Ecken. |
| `1950er-abzug` | Früher Farbabzug: gedämpfte Farben, gelbliches Papier. |
| `1960er-dia` | Gealtertes Dia: Farben kippen ins Rötliche. |
| `1970er-verblasst` | Verblasster Abzug aus dem Album: flaue Schatten, Gelb-Orange-Stich. |
| `1980er-abzug` | Bunter Abzug vom Schnelllabor, leichter Magentastich. |
| `1990er-kompakt` | Abzug aus der Kompaktkamera: kühle, grünliche Schatten. |

Die Jahrzehnt-Looks sind freie Nachempfindungen. Sie beruhen auf keinem bestimmten Foto.

## Fertige Kamera-JPEGs

Hast du nur das JPEG aus der Kamera, geht das Rezeptbuch auch damit. Für die drei Filme mit Farbtabelle (`negativ-warm`, `negativ-pastell`, `portraet-weich`) gibt es dafür je eine eigene Farbtabelle für JPEGs.

Der Grund: Die Farbtabellen der Filme erwarten Helligkeiten, wie sie im RAW stehen. Ein Kamera-JPEG hat aber schon die Kontrastkurve der Kamera: dunkle Töne sind abgesenkt, helle gestaucht. Legt man den Film direkt darüber, wird der Kontrast doppelt angewendet. Das Bild wirkt zu kräftig, und große dunkle Flächen laufen in das bläuliche Schwarz des Films.

Die JPEG-Farbtabelle nimmt deshalb zuerst die Kontrastkurve der K20D zurück und wendet dann denselben Film an. Zusätzlich nimmt sie in den tiefsten Schatten einen Teil des Blaustichs heraus. Das Ergebnis aus dem JPEG liegt damit nah am Ergebnis aus dem RAW. Du musst nichts einstellen: Das Rezeptbuch nimmt für JPEGs von selbst die passende Tabelle.

Das RAW bleibt die bessere Quelle. Im JPEG sind ausgebrannte Lichter und zugelaufene Schatten verloren, und der Bildstil der Kamera steckt schon im Bild. `dia-kraeftig` und `schwarzweiss-koernig` haben keine Farbtabelle und arbeiten bei RAW und JPEG mit denselben Reglerwerten.

## Im Programm

1. Öffne rechts das **Culling-Menü** und klicke im Abschnitt **Rezeptbuch** auf **Filmrezept auf Ordner …**.
2. Als Bilderordner ist der Ordner vorgeschlagen, der gerade in der Bibliothek offen ist. Mit **Ordner wählen** nimmst du einen anderen, zum Beispiel die Speicherkarte.
3. Wähle **Film** und, wenn du magst, ein **Jahrzehnt**. Darunter steht kurz, wie der Look wirkt.
4. **Quelle**: „RAW, sonst JPEG“ nimmt bei RAW+JPEG das RAW und rechnet ein JPEG nur, wenn es kein RAW dazu gibt. Du kannst auch nur RAW oder nur Kamera-JPEG wählen.
5. **Belichtung** hellt alle Bilder des Laufs auf oder dunkelt sie ab. Doppelklick setzt sie auf 0.
6. Das Fenster zeigt vorher, wie viele Bilder zu entwickeln sind und wie viele schon fertig sind. **Entwickeln** startet den Lauf, **Abbrechen** hält ihn an.
7. Am Ende öffnet **Ergebnis öffnen** den Ordner mit den fertigen Bildern in der Bibliothek.

Im Programm werden die Originale direkt gelesen, ohne Zwischenordner. Geschrieben wird nur in `GRADED`. Schon entwickelte Bilder werden übersprungen, nichts wird überschrieben.

## Einen Ordner rechnen

Das Skript liegt im Quellordner von Raw-o-mat unter `rezeptbuch`. Öffne dort die PowerShell.

Am einfachsten startest du mit einem Doppelklick auf **Rezeptbuch starten.cmd**. Es öffnet sich ein kleines Fenster: Bilderordner wählen, Film wählen, Jahrzehnt wählen (oder ohne), dann **Entwickeln**. Am Ende öffnet sich der Ordner `GRADED` mit den Ergebnissen.

Wer lieber tippt, nimmt die PowerShell:

1. Alle Rezepte anzeigen: `.\Rezeptbuch.ps1 -Liste`
2. Nur Film: `.\Rezeptbuch.ps1 -Ordner "D:\DCIM" -Film negativ-warm`
3. Film und Jahrzehnt: `.\Rezeptbuch.ps1 -Ordner "D:\DCIM" -Film negativ-warm -Jahrzehnt 1970er-verblasst`

Meldet Windows, dass Skripte gesperrt sind, starte so: `powershell -ExecutionPolicy Bypass -File .\Rezeptbuch.ps1 -Liste`

Das Ergebnis liegt in `GRADED\<Rezept>` im gewählten Ordner. Bilder, die aus einem Kamera-JPEG entwickelt sind, liegen daneben in `GRADED\<Rezept>_aus-jpeg`. So kannst du dasselbe Bild aus RAW und aus JPEG vergleichen. Die Dateien heißen wie das Original mit dem Zusatz `_edited` und der Endung `.jpeg`. Aufnahmedaten bleiben erhalten.

## Was das Skript genau tut

- Es sucht alle Bilder im Ordner und seinen Unterordnern. Den Ordner **GRADED** lässt es aus.
- Gibt es zu einem Bild RAW und JPEG, nimmt es das RAW. Mit `-Quelle JPEG` oder `-Quelle RAW` legst du es fest.
- Es kopiert die Bilder in einen Zwischenordner und rechnet nur auf den Kopien. Danach leert es den Zwischenordner.
- Bilder, die für dieses Rezept schon gerechnet sind, lässt es aus. Ein zweiter Lauf rechnet nur Neues.
- Reicht der Platz im Zwischenordner nicht, bricht es vorher ab. Mit `-Zwischenordner "S:\Temp"` wählst du einen anderen Ort.
- RAW-Dateien und fertige JPEGs rechnet es in zwei getrennten Durchgängen. Kamera-JPEGs bekommen ihre eigene Farbtabelle aus dem Ordner `luts-jpeg`, siehe „Fertige Kamera-JPEGs“.
- Mit `-Belichtung 0.5` hellst du alle Bilder des Laufs um eine halbe Blende auf, mit `-Belichtung -0.5` dunkelst du sie ab.
- Liegt das Programm nicht unter `C:\rapidraw\app\RapidRAW.exe`, gib es mit `-Programm` an.

## Herkunft und Lizenzen

Die Filme `negativ-warm`, `negativ-pastell` und `portraet-weich` benutzen Farbtabellen aus spektrafilm von Andrea Volpato (CC BY-SA 4.0), die RapidRAW mitliefert. Die JPEG-Farbtabellen im Ordner `rezeptbuch\luts-jpeg` sind daraus abgeleitet (Kontrastkurve der Kamera zurückgenommen, tiefste Schatten teilweise entfärbt) und stehen ebenfalls unter CC BY-SA 4.0. Die übrigen Rezepte und alle Jahrzehnte sind eigene Reglerwerte. Die genaue Liste steht in `rezeptbuch\CREDITS.md`.

## Stand

Die JPEG-Farbtabellen sind am 15.12.2026 an vier Bildpaaren der K20D (Kamera-JPEG gegen RAW-Ergebnis) abgestimmt und mit dem Rechenkern von Raw-o-mat geprüft. Im Programm unter Windows sind sie noch nicht ausprobiert. Sie gelten für JPEGs im Bildstil der Testbilder; ein sehr kräftiger Bildstil an der Kamera bleibt im Ergebnis sichtbar.

Die Werte sind an sieben K20D-Bildern (DNG mit Kamera-JPEG) abgestimmt. Bei „Negativ warm“ rutscht Gelb noch nach Orange, und die Jahrzehnte 1960er und 1980er färben Weiß leicht rosa bzw. flieder.
