# Entwicklung auf dem Mac

Die App zum Herunterladen baut `just package`. Der Weg zu einer neuen Version steht in der [Release-Anleitung](release.md), der Aufbau des Programms in der [Architektur](architecture/overview.md).

Getestet auf Apple Silicon mit Rust 1.100.1, Bevy 0.20.1 und Avian3D 0.8.0. Benötigt werden Cargo, die Xcode Command Line Tools und beim ersten Build Zugang zu den Abhängigkeiten. Für die folgenden Befehle zusätzlich just und Python ab 3.11 installieren, für die Bildprüfung auch ImageMagick 7. Im Projektverzeichnis ausführen.

```sh
just --list
just paths
just run-local
just verify-local
```

`just run-local` und `just playtest-local` legen für jeden Aufruf ein eigenes Testprofil an. Der Doppelklick auf **Mein Kinderzimmer.command** baut das Spiel und verwendet den normalen Spielstand, den auch die App benutzt. **Profilverwaltung.command** und **Diagnose.command** öffnen die Werkzeuge für Erwachsene. Die Programme liegen getrennt unter `target/interactive`, `target/playtest`, `target/checks`, `target/benchmark` und `target/package` im jeweiligen Arbeitsverzeichnis. Die [Anleitung zu R0](r0.md) beschreibt den Vergleichsstand und die Messungen.

Mit `just test-scenarios` prüft ihr die [Simulation](simulation.md) ohne Spielfenster, Ton oder Eingabegeräte. Die Tests vergleichen den Spielverlauf mit [R2](r2.md).

Mit `just preview-r7` startet ihr eine frische Testkopie für [R7](r7.md). Wählt **Weiter im Garten** und berührt den Stein. Nach Inas Erwachen könnt ihr über **Neu starten** noch einmal bis zum Stein spielen und die Szene in der Pause überspringen. Die [Anleitung zu den Szenen](narrative.md) beschreibt die fünf Abläufe, die deutschen Stimmen und die Wiedergabe ohne Speichern.

Prüft die [Inhalte und Herzwellen](content.md) mit `just check-content`. Mit `just preview-r6` startet ihr eine frische Testkopie. In `just dev-content-local` zeigt F8 den Spielzustand im Terminal. F9 prüft beide Inhaltsdateien und übernimmt gültige Änderungen gemeinsam. Fehler lassen die bisherige Fassung aktiv. Die normale Spielversion enthält diese Tasten nicht.

Mit `just preview-r5` könnt ihr die [Steuerung](controls.md) in einer frischen Kopie von Test ausprobieren. Eigene Tasten bleiben in diesem Testordner. `just test-remap` prüft den Controller-Tausch mit simulierten Eingaben und Bildschirmfotos, `just test-stomp` den Sandkasten mit Maus, Tastatur und Controller.

Mit `just preview-r3` startet ihr für [R3](r3.md) eine eigene Kopie des Profils Test. Wählt **Weiter im Garten**, solange Ina noch schläft. Jeder Aufruf beginnt mit einem frischen Teststand.

`just test-profiles` prüft die Migration und die Befehle für Erwachsene an Testkopien. `just test-studio` verwendet ausschließlich künstliche Töne. Die [Speicherregeln](profiles.md) beschreiben den Ablauf. `just test-paths` prüft die Trennung der Spielstände mit einem künstlichen Benutzerordner. `just test-stomp` backt und zerdrückt Kuchen mit allen drei Eingabegeräten, vor und nach Inas Erwachen, mit und ohne Tipps. Beide Tests öffnen das Spiel mit einer eigenen Testkamera. Für wiederverwendbare Testdaten ein eigenes Verzeichnis unter `target/fixtures/` anlegen und dessen absoluten Pfad dem Testprogramm direkt als `LEONIE_DATA_DIR` übergeben. Testläufe können beide Profile ändern. Verwendet ausschließlich künstliche Daten ohne Verknüpfungen und ohne persönliche Aufnahmen.

Für einzelne Rust-Tests im selben Terminal gilt

```sh
export CARGO_TARGET_DIR="$PWD/target/checks"
```

## Ortswechsel und Modelle

Die [Ortswechsel](locations.md) steuern auch, welche Modelle im Speicher bleiben. Durch die Glastür bleibt der Garten sichtbar. Auf dem Weg in die Baumkrone gibt das Spiel die entfernten Räume frei. Ist ein Ziel noch nicht geladen, wartet Leonie am Übergang. Bei einem Ladefehler bleibt der letzte sichere Spielstand erhalten.

