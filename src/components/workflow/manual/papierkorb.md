# Papierkorb

Raw-o-mat löscht nie sofort. Alles, was aussortiert wird, kommt nach `<Papierkorb>\<Jahr>\<JJJJ-MM>` (Datum aus dem Dateinamen). Wann eine Datei hineinkam, merkt sich Raw-o-mat in `_rawomat_papierkorb.jsonl` im Papierkorb-Ordner.

## Papierkorb leeren

Culling-Menü → **Papierkorb leeren**. Raw-o-mat zeigt vorher Anzahl und Speicherplatz der Dateien, die älter als die Frist sind, und fragt einmal nach. Erst dann wird endgültig gelöscht. Leere Monatsordner werden entfernt.

Ordner und Frist (Voreinstellung 30 Tage) stellst du unter Einstellungen → Workflow ein.

Gelöschte Bilder bleiben im Importbuch vermerkt. Mit der Einstellung „Papierkorb-Bilder nicht erneut importieren“ (Standard: an) sind sie auch nach dem Leeren in der Importliste abgewählt. Von Hand angehakt, lassen sie sich wieder importieren.

## Fremde Dateien im Papierkorb

Liegen im Papierkorb-Ordner Dateien, die Raw-o-mat nicht selbst hineingelegt hat (zum Beispiel vom früheren PowerShell-Skript), werden sie nicht sofort gelöscht. Ihre Frist beginnt an dem Tag, an dem Raw-o-mat sie beim Öffnen von „Papierkorb leeren“ zum ersten Mal sieht. Das Dateidatum hilft hier nicht, ein verschobenes Foto behält sein altes Datum.

## Etwas zurückholen

Bis zum Leeren geht nichts verloren. Verschiebe das Bild samt Begleitdateien im Windows-Explorer zurück an seinen Platz.
