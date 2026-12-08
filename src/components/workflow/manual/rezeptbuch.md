# Rezeptbuch

Das Rezeptbuch gibt einem ganzen Ordner oder einer SD-Karte in einem Durchgang einen Film-Look. Die Ergebnisse landen als JPEG im Unterordner **GRADED**, die Originale werden nur gelesen. Es ist für die Pentax K20D abgestimmt und läuft vorerst als Skript außerhalb des Programmfensters.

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

## Einen Ordner rechnen

Das Skript liegt im Quellordner von Raw-o-mat unter `rezeptbuch`. Öffne dort die PowerShell.

Am einfachsten startest du mit einem Doppelklick auf **Rezeptbuch starten.cmd**. Es öffnet sich ein kleines Fenster: Bilderordner wählen, Film wählen, Jahrzehnt wählen (oder ohne), dann **Entwickeln**. Am Ende öffnet sich der Ordner `GRADED` mit den Ergebnissen.

Wer lieber tippt, nimmt die PowerShell:

1. Alle Rezepte anzeigen: `.\Rezeptbuch.ps1 -Liste`
2. Nur Film: `.\Rezeptbuch.ps1 -Ordner "D:\DCIM" -Film negativ-warm`
3. Film und Jahrzehnt: `.\Rezeptbuch.ps1 -Ordner "D:\DCIM" -Film negativ-warm -Jahrzehnt 1970er-verblasst`

Meldet Windows, dass Skripte gesperrt sind, starte so: `powershell -ExecutionPolicy Bypass -File .\Rezeptbuch.ps1 -Liste`

Das Ergebnis liegt in `GRADED\<Rezept>` im gewählten Ordner. Die Dateien heißen wie das Original mit dem Zusatz `_edited` und der Endung `.jpeg`. Aufnahmedaten bleiben erhalten.

## Was das Skript genau tut

- Es sucht alle Bilder im Ordner und seinen Unterordnern. Den Ordner **GRADED** lässt es aus.
- Gibt es zu einem Bild RAW und JPEG, nimmt es das RAW. Mit `-Quelle JPEG` oder `-Quelle RAW` legst du es fest.
- Es kopiert die Bilder in einen Zwischenordner und rechnet nur auf den Kopien. Danach leert es den Zwischenordner.
- Bilder, die für dieses Rezept schon gerechnet sind, lässt es aus. Ein zweiter Lauf rechnet nur Neues.
- Reicht der Platz im Zwischenordner nicht, bricht es vorher ab. Mit `-Zwischenordner "S:\Temp"` wählst du einen anderen Ort.
- RAW-Dateien und fertige JPEGs rechnet es in zwei getrennten Durchgängen. Die Farbtabellen der Filme sind für RAW gedacht. Auf einem Kamera-JPEG wirken sie kräftiger und weniger genau.
- Mit `-Belichtung 0.5` hellst du alle Bilder des Laufs um eine halbe Blende auf, mit `-Belichtung -0.5` dunkelst du sie ab.
- Liegt das Programm nicht unter `C:\rapidraw\app\RapidRAW.exe`, gib es mit `-Programm` an.

## Herkunft und Lizenzen

Die Filme `negativ-warm`, `negativ-pastell` und `portraet-weich` benutzen Farbtabellen aus spektrafilm von Andrea Volpato (CC BY-SA 4.0), die RapidRAW mitliefert. Die übrigen Rezepte und alle Jahrzehnte sind eigene Reglerwerte. Die genaue Liste steht in `rezeptbuch\CREDITS.md`.

## Stand

Alle Werte sind Startwerte und noch nicht mit Testbildern der K20D abgestimmt. Ein eigener Bereich im Programmfenster folgt, wenn die Rezepte gefallen.