Mit `just test-residency` prüft ihr zehn Reisen zwischen Garten, Insel und Lichtung in einem eigenen Testordner. Die Zahlen zeigen, wie viele Objekte und Modelle Bevy jeweils hält.

Die gemeinsamen Maße stehen unter [art/spatial](../art/spatial). Nach Änderungen am Modell zuerst die betroffene Szene in Blender exportieren, dann `just export-spatial` und `just check-spatial` ausführen. Die erzeugten Dateien unter `art/spatial/generated` und `src/generated` gehören zusammen. `just test-playground-export` vergleicht zwei neue Exporte in getrennten Testordnern mit dem vorhandenen Spielplatz.

## Oberflächen, Licht und Luft der Orte

Kinderzimmer, Wohnung, Garten, Sternentunnel, Herzbaum-Insel und Lichtung teilen sich einen Materialkasten. Das erste Wort eines Blender-Materials bestimmt die Oberfläche, zum Beispiel `plüsch`, `filz`, `samt`, `holz`, `blatt`, `halm`, `wasser` oder `zauber`. `src/world.rs` ordnet ihm Relief, Glanz, Wind und eigenes Leuchten zu, `assets/shaders/welt.wesl` zeichnet es. Die Reliefs liegen gestapelt in `assets/welt/Muster.png`. Endet ein Materialname auf ` außen`, bekommt das Teil keinen Schatten. Bei Blättern, Gräsern und Vorhängen steht die Beweglichkeit im Alphakanal der Farbe: 1 ist fest, 0 weht am stärksten.

| Datei | Inhalt | Blender-Skript |
| --- | --- | --- |
| `assets/welt/Muster.png` | Reliefs für alle Oberflächen | `art/welt/muster.py` |
| `assets/zimmer/Kinderzimmer.glb` | Zimmer, Zelt, Holzkatze, Ausblick | `art/zimmer/build.py` mit `weich.py` |
| `assets/wohnung/Wohnung.glb` | Wohnzimmer, Küche, Flure, Abstellkammer, Elternschlafzimmer, Badezimmer, Gäste-WC, Hausfront und Dach | `art/wohnung/build.py` mit `raum.py`, `wohnen.py`, `kueche.py`, `eltern.py` und `bad.py` |
| `assets/garten/Apfelgarten.glb` | Landschaft, Apfelbaum, Schuppen, Teich | `art/garten/build.py` |
| `assets/spielplatz/Spielplatz.glb` | Rosenbogen, Schaukel, Spielturm, Sandkasten, Förmchen und Schätze | `art/spielplatz/build.py` |
| `assets/insel/Herzinsel.glb` | Insel, Herzbaum, Wolken, graue Äste, Wohnungen der Lumies, Tor zum Flüsterwald | `art/insel/build.py` mit `krone.py` |
| `assets/lichtung/Lichtung.glb` | Lichtung und Waldrand, Moosbär mit Blätterdecke, Riesenblumen, Rückweg | `art/lichtung/build.py` |
| `assets/bausteine/Bausteine.glb`, `Karte1.png` bis `Karte6.png` | Bausteine, Truhe, Kartentafel und die Bilder der Karten | `art/bausteine/build.py` |
| `assets/titel/Titel.glb` | Buchstaben des Startbildschirms | `art/titel/build.py` |
| `assets/requisiten/Requisiten.glb` | Tor, Sterne, Falter, Blumen und andere bewegte Dinge | `art/requisiten/build.py` |
| `assets/freunde/Freunde.glb` | Kuscheltiere, Lumies und Gartentiere | `art/freunde/build.py` mit `garten.py` |
| `assets/schatten/Schattenlinge.glb` | Fussel und Lunas Wollknäuel | `art/schatten/build.py` |
| `assets/eule/Eule.glb` | Die weiße Eule, wenn sie ihr Bild verlässt | `art/eule/build.py` |

Jedes Skript startet wie beim Kinderzimmer mit `Blender -b --factory-startup --python-exit-code 1 --python …` und überschreibt die Szene und den Export. `art/welt/werkzeug.py` enthält die gemeinsamen Werkzeuge in Spielkoordinaten.

`src/props.rs` stellt Modelle über ihren Namen auf. Teile wie `Luna.Schweif` oder `FalterRosa.Falter.L` bewegt es von selbst. `src/sky.rs` setzt Himmel, Sonne, Dunst und Farbstimmung je Ort. `src/motes.rs` zeichnet Pollen, Blütenblätter, Glühwürmchen, Sonnenstrahlen, Seifenblasen und Sternenstaub. Alle Bewegungen folgen dem Simulationstakt, die Pause hält sie an.

