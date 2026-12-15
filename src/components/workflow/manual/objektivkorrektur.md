# Objektivkorrektur

Raw-o-mat gleicht typische Fehler eines Objektivs aus: **Verzerrung** (gebogene Linien), **chromatische Aberration** (Farbsäume an Kanten) und **Vignettierung** (dunkle Ecken). Die Werte dafür stammen aus der Objektivdatenbank des Lensfun-Projekts. Die Funktion bringt RapidRAW schon mit; neu in Raw-o-mat sind die Textsuche und das Aktualisieren der Datenbank.

## Korrektur am Bild

Die Objektivkorrektur findest du beim Bearbeiten im Bereich **Zuschneiden**.

- **Auto** liest Kamera und Objektiv aus den Bilddaten und sucht das passende Profil. Steht dort „Objektivprofil nicht gefunden“, kennt die Datenbank das Objektiv nicht oder das Bild nennt keines.
- **Manuell** lässt dich Hersteller und Objektivmodell selbst wählen. Das brauchst du bei alten Objektiven ohne Elektronik, zum Beispiel an einem Adapter. Deine gespeicherten Objektive stehen dort als Schnellauswahl.
- Verzerrung, chromatische Aberration und Vignettierung lassen sich einzeln ein- und ausschalten und in der Stärke regeln.

Soll die Korrektur bei jedem Bild von selbst greifen, schalte in den Einstellungen **Automatische Objektivkorrektur** ein.

## Meine Objektive

In den Einstellungen gibt es den Abschnitt **Meine Objektive**. Was du dort speicherst, steht bei der manuellen Wahl als Schnellauswahl bereit.

- **Neues Objektiv hinzufügen**: erst den Hersteller wählen, dann das Modell.
- **Alle Objektive durchsuchen**: Tippe ein paar Wörter ein, zum Beispiel `sigma 24-70` oder `pentax 18-55`. Die Reihenfolge und Groß- oder Kleinschreibung sind egal, jedes Wort muss im Hersteller oder im Namen vorkommen. Das Plus rechts übernimmt das Objektiv in deine Liste, ein Haken zeigt, dass es schon drin ist. Gezeigt werden höchstens 80 Treffer.

## Objektivdatenbank aktualisieren

Raw-o-mat liefert einen Stand der Lensfun-Datenbank mit. Der Knopf **Objektivdatenbank aktualisieren** holt den aktuellen Stand aus dem Internet (von GitHub, Projekt `lensfun/lensfun`). Danach siehst du:

- wie viele Objektive und Kameras neu dazugekommen sind,
- die neuen Objektive als Liste, jedes mit einem Plus zum Übernehmen in **Meine Objektive**,
- die neuen Kameras.

Die neue Datenbank gilt sofort, ein Neustart ist nicht nötig. Sie bleibt auch nach dem nächsten Programmstart aktiv. Unter dem Titel steht, ob gerade der mitgelieferte Stand oder ein aktualisierter Stand (mit Datum) benutzt wird.

**Zurück zum mitgelieferten Stand** löscht die heruntergeladene Kopie wieder. Der Knopf erscheint nur, wenn du schon einmal aktualisiert hast.

Schlägt das Laden fehl oder wirkt die geladene Datenbank unvollständig, bleibt alles beim Alten. Raw-o-mat ersetzt die Datenbank erst, wenn der neue Stand komplett da ist.

## Was die Datenbank nicht kann

- Fehlt ein Objektiv bei Lensfun, hilft auch das Aktualisieren nicht. Neue Profile entstehen dort durch Freiwillige; Wünsche nimmt das Lensfun-Projekt auf GitHub an.
- Manche Profile enthalten nur einen Teil der Werte, zum Beispiel nur die Verzerrung. Die anderen Korrekturen bleiben dann ohne Wirkung.
- Ein gespeichertes Objektiv, das in einem neueren Stand anders heißt, musst du neu aus der Suche übernehmen.

## Lizenz und Dateien

Die Datenbank steht unter der Lizenz Creative Commons BY-SA 3.0, Quelle ist das Lensfun-Projekt. Die heruntergeladene Kopie liegt im Datenordner des Programms im Unterordner `lensfun_db_update`. Die mitgelieferten Dateien im Programmordner werden nie verändert.
