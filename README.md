<p align="center"><a href="https://hendrikreh.github.io/Leonie/"><img src="pages/assets/social-preview.png" width="900" alt="Startbildschirm: Leonie mit Hexenhut und Flügeln und Igelin Ina auf einer schwebenden Insel vor einem großen Mond"></a></p>

# Leonie & Ina – Das Geheimnis der Zaubersteine

Ein Entdeckungsspiel für Kinder ab etwa sieben Jahren. Leonie wohnt in einem Zimmer voller Kuscheltiere. Eines davon, die Igelin Ina, erwacht unter dem Apfelbaum im Garten. Zusammen spielen sie Verstecken, retten kleine Lumies und fliegen durch einen Sternentunnel zum Herzbaum.

**[Für den Mac laden](https://github.com/HendrikReh/Leonie/releases/latest)** · [Projektseite](https://hendrikreh.github.io/Leonie/) · [Spielanleitung](docs/anleitung.md) · [Änderungen](CHANGELOG.md)

*In English: a 3D discovery platformer for children, spoken and written in German, for Apple silicon Macs. Free for noncommercial use.*

| | |
| --- | --- |
| <img src="pages/assets/zimmer.webp" alt="Kinderzimmer mit Hochbett, Rutsche, Sternenteppich und einem Zelt voller Kuscheltiere"> | <img src="pages/assets/portal.webp" alt="Leonie und Ina vor einem leuchtenden Tor im Apfelbaum"> |
| <img src="pages/assets/fips.webp" alt="Lumie Fips schaut aus seinem Blütenhaus am Herzbaum"> | <img src="pages/assets/baer.webp" alt="Ein schlafender Bär aus Moos zwischen Riesenblumen"> |

## Was im Spiel steckt

- **Ein ganzes Zuhause.** Kinderzimmer, Küche, Wohnzimmer, Schlafzimmer und Bad mit Hochbett, Rutsche, Kuschelhöhle und Schaumbad.
- **24 Bausteine und zwölf Kuscheltiere.** Bauwerke bleiben stehen, bis jemand sie umwirft.
- **Garten und Spielplatz** mit Schaukel, Spielturm und Sandkasten.
- **Verstecken und Fangen mit Ina** im Haus und draußen.
- **Der Anfang einer Geschichte.** Sie führt zum Herzbaum und durch ein Blütentor in den Flüsterwald. Weitere Kapitel sind in Arbeit.

Niemand kann verlieren, und es gibt keinen Zeitdruck. Alle Sätze werden gesprochen und lassen sich mitlesen. Das Spiel braucht kein Internet und kein Konto, zeigt keine Werbung und sendet nichts. Spielstände bleiben auf dem Mac.

## Installieren

Ihr braucht einen Mac mit Apple-Chip und macOS 13 oder neuer. Spielen könnt ihr mit Tastatur, Maus oder PS5-Controller.

1. Ladet das ZIP der [neuesten Version](https://github.com/HendrikReh/Leonie/releases/latest) und öffnet es.
2. Zieht **Leonie & Ina** in den Ordner **Programme** und startet das Spiel.

Tasten, Tipps und Hilfe beim Speichern stehen in der [Spielanleitung](docs/anleitung.md).

## Selbst bauen

Ihr braucht [Rust](https://rustup.rs) und die Xcode Command Line Tools. Der erste Build lädt die Bibliotheken und dauert einige Minuten.

```bash
git clone https://github.com/HendrikReh/Leonie.git
```

Ein Doppelklick auf **Mein Kinderzimmer.command** im geladenen Ordner baut das Spiel und startet es. Die [Entwicklungsanleitung](docs/entwicklung.md) erklärt Tests, Blender-Szenen, Stimmen und Musik.

## Wie es entstanden ist

Das Spiel läuft mit [Rust](https://www.rust-lang.org) und [Bevy](https://bevy.org). Figuren und Orte entstehen aus Blender-Skripten unter [art](art). Die Stimmen sind mit [Qwen3-TTS](https://github.com/QwenLM/Qwen3-TTS) aus Text erzeugt, die Musik mit [ACE-Step 1.5](https://github.com/ACE-Step/ACE-Step-1.5), die Geräusche berechnet ein eigenes Skript. Keine echte Stimme diente als Vorlage. Code, Modelle und Texte sind zusammen mit KI-Agenten entstanden.

## Lizenz

© 2026 Hendrik Reh. Kostenlos für nichtkommerzielle Zwecke nach der [Leonie & Ina Noncommercial License 1.0](LICENSE). Ihr dürft das Spiel zu Hause, in Kitas und Schulen kostenlos spielen, weitergeben und verändern. Verkaufen dürft ihr es nicht, auch keine Produkte mit seinen Figuren.

Die Bibliotheken im Spiel haben eigene Lizenzen. Ihre Texte liegen der App bei. DualSense und PlayStation sind Marken von Sony Interactive Entertainment. Dieses Spiel ist kein Produkt von Sony.
