# Bearbeiten

In der Bearbeitung stellst du ein einzelnes Bild ein. Du öffnest sie mit einem Doppelklick auf ein Bild in der Bibliothek oder mit Enter. Die Regler stehen rechts im Panel **Anpassungen** (Taste D). Deine RAW-Datei wird dabei nie verändert, Raw-o-mat merkt sich nur die Reglerwerte in einer Begleitdatei.

## Die rechte Leiste

Die Symbole am rechten Rand wechseln das Panel. Bleibst du mit der Maus auf einem Symbol, zeigt es Namen und Taste.

| Panel | Taste | Wofür |
|---|---|---|
| Metadaten | I | Kameradaten, Bewertung, Tags |
| Anpassungen | D | Alle Regler, um die es in diesem Kapitel geht |
| Zuschnitt & Form | R | Zuschneiden, Drehen, Perspektive, Objektivkorrektur |
| Maskieren | M | Regler nur auf einen Teil des Bildes anwenden |
| Reparieren | K | Störendes entfernen |
| Vorgaben | P | Bildstile und eigene Vorgaben, siehe [Bildstile](#bildstile) |
| Export | E | Fertiges Bild speichern, siehe [Export](#export) |

Darunter liegt das **Culling-Menü** für Import, Ablageart und Umzug, siehe [Überblick](#ueberblick).

Die Taste S öffnet das Panel Zuschnitt & Form gleich mit dem Werkzeug zum Geraderichten. Alle Tasten sind die Voreinstellung, du kannst sie unter Einstellungen → Steuerung umlegen.

## Abschnitte und Module

Das Panel Anpassungen hat fünf Abschnitte. Jeder Abschnitt enthält Module, die sich einzeln auf- und zuklappen und einzeln ausschalten lassen.

| Abschnitt | Module |
|---|---|
| Basis | Belichtung (mit Tonemapper und Helligkeit), Kontrast, Schatten und Lichter (Lichter, Tiefen, Weiß, Schwarz) |
| Farbe | Weißabgleich (Temperatur, Tonung), Präsenz (Dynamik, Sättigung, Velvia Stärke, Velvia Mittenbetonung), Farbton, Color Grading, Farbmischer |
| Kurven | Punktkurve und parametrische Kurve |
| Details | Schärfen (Schärfe, Schwellenwert), Präsenz (Klarheit, Dunst entfernen, Struktur), Rauschreduzierung, RapidRes, Negativumwandlung |
| Effekte | Kreativ, Räumlich, LUT, Vignettierung, Bewegungsunschärfe, Verpixeln, Körnung |

Farbkalibrierung und Chromatische Aberration sind ab Werk ausgeblendet. Du holst sie über einen Rechtsklick auf eine Abschnitts-Überschrift und **Panels anpassen** dazu. Dort blendest du auch Module aus, die du nie brauchst.

Die beiden Velvia-Regler erklärt das Kapitel [Velvia-Regler](#velvia).

## Ein Modul aus- und einschalten

Wie in darktable kannst du jedes Modul ausschalten, ohne seine Werte zu verlieren.

- Fahre mit der Maus auf die Überschrift eines Moduls. Neben dem Namen erscheint ein Auge. Ein Klick darauf schaltet das Modul aus oder wieder ein.
- Ein ausgeschaltetes Modul erkennst du am blassen, kursiven Namen und an den blassen Reglern. Es wird nicht mitgerechnet.
- Ein Klick auf die Überschrift selbst klappt das Modul nur auf oder zu.

So prüfst du schnell, was ein einzelnes Modul am Bild ändert. Am X-Touch Mini geht dasselbe mit einem zweiten Druck auf die Modul-Taste, siehe [X-Touch Mini](#xtouch).

## Einen Regler bedienen

| Bedienung | Wirkung |
|---|---|
| Ziehen | Wert ändern |
| Ziehen mit Umschalt oder Alt | Feiner ändern, mit einem Fünftel der Geschwindigkeit |
| Umschalt + Mausrad über dem Regler | Wert in einzelnen Schritten ändern |
| Klick auf die Zahl | Wert eintippen |
| Doppelklick auf Regler oder Namen | Diesen Regler zurücksetzen |

„Zurücksetzen“ heißt immer: zurück auf den Wert, mit dem das Bild geöffnet wurde. Hast du für die Kamera eine Vorgabe als Standard festgelegt, ist das deren Wert, sonst der neutrale Wert.

Im Block Belichtung wählst du den **Tonemapper**: Standard oder AgX (filmähnlich).

## Die Knöpfe oben im Panel

| Knopf | Wirkung |
|---|---|
| Bild autom. anpassen | Stellt die Regler automatisch ein. Ein Rechtsklick lässt dich zwischen Dezent, Normal und Stark wählen. |
| Analyseanzeige umschalten (Taste A) | Blendet die Analyseanzeige ein oder aus. |
| Anpassungen zurücksetzen | Setzt alle Regler der fünf Abschnitte zurück und schaltet die Module wieder so, wie sie beim Öffnen waren. Zuschnitt und Masken bleiben. |

Ein Rechtsklick auf eine Abschnitts-Überschrift bietet außerdem an, nur die Einstellungen dieses Abschnitts zu kopieren, einzufügen oder zurückzusetzen.

## Rückgängig, Vergleichen, Übertragen

| Taste | Wirkung |
|---|---|
| Strg + Z | Rückgängig |
| Strg + Y | Wiederholen |
| B | Zwischen Original und Bearbeitung umschalten |
| Strg + C | Einstellungen des Bildes kopieren |
| Strg + V | Kopierte Einstellungen einfügen |
| V | Schwarzweiß ein oder aus |
| Pfeil links, Pfeil rechts | Voriges oder nächstes Bild |

- Ein Rechtsklick auf die Pfeile für Rückgängig und Wiederholen in der Werkzeugleiste zeigt den **Verlauf**. Dort springst du zu einem früheren Stand zurück.
- Ein Rechtsklick auf den Vergleichs-Knopf bietet Vorher und Nachher nebeneinander oder geteilt an.
- Welche Regler beim Kopieren mitgehen, legst du im Rechtsklick-Menü des Bildes unter **Einstellungen für Kopieren & Einfügen…** fest. Dort wählst du auch zwischen Zusammenführen (übrige Regler bleiben) und Ersetzen (übrige Regler gehen auf Standard).
- Sterne, Farben und Ablehnen funktionieren auch in der Bearbeitung, siehe [Tasten](#tasten).

## Fokusmodus

Mit dem **Fokusmodus** (Einstellungen → Allgemein) bleibt immer nur ein Abschnitt offen: Öffnest du einen, klappen die anderen zu. Das spart Rollen in der Reglerleiste.
