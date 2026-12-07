# Erster Testlauf

Bevor Raw-o-mat an dein echtes Archiv auf `M:` darf, spielst du den ganzen Weg einmal im Profil **Test** durch. Das dauert etwa zehn Minuten und braucht nur eine Handvoll Bilder. Raw-o-mat startet mit diesem Profil.

## Vorbereiten

1. Lege den Ordner `C:\Fototest\Karte\DCIM` an. Er spielt die Speicherkarte.
2. Kopiere fünf bis zehn Bildpaare (RAW + JPG) hinein, am besten von zwei verschiedenen Kameras. Nimm Kopien, keine Originale.
3. Prüfe oben im Culling-Menü, dass das Profil **Test** aktiv ist. Darunter steht der Eingang `C:\Fototest\1000 Eingang`.

Alle anderen Testordner legt Raw-o-mat selbst an.

## Durchspielen

1. **Import**: Culling-Menü → **Von Karte importieren …** → **Liste anzeigen**. Trage bei gelb umrandeten Kameras ein Kürzel ein, dann **Dateien importieren**. Der Prüfbericht sollte „… von … Dateien fehlerfrei“ melden.
2. **Ordner öffnen**: Klicke im Prüfbericht auf **Öffnen: …**. Der Monatsordner im Eingang erscheint in der Bibliothek.
3. **Bewerten**: Culling-Menü → **Culling-Ansicht**. Vergib jede Stufe mindestens einmal: 5, 4, 3, 2, 1 und X für Ablehnen. Lass ein Paar ohne Bewertung.
4. **Ablageart**: Culling-Menü → **Sortieren-Ansicht**. Markiere zwei Bilder und drücke E, gib einen Event-Namen ein. Ein Projekt brauchst du erst, wenn du unter Einstellungen → Workflow → Ablagearten eines angelegt hast.
5. **Umzug**: Culling-Menü → **Ordner umziehen …**. Lies den Plan, dann **Umzug starten**.
6. **Papierkorb**: Culling-Menü → **Papierkorb leeren …**. Am ersten Tag ist nichts älter als die Frist, der Knopf **Endgültig löschen** bleibt also grau. Das ist richtig so.

## Was du danach sehen solltest

| Bewertung | Wo die Dateien liegen |
|---|---|
| 5 | RAW in `C:\Fototest\Archiv\<Jahr>\<JJJJ-MM>\<JJJJ-MM> Final RAW`, JPG in `… Final` |
| 4 | RAW und JPG im Monatsordner |
| 3 | RAW im Monatsordner, JPG im Papierkorb |
| 2 | JPG im Monatsordner, RAW im Papierkorb |
| 1 | RAW und JPG in `… Backlog` |
| Abgelehnt | beide im Papierkorb |
| ohne Bewertung | beide weiter im Eingang |
| Event | eigener Ordner `<JJJJ-MM>-<Name>` mit denselben Unterordnern |

Die Originale aller umgezogenen Gruppen liegen in `C:\Fototest\Papierkorb\<Jahr>\<JJJJ-MM>`.

## Gegenproben

- **Doppelimport**: Starte den Import noch einmal. Alle Dateien müssen als „schon importiert“ oder „im Papierkorb“ erscheinen und abgewählt sein.
- **Zweiter Umzug**: Öffne den Eingang erneut und starte den Umzug. Nur das unbewertete Paar ist noch da, der Plan meldet „Nichts umzuziehen“.
- **Nachzügler**: Gib dem unbewerteten Paar jetzt 4 Sterne und ziehe um. Es landet im Monatsordner.

Stimmt alles, stellst du im Profil **Standard** deine echten Ordner ein (siehe [Einstellungen](#einstellungen)) und lässt einmal die Bestände initialisieren (siehe [Bestand und Duplikate](#bestand)). Klappt etwas nicht, hilft [Fragen und Fehler](#fehler).
