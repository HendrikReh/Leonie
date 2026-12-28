"""Das gemeinsame Thema von Leonie und Ina: eigene Melodie, F-Dur, 4/4.

Leonies Motiv steigt neugierig auf (C F G A), Inas Antwort fällt weich zurück.
Alle Musikstücke des Spiels sind Fassungen dieser sechzehn Takte."""

import numpy as np

import klang as k

BPM = 92
F, G, A, B, C, D, E = 77, 79, 81, 82, 72, 74, 76  # B is the German B, English B flat
C2, D2 = 84, 86

# (note or None, beats), one row per bar, with the chord below it
BARS = [
    ("F", [(C, 0.5), (F, 0.5), (G, 0.5), (A, 1.5), (F, 1)]),
    ("Dm", [(A, 0.5), (G, 0.5), (F, 1), (D, 2)]),
    ("Bb", [(D, 0.5), (F, 0.5), (G, 0.5), (B, 1.5), (A, 1)]),
    ("C", [(G, 1), (E, 1), (C, 2)]),
    ("F", [(C, 0.5), (F, 0.5), (G, 0.5), (A, 1.5), (C2, 1)]),
    ("Gm", [(B, 0.5), (A, 0.5), (G, 1), (D, 2)]),
    ("C7", [(E, 0.5), (F, 0.5), (G, 1), (B, 1), (E, 1)]),
    ("F", [(F, 3), (None, 1)]),
    ("Bb", [(F, 1), (D, 0.5), (F, 0.5), (B, 2)]),
    ("F", [(A, 1), (F, 0.5), (A, 0.5), (C2, 2)]),
    ("Gm", [(B, 0.5), (A, 0.5), (G, 1), (D, 1), (G, 1)]),
    ("C", [(G, 0.5), (F, 0.5), (E, 1), (C, 2)]),
    ("F", [(C, 0.5), (F, 0.5), (G, 0.5), (A, 1.5), (F, 1)]),
    ("Dm", [(D2, 1), (C2, 0.5), (A, 0.5), (F, 2)]),
    ("C7", [(G, 0.5), (A, 0.5), (B, 1), (A, 0.5), (G, 0.5), (E, 1)]),
    ("F", [(F, 4)]),
]
CHORDS = {  # bass, then the broken chord
    "F": (41, [53, 60, 65, 69]),
    "Dm": (38, [50, 57, 62, 65]),
    "Bb": (46, [58, 62, 65, 70]),
    "C": (36, [48, 55, 60, 64]),
    "Gm": (43, [55, 58, 62, 67]),
    "C7": (36, [48, 58, 60, 64]),
}
PATTERN = [0, 2, 1, 3, 2, 3, 1, 2]


def beat(bpm=BPM):
    return 60 / bpm


def melody(bpm=BPM, shift=0):
    """(start in seconds, seconds, note) of the whole theme"""
    at, out = 0.0, []
    for _, bar in BARS:
        assert sum(n for _, n in bar) == 4
        for note, beats in bar:
            if note:
                out.append((at * beat(bpm), beats * beat(bpm), note + shift))
            at += beats
    return out


# Begleitungen: (Partitur, Beginn des Taktes, Länge eines Schlags, Bass, Akkord)


def broken(s, start, b, bass, chord):
    """Music box and piano: broken chords"""
    s.add(k.string(bass, 2.4, 0.5, 0.8), start, side=-0.1)
    s.add(k.string(bass + 12, 1.6, 0.22, 0.8), start + 2 * b, side=-0.1)
    for j, step in enumerate(PATTERN):
        s.add(k.string(chord[step], 1.5, 0.20 + 0.04 * (j % 4 == 0), 0.7, j), start + j * b / 2, side=0.25)


def strum(s, start, b, bass, chord):
    """Ukulele: bass on one and three, short strokes in between"""
    s.add(k.string(bass, 0.9, 0.6, 0.85), start, side=-0.1)
    s.add(k.string(bass + 7, 0.8, 0.42, 0.85), start + 2 * b, side=-0.1)
    strings = [n + 12 if n < 60 else n for n in chord]
    for at, gain, down in ((1, 0.10, True), (1.5, 0.05, False), (3, 0.10, True), (3.5, 0.06, False)):
        for i, note in enumerate(sorted(strings, reverse=not down)):
            s.add(k.string(note, 0.42, gain, 0.35, i), start + at * b + i * 0.013, side=0.3)


def ensemble(s, start, b, bass, chord):
    """Storybook orchestra: held strings, plucked bass, a little harp"""
    for i, note in enumerate(chord[:3]):
        s.add(k.bows(note, 4 * b + 0.35, 0.20), start, side=(i - 1) * 0.5)
    for at, note in ((0, bass), (2, bass + 7)):
        s.add(k.string(note, 0.8, 0.42, 0.85), start + at * b, side=-0.2)
    for j in (1, 3, 5, 7):
        s.add(k.string(chord[PATTERN[j]] + 12, 1.0, 0.09, 0.6, j), start + j * b / 2, side=0.5)


