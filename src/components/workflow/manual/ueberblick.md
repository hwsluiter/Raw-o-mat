# Überblick

Raw-o-mat bringt deine Bilder von der Speicherkarte ins Archiv, ohne FastStone und ohne PowerShell-Skript. Der Weg hat vier Schritte, jeder einzeln auslösbar:

1. **Import** von Karte oder Kamera in den Eingang (`<Eingang>\JJJJ-MM`), mit Umbenennung, Doppelimport-Schutz und Prüfbericht.
2. **Bewerten** in der Culling-Ansicht: Sterne 0 bis 5 oder Ablehnen.
3. **Ablageart setzen** in der Sortieren-Ansicht: Standard (S), Event (E) oder Projekt (P).
4. **Umzug**: Plan anzeigen, bestätigen, kopieren, Originale in den Papierkorb, Ergebnis lesen.

Alles findest du im **Culling-Menü** in der rechten Leiste (Icon unter den Presets).

## Grundsätze

- Raw-o-mat kopiert, statt zu verschieben. Endgültig gelöscht wird nur über „Papierkorb leeren“ nach Ablauf der Frist.
- Nichts wird doppelt importiert. Die Karte wird nur gelesen, Raw-o-mat kann keine Karte formatieren.
- Nur Bilddateien (RAW und JPG), keine Videos.
- Bilddateien werden nie verändert. Bewertungen stehen in Begleitdateien. XMP-Dateien heißen wie bei darktable: `P1040001.RW2.xmp`.
- Alle Ordner, Regeln und Kürzel stellst du unter Einstellungen → Workflow ein.

## Erst testen

Starte mit dem Profil **Test**. Es zeigt auf `C:\Fototest` statt auf `M:`. Lege dort eine kleine „Karte“ an (`C:\Fototest\Karte\DCIM`) mit ein paar Bildpaaren und spiele den ganzen Weg einmal durch. Die Schritte stehen im Kapitel [Erster Testlauf](#erster-testlauf).

## Wo du was findest

- Filmrezepte auf einen ganzen Ordner anwenden: [Rezeptbuch](#rezeptbuch)
- Tasten auf einen Blick: [Tasten](#tasten)
- Welche Dateien Raw-o-mat anlegt und wo: [Dateien von Raw-o-mat](#dateien)
- Wenn etwas nicht klappt: [Fragen und Fehler](#fehler)
- Was sich zuletzt geändert hat: [Stand des Handbuchs](#aenderungen)