`src/luna.rs` enthält die Szene am Stamm: Sätze, Wege, Gesten und Kamera stehen dort mit ihren Zeiten in Hundertstelsekunden. `src/room/luna.rs` zeigt sie an. Genauso beschreiben `src/homes.rs` den Einzug der Lumies und `src/gate.rs` die Knospe, das Tor und den Aufwind. Beide zeigt `src/room/crown.rs` an. `src/glade.rs` regelt die Lichtung: den Weg durch beide Blüten, Atem und Szene des Bären und die Riesenblumen. `src/room/glade.rs` zeigt sie an. Die Körper des Bären verwenden in Blender und im Spiel dieselben Maße aus `art/spatial/layout/glade.json`. Fips’ Haus ist im Modell ein eigenes Teil namens `Blumenhaus` und lässt sich austauschen.

`src/owl.rs` regelt die weiße Eule: das Blinzeln auf dem Bild, das Erwachen, die Flugwege und ihre Sitzplätze. Sie wählt den nächsten freien Platz, den die Kamera gerade zeigt, und macht Leonie, Ina, Kuscheltieren und Bausteinen Platz. `src/room/owl.rs` zeigt sie an. Das Bild an der Wand zeichnet `owl()` in `art/zimmer/build.py` mit denselben Maßen wie das Modell. Wer das Bild verschiebt, muss auch `PAPER` in `src/owl.rs` anpassen.

`src/bath.rs` regelt die Wanne, `src/wash.rs` Toiletten, Waschbecken und Dusche. Ihre Plätze stehen dort, in `art/wohnung/bad.py`, für die Küchenspüle in `art/wohnung/kueche.py` und für die festen Körper in `art/spatial/layout/home.json` mit denselben Zahlen. Tests vergleichen Wanne, Toiletten und Tritthocker mit dem Grundriss und `JETS` mit den Wasserstrahlen im Modell. Wer die Dusche verschiebt, passt `TRAY` in `src/wash.rs` von Hand an. Wasserstrahlen, Ketten und Strudel sind im Modell eigene Teile, `src/room/home.rs` bewegt sie.

Für einzelne Blickwinkel gibt es die Galerie des Testbuilds. Jeder Eintrag nennt Name, Kamera, Blickpunkt und Ort. Möglich sind `room`, `home`, `asleep`, `garden`, `tunnel`, `bare` und `island`. `den/-3.85,-3.1,3.14` zeigt Leonie in der Kuschelhöhle (Ort und Drehung), `den-witch/…` dasselbe im Hexenkleid, `#5` am Ende das sechste Kuscheltier und `#b17` den achtzehnten Baustein auf ihrem Rücken; mit `-` als Kamera und Blickpunkt filmt auch hier die Spielkamera. Mit dem Ort `walk` filmt die Spielkamera: Dann stehen an den beiden Stellen Leonies Füße und danach Drehung, Neigung und die Glastür (1 ist offen), zum Beispiel `sofa@-11,0.01,2@0.4,0,0@walk`.

```sh
LEONIE_OFFSCREEN=1 LEONIE_VIEWS="zelt@4,3.8,5.2@4,0.8,-1.95@room;teich@2,4,-6.5@0,0.5,-11.6@garden" just playtest-local
```

`LEONIE_SIZE=2560x1600` ändert die Bildgröße. `LEONIE_HOLD` legt fest, wie viele Bilder jede Ansicht stehen bleibt (sonst 40). Zwei Läufe mit verschiedenen Werten zeigen die echte Zeit je Bild: Zeitunterschied geteilt durch den Unterschied der Bilder. Teuer sind vor allem Dreiecke, denn jede Schattenstufe zeichnet sie erneut. Flor, Halme, Decken und Putz werfen deshalb keinen eigenen Schatten, und die feinen Haarspitzen der Kuscheltiere verschwinden ab sieben Metern.

## Kinderzimmer in Blender

Die bearbeitbare Szene liegt in `art/zimmer/Kinderzimmer.blend`. Im Spiel lädt Bevy `assets/zimmer/Kinderzimmer.glb`. Leonie, Ina und die auswählbaren Kuscheltiere fügt das Spiel separat hinzu. Alle Motive sind modelliert, die Stoffe entstehen prozedural. Möbel und Wände baut `build.py`. Teppich, Decke, Vorhänge, Zelt, Wandfalter und der Blick aus der Tür entstehen in `weich.py`, die Holzkatze in `katze.py`.

Das Hochbett steht links, das Schlosszelt rechts vom Gartenausgang. Die Terrassentür, die beiden Eingänge und die Rutsche folgen den vorhandenen Spielwegen. Die Spielküche und der Maltisch stehen in einer seitlichen Nische. Die Spielwelt ist für die Kamera verbreitert.

