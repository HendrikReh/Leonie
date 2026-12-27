import AppKit
import AVFoundation

// The microphone is never used by the game. Only approved takes go into Stimmen/.
let files = FileManager.default
let library = files.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
let home = library.appendingPathComponent("Leonie/Prototype-0.1/Stimmen", isDirectory: true)
let script = try String(contentsOf: Bundle.main.url(forResource: "lines", withExtension: "tsv")!, encoding: .utf8)
let lines = script.split(separator: "\n").map { $0.components(separatedBy: "\t") }

struct BadTake: Error {}

// Trim silence and even out microphone levels. Always export 24 kHz mono PCM.
func cleanTake(_ url: URL) throws -> Data {
    let source = try AVAudioFile(forReading: url)
    guard source.processingFormat.channelCount == 1, source.processingFormat.sampleRate == 24000,
          source.length >= 3600, source.length <= 192000,
          let buffer = AVAudioPCMBuffer(pcmFormat: source.processingFormat,
                                        frameCapacity: AVAudioFrameCount(source.length)) else { throw BadTake() }
    try source.read(into: buffer)
    let samples = UnsafeBufferPointer(start: buffer.floatChannelData![0], count: Int(buffer.frameLength))
    let peak = samples.reduce(Float(0)) { max($0, abs($1)) }
    guard peak > 0.008,
          let start = samples.firstIndex(where: { abs($0) > peak * 0.035 }),
          let end = samples.lastIndex(where: { abs($0) > peak * 0.035 }),
          end - start >= 1800 else { throw BadTake() }
    let take = samples[max(0, start - 1920)..<min(samples.count, end + 3360)]
    guard take.count >= 3600 else { throw BadTake() }
    var wav = Data()
    func put<T: FixedWidthInteger>(_ x: T) {
        var value = x.littleEndian
        withUnsafeBytes(of: &value) { wav.append(contentsOf: $0) }
    }
    wav.append(contentsOf: "RIFF".utf8)
    put(UInt32(36 + 2 * take.count))
    wav.append(contentsOf: "WAVEfmt ".utf8)
    put(UInt32(16)); put(UInt16(1)); put(UInt16(1))
    put(UInt32(24000)); put(UInt32(48000)); put(UInt16(2)); put(UInt16(16))
    wav.append(contentsOf: "data".utf8)
    put(UInt32(2 * take.count))
    for sample in take { put(Int16(sample * (26000 / peak))) }
    return wav
}

