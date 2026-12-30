import AppKit
import AVFoundation

// The microphone is never used by the game. Only approved takes go into Stimmen/.
let files = FileManager.default
let library = files.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
let takes = Takes(root: library.appendingPathComponent("Leonie", isDirectory: true))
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

// Only explicit approval publishes an exact line filename. The game has
// no path to the drafts folder. Never enumerate recordings to build logs.
struct Takes {
    let root: URL
    var approved: URL { root.appendingPathComponent("Stimmen") }
    var legacy: URL { root.appendingPathComponent("Prototype-0.1/Stimmen") }
    var drafts: URL { root.appendingPathComponent("Entwuerfe") }
    private func prepare(_ dir: URL) throws {
        try files.createDirectory(at: dir, withIntermediateDirectories: true, attributes: [.posixPermissions: 0o700])
        let attrs = try files.attributesOfItem(atPath: dir.path)
        guard attrs[.type] as? FileAttributeType == .typeDirectory else { throw BadTake() }
    }

    private func regular(_ url: URL) -> Bool {
        guard let attrs = try? files.attributesOfItem(atPath: url.path) else { return false }
        return attrs[.type] as? FileAttributeType == .typeRegular
    }
    func active(_ file: String) -> URL? {
        let saved = approved.appendingPathComponent(file)
        if regular(saved) { return saved }
        let old = legacy.appendingPathComponent(file)
        return !files.fileExists(atPath: saved.path + ".retired") && regular(old) ? old : nil
    }
    func publish(_ bytes: Data, _ file: String) throws {
        try prepare(approved)
        let saved = approved.appendingPathComponent(file)
        try bytes.write(to: saved, options: .atomic)
    }
    func remove(_ file: String, trash: (URL) throws -> Void) throws {
        guard let current = active(file) else { return }
        // Removing a replacement must never reactivate a retained V1 take.
        if current.deletingLastPathComponent().path == approved.path {
            try Data().write(to: approved.appendingPathComponent(file + ".retired"), options: .atomic)
        }
        try trash(current)
    }
    func start() throws -> URL {
        try prepare(drafts)
        return drafts.appendingPathComponent(".probe-\(UUID().uuidString).wav")
    }
    func cleanAbandoned(now: Date = Date()) {
        // The studio limits takes to seven seconds. Leave recent files alone
        // in case another Studio process is still recording or trimming.
        for dir in [drafts, legacy] {
            guard let attrs = try? files.attributesOfItem(atPath: dir.path),
                  attrs[.type] as? FileAttributeType == .typeDirectory,
                  let entries = try? files.contentsOfDirectory(at: dir, includingPropertiesForKeys: nil) else { continue }
            for url in entries {
                let name = url.lastPathComponent
                guard name.hasPrefix(".probe-"), name.hasSuffix(".wav"),
                      let id = UUID(uuidString: String(name.dropFirst(7).dropLast(4))),
                      name == ".probe-\(id.uuidString).wav", regular(url),
                      let attrs = try? files.attributesOfItem(atPath: url.path),
                      let modified = attrs[.modificationDate] as? Date,
                      now.timeIntervalSince(modified) >= 60 else { continue }
                try? files.removeItem(at: url)
            }
        }
    }
}

func checkTakes() throws {
    let root = files.temporaryDirectory.appendingPathComponent(UUID().uuidString)
    try files.createDirectory(at: root, withIntermediateDirectories: false)
    defer { try? files.removeItem(at: root) }
    let store = Takes(root: root)
    let file = "Love.wav"
    let raw = try store.start()
    let format = AVAudioFormat(standardFormatWithSampleRate: 24000, channels: 1)!
    let buffer = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: 6000)!
    buffer.frameLength = 6000
    for i in 0..<6000 { buffer.floatChannelData![0][i] = Float(i % 64 - 32) / 100 }
    do {
        let output = try AVAudioFile(forWriting: raw, settings: [AVFormatIDKey: kAudioFormatLinearPCM,
            AVSampleRateKey: 24000, AVNumberOfChannelsKey: 1, AVLinearPCMBitDepthKey: 16])
        try output.write(from: buffer)
    }
    precondition(store.active(file) == nil)
    let bytes = try cleanTake(raw)
    try files.createDirectory(at: store.legacy, withIntermediateDirectories: true)
    let old = store.legacy.appendingPathComponent(file)
    try bytes.write(to: old)
    precondition(store.active(file)?.path == old.path)
    let stray = store.drafts.appendingPathComponent(".probe-not-a-recording.wav")
    try bytes.write(to: stray)
    store.cleanAbandoned()
    precondition(files.fileExists(atPath: raw.path))
    store.cleanAbandoned(now: Date().addingTimeInterval(120))
    precondition(!files.fileExists(atPath: raw.path) && files.fileExists(atPath: stray.path))
    try store.publish(bytes, file)
    let read = try Data(contentsOf: store.active(file)!)
    precondition(bytes == read)
    try store.remove(file) { try files.moveItem(at: $0, to: root.appendingPathComponent("private-trash")) }
    precondition(store.active(file) == nil && files.fileExists(atPath: old.path))
    print("Synthetic Studio checks passed")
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
    var file: String { lines[choices.indexOfSelectedItem][0] + ".wav" }
    var exists: Bool { !CommandLine.arguments.contains("--preview") && takes.active(file) != nil }

    func applicationDidFinishLaunching(_ notification: Notification) {
        if !CommandLine.arguments.contains("--preview") { takes.cleanAbandoned() }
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
            let url = try takes.start()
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
            guard let audio = try draft ?? takes.active(file).map({ try Data(contentsOf: $0) }) else { throw BadTake() }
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
            try takes.publish(draft, file)
            self.draft = nil
            sync("Gespeichert! Beim nächsten Mal hörst du diesen Satz mit deiner Stimme.")
        } catch { sync("Die Aufnahme konnte nicht gespeichert werden.") }
    }

    @objc func remove() {
        guard confirm("Aufnahme in den Papierkorb legen und die Spielstimme verwenden?", "In den Papierkorb") else { return }
        do {
            try takes.remove(file) { try files.trashItem(at: $0, resultingItemURL: nil) }
            selectLine()
        } catch { sync("Die Aufnahme konnte nicht entfernt werden.") }
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
    func applicationWillTerminate(_ notification: Notification) {
        recorder?.stop()
        clearScratch()
    }
}

if CommandLine.arguments.dropFirst().first == "--self-test" {
    try checkTakes()
} else if CommandLine.arguments.count == 4 && CommandLine.arguments[1] == "--check" {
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