Der Blender-Export verwendet Meter und schreibt eine `game_id` je Baugruppe. `src/room.rs` verbindet die beweglichen Baugruppen mit dem Spiel. Die Matratze ist 12 cm dick, die Ziernaht liegt 3,5 mm über der Sprungfläche. Die Spielphysik bleibt auch bei ausgeblendetem Zeltdach aktiv. Bei einer manuellen Bearbeitung die Namen und Mittelpunkte der beweglichen Objekte beibehalten.

Mit Blender 5.3.1 lässt sich der Raum neu erzeugen. Der erste Befehl überschreibt die Szene und die exportierten Zimmerdateien. Manuelle Änderungen vorher in einer eigenen Kopie sichern.

```sh
/Applications/Blender.app/Contents/MacOS/Blender -b --factory-startup --python-exit-code 1 --python art/zimmer/build.py
cargo test --release --locked room_tests
LEONIE_OFFSCREEN=1 LEONIE_ROOM_TEST=1 just playtest-local
/Applications/Blender.app/Contents/MacOS/Blender -b art/zimmer/Kinderzimmer.blend --python-exit-code 1 --python art/zimmer/still.py
```

Der Grafiktest speichert Ansichten im Tageslicht und bei gedämpftem Abendlicht. Die Abendbeleuchtung ist eine Materialprobe. Die separate Cycles-Studie in `target/Kuschelmoment.png` zeigt die Umarmung auf dem Bett für den Lichtvergleich. Die erste erwiderte Umarmung findet im Spiel weiterhin am Apfelbaum statt.

## Wohnung in Blender

Der folgende Befehl erzeugt `art/wohnung/Wohnung.blend` und `assets/wohnung/Wohnung.glb` neu. Manuelle Änderungen vorher sichern.

```sh
/Applications/Blender.app/Contents/MacOS/Blender -b --factory-startup --python-exit-code 1 --python art/wohnung/build.py
cargo test --release --locked room::home
```

Die Wände und die Stellflächen der Möbel stehen in `art/spatial/layout/home.json`. Der Test vergleicht beides mit dem Export. `src/room/home.rs` legt fest, was die Kamera zeigt: Wände und hohe Möbel vor Leonie sinken in ihren Sockel, von der Wiese aus ist das Haus geschlossen. Der gemalte Ausblick des Kinderzimmers ist nur im Kinderzimmer zu sehen. Dort stehen auch die Bewegungen von Uhr, Lampen, Mobile, Topfdeckel und Film.

## Apfelgarten in Blender

Der folgende Befehl erzeugt `art/garten/Apfelgarten.blend` und `assets/garten/Apfelgarten.glb` neu. Manuelle Änderungen vorher sichern.

```sh
/Applications/Blender.app/Contents/MacOS/Blender -b --factory-startup --python-exit-code 1 --python art/garten/build.py
cargo test --release --locked room_tests
```

Der Export enthält die Farben und die Windstärke an den Meshes. Die Bäume im Hintergrund teilen sich fünf Modelle. Rasen, Büsche und Bäume sparen den Grundriss des Hauses aus (`PLOT` und `WING`). Bevy platziert die Szene am Gartenursprung und steuert Portal, Sammelobjekte und Interaktionen. Beim Ändern der Pilzkappen müssen ihre Mittelpunkte und Höhen zu den Landeflächen passen. Der Grafiktest mit `LEONIE_ROOM_TEST=1` speichert zusätzlich die Ansichten `witch.png`, `friends.png` und `apple-garden.png` im Testverzeichnis.

## Spielplatz in Blender

```bash
/Applications/Blender.app/Contents/MacOS/Blender -b --factory-startup --python-exit-code 1 --python art/spielplatz/build.py
```

`build.py` liest Orte und Maße aus `art/spatial/playground.py`. Ändere sie dort und exportiere danach neu. Hecken, Blumen und die ebene Fläche unter dem Spielplatz gehören zu `art/garten/build.py`.

## Figuren und Spieltests

Die animierten Figuren liegen in `assets/leonie/Leonie.glb` und `assets/ina/Ina.glb`. Die zwei Dateien in `assets/pair/` liefern die synchronisierten Bewegungen der Umarmung. Beide Animationen laufen auf den bereits sichtbaren Skeletten. Bei einem neuen Blender-Export prüft `cargo test --release --locked actors::` die Clip-Reihenfolge, die Gelenkpfade und die Dauer. Die deutsche Sprachausgabe läuft weiterhin über die Einstellungen des aktiven Profils.