final class Studio: NSObject, NSApplicationDelegate, AVAudioRecorderDelegate {
    let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 596, height: 384),
                          styleMask: [.titled, .closable, .miniaturizable], backing: .buffered, defer: false)
    let choices = NSPopUpButton()
    let record = NSButton()
    let listen = NSButton()
    let save = NSButton()
    let revert = NSButton()
    let status = NSTextField(labelWithString: "")
    var recorder: AVAudioRecorder?
    var player: AVAudioPlayer?
    var draft: Data?
    var scratch: URL?
    var saved: URL { home.appendingPathComponent(lines[choices.indexOfSelectedItem][0] + ".wav") }
    var exists: Bool { files.fileExists(atPath: saved.path) }

    func applicationDidFinishLaunching(_ notification: Notification) {
        window.title = "Leonies Stimmenstudio"
        window.isReleasedWhenClosed = false
        let box = window.contentView!
        func add(_ view: NSView, _ x: Int, _ y: Int, _ w: Int, _ h: Int) {
            view.frame = NSRect(x: x, y: y, width: w, height: h)
            box.addSubview(view)
        }
        let title = NSTextField(labelWithString: "Deine Stimme im Spiel")
        title.font = .systemFont(ofSize: 28, weight: .bold)
        add(title, 36, 308, 526, 42)
        add(NSTextField(labelWithString: "Wähle einen Satz und sprich ihn nach dem Klick auf „Aufnehmen“."), 36, 277, 530, 24)
        choices.addItems(withTitles: lines.map { $0[1] })
        choices.font = .systemFont(ofSize: 20, weight: .medium)
        choices.controlSize = .large
        choices.target = self
        choices.action = #selector(selectLine)
        add(choices, 31, 214, 535, 48)
        for (index, item) in [(record, "Aufnehmen", #selector(toggle)),
                              (listen, "Anhören", #selector(preview)),
                              (save, "Übernehmen", #selector(approve))].enumerated() {
            let (button, label, action) = item
            button.title = label
            button.bezelStyle = .rounded
            button.controlSize = .large
            button.target = self
            button.action = action
            add(button, 30 + index * 180, 158, 176, 44)
        }
        record.bezelColor = .systemPink
        save.bezelColor = .systemBlue
        status.font = .systemFont(ofSize: 14, weight: .medium)
        status.maximumNumberOfLines = 2
        status.lineBreakMode = .byWordWrapping
        add(status, 36, 104, 526, 46)
        revert.title = "Eigene Aufnahme entfernen …"
        revert.bezelStyle = .rounded
        revert.target = self
        revert.action = #selector(remove)
        add(revert, 30, 65, 252, 32)
        let note = NSTextField(labelWithString: "Nur auf diesem Mac  ·  Kein Upload  ·  Ohne Aufnahme spricht die Spielstimme")
        note.textColor = .secondaryLabelColor
        note.font = .systemFont(ofSize: 12)
        add(note, 36, 24, 530, 22)
        selectLine()
        window.center()
        window.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
        if CommandLine.arguments.count == 3 && CommandLine.arguments[1] == "--preview" {
            box.layoutSubtreeIfNeeded()
            if let rep = box.bitmapImageRepForCachingDisplay(in: box.bounds) {
                box.cacheDisplay(in: box.bounds, to: rep)
                try? rep.representation(using: .png, properties: [:])?.write(to: URL(fileURLWithPath: CommandLine.arguments[2]))
            }
            NSApp.terminate(nil)
        }
    }

    func sync(_ message: String) {
        let active = recorder != nil
        choices.isEnabled = !active
        listen.isEnabled = !active && (draft != nil || exists)
        save.isEnabled = !active && draft != nil
        revert.isEnabled = !active && exists
        record.title = active ? "Stopp" : (draft == nil ? "Aufnehmen" : "Neu aufnehmen")
        status.stringValue = message
    }

    @objc func selectLine() {
        player?.stop()
        draft = nil
        sync(exists ? "Deine Aufnahme ist im Spiel aktiv." : "Für diesen Satz ist die Spielstimme aktiv.")
    }

    @objc func toggle() {
        if let recorder {
            recorder.stop()
            return
        }
        player?.stop()
        record.isEnabled = false
        choices.isEnabled = false
        AVCaptureDevice.requestAccess(for: .audio) { granted in
            DispatchQueue.main.async {
                self.record.isEnabled = true
                guard granted else {
                    self.sync("Bitte erlaube den Mikrofonzugriff in den Systemeinstellungen unter Datenschutz & Sicherheit.")
                    return
                }
                self.start()
            }
        }
    }

    func start() {
        do {
            try files.createDirectory(at: home, withIntermediateDirectories: true, attributes: [.posixPermissions: 0o700])
            let url = home.appendingPathComponent(".probe-\(UUID().uuidString).wav")
            scratch = url
            let mic = try AVAudioRecorder(url: url, settings: [
                AVFormatIDKey: kAudioFormatLinearPCM, AVSampleRateKey: 24000,
                AVNumberOfChannelsKey: 1, AVLinearPCMBitDepthKey: 16,
                AVLinearPCMIsFloatKey: false, AVLinearPCMIsBigEndianKey: false
            ])
            mic.delegate = self
            guard mic.record(forDuration: 7) else { throw BadTake() }
            recorder = mic
            sync("●  Sprich jetzt. Drücke danach „Stopp“. Nach 7 Sekunden endet die Aufnahme automatisch.")
        } catch {
            clearScratch()
            sync("Aufnahme nicht möglich. Prüfe bitte das Mikrofon und die Toneingabe.")
        }
    }

    func clearScratch() {
        if let scratch { try? files.removeItem(at: scratch) }
        scratch = nil
    }

    func audioRecorderDidFinishRecording(_ mic: AVAudioRecorder, successfully ok: Bool) {
        recorder = nil
        defer { clearScratch() }
        guard ok, let audio = try? cleanTake(mic.url) else {
            sync("Zu kurz oder zu leise. Bitte noch einmal aufnehmen.")
            return
        }
        draft = audio
        sync("Hör dir die Probe an. Erst „Übernehmen“ speichert sie für das Spiel.")
    }

    @objc func preview() {
        player?.stop()
        do {
            let audio = try draft ?? Data(contentsOf: saved)
            player = try AVAudioPlayer(data: audio)
            if player?.play() != true { throw BadTake() }
        } catch { sync("Die Aufnahme konnte nicht abgespielt werden.") }
    }

    func confirm(_ question: String, _ action: String) -> Bool {
        let alert = NSAlert()
        alert.messageText = question
        alert.informativeText = choices.titleOfSelectedItem ?? ""
        alert.addButton(withTitle: "Abbrechen")
        alert.addButton(withTitle: action)
        return alert.runModal() == .alertSecondButtonReturn
    }

    @objc func approve() {
        guard let draft, !exists || confirm("Bisherige Aufnahme ersetzen?", "Ersetzen") else { return }
        do {
            try draft.write(to: saved, options: .atomic)
            self.draft = nil
            sync("Gespeichert! Beim nächsten Mal hörst du diesen Satz mit deiner Stimme.")
        } catch { sync("Die Aufnahme konnte nicht gespeichert werden.") }
    }

    @objc func remove() {
        guard confirm("Aufnahme in den Papierkorb legen und die Spielstimme verwenden?", "In den Papierkorb") else { return }
        do {
            try files.trashItem(at: saved, resultingItemURL: nil)
            selectLine()
        } catch { sync("Die Aufnahme konnte nicht entfernt werden.") }
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
    func applicationWillTerminate(_ notification: Notification) {
        recorder?.stop()
        clearScratch()
    }
}

if CommandLine.arguments.count == 4 && CommandLine.arguments[1] == "--check" {
    let wav = try cleanTake(URL(fileURLWithPath: CommandLine.arguments[2]))
    let preview = try AVAudioPlayer(data: wav)
    print("Clips: \(lines.count), duration: \(preview.duration)")
    try wav.write(to: URL(fileURLWithPath: CommandLine.arguments[3]))
} else {
    let app = NSApplication.shared
    let studio = Studio()
    app.setActivationPolicy(.regular)
    app.delegate = studio
    app.run()
}