def lullaby(s, start, b, bass, chord):
    """Children's room: quiet strings under a slow music box"""
    for i, note in enumerate(chord[:3]):
        s.add(k.bows(note, 4 * b + 0.4, 0.15), start, side=(i - 1) * 0.5)
    s.add(k.string(bass, 2.2, 0.30, 0.85), start)
    for j, step in ((0, 0), (2, 1), (4, 2), (6, 1)):
        s.add(k.musicbox(chord[step] + 12, 1.8, 0.10), start + j * b / 2, side=0.4)


def pizzicato(s, start, b, bass, chord):
    """Flat: short plucked strings, bass and answer"""
    for at, note, gain in ((0, bass, 0.5), (2, bass + 7, 0.4)):
        s.add(k.string(note, 0.45, gain, 0.85), start + at * b, side=-0.2)
    for at in (1, 1.5, 3, 3.5):
        for i, note in enumerate(chord[1:4]):
            s.add(k.string(note, 0.28, 0.15 if at % 1 == 0 else 0.08, 0.7, i), start + at * b, side=0.15 + 0.2 * i)


def household(s, start, b, bass, chord):
    """Flat: the same plucked strings over a thin held chord that carries the melody"""
    pizzicato(s, start, b, bass, chord)
    for i, note in enumerate(chord[1:4]):
        s.add(k.bows(note, 4 * b + 0.3, 0.12), start, side=(i - 1) * 0.5)


def meadow(s, start, b, bass, chord):
    """Garden: running harp over open strings"""
    for i, note in enumerate((chord[0], chord[1], chord[3])):
        s.add(k.bows(note, 4 * b + 0.4, 0.17), start, side=(i - 1) * 0.6)
    s.add(k.string(bass, 1.8, 0.36, 0.85), start, side=-0.2)
    for j in range(8):
        note = sorted(chord)[(0, 1, 2, 3, 3, 2, 1, 2)[j]]
        s.add(k.string(note + (12 if j in (3, 4) else 0), 1.3, 0.15, 0.6, j), start + j * b / 2, side=0.45 - 0.1 * j)


def stars(s, start, b, bass, chord):
    """Island: wide floating chords and single bells"""
    for i, note in enumerate((bass + 12, chord[1], chord[2], chord[3])):
        s.add(k.bows(note, 4 * b + 1.2, 0.17), start, side=(i - 1.5) * 0.5)
    for j, step in ((1, 3), (3, 1), (5, 2)):
        s.add(k.bell(chord[step] + 12, 2.0, 0.07), start + j * b / 2 + 0.02, side=(j - 3) * 0.3)
    s.add(k.string(chord[0], 2.4, 0.16, 0.8), start)


def pluck(note, seconds, gain=1.0):
    # An octave lower and rounder than the comb of the music box
    return k.string(note - 12, 1.2, gain * 1.4, 0.8) + k.kalimba(note - 12, 1.2, gain * 0.35)


def held(lead):
    """Struck instruments ring as long as they like"""
    return lambda note, seconds, gain=1.0: lead(note, gain=gain)


def doubled(note, seconds, gain=1.0):
    """Flute with a music box shining through"""
    n = max(seconds, 1.4)
    x = k.musicbox(note, n, gain * 0.3)
    y = k.flute(note, seconds, gain * 0.9)
    x[: len(y)] += y
    return x


def template(lead=held(k.musicbox), backing=broken, bpm=BPM, shift=0):
    """Clean model of the theme for the music generator and for listening"""
    b = beat(bpm)
    s = k.Score(len(BARS) * 4 * b + 3)
    for i, (name, _) in enumerate(BARS):
        bass, chord = CHORDS[name]
        backing(s, i * 4 * b, b, bass + shift, [n + shift for n in chord])
    for at, seconds, note in melody(bpm, shift):
        s.add(lead(note, seconds, 0.62), at)
    return k.finish(k.room(s.x, 1.4, 0.22), -19, -2)


def fingerprint(x, bpm=BPM, shift=0):
    """Chroma per half beat, to measure whether a version still follows the theme"""
    from scipy import signal

    mono = np.atleast_2d(x).mean(axis=0)
    size = 8192
    freqs, times, z = signal.stft(mono, k.RATE, nperseg=size, noverlap=size - 1200)
    scale = 2 ** (shift / 12)
    use = (freqs > 480 * scale) & (freqs < 1250 * scale)
    chroma = np.zeros((12, len(times)))
    for row, f in zip(np.abs(z)[use], freqs[use]):
        chroma[int(round(12 * np.log2(f / 440) + 69)) % 12] += row**2
    grid = beat(bpm) / 2
    count = min(int(times[-1] / grid), len(BARS) * 8)
    cells = np.array([chroma[:, (times >= i * grid) & (times < (i + 1) * grid)].mean(axis=1) for i in range(count)])
    cells = np.sqrt(cells)
    return cells / (np.linalg.norm(cells, axis=1, keepdims=True) + 1e-9)


def target(shift=0):
    """What the melody alone should look like in `fingerprint`"""
    grid = beat() / 2
    cells = np.zeros((len(BARS) * 8, 12))
    for at, length, note in melody(BPM, shift):
        for i in range(int(round(at / grid)), int(round((at + length) / grid))):
            cells[i, note % 12] = 1
    return cells