Die Blender-Quellen liegen unter `art/leonie/` und `art/ina/`. Das jeweilige Skript `model.py` erzeugt die Blender-Datei und das Spielmodell neu und überschreibt manuelle Änderungen. Wer eine von Hand bearbeitete Szene exportiert, verwendet beim Blender-Aufruf die Argumente `-b art/leonie/Leonie.blend --python-exit-code 1 --python art/leonie/export.py` oder `-b art/ina/Ina.blend --python-exit-code 1 --python art/ina/export.py`. Anschließend beide Modelle prüfen. Stoff-, Fell- und Haartexturen entstehen im selben Lauf. `art/zimmer/textiles.py` ist für diese Figuren nicht mehr nötig.

```sh
/Applications/Blender.app/Contents/MacOS/Blender -b --factory-startup --python-exit-code 1 --python art/leonie/model.py
/Applications/Blender.app/Contents/MacOS/Blender -b --factory-startup --python-exit-code 1 --python art/ina/model.py
python3 art/leonie/validate.py
python3 art/ina/validate.py
```

`art/figuren/stoff.py` enthält die gemeinsamen Werkzeuge für Filz, Fell, Haarsträhnen und Nähte. Leonies Gesicht, Haare und Kleidung liegen in `gesicht.py`, `haare.py` und `kleider.py`, Inas Fell in `art/ina/kuschel.py`. Im Spiel ersetzt `src/fabric.rs` die Materialien beim Laden durch den Stoff-Shader `assets/shaders/figuren.wesl`.

Das Schweben liegt in `src/glide.rs`. Dort entstehen Haltung, Schräglage, Pirouette, Flügel und Glitzer aus dem Simulationstakt, die Pause hält deshalb alles an. Tempo, Steuerung und Landung bleiben in `src/movement.rs`. Umhang und Zöpfe haben dafür die zusätzlichen Gelenke `CapeMid`, `CapeHem` und `BraidTip`. Flügel und Glitzer zeichnet `assets/shaders/schweben.wesl`.

Der grafische Test braucht eine aktive macOS-Sitzung. Er steuert die Tastatur- und Gamepad-Eingaben innerhalb von Bevy, prüft die Höhle, die Leiter und die Rutsche, folgt dem Schmetterling bis zum Herzstein, prüft Inas Erwachen, den Zauber und eine weitere Umarmung und gibt die Bildzeiten aus. Die Controller-Route testet zusätzlich die Abstecher im Garten. Der zweite Aufruf testet die Maus mit Klicks auf die angezeigten Schaltflächen und simuliert das Ziehen bei gedrückter Maustaste. Ein virtuelles Gamepad übernimmt, wenn kein Gerät angeschlossen ist. Die tatsächliche Tastenbelegung am Gerät muss separat geprüft werden.

```sh
just playtest-local
LEONIE_MOUSE_TEST=1 just playtest-local
```

Mit `LEONIE_SLIDE_TEST=1` und `LEONIE_PAD_TEST=1` läuft Leonie auf die Rutsche, bleibt stehen, rutscht, läuft wieder hinauf und rutscht noch einmal. Der Test bricht ab, sobald sie dabei den Boden verliert.

Mit `LEONIE_BAU_TEST=1` holt Leonie Teile aus der Truhe, baut das Tor der Bildkarte, läuft hindurch, stampft es um, klettert auf eine Treppe, räumt auf, wählt eine Karte und schiebt einen Würfel mit einem Kuscheltier und einen Balken. Der Test prüft dabei Vorschau, Feier und Speichern. Er läuft mit Tastatur, `LEONIE_PAD_TEST=1` und `LEONIE_MOUSE_TEST=1`.

Mit `LEONIE_SPIEL_TEST=1` geht Leonie durch den Rosenbogen und benutzt jedes Spielgerät: Sie schaukelt und springt ab, klettert, hangelt in beide Richtungen, rutscht, läuft die Rutsche hinauf, backt, schmückt und gräbt. Der Test prüft, dass sie überall wieder auf eigenen Füßen steht und dass Ina mitspielt. Er läuft mit Tastatur, `LEONIE_PAD_TEST=1` und `LEONIE_MOUSE_TEST=1`.

Mit `LEONIE_RUNDEN_TEST=room`, `home` oder `garden` beginnt Leonie dort und spielt Verstecken in beiden Rollen, im Garten vorher auch Fangen. Mit `house` spielt sie zwölf Runden Verstecken durch alle Räume und wartet dabei in jeder vierten auf Inas Rätselsatz. Der Test wählt die Spiele über die Bilder aus, läuft auf Inas Wegekarte, öffnet die Türen auf dem Weg und prüft, dass jede Runde mit einer Umarmung endet und die nächste angeboten wird. `LEONIE_SEED=3` ändert die Verstecke. Er läuft mit Tastatur, `LEONIE_PAD_TEST=1` und `LEONIE_MOUSE_TEST=1`. Die Verstecke stehen in `src/games/spots.rs`, die Räume, ihre Türen und die Zuordnung der Rätselsätze in `src/games/rooms.rs`, die Sätze selbst in `src/voice.rs`. Die Wegekarten misst `src/games/path.rs` beim ersten Spiel aus denselben festen Körpern, an denen auch Leonie anstößt.

