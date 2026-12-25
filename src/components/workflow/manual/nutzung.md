# Nutzung zählen

Raw-o-mat zählt mit, welche Funktionen du wie oft benutzt. Nach ein paar Wochen sieht man daran, was du ständig brauchst und was nie. Danach lässt sich die Oberfläche so umbauen, dass oft benutzte Funktionen nah beieinander liegen.

## Was gezählt wird

| Art       | Gezählt wird                                                                                                 |
| --------- | ------------------------------------------------------------------------------------------------------------ |
| Regler    | jedes Anfassen eines Reglers mit der Maus, auch Mausrad und Klick auf den Namen. Einmal ziehen zählt einmal. |
| Knopf     | jeder Klick auf einen Knopf, Schalter, Menüeintrag oder ein Auswahlfeld                                      |
| Abschnitt | Auf- und Zuklappen eines Abschnitts über seine Kopfzeile                                                     |
| Bildstil  | jeder Klick auf einen Bildstil im Vorgaben-Panel                                                             |
| Taste     | jede Taste und Tastenkombination außerhalb von Textfeldern                                                   |
| X-Touch   | Drehen, Drücken und Tasten am X-Touch Mini, siehe [X-Touch Mini](#xtouch)                                    |

Zu jedem Eintrag merkt sich Raw-o-mat den Bereich, in dem er liegt, zum Beispiel den Abschnitt oder das Fenster. Außerdem zählt es, welche zwei Funktionen du direkt nacheinander benutzt (innerhalb von zwei Minuten). Genau das zeigt, was nebeneinander liegen sollte.

Die Zählung läuft tageweise. So lässt sich später auch ein einzelner Zeitraum auswerten.

## Was nicht gezählt wird

- Text, den du in Felder tippst.
- Namen von Bildern und Ordnern. Ein Klick darauf erscheint nur als **(Datei oder Ordner)**.
- Reglerwerte, Bildinhalte und Zeiten. Es gibt nur Zähler je Tag.
- Klicks ins Bild selbst, zum Beispiel beim Zuschneiden oder Malen einer Maske.

## Wo die Zählung liegt

Die Zählung bleibt auf deinem Rechner. Raw-o-mat überträgt sie nirgendwohin. Sie steht in der Datei `nutzung.json` im Ordner `workflow` der Programmdaten. Den genauen Pfad zeigt der Einstellungsblock an. Gespeichert wird alle 15 Sekunden und sobald das Fenster den Fokus verliert.

## Ansehen, abschalten, löschen

Unter **Einstellungen**, Reiter **Arbeitsablauf**, ganz unten im Block **Nutzung zählen**:

- **Zählen, welche Funktionen ich benutze**: Schalter für die Zählung. Sie ist ab Werk eingeschaltet.
- Die Tabelle zeigt die 30 meistbenutzten Funktionen. Über das Auswahlfeld siehst du nur eine Art, mit **Alle zeigen** die ganze Liste.
- **Aktualisieren** liest den neuesten Stand ein.
- Darunter stehen die Paare, die du am häufigsten direkt nacheinander benutzt.
- **Zählung auf null setzen** löscht alles nach einer Rückfrage. Der Schalter bleibt, wie er ist.

## Grenzen

- Regler und Knöpfe heißen in der Zählung so, wie sie auf dem Bildschirm stehen. Wechselst du die Sprache, entstehen neue Einträge.
- Knöpfe ohne Text und ohne Tooltip erscheinen als **(ohne Namen)**.
- Ein Bildstil zählt beim Klick, auch wenn der Klick ihn wieder wegnimmt.
- Jede Taste zählt, auch wenn sie in dem Moment nichts auslöst.