Mit `LEONIE_HOME_TEST=1` startet der Rundgang am Fuß der Rutsche. Er führt ins Elternschlafzimmer und dort bis zum höchsten Sprung auf dem Bett, ins Schaumbad, ans Waschbecken, unter die Dusche und auf die Toilette, danach durch beide Flure, die Abstellkammer, das Gäste-WC mit Toilette und Becken und die Wohnküche mit der Spüle, gibt Leonie dort Ina zum Kuscheln und prüft beide Gartenwege. Verwende wie oben ein eigenes Testprofil. Mit `LEONIE_PAD_TEST=1` oder `LEONIE_MOUSE_TEST=1` läuft die Route mit simulierten Controller- oder Mauseingaben.

Die Herzstein-Route prüft auch den Griff an Inas Seite, eine Pause während der ersten Umarmung und das erneute Laden des Testprofils. Mit `LEONIE_SCENE_TEST=1 LEONIE_PAD_TEST=1 LEONIE_SCREENSHOTS=1 LEONIE_OFFSCREEN=1 LEONIE_FILM=1` zeichnet der Test stattdessen die Szene ohne Pause mit 20 Bildern pro Sekunde auf. Mit `just playtest-local` erhält der Film einen eigenen Testordner.

Mit `LEONIE_MAGIC_TEST=1` startet der Test nach Inas Erwachen und setzt Leonie nacheinander an die sieben Orte. Er prüft die tatsächlichen Tasten und Mausschaltflächen sowie die freigeschalteten Herzen. `LEONIE_OFFSCREEN=1` rendert die Testkamera direkt in eine Bildtextur bei simulierten 60 Hz. Die Zeitwerte dieses Modus sind keine Leistungsmessung. Nutze für jeden Lauf ein eigenes Testverzeichnis.

Mit `LEONIE_GLIDE_TEST=1` schwebt Leonie einmal auf der Stelle und einmal in einer Kurve durch den Garten. Zusammen mit `LEONIE_SCREENSHOTS=1` entsteht jedes vierte Bild als Aufnahme.

Mit `LEONIE_PORTAL_TEST=1` startet der Test bei der wachen Ina. Er setzt Leonie an das Vogelhäuschen und vor den Baum. Die Eingaben befreien Fips, führen durchs Portal und lösen am Herzbaum die Blüte aus. Die Tastaturroute fliegt ohne Lenkeingaben durch den Tunnel, die Maus- und Controller-Routen sammeln Sterne. Alle drei prüfen die Landung, den gespeicherten Fortschritt und die Rückreise.

Mit `LEONIE_KLETTER_TEST=1` weckt Leonie den Herzbaum, erlebt die Szene mit Luna samt einer Pause und klettert bis ins Nest. Unterwegs fällt sie fünfmal, damit beide Hilfen kommen, und lässt sich einmal vom Wind zum Rastplatz tragen. Am Rastplatz zieht Fips ein. Oben probiert sie erst die Herzwelle, dann öffnet die Umarmung das Tor. Sie geht hindurch, erlebt die Szene am atmenden Hügel, weckt alle Riesenblumen, springt auf den Bären, kuschelt und geht zurück. Danach besucht sie die Lichtung ein zweites Mal. Sie springt hinunter, schwebt mit dem Aufwind noch einmal hinauf und reist in den Garten zurück. Der Test läuft mit Tastatur, `LEONIE_PAD_TEST=1` und `LEONIE_MOUSE_TEST=1`. Für einzelne Bilder zeigt `LEONIE_VIEWS="rast@-@-@klettern-5"` die Kamera auf der sechsten Blüte, gezählt wird ab 0. Wartet dabei mit `LEONIE_HOLD=200`, bis die Kamera herumgefahren ist. `LEONIE_VIEWS="szene@-@-@luna-1300"` zeigt die Szene am Stamm nach 1300 Hundertstelsekunden, `luna` die Zeit danach und `luna-fort` den Garten ohne Luna. `haus-300` und `tor-600` zeigen ebenso den Einzug und das Tor. `wach-7-5` zeigt die Insel danach: Die erste Zahl zählt die geretteten Lumies zusammen (Fips 1, Blubbi 2, Knöpfchen 4), die zweite ist die Blüte. Statt der Blüte geht auch ein Ort auf der Wiese, zum Beispiel `wach-1-1.8,1.5`. `licht/0,3.6,2` zeigt die Lichtung mit Leonie an diesem Ort, die letzte Zahl steht für den Fortschritt: 0 vor der Szene, 1 danach, 2 mit wachen Blumen. `baer-300` zeigt die Szene am Hügel, `hin-20` und `her-20` die Wege durch die Blüten. Beginne mit einer Ansicht der Spielkamera (`-@-`), sonst liegt das Startmenü über dem Bild.

Mit `LEONIE_EULE_TEST=1` kommt Leonie zweimal aus dem Garten ins Kinderzimmer. Beim ersten Mal blinzelt die Eule, fliegt nach der Herzwelle mit der Kamera durchs Zimmer, hält in der Pause an und zieht nach einer zweiten Welle um. Im Garten ist sie wieder ein Bild. Beim zweiten Mal läuft Leonie weiter, während sie fliegt. Der Test läuft mit Tastatur, `LEONIE_PAD_TEST=1` und `LEONIE_MOUSE_TEST=1`. Einzelne Bilder zeigt der Ort `eule/0.3,0.01,0.6/700/1100`: Leonies Platz, Hundertstelsekunden bis zur Herzwelle und danach.

Mit `LEONIE_TITLE_TEST="1,8,20" LEONIE_SCREENSHOTS=1 LEONIE_OFFSCREEN=1` entstehen Bilder des Startbildschirms nach diesen Sekunden, dazu das volle Menü, die Einstellungen und der Übergang ins Zimmer.

Mit `LEONIE_LUMIES_TEST=1` prüft der Test die drei Rettungen, den Hinweis am Baum nach Fips allein, das Laden und einen Abstecher ins Zimmer. Für diese Route wird Leonie jeweils an den Spielort gesetzt. Die Aktionen laufen über die gewählte Eingabesteuerung.

Mit `LEONIE_LOOK_TEST=1 LEONIE_PAD_TEST=1 LEONIE_OFFSCREEN=1` prüft der Test Kamerafahrt, Rückansichten, R3 und das Speichern von Empfindlichkeit und Y-Umkehr. Mit `LEONIE_TOYS_TEST=1` prüft der Test gezielt die Kuscheltiere und den Turm, mit `LEONIE_SCENE_TEST=1` startet er direkt am gelösten Baum. `LEONIE_PAD_TEST=1` wählt den Controller. Für Bildschirmfotos zusätzlich `LEONIE_SCREENSHOTS=1` vor den Testbefehl setzen. Das interaktive Programm unter `target/interactive/release/leonie` bleibt dabei unverändert.

## Eigene Stimmen aufnehmen

Doppelklicke auf **Stimmenstudio.command**. Beim ersten Start baut der Mac das kleine Aufnahmeprogramm mit Swift. Wähle einen Satz, etwa **Ich habe dich lieb!**. Klicke auf **Aufnehmen**, erlaube dem Studio den Mikrofonzugriff und warte auf **Sprich jetzt**. Mit **Stopp** endet die Aufnahme, spätestens nach sieben Sekunden.

Mit **Anhören** kannst du die Probe prüfen und mit **Neu aufnehmen** noch einmal beginnen. Klicke vor dem Wechsel zu einem anderen Satz auf **Übernehmen**, wenn du die Probe behalten möchtest. Das Spiel verwendet sie beim nächsten Abspielen des Satzes automatisch. **Eigene Aufnahme entfernen** legt die gespeicherte Datei nach einer Rückfrage in den Papierkorb. Danach übernimmt wieder die Mädchenstimme.

Beide Spielprofile desselben Mac-Benutzers verwenden die freigegebenen Aufnahmen in `~/Library/Application Support/Leonie/Stimmen/`. Bereits freigegebene Aufnahmen unter `Prototype-0.1/Stimmen/` bleiben verfügbar. Entfernt ihr eine neue Fassung, spielt das Spiel wieder die mitgelieferte Stimme. Die frühere Fassung wird dabei nicht erneut aktiviert. Proben liegen getrennt unter `Leonie/Entwuerfe/`. Beim Start räumt das Studio liegen gebliebene eigene Proben auf, die mindestens eine Minute alt sind. Nur das Studio braucht das Mikrofon. Es speichert die freigegebenen Sätze als einzelne WAV-Dateien außerhalb des Projekts. Spiel und Studio laden keine Aufnahmen hoch. Aufnehmen lassen sich die neun Kuschelsätze, zwei Sätze aus der Szene am Herzstein, „Noch höher!“ und „Hui!“ aus den Spieltipps das Zählen, Finden und Fangen in den Spielen mit Ina sowie „Du kannst ja auch sprechen!“ am Herzbaum und „Psst! Er schläft.“ auf der Lichtung.

## Mitgelieferte deutsche Stimmen

Die Satzliste in `src/voice.rs` liefert die Texte und die Zuordnung zu den Clips in `assets/voices`. Bevy spielt sie direkt aus der ausführbaren Datei ab. Die Erzählerin, die Mädchenstimme, Inas Stimme und Lunas Stimme wurden lokal aus Text mit [Qwen3-TTS VoiceDesign](https://huggingface.co/mlx-community/Qwen3-TTS-12Hz-1.7B-VoiceDesign-8bit) erzeugt. Das Modell bekommt keine persönlichen Aufnahmen. Das Spiel und das Studio funktionieren ohne das Modell.

Nur zur Neuproduktion der synthetischen Stimmen auf Apple Silicon benötigt man die folgende Umgebung. Für das Herunterladen der Pakete und Modellgewichte wird Internet benötigt.

```sh
uv venv --python 3.12 target/voice-lab/env
uv pip install --python target/voice-lab/env/bin/python mlx-audio==0.6.13 soundfile
target/voice-lab/env/bin/hf download mlx-community/Qwen3-TTS-12Hz-1.7B-VoiceDesign-8bit --revision f90d617701d9f7f4ca499291e0b57f2b3c2fd2ee --local-dir target/voice-lab/model
target/voice-lab/env/bin/python tools/make_voices.py
```

Mit `--only cuddleSoft cuddleFun` entstehen nur diese Gruppen. Höre die Ergebnisse in `target/voice-lab/review/` einzeln an. Bei geänderten Texten oder Sprechpausen müssen die Schnittpunkte in `GROUPS` an die neuen WAV-Dateien angepasst werden. Das Modell trifft eine Stimme nicht bei jedem Text gleich. Vergleiche Tonhöhe und Klang mit den vorhandenen Sätzen derselben Figur und trag einen passenden Startwert in `SEEDS` ein. Lunas Sätze stammen alle aus einer einzigen Aufnahme, neue Sätze für sie brauchen deshalb denselben Vergleich. Übernimm nur geprüfte OGG-Dateien nach `assets/voices/`. Mit `cargo test --release --locked voice::` lassen sich die Aufnahmen und Auslöser prüfen.

## Musik und Geräusche erzeugen

Das gemeinsame Thema von Leonie und Ina steht als Noten in `tools/thema.py`. `tools/make_music.py` spielt es mit [ACE-Step 1.5](https://github.com/ACE-Step/ACE-Step-1.5) (MIT-Lizenz) lokal in verschiedenen Klangfarben ein und misst, wie treu jede Aufnahme der Melodie folgt. `tools/make_sounds.py` berechnet alle Geräusche ohne Aufnahmen und ohne Modell. Das Spiel lädt die fertigen Dateien aus `assets/music/` und `assets/sounds/`. `src/sound.rs` entscheidet, wann etwas zu hören ist: Titel, Zimmer, Wohnung, Garten und Herzinsel haben je zwei Aufnahmen, zwischen den Stücken ist 20 bis 40 Sekunden Pause, und beim Sprechen wird alles andere leiser. Auf der Lichtung spielt vorerst die Musik der Insel.

Nur für neue Aufnahmen auf Apple Silicon wird diese Umgebung gebraucht (rund 14 GB in `target/musik-labor`):

```sh
git clone --depth 1 --branch v0.1.8 https://github.com/ACE-Step/ACE-Step-1.5.git target/musik-labor/ace
cd target/musik-labor/ace
uv sync --python 3.12
.venv/bin/hf download ACE-Step/Ace-Step1.5 --local-dir checkpoints
cd ../../..
target/musik-labor/ace/.venv/bin/python tools/make_music.py target/musik-labor/orte
target/musik-labor/ace/.venv/bin/python tools/make_music.py fertig target/musik-labor/orte
target/musik-labor/ace/.venv/bin/python tools/make_sounds.py
```

Der erste Aufruf spielt für jeden Ort acht Fassungen ein. Mit Namen dahinter (`titel zimmer wohnung garten insel`) entstehen nur diese. Hör sie an und trag je zwei in `PICKS` ein. Der zweite Aufruf schneidet sie zu und schreibt sie ins Spiel. Auch `make_sounds.py` nimmt einzelne Namen an. `cargo test --release --locked sound::` prüft Länge und Pegel aller Dateien und die Auslöser.
