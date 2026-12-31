"""Berechnet alle Geräusche des Spiels, nichts ist aufgenommen oder geladen.

Aufruf: python tools/make_sounds.py [name ...]
Die Namen entsprechen den Einträgen in src/sound.rs. Jede Funktion bekommt die
Nummer der Variante, damit sich häufige Geräusche nicht wiederholen."""

import pathlib
import sys

import numpy as np
import soundfile as sf

import klang as k

OUT = pathlib.Path(__file__).resolve().parent.parent / "assets" / "sounds"
SOUNDS = {}


def sound(loudness, takes=1, loop=False):
    """Loudness of the loudest 400 ms in LUFS. The voices sit at -18."""

    def keep(make):
        SOUNDS[make.__name__] = (loudness, takes, loop, make)
        return make

    return keep


# Schritte ------------------------------------------------------------------


def step(low, high, thump, seed, body=0.9, grit=0.5, length=0.16):
    """One soft shoe: heel, then the ball of the foot"""
    s = k.Score(length + 0.08)
    r = k.rng(seed)
    for at, gain in ((0, 1), (0.034 + r.uniform(0, 0.012), 0.55)):
        t = k.time(length)
        f = thump * r.uniform(0.92, 1.08) * (1 + 0.6 * np.exp(-t / 0.012))
        heel = np.sin(2 * np.pi * np.cumsum(f) / k.RATE) * np.exp(-t / 0.028)
        rub = k.noise(length, low, high, seed + int(at * 1000)) * np.exp(-t / 0.02)
        rub *= np.clip(t / 0.003, 0, 1)
        s.add(body * heel * np.clip(t / 0.002, 0, 1) + grit * rub, at, gain)
    return s.x[0]


@sound(-31, 5)
def StepWood(i):
    x = step(300, 1900, 128, i + 3, 0.8, 0.35)
    plank = k.modes(208 + 13 * i, [1, 2.3, 3.9], [0.35, 0.14, 0.06], [0.03, 0.018, 0.01], 0.2)
    x[: len(plank)] += plank
    return k.room(x, 0.4, 0.08, 3500)


@sound(-34, 5)
def StepRug(i):
    return step(160, 800, 84, i + 21, 0.9, 0.5)


@sound(-33, 5)
def StepGrass(i):
    x = step(500, 2400, 78, i + 41, 0.45, 0.25, 0.2)
    r = k.rng(i + 77)
    blades = np.zeros(int(0.2 * k.RATE))
    for _ in range(26):
        at = int(r.beta(1.6, 3) * 0.17 * k.RATE)
        n = min(int(r.uniform(0.004, 0.014) * k.RATE), len(blades) - at)
        weight = r.uniform(0.2, 1) * np.exp(-at / k.RATE / 0.055)
        blades[at : at + n] += weight * np.hanning(n) * r.standard_normal(n)
    blades = k.band(blades, 1400, 5200) * k.swell(0.2, 0.012, 0.12)
    x[: len(blades)] += blades * 0.55
    return x


@sound(-32, 4)
def StepTile(i):
    x = step(700, 3200, 150, i + 61, 0.6, 0.4, 0.13)
    tile = k.modes(640 + 40 * i, [1, 2.76], [0.12, 0.06], [0.014, 0.008], 0.1)
    x[: len(tile)] += tile
    return k.room(x, 0.6, 0.13, 4200)


@sound(-32, 4)
def StepStone(i):
    return step(420, 2600, 105, i + 81, 0.8, 0.6, 0.15)


@sound(-33, 3)
def StepSoft(i):
    """Bed and sofa"""
    n = 0.22
    x = step(120, 600, 70, i + 101, 0.9, 0.4, 0.2)
    cloth = k.noise(n, 600, 2600, i + 111) * k.swell(n, 0.05, 0.15) * 0.12
    x[: len(cloth)] += cloth
    return x


@sound(-29, 4)
def Rung(i):
    """Hand and foot on the painted ladder"""
    s = k.Score(0.35)
    s.add(k.wood(270 + 22 * i, 0.25, i + 7, 0.25), 0.0, 0.7)
    s.add(step(200, 1200, 110, i + 121, 0.6, 0.35), 0.03, 0.6)
    return k.room(s.x, 0.4, 0.08, 3500)


# Bewegung ------------------------------------------------------------------


@sound(-29, 3)
def Jump(i):
    n = 0.26
    s = k.Score(0.8)
    s.add(k.noise(n, 500, 3200, i + 5) * k.swell(n, 0.05, 0.2) * 0.35)
    s.add(k.kalimba((65, 67, 69)[i], 0.6, 0.20), 0.0)
    s.add(k.kalimba((72, 74, 76)[i], 0.7, 0.26), 0.06)
    return k.room(s.x, 0.4, 0.08)


@sound(-26)
def AirJump(_):
    """Second jump with the witch hat"""
    s = k.Score(1.5)
    n = 0.34
    s.add(k.noise(n, 900, 5200, 6) * k.swell(n, 0.06, 0.26) * 0.30)
    for i, note in enumerate((77, 81, 84, 89)):
        s.add(k.bell(note, 1.0, 0.16), 0.02 + i * 0.045, side=-0.4 + 0.27 * i)
    return k.room(s.x, 0.9, 0.2, 7000)


@sound(-27, 3)
def Land(i):
    return step(130, 900, 76, i + 141, 1.1, 0.4, 0.22)


@sound(-24)
def Bounce(_):
    """Mattress and sofa: springs give in, then push back"""
    t = k.time(0.75)
    glide = 118 * (1 + 0.9 * (1 - np.exp(-t / 0.10))) * (1 + 0.05 * np.exp(-t / 0.2) * np.sin(2 * np.pi * 13 * t))
    phase = 2 * np.pi * np.cumsum(glide) / k.RATE
    x = (np.sin(phase) + 0.30 * np.sin(2 * phase) + 0.10 * np.sin(3.02 * phase)) * np.exp(-t / 0.17)
    x *= np.clip(t / 0.006, 0, 1)
    puff = k.noise(0.12, 150, 900, 60) * k.swell(0.12, 0.01, 0.1)
    x[: len(puff)] += 0.6 * puff
    s = k.Score(1.1).add(x, 0, 0.9).add(k.kalimba(65, 0.9, 0.24), 0.05)
    return k.room(s.x, 0.4, 0.08)


@sound(-24)
def Cap(_):
    """Big soft mushroom"""
    t = k.time(0.6)
    f = 150 * (1 + 1.5 * (1 - np.exp(-t / 0.13)))
    x = np.sin(2 * np.pi * np.cumsum(f) / k.RATE) * np.exp(-t / 0.15) * np.clip(t / 0.008, 0, 1)
    s = k.Score(1.3).add(x, 0, 0.9)
    s.add(k.noise(0.16, 200, 1200, 3) * k.swell(0.16, 0.01, 0.14), 0, 0.35)
    for i, note in enumerate((72, 77, 81)):
        s.add(k.musicbox(note, 1.0, 0.14), 0.08 + i * 0.06)
    return k.room(s.x, 0.6, 0.12)


@sound(-23)
def Slide(_):
    n = 1.0
    t = k.time(n)
    p = t / n
    rush = k.noise(n, 350, 1500, 11) * (1 - p) + k.noise(n, 900, 3600, 12) * p
    rush *= k.swell(n, 0.2, 0.22) * (0.35 + 0.65 * p) * (1 + 0.12 * np.sin(2 * np.pi * 21 * t))
    s = k.Score(1.9).add(rush * 0.5)
    for i, note in enumerate([84, 81, 79, 77, 74, 72, 69, 67, 65]):
        s.add(k.kalimba(note, 0.8, 0.24), 0.05 + 0.88 * (i / 9) ** 0.72)
    return k.room(s.x, 0.6, 0.12)


# Spielplatz ----------------------------------------------------------------


def grains(seconds, count, seed, low, high, early=2.0, late=3.0):
    """Many tiny grains that rub against each other"""
    r = k.rng(seed)
    x = np.zeros(int(seconds * k.RATE))
    for _ in range(count):
        n = int(r.uniform(0.001, 0.005) * k.RATE)
        at = int(r.beta(early, late) * (len(x) - n - 1))
        x[at : at + n] += r.uniform(0.15, 1) * np.hanning(n) * r.standard_normal(n)
    x = k.band(x, low, high)
    return x / (np.abs(x).max() + 1e-9)


@sound(-33, 4)
def StepSand(i):
    x = step(180, 900, 72, i + 601, 0.8, 0.15, 0.22)
    sand = grains(0.26, 260, i + 611, 1500, 6000, 1.6, 3.2)
    x = np.pad(x, (0, max(0, len(sand) - len(x))))
    x[: len(sand)] += 0.42 * sand
    return x


@sound(-29, 2)
def Swing(i):
    """The seat rushes past, first forward and then back"""
    n = 0.75
    t = k.time(n)
    x = k.noise(n, 240 + 60 * i, 1300 + 260 * i, 621 + i) * k.swell(n, 0.30, 0.42) * 0.6
    x += k.noise(n, 1200, 3600, 623 + i) * k.swell(n, 0.34, 0.36) ** 2 * 0.14
    s = k.Score(1.2)
    s.add(x * (1 + 0.05 * np.sin(2 * np.pi * 7 * t)), 0, 1.0, -0.25 + 0.5 * i)
    return k.room(s.x, 0.5, 0.1)


@sound(-36, 2)
def Creak(i):
    """The rope turns on its wooden beam"""
    n = 0.30
    s = k.Score(0.6)
    s.add(hinge(631 + i, n, 300 + 70 * i, 460 + 90 * i), 0, 0.5)
    s.add(k.wood(250 + 40 * i, seed=633 + i, hard=0.2), 0.02, 0.25)
    return k.room(s.x, 0.4, 0.1, 3500)


@sound(-28, 2)
def Dig(i):
    """The shovel cuts into the sand and throws it aside"""
    s = k.Score(0.7)
    s.add(k.noise(0.13, 700, 3200, 641 + i) * k.swell(0.13, 0.03, 0.09), 0, 0.5)
    s.add(grains(0.30, 420, 643 + i, 1300, 6500, 1.8, 2.6), 0.07, 0.55, 0.25)
    s.add(step(120, 700, 88, 645 + i, 0.8, 0.2), 0.03, 0.6)
    return s.x


@sound(-28, 2)
def Pat(i):
    """A small hand pats the mould"""
    s = k.Score(0.5)
    s.add(k.modes(190 + 24 * i, [1, 1.9, 3.1], [0.5, 0.2, 0.1], [0.035, 0.02, 0.01], 0.2), 0, 0.8)
    s.add(step(160, 1100, 96, 651 + i, 0.8, 0.3), 0.0, 0.6)
    s.add(grains(0.14, 90, 653 + i, 1400, 5200), 0.02, 0.2)
    return k.room(s.x, 0.4, 0.08)


@sound(-25)
def Cake(_):
    """The mould comes off with a soft pop"""
    s = k.Score(1.7)
    n = 0.12
    t = k.time(n)
    pop = np.sin(2 * np.pi * np.cumsum(260 + 520 * (t / n) ** 2) / k.RATE) * k.swell(n, 0.03, 0.05)
    s.add(pop, 0, 0.5)
    s.add(grains(0.22, 160, 661, 1500, 6000), 0.03, 0.16)
    for i, note in enumerate((72, 77, 81)):
        s.add(k.kalimba(note, 1.1, 0.30), 0.09 + i * 0.075, side=-0.25 + 0.25 * i)
    return k.room(s.x, 0.7, 0.14)


@sound(-22)
def Treasure(_):
    """Something glitters in the sand: a run of bells and a warm chord"""
    s = k.Score(3.6)
    for i, note in enumerate((65, 69, 72, 77, 81, 84, 89)):
        s.add(k.musicbox(note, 1.8, 0.24), i * 0.07, side=-0.5 + 0.16 * i)
        s.add(k.bell(note + 12, 1.4, 0.08), 0.02 + i * 0.07, side=0.5 - 0.16 * i)
    for note in (53, 60, 65, 69, 72):
        s.add(k.string(note, 2.2, 0.20, 0.5), 0.56, side=(note - 62) * 0.05)
    r = k.rng(671)
    for _ in range(14):
        s.add(k.bell(int(r.choice([89, 93, 96, 101])), 0.9, 0.05), 0.5 + r.uniform(0, 1.3), side=r.uniform(-0.8, 0.8))
    return k.room(s.x, 1.2, 0.22, 7500)


@sound(-27)
def Crumble(_):
    """A sand cake becomes a pancake"""
    s = k.Score(0.9)
    s.add(step(90, 600, 70, 681, 1.0, 0.3, 0.2), 0, 0.8)
    s.add(grains(0.6, 900, 682, 1100, 5600, 1.3, 3.6), 0.01, 0.6)
    return k.room(s.x, 0.3, 0.06)


# Bausteine und Kuscheltiere --------------------------------------------------


@sound(-26, 2)
def BlockUp(i):
    s = k.Score(0.5)
    s.add(k.wood(600 + 30 * i, seed=2 + i, hard=0.35), 0.0, 0.5)
    s.add(k.wood(800 + 40 * i, seed=3 + i, hard=0.3), 0.075, 0.42)
    return k.room(s.x, 0.4, 0.10)


@sound(-25, 2)
def BlockDown(i):
    s = k.Score(0.5)
    s.add(k.wood(360 + 30 * i, seed=8 + i, hard=0.35), 0.0, 0.8)
    s.add(step(150, 700, 90, i + 151, 0.8, 0.3), 0.0, 0.6)
    return k.room(s.x, 0.4, 0.10)


@sound(-23)
def Stack(_):
    """Wood on wood with a note. The game raises it with every storey."""
    s = k.Score(1.4)
    s.add(k.wood(430, seed=4, hard=0.7), 0, 0.8)
    s.add(k.wood(300, seed=14, hard=0.3), 0.018, 0.4)
    s.add(k.kalimba(65, 1.2, 0.42), 0.01)
    return k.room(s.x, 0.6, 0.12)


@sound(-31, 4)
def Push(i):
    """A block slides a hand's breadth"""
    n = 0.22
    t = k.time(n)
    x = k.noise(n, 260, 1300, i + 161) * k.swell(n, 0.04, 0.13) * (1 + 0.3 * np.sin(2 * np.pi * (31 + 3 * i) * t))
    x += 0.5 * k.noise(n, 90, 260, i + 171) * k.swell(n, 0.05, 0.14)
    return x


@sound(-26, 4)
def Clack(i):
    """A block tumbles over the floor: a hard edge and two short bounces"""
    s = k.Score(0.8)
    r = k.rng(501 + i)
    for at, gain in ((0, 1), (0.085 + r.uniform(0, 0.03), 0.45), (0.15 + r.uniform(0, 0.04), 0.22)):
        s.add(k.wood(420 * r.uniform(0.86, 1.2), seed=511 + i, hard=0.75), at, 0.7 * gain, r.uniform(-0.4, 0.4))
        s.add(k.wood(260 * r.uniform(0.9, 1.1), seed=521 + i, hard=0.3), at + 0.006, 0.4 * gain)
    return k.room(s.x, 0.5, 0.12)


@sound(-32, 2)
def Turn(i):
    """A quarter turn in the hands"""
    s = k.Score(0.4)
    n = 0.10
    s.add(k.noise(n, 700, 2600, 531 + i) * k.swell(n, 0.03, 0.06), 0, 0.22)
    s.add(k.wood(720 + 60 * i, 0.2, 541 + i, 0.3), 0.05, 0.5)
    return k.room(s.x, 0.4, 0.08)


def hinge(seed, n, low, high):
    """The lid of the old chest creaks a little: many tiny slips of the wood"""
    t = k.time(n)
    r = k.rng(seed)
    x = np.zeros(len(t))
    at = 0.03
    while at < n - 0.08:
        u = at / n
        f = low + (high - low) * np.sin(np.pi * u * 0.8) + r.uniform(-25, 25)
        i = int(at * k.RATE)
        tick = k.modes(f, [1, 2.1, 3.3], [0.5, 0.3, 0.12], [0.012, 0.008, 0.005], 0.05)[: len(x) - i]
        x[i : i + len(tick)] += tick * np.sin(np.pi * u) ** 0.5 * r.uniform(0.5, 1)
        at += 0.012 + 0.016 * r.random() + 0.02 * u
    return x


@sound(-27)
def ChestOpen(_):
    s = k.Score(1.6)
    s.add(k.wood(520, seed=551, hard=0.6), 0, 0.4)
    s.add(hinge(552, 0.42, 420, 700), 0.05, 0.5)
    for i, note in enumerate((65, 69, 72, 77)):
        s.add(k.kalimba(note, 1.0, 0.22), 0.14 + i * 0.07, side=-0.3 + 0.2 * i)
    return k.room(s.x, 0.7, 0.14)


@sound(-28)
def ChestClose(_):
    s = k.Score(1.0)
    s.add(hinge(553, 0.26, 560, 380), 0, 0.35)
    s.add(k.wood(210, seed=554, hard=0.4), 0.27, 0.9)
    s.add(k.wood(330, seed=555, hard=0.5), 0.30, 0.4)
    return k.room(s.x, 0.6, 0.12)


@sound(-28)
def Card(_):
    """Stiff paper in the hand"""
    s = k.Score(0.9)
    n = 0.13
    s.add(k.noise(n, 1600, 6500, 561) * k.swell(n, 0.015, 0.1), 0, 0.5, -0.2)
    s.add(k.noise(0.05, 2200, 7500, 562) * k.swell(0.05, 0.004, 0.04), 0.13, 0.35, 0.2)
    s.add(k.musicbox(77, 0.8, 0.22), 0.06)
    return k.room(s.x, 0.5, 0.1)


@sound(-21)
def Built(_):
    """A picture card is finished: the start of the theme on kalimba and bells"""
    s = k.Score(4.2)
    b = 0.17
    for at, note, long in ((0, 65, 1), (1, 70, 1), (2, 72, 1), (3, 74, 2), (5, 72, 1), (6, 77, 5)):
        s.add(k.kalimba(note, 1.4, 0.42), at * b)
        s.add(k.bell(note + 12, 1.4, 0.13), at * b, side=0.3)
        s.add(k.flute(note, long * b + 0.1, 0.16), at * b, side=-0.2)
    for note in (53, 60, 65, 69):
        s.add(k.string(note, 2.2, 0.22, 0.5), 6 * b, side=(note - 61) * 0.05)
        s.add(k.bows(note, 1.6, 0.10), 6 * b)
    r = k.rng(571)
    for _ in range(12):
        s.add(k.bell(int(r.choice([89, 93, 96, 101])), 0.9, 0.05), 6 * b + r.uniform(0, 1.1), side=r.uniform(-0.8, 0.8))
    return k.room(s.x, 1.3, 0.22, 7500)


@sound(-29, 3)
def ToyUp(i):
    """Plush in both arms"""
    n = 0.3
    x = k.noise(n, 300, 1900, i + 181) * k.swell(n, 0.09, 0.2)
    s = k.Score(0.7).add(x, 0, 0.6).add(k.kalimba((69, 72, 74)[i], 0.6, 0.12), 0.08)
    return s.x


@sound(-31, 2)
def ToyDown(i):
    x = step(140, 700, 86, i + 191, 1.0, 0.5, 0.2)
    return x


@sound(-25)
def Hug(_):
    s = k.Score(3.2)
    cloth = k.noise(0.5, 250, 1400, 201) * k.swell(0.5, 0.2, 0.3)
    s.add(cloth, 0, 0.14)
    for i, note in enumerate((53, 60, 65, 69, 72, 77)):
        s.add(k.string(note, 2.2, 0.26, 0.6), i * 0.085, side=-0.4 + 0.16 * i)
    s.add(k.musicbox(81, 2.0, 0.16), 0.62).add(k.musicbox(84, 2.0, 0.14), 0.86)
    return k.room(s.x, 1.3, 0.22)


# Dinge ---------------------------------------------------------------------


def latch(seed, seconds=0.12):
    x = k.modes(1450, [1, 1.72, 2.9], [0.5, 0.35, 0.2], [0.018, 0.012, 0.008], seconds)
    return x + 0.8 * k.wood(260, seconds, seed, 0.6)


def creak(seconds, seed):
    """Stick and slip of a hinge through the wood of the door"""
    t = k.time(seconds)
    rate = 34 + 30 * np.sin(np.pi * t / seconds) + 5 * np.sin(2 * np.pi * 2.3 * t)
    ticks = np.diff(np.floor(np.cumsum(rate) / k.RATE), prepend=0)
    ticks *= k.rng(seed).uniform(0.6, 1.0, len(ticks))
    x = sum(k.band(ticks, f * 0.93, f * 1.07) * g for f, g in ((410, 1), (730, 0.7), (1180, 0.35)))
    return x / np.abs(x).max() * k.swell(seconds, 0.2, 0.3)


@sound(-26)
def DoorOpen(_):
    s = k.Score(1.0).add(latch(1), 0, 0.5).add(creak(0.7, 2), 0.08, 0.18)
    s.add(k.noise(0.6, 150, 600, 3) * k.swell(0.6, 0.2, 0.35), 0.1, 0.08)
    return k.room(s.x, 0.6, 0.14, 3800)


@sound(-26)
def DoorClose(_):
    s = k.Score(1.0).add(creak(0.4, 5)[::-1], 0, 0.14)
    s.add(k.wood(150, 0.4, 7, 0.35), 0.38, 0.8).add(step(120, 500, 74, 3, 1.0, 0.3, 0.25), 0.38, 0.7)
    s.add(latch(9), 0.41, 0.4)
    return k.room(s.x, 0.7, 0.16, 3800)


@sound(-28)
def GlassDoor(_):
    n = 0.85
    t = k.time(n)
    roll = k.noise(n, 180, 900, 211) * k.swell(n, 0.15, 0.2) * (1 + 0.25 * np.sin(2 * np.pi * 17 * t))
    s = k.Score(1.2).add(roll, 0, 0.5).add(k.wood(210, 0.3, 4, 0.3), 0.82, 0.6)
    s.add(k.modes(2300, [1, 1.51, 2.2], [0.1, 0.06, 0.03], [0.08, 0.05, 0.03], 0.3), 0.82, 0.5)
    return k.room(s.x, 0.6, 0.12)


@sound(-24)
def Star(_):
    """One of five stars. The game plays them as the first notes of the theme."""
    s = k.Score(2.6)
    s.add(k.bell(84, 1.9, 0.42)).add(k.musicbox(72, 1.8, 0.26)).add(k.bell(96, 1.2, 0.10), 0.05)
    r = k.rng(3)
    for _ in range(8):
        s.add(k.bell(int(r.choice([91, 96, 100, 103])), 0.7, 0.045), 0.12 + r.uniform(0, 0.6), side=r.uniform(-0.8, 0.8))
    return k.room(s.x, 1.3, 0.24, 7000)


@sound(-24)
def Bud(_):
    """A flower opens under the apple tree"""
    s = k.Score(3.0)
    for i, note in enumerate((65, 69, 72, 77, 81)):
        s.add(k.string(note, 1.8, 0.30, 0.45), i * 0.07, side=-0.5 + 0.25 * i)
    s.add(k.bell(89, 1.8, 0.16), 0.40).add(k.bell(93, 1.8, 0.12), 0.52)
    return k.room(s.x, 1.5, 0.26, 7000)


# Zauber --------------------------------------------------------------------


@sound(-24, 2)
def Wave(i):
    """Short heart wave"""
    s = k.Score(1.8)
    for j, note in enumerate(((72, 77, 81, 84), (72, 76, 79, 84))[i]):
        s.add(k.string(note, 1.2, 0.26, 0.4), j * 0.04, side=-0.3 + 0.2 * j)
    n = 0.5
    s.add(k.noise(n, 1800, 7000, i + 221) * k.swell(n, 0.05, 0.42), 0.0, 0.10)
    s.add(k.bell(96, 1.0, 0.08), 0.16)
    return k.room(s.x, 1.1, 0.24, 7000)


@sound(-22)
def BigWave(_):
    s = k.Score(3.2)
    notes = [65, 67, 69, 72, 74, 77, 79, 81, 84, 86, 89, 91, 93, 96]
    for i, note in enumerate(notes):
        s.add(k.string(note, 1.8, 0.26, 0.35), 0.45 * (i / 14) ** 0.8, side=-0.7 + 0.1 * i)
    n = 2.0
    air = k.noise(n, 3000, 9000, 31) * k.swell(n, 0.35, 1.5) * (0.6 + 0.4 * np.sin(2 * np.pi * 7 * k.time(n)))
    s.add(air, 0.1, 0.07)
    r = k.rng(12)
    for _ in range(18):
        s.add(k.bell(int(r.choice([89, 91, 93, 96, 98, 101])), 1.2, 0.07), 0.35 + r.beta(1.3, 2.4) * 1.4, side=r.uniform(-0.9, 0.9))
    for note in (65, 72, 81):
        s.add(k.musicbox(note, 2.4, 0.20), 0.45)
    return k.room(s.x, 1.8, 0.28, 7500)


@sound(-31)
def Charge(_):
    """0.65 s of gathering light, the game releases it with BigWave"""
    n = 0.72
    t = k.time(n)
    f = 392 * 2 ** (t / n * 7 / 12)
    x = np.sin(2 * np.pi * np.cumsum(f) / k.RATE) * (0.6 + 0.4 * np.sin(2 * np.pi * 11 * t))
    x += 0.5 * np.sin(4 * np.pi * np.cumsum(f) / k.RATE) + 1.2 * k.noise(n, 2500, 7000, 241) * t / n
    return k.room(x * (t / n) ** 1.2 * np.clip((n - t) / 0.06, 0, 1), 0.6, 0.2)


@sound(-24)
def Slam(_):
    s = k.Score(1.4)
    t = k.time(0.4)
    s.add(np.sin(2 * np.pi * np.cumsum(62 * (1 + 1.4 * np.exp(-t / 0.03))) / k.RATE) * np.exp(-t / 0.09) * np.clip(t / 0.002, 0, 1), 0, 1.0)
    s.add(k.noise(0.3, 200, 1500, 251) * k.swell(0.3, 0.004, 0.28), 0, 0.45)
    for i, note in enumerate((60, 65, 69)):
        s.add(k.kalimba(note, 0.9, 0.16), 0.05 + i * 0.04)
    return k.room(s.x, 0.6, 0.14)


@sound(-23)
def Flowers(_):
    s = k.Score(3.6)
    for i, note in enumerate((67, 71, 74, 79, 83, 86, 91, 95)):
        s.add(k.string(note, 1.8, 0.26, 0.4), i * 0.09, side=-0.7 + 0.2 * i)
        s.add(k.bell(note + 12, 1.2, 0.05), i * 0.09 + 0.3, side=0.7 - 0.2 * i)
    s.add(k.noise(1.6, 1500, 5000, 261) * k.swell(1.6, 0.5, 1.0), 0.1, 0.05)
    return k.room(s.x, 1.6, 0.28, 7000)


def drop(f, d):
    t = k.time(d * 5)
    return np.sin(2 * np.pi * f * (t + 0.16 * t**2 / d)) * np.exp(-t / d) * np.clip(t / 0.002, 0, 1)


@sound(-29, 3)
def Foam(i):
    """Dry foam gives way: a soft puff and hundreds of tiny bubbles that burst"""
    n = 0.75
    s = k.Score(1.2)
    s.add(k.noise(0.4, 160, 750, 2701 + i) * k.swell(0.4, 0.05, 0.32), 0, 0.45)
    r = k.rng(2711 + i)
    x = np.zeros(int(n * k.RATE))
    for _ in range(420):
        m = int(r.uniform(0.0008, 0.0030) * k.RATE)
        at = int(r.beta(1.5, 3.4) * (len(x) - m - 1))
        x[at : at + m] += r.uniform(0.1, 1) ** 2 * np.hanning(m) * r.standard_normal(m)
    x = k.band(x, 1300, 6500)
    s.add(x / np.abs(x).max(), 0.02, 0.5, -0.2 + 0.2 * i)
    for _ in range(5):
        s.add(drop(r.uniform(700, 1500), r.uniform(0.012, 0.022)), r.uniform(0.05, 0.5), 0.12, r.uniform(-0.6, 0.6))
    return k.room(s.x, 0.4, 0.08, 6000)


@sound(-36, 3)
def Pop(i):
    """A soap bubble bursts."""
    s = k.Score(0.5)
    s.add(drop(1150 + 160 * i, 0.012), 0, 0.8)
    s.add(k.noise(0.02, 2200, 7000, 2741 + i) * k.swell(0.02, 0.001, 0.018), 0, 0.35)
    s.add(k.bell(89 + 2 * i, 0.4, 0.05), 0.01)
    return k.room(s.x, 0.6, 0.16, 7000)


@sound(-25)
def Flush(_):
    """The chain clinks, the water rushes through the pipe, gurgles and fills up again."""
    s = k.Score(5.0)
    for i in range(5):
        s.add(k.bell(93 + (i * 5) % 7, 0.18, 0.10), 0.02 + 0.035 * i, 0.5, 0.3)
    s.add(k.wood(190, 0.3, 2761, 0.35), 0.17, 0.8)
    n = 2.7
    t = k.time(n)
    fall = np.clip(1 - t / n, 0, 1)
    for side, seed in ((-0.55, 2771), (0.55, 2772)):
        low = k.noise(n, 180, 700, seed) * (0.6 + 0.4 * fall)
        high = k.noise(n, 700, 3400, seed + 4) * fall**0.8
        whirl = 1 + 0.28 * np.sin(2 * np.pi * (3.2 * t + 0.9 * t**2) + side)
        s.add((low + 0.75 * high) * whirl * k.swell(n, 0.22, 1.3), 0.22, 0.62, side)
    # The last water leaves with a merry gurgle.
    r = k.rng(2781)
    for i in range(26):
        f = 230 + 260 * (i / 26) + r.uniform(-40, 60)
        s.add(drop(f, r.uniform(0.030, 0.055)), 1.75 + 0.052 * i + r.uniform(0, 0.02), 0.55 * np.sin(np.pi * (i + 1) / 28), r.uniform(-0.3, 0.3))
    # The tank fills up, the tone rises.
    n = 1.5
    t = k.time(n)
    f = 620 * 2 ** (0.75 * t / n)
    hiss = k.noise(n, 1500, 5200, 2791) * 0.16 + 0.05 * np.sin(2 * np.pi * np.cumsum(f) / k.RATE)
    s.add(hiss * k.swell(n, 0.35, 0.25), 2.75, 0.6, 0.2)
    s.add(k.wood(260, 0.2, 2793, 0.3), 4.18, 0.35, 0.2)
    return k.room(s.x, 0.7, 0.16, 6500)


@sound(-31, 2)
def Faucet(i):
    """A little brass handle turns with a squeak."""
    n = 0.24
    s = k.Score(0.6)
    t = k.time(n)
    f = (1180 + 160 * i) * 2 ** (0.35 * np.sin(np.pi * t / n))
    phase = 2 * np.pi * np.cumsum(f) / k.RATE
    s.add((np.sin(phase) + 0.35 * np.sin(2.01 * phase)) * k.swell(n, 0.05, 0.12) * (0.7 + 0.3 * np.sin(2 * np.pi * 38 * t)), 0.02, 0.22)
    s.add(k.wood(420, 0.12, 2811 + i, 0.3), 0, 0.35)
    s.add(k.bell(91 + 2 * i, 0.2, 0.05), 0.22)
    return k.room(s.x, 0.4, 0.14, 6500)


@sound(-27)
def Clean(_):
    """The last drops fly off and clean hands sparkle."""
    s = k.Score(1.8)
    r = k.rng(2821)
    for i in range(16):
        s.add(drop(r.uniform(900, 2100), r.uniform(0.010, 0.022)), 0.03 * i + r.uniform(0, 0.02), 0.20, r.uniform(-0.6, 0.6))
    for i, note in enumerate((77, 81, 84, 89)):
        s.add(k.musicbox(note, 1.2, 0.22), 0.30 + 0.085 * i, side=-0.3 + 0.2 * i)
    return k.room(s.x, 1.0, 0.24, 6500)


@sound(-24)
def Bubbles(_):
    s = k.Score(2.2)
    r = k.rng(271)
    for i in range(16):
        s.add(drop(r.uniform(420, 1300) * (1 + i * 0.03), r.uniform(0.02, 0.045)), i * 0.075 + r.uniform(0, 0.05), r.uniform(0.2, 0.5), r.uniform(-0.7, 0.7))
    s.add(k.musicbox(79, 1.6, 0.2), 0.3).add(k.musicbox(86, 1.6, 0.2), 0.55).add(k.musicbox(91, 1.5, 0.14), 0.8)
    return k.room(s.x, 1.0, 0.2)


@sound(-23)
def Roots(_):
    """The big carrot pops out"""
    s = k.Score(2.0)
    s.add(k.noise(0.35, 160, 900, 281) * k.swell(0.35, 0.25, 0.08), 0, 0.5)
    t = k.time(0.16)
    s.add(np.sin(2 * np.pi * np.cumsum(260 + 1500 * t / 0.16) / k.RATE) * k.swell(0.16, 0.01, 0.1), 0.34, 0.7)
    for i, note in enumerate((67, 74, 79, 83)):
        s.add(k.kalimba(note, 0.9, 0.3), 0.50 + i * 0.09)
    return k.room(s.x, 0.8, 0.16)


@sound(-24)
def Hats(_):
    s = k.Score(2.0)
    for i, note in enumerate((74, 79, 83, 86)):
        t = k.time(0.09)
        s.add(np.sin(2 * np.pi * np.cumsum(400 + 700 * t / 0.09) / k.RATE) * k.swell(0.09, 0.008, 0.07), i * 0.16, 0.30)
        s.add(k.musicbox(note, 1.2, 0.26), i * 0.16 + 0.05, side=-0.5 + 0.33 * i)
    return k.room(s.x, 0.9, 0.18)


@sound(-25)
def Cups(_):
    """China clinks at the picnic"""
    s = k.Score(1.8)
    for at, f, gain in ((0, 1650, 0.5), (0.09, 2080, 0.45), (0.42, 1840, 0.35), (0.50, 2350, 0.3)):
        s.add(k.modes(f, [1, 1.58, 2.41, 3.3], [1, 0.5, 0.25, 0.1], [0.22, 0.14, 0.08, 0.05], 0.8), at, gain, (at - 0.25) * 1.5)
    s.add(k.kalimba(74, 1.0, 0.3), 0.62).add(k.kalimba(79, 1.0, 0.3), 0.74)
    return k.room(s.x, 0.8, 0.14)


@sound(-22)
def Lumie(_):
    """A little light is free"""
    s = k.Score(3.4)
    for i, note in enumerate((79, 83, 86, 91, 95, 98)):
        s.add(k.bell(note, 1.8, 0.24), i * 0.075, side=-0.6 + 0.24 * i)
        s.add(k.musicbox(note - 12, 1.6, 0.18), i * 0.075)
    r = k.rng(291)
    for _ in range(14):
        s.add(k.bell(int(r.choice([98, 103, 107, 110])), 0.8, 0.04), 0.5 + r.uniform(0, 1.2), side=r.uniform(-0.9, 0.9))
    return k.room(s.x, 1.7, 0.28, 8000)


@sound(-20)
def Finale(_):
    """All seven garden hearts: the first bars of the theme as a small fanfare"""
    s = k.Score(6.5)
    b = 0.30
    for at, note, long in ((0, 74, 1), (1, 79, 1), (2, 81, 1), (3, 83, 3), (6, 79, 1), (7, 81, 1), (8, 83, 1), (9, 86, 1), (10, 91, 5)):
        s.add(k.flute(note, long * b + 0.12, 0.30), at * b)
        s.add(k.bell(note, 1.5, 0.12), at * b, side=0.3)
        s.add(k.string(note - 12, 1.4, 0.22, 0.5), at * b, side=-0.3)
    for at, chord in ((0, (43, 55, 62, 67)), (3, (55, 59, 62, 67)), (6, (48, 55, 60, 64)), (9, (50, 57, 62, 66)), (10, (43, 55, 62, 71))):
        for note in chord:
            s.add(k.bows(note, 3 * b + (1.6 if at == 10 else 0.2), 0.16), at * b)
            s.add(k.string(note, 1.6, 0.14, 0.7), at * b)
    r = k.rng(301)
    for _ in range(20):
        s.add(k.bell(int(r.choice([91, 95, 98, 103])), 1.0, 0.04), 10 * b + r.uniform(0, 1.6), side=r.uniform(-0.9, 0.9))
    return k.room(s.x, 1.8, 0.26, 7500)


@sound(-23)
def Portal(_):
    n = 3.2
    s = k.Score(5.0)
    for i, note in enumerate((50, 57, 62, 66, 69, 74)):
        s.add(k.bows(note, n, 0.22), i * 0.12, side=(i - 2.5) * 0.3)
    for i in range(16):
        note = (62, 66, 69, 74, 78, 81, 86, 90)[i % 8] + 12 * (i // 8)
        s.add(k.string(note, 1.6, 0.18, 0.35), 0.3 + 2.0 * (i / 16) ** 0.85, side=np.sin(i) * 0.8)
    s.add(k.noise(n, 1500, 7000, 311) * k.swell(n, 1.8, 1.2), 0.2, 0.07)
    return k.room(s.x, 2.0, 0.32, 7500)


@sound(-24)
def Dust(_):
    """A star in the tunnel. The game raises it from star to star."""
    s = k.Score(1.8)
    for i, note in enumerate((86, 90, 93)):
        s.add(k.bell(note, 1.4, 0.26), i * 0.05, side=-0.3 + 0.3 * i)
    s.add(k.noise(0.4, 4000, 10000, 321) * k.swell(0.4, 0.02, 0.36), 0, 0.08)
    return k.room(s.x, 1.5, 0.3, 8000)


@sound(-22)
def Bloom(_):
    """The heart tree wakes"""
    s = k.Score(6.0)
    for i, note in enumerate((38, 50, 57, 62, 66, 69)):
        s.add(k.bows(note, 4.2, 0.24), 0.08 * i, side=(i - 2.5) * 0.3)
    for i, note in enumerate((62, 66, 69, 74, 78, 81, 86, 90, 93, 98)):
        s.add(k.string(note, 2.0, 0.22, 0.4), 0.3 + i * 0.13, side=-0.8 + 0.17 * i)
        s.add(k.bell(note + 12 if note < 90 else note, 1.6, 0.05), 0.5 + i * 0.13, side=0.8 - 0.17 * i)
    return k.room(s.x, 2.2, 0.32, 7500)


# Tiere und Ina --------------------------------------------------------------


@sound(-29, 2)
def Frog(i):
    s = k.Score(0.9)
    for j, at in enumerate((0, 0.22)):
        n = 0.15
        t = k.time(n)
        f = (300 + 40 * i) * (1 + 0.25 * t / n)
        pulses = np.clip(np.sin(2 * np.pi * (48 + 6 * i) * t), 0, 1) ** 2
        x = (np.sin(2 * np.pi * np.cumsum(f) / k.RATE) + 0.6 * np.sin(6 * np.pi * np.cumsum(f) / k.RATE)) * pulses
        s.add(x * k.swell(n, 0.02, 0.06), at, 0.9 - 0.2 * j)
    return k.room(s.x, 0.6, 0.16, 3500)


@sound(-31)
def Purr(_):
    """Luna is happy about a visit"""
    n = 2.8
    t = k.time(n)
    breath = 0.55 + 0.45 * np.sin(2 * np.pi * 0.72 * t - 1.2)
    pulse = np.clip(np.sin(2 * np.pi * 25 * t), 0, 1) ** 1.5
    x = (k.noise(n, 90, 420, 331) + 0.4 * k.noise(n, 400, 1100, 332)) * pulse * breath
    return x * k.swell(n, 0.4, 0.7)


def voice(notes, seconds, vowel, seed, breath=0.05):
    """Tiny soft voice through three formants. `notes` are (time 0-1, MIDI)."""
    t = k.time(seconds)
    line = np.interp(t / seconds, [a for a, _ in notes], [b for _, b in notes])
    f = k.pitch(line) * (1 + 0.012 * np.sin(2 * np.pi * 6.2 * t))
    phase = np.cumsum(f) / k.RATE
    source = sum(np.sin(2 * np.pi * h * phase) / h**1.25 for h in range(1, 13))
    source += breath * k.noise(seconds, 800, 6000, seed) * 4
    x = sum(g * k.band(source, c * 0.88, c * 1.12) for c, g in vowel)
    x += 0.25 * np.sin(2 * np.pi * phase)
    return x / np.abs(x).max() * k.swell(seconds, 0.05, seconds * 0.45)


UH = ((620, 1.0), (1250, 0.5), (3300, 0.10))
AH = ((980, 1.0), (1750, 0.55), (3700, 0.14))
MM = ((420, 1.0), (1300, 0.12))


@sound(-29, 3)
def InaSniff(i):
    s = k.Score(1.2)
    for j, at in enumerate(((0, 0.17, 0.34), (0, 0.19), (0, 0.15, 0.30, 0.45))[i]):
        n = 0.11 + 0.02 * (j % 2)
        x = k.noise(n, 1300, 3400, i * 10 + j + 80) + 0.5 * k.noise(n, 500, 900, i * 10 + j + 90)
        s.add(x * k.swell(n, 0.035, 0.06), at, 0.6 - 0.05 * j)
    if i != 1:
        s.add(voice([(0, 74), (0.4, 78 + i), (1, 76)], 0.26, MM, 5 + i), 0.72, 0.55)
    return k.room(s.x, 0.4, 0.08)


@sound(-25, 3)
def InaHappy(i):
    up = (0, 2, -2)[i]
    s = k.Score(1.5)
    s.add(voice([(0, 74 + up), (1, 77 + up)], 0.17, UH, 1 + i), 0.0, 0.7)
    s.add(voice([(0, 77 + up), (0.4, 82 + up), (1, 81 + up)], 0.36, AH, 2 + i), 0.20, 0.9)
    if i != 2:
        s.add(voice([(0, 81 + up), (0.5, 84 + up), (1, 79 + up)], 0.22, AH, 3 + i), 0.66, 0.6)
    if i == 0:
        s.add(voice([(0, 80), (0.5, 83), (1, 77)], 0.26, UH, 4), 0.90, 0.5)
    return k.room(s.x, 0.4, 0.09)


# Herzbaum und Flüsterwald ------------------------------------------------------


@sound(-25, 3)
def Petal(i):
    """Off a blossom of the way up: the petals give in and spring back. The game raises it from step to step."""
    t = k.time(0.6)
    f = 172 * (1 + 0.9 * (1 - np.exp(-t / 0.11))) * (1 + 0.04 * np.exp(-t / 0.16) * np.sin(2 * np.pi * (11 + i) * t))
    x = np.sin(2 * np.pi * np.cumsum(f) / k.RATE) * np.exp(-t / 0.12) * np.clip(t / 0.008, 0, 1)
    s = k.Score(1.6).add(x, 0, 0.55)
    s.add(k.noise(0.22, 700, 3200, 801 + i) * k.swell(0.22, 0.02, 0.19), 0, 0.22)
    for j, note in enumerate(((65, 72), (69, 72), (65, 69))[i]):
        s.add(k.string(note, 1.2, 0.34, 0.5), 0.03 + 0.055 * j, side=-0.2 + 0.4 * j)
    s.add(k.bell(84, 0.9, 0.07), 0.12)
    return k.room(s.x, 0.9, 0.18, 6000)


@sound(-26, 2)
def PetalLand(i):
    """Soft feet on a big blossom, and it answers"""
    s = k.Score(1.6)
    puff = k.noise(0.18, 160, 1100, 811 + i) * k.swell(0.18, 0.008, 0.16)
    t = k.time(0.3)
    thump = np.sin(2 * np.pi * np.cumsum(96 * (1 + 0.5 * np.exp(-t / 0.03))) / k.RATE) * np.exp(-t / 0.06)
    s.add(puff, 0, 0.55).add(thump * np.clip(t / 0.004, 0, 1), 0, 0.6)
    s.add(k.kalimba(65, 1.3, 0.42), 0.02).add(k.kalimba(77, 1.0, 0.14), 0.06 + 0.02 * i, side=0.3)
    return k.room(s.x, 0.8, 0.16, 5000)


def rustling(seconds, seed, low=1100, high=4800):
    """A leaf or a petal unfolds: many tiny folds, quicker in the middle"""
    r = k.rng(seed)
    x = k.noise(seconds, low, high, seed) * k.swell(seconds, seconds * 0.4, seconds * 0.6) * 0.35
    for at in np.sort(r.beta(2, 2.6, int(26 * seconds) + 5)) * seconds * 0.9:
        n = r.uniform(0.012, 0.04)
        grain = k.noise(n, low, high, int(at * 9999) + seed) * k.swell(n, n * 0.2, n * 0.8)
        j = int(at * k.RATE)
        x[j : j + len(grain)] += grain[: len(x) - j] * r.uniform(0.2, 0.8)
    return x


@sound(-26)
def Unfold(_):
    """One blossom of the way up opens. Each next one is a step higher."""
    s = k.Score(2.2)
    s.add(rustling(0.5, 821), 0, 0.28)
    for i, note in enumerate((65, 72, 77)):
        s.add(k.string(note, 1.6, 0.30, 0.45), 0.10 + i * 0.075, side=-0.35 + 0.35 * i)
    s.add(k.bell(89, 1.3, 0.09), 0.36)
    return k.room(s.x, 1.2, 0.24, 6500)


def shy(notes, seconds, vowel, seed):
    """Fussel speaks no words. A small, airy voice like a breath through wool."""
    return voice(notes, seconds, vowel, seed, 0.16)


OO = ((430, 1.0), (900, 0.30), (2700, 0.05))
EE = ((400, 1.0), (2300, 0.30), (3100, 0.12))


@sound(-30)
def FusselPeek(_):
    """Hm? Is anybody there?"""
    s = k.Score(1.1).add(shy([(0, 76), (0.35, 75), (1, 82)], 0.42, OO, 831), 0.02, 0.7)
    return k.room(s.x, 0.6, 0.14, 4500)


@sound(-28)
def FusselHappy(_):
    """The blossom is in his hands."""
    s = k.Score(1.8)
    s.add(shy([(0, 79), (0.5, 84), (1, 83)], 0.26, OO, 841), 0, 0.55)
    s.add(shy([(0, 82), (0.45, 89), (0.8, 88), (1, 86)], 0.62, OO, 842), 0.25, 0.8)
    return k.room(s.x, 0.8, 0.2, 5000)


@sound(-28)
def FusselFright(_):
    """Somebody has seen him. A little jump, no scream."""
    s = k.Score(1.6)
    s.add(shy([(0, 82), (0.25, 91), (1, 87)], 0.24, EE, 851), 0, 0.7)
    s.add(shy([(0, 81), (0.3, 80), (0.6, 78), (1, 74)], 0.42, OO, 852), 0.36, 0.45)
    return k.room(s.x, 0.6, 0.14, 4500)


@sound(-33, 3)
def Patter(i):
    """One of his quick feet, a ball of wool on the grass"""
    n = 0.09
    t = k.time(n)
    x = np.sin(2 * np.pi * np.cumsum((210 + 24 * i) * (1 + 0.7 * np.exp(-t / 0.012))) / k.RATE) * np.exp(-t / 0.018)
    x += 0.7 * k.noise(n, 500, 2600, 861 + i) * np.exp(-t / 0.014)
    return k.room(x * np.clip(t / 0.003, 0, 1), 0.3, 0.08, 4000)


@sound(-25)
def Pluck(_):
    """The blossom comes off its twig."""
    s = k.Score(2.4)
    t = k.time(0.12)
    pop = np.sin(2 * np.pi * np.cumsum(340 + 520 * t / 0.12) / k.RATE) * np.exp(-t / 0.028) * np.clip(t / 0.002, 0, 1)
    s.add(pop, 0, 0.6).add(rustling(0.5, 871), 0.03, 0.25)
    for i, note in enumerate((89, 86, 81, 77)):
        s.add(k.musicbox(note, 1.4, 0.20), 0.10 + i * 0.11, side=0.4 - 0.25 * i)
    return k.room(s.x, 1.1, 0.24, 6500)


@sound(-30)
def Wool(_):
    """Luna's ball of wool rolls out of its hiding place, slower and slower."""
    n = 1.75
    t = k.time(n)
    far = 1 - (1 - np.clip(t / 1.6, 0, 1)) ** 2
    turns = 5.2 / (2 * np.pi * 0.155) * far
    pace = np.clip(1 - t / 1.62, 0, 1)
    bump = 0.35 + 0.65 * np.clip(np.sin(2 * np.pi * turns * 2), 0, 1) ** 2
    x = (k.noise(n, 130, 620, 881) + 0.35 * k.noise(n, 900, 2600, 882)) * bump * pace**0.7
    s = k.Score(2.2).add(x * np.clip(t / 0.05, 0, 1), 0, 0.8)
    s.add(k.kalimba(72, 0.7, 0.10), 1.52)
    return k.room(s.x, 0.4, 0.1, 4000)


@sound(-25)
def Glimmer(_):
    """The bud wakes for a moment, sighs and falls asleep again. In step with gate.rs."""
    s = k.Score(3.4)
    n = 2.1
    t = k.time(n)
    glow = np.clip((t - 0.05) / 0.5, 0, 1) ** 2 * np.cos(np.clip((t - 1.1) / 1.0, 0, 1) * np.pi / 2) ** 2
    for i, note in enumerate((65, 72, 77)):
        s.add(np.sin(2 * np.pi * k.pitch(note) * t + 0.3 * np.sin(2 * np.pi * 5 * t)) * glow, 0, 0.14, side=-0.4 + 0.4 * i)
    for at, note, gain in ((0.08, 77, 0.24), (0.24, 81, 0.24), (0.42, 84, 0.26), (1.15, 81, 0.18), (1.42, 77, 0.15), (1.75, 72, 0.12)):
        s.add(k.musicbox(note, 1.5, gain), at, side=np.sin(at * 5) * 0.4)
    s.add(k.noise(0.9, 500, 1700, 891) * k.swell(0.9, 0.35, 0.5), 1.1, 0.07)
    return k.room(s.x, 1.4, 0.28, 6500)


@sound(-21)
def GateOpen(_):
    """The bud becomes a gate as tall as Leonie: leaves first, then both rings of petals, then the wood is heard."""
    s = k.Score(5.7)
    for i in range(6):
        s.add(rustling(1.3, 901 + i, 400, 2200), 0.05 + 0.12 * i, 0.30, side=np.sin(i * 2.4) * 0.7)
    for i in range(9):
        s.add(rustling(1.1, 911 + i), 0.40 + 0.09 * i, 0.20, side=np.sin(i * 1.9) * 0.8)
    for i, note in enumerate((41, 53, 60, 65, 69)):
        s.add(k.bows(note, 3.9, 0.22), 0.1 + 0.14 * i, side=(i - 2) * 0.35)
    for i, note in enumerate((58, 62, 65, 70, 74)):
        s.add(k.bows(note, 2.7, 0.20), 2.8 + 0.05 * i, side=(2 - i) * 0.35)
    for i, note in enumerate((53, 57, 60, 65, 69, 72, 77, 81, 84, 89)):
        s.add(k.string(note, 2.2, 0.26, 0.42), 0.45 + 2.5 * (i / 10) ** 0.9, side=-0.7 + 0.155 * i)
    # Out of the open blossom comes the air of the wood.
    n = 3.4
    s.add(k.noise(n, 260, 1500, 931) * k.swell(n, 1.4, 1.8), 1.6, 0.12)
    for at, note in ((3.0, 77), (3.22, 81), (3.44, 84), (3.70, 89), (4.1, 86), (4.32, 89)):
        s.add(k.bell(note, 2.0, 0.15), at, side=np.sin(at * 7) * 0.6)
        s.add(k.musicbox(note - 12, 1.9, 0.14), at)
    return k.room(s.x, 1.5, 0.30, 7000)


@sound(-25)
def Through(_):
    """Between the petals into the other place: one soft gust with leaves in it"""
    n = 1.7
    t = k.time(n)
    s = k.Score(2.9)
    for side, seed in ((-0.8, 941), (0.8, 942)):
        hum = k.noise(n, 240, 900, seed) + 0.5 * k.noise(n, 900, 3800, seed + 5) * (t / n)
        s.add(hum * k.swell(n, 0.75, 0.85), 0.08 * (side > 0), 0.40, side)
    s.add(rustling(1.0, 951), 0.45, 0.16)
    for i, note in enumerate((65, 72, 77, 81, 84)):
        s.add(k.string(note, 1.5, 0.17, 0.4), 0.30 + i * 0.12, side=-0.6 + 0.3 * i)
    return k.room(s.x, 1.7, 0.3, 6500)


@sound(-24)
def Updraft(_):
    """The warm wind takes both of them up into the nest."""
    n = 3.3
    t = k.time(n)
    s = k.Score(4.6)
    for side, seed in ((-0.7, 961), (0.7, 962)):
        low = k.noise(n, 200, 620, seed) * np.cos(t / n * np.pi / 2) ** 0.5
        high = k.noise(n, 700, 2600, seed + 4) * np.sin(t / n * np.pi / 2)
        gust = 1 + 0.25 * np.sin(2 * np.pi * 1.3 * t + side)
        s.add((low + 0.7 * high) * gust * k.swell(n, 0.35, 1.1), 0, 0.42, side)
    for i, note in enumerate((53, 60, 65, 67, 69, 72, 77, 79, 81, 84, 89)):
        s.add(k.string(note, 1.7, 0.17, 0.4), 0.15 + 0.265 * i, side=np.sin(i * 1.3) * 0.7)
    s.add(k.bell(89, 1.4, 0.08), 3.1).add(k.bell(93, 1.4, 0.07), 3.2)
    return k.room(s.x, 1.6, 0.26, 6500)


def breath(n, low, high, seed, rise, lung):
    """Air through a very big, very soft nose. `rise` bends the colour up or down."""
    t = k.time(n) / n
    x = np.zeros(len(t))
    for i in range(5):
        c = np.sqrt(low * high) * 2 ** (rise * (i / 4 - 0.5))
        x += k.noise(n, c * 0.62, c * 1.6, seed + i) * np.clip(1 - np.abs(t * 4 - i), 0, 1) ** 0.5
    x += lung * k.noise(n, 110, 240, seed + 9)
    return x


@sound(-31)
def BreathIn(_):
    """The hill fills itself with air. As long as the calm breath in glade.rs."""
    n = 2.15
    return k.room(breath(n, 330, 800, 971, 0.7, 0.35) * k.swell(n, 1.0, 0.75), 0.9, 0.16, 3200)


@sound(-29)
def BreathOut(_):
    """And lets it go, with a little hum of comfort at the end"""
    n = 2.5
    t = k.time(n)
    x = breath(n, 230, 560, 981, -0.8, 0.55) * k.swell(n, 0.55, 1.7)
    f = 104 * (1 - 0.06 * t / n)
    hum = sum(np.sin(2 * np.pi * h * np.cumsum(f) / k.RATE) / h**1.1 for h in (1, 2, 3, 4))
    x += 0.11 * hum * (0.75 + 0.25 * np.sin(2 * np.pi * 9 * t)) * k.swell(n, 0.8, 1.3)
    return k.room(x, 0.9, 0.16, 2800)


@sound(-25)
def Sigh(_):
    """A long, happy sigh. In the scene it blows the leaves off his face."""
    n = 2.4
    t = k.time(n)
    x = breath(n, 260, 900, 991, -1.1, 0.6) * k.swell(n, 0.22, 1.7)
    f = np.interp(t / n, (0, 0.18, 1), (128, 146, 92))
    phase = 2 * np.pi * np.cumsum(f) / k.RATE
    hum = sum(np.sin(h * phase) / h**0.9 for h in range(1, 7))
    x += 0.15 * k.band(hum, 90, 900) * k.swell(n, 0.35, 1.6)
    return k.room(x, 1.1, 0.2, 3600)


@sound(-27)
def LeavesFly(_):
    """Twelve big leaves whirl away."""
    s = k.Score(3.0)
    r = k.rng(1001)
    for i in range(12):
        n = r.uniform(0.35, 0.8)
        flap = 0.45 + 0.55 * np.sin(2 * np.pi * r.uniform(8, 14) * k.time(n) + i) ** 2
        s.add(rustling(n, 1002 + i, 700, 4200) * flap, 0.05 + 0.13 * i + r.uniform(0, 0.08), 0.5 * (1 - i / 18), side=-0.8 + 0.145 * i)
    return k.room(s.x, 1.0, 0.18, 5500)


# Verstecken und Fangen --------------------------------------------------------


@sound(-29, 2)
def Rustle(i):
    """Ina pushes leaves and cloth aside and looks behind them"""
    s = k.Score(0.9)
    r = k.rng(i + 691)
    for j in range(3):
        n = r.uniform(0.16, 0.26)
        x = k.noise(n, 900, 4200, i * 10 + j + 701) + 0.6 * k.noise(n, 260, 900, i * 10 + j + 731)
        s.add(x * k.swell(n, 0.05, n * 0.6), 0.17 * j + r.uniform(0, 0.03), 0.8 - 0.15 * j, side=(-0.3, 0.3, 0)[j])
    return k.room(s.x, 0.4, 0.08)


@sound(-22)
def Caught(_):
    """Found or caught: three quick steps up, it is good news for both"""
    s = k.Score(2.6)
    b = 0.105
    for at, note in enumerate((65, 69, 72, 77)):
        s.add(k.kalimba(note, 1.1, 0.42), at * b)
        s.add(k.bell(note + 12, 1.1, 0.11), at * b, side=0.3 - 0.2 * at)
    for note in (81, 84):
        s.add(k.kalimba(note, 1.3, 0.26), 5 * b, side=(note - 82) * 0.2)
        s.add(k.bell(note + 12, 1.2, 0.08), 5 * b)
    s.add(k.wood(620, 0.2, 5, 0.4), 0, 0.25)
    return k.room(s.x, 1.0, 0.18, 7000)


# Uhr, Topf und Menü -----------------------------------------------------------


@sound(-38, 2)
def Tick(i):
    return k.room(k.wood((1150, 960)[i], 0.12, i + 341, 0.5), 0.4, 0.12)


@sound(-29)
def Cuckoo(_):
    s = k.Score(1.1)
    for at, note, long in ((0, 79, 0.28), (0.36, 75, 0.42)):
        s.add(k.flute(note, long, 0.6) + 0.4 * k.flute(note - 12, long, 0.6), at)
    return k.room(s.x, 0.8, 0.2, 3500)


@sound(-36, 2)
def Lid(i):
    s = k.Score(0.9)
    r = k.rng(i + 351)
    at = 0.0
    for j in range(5):
        s.add(k.modes(1900 + 160 * i, [1, 1.47, 2.09], [1, 0.6, 0.3], [0.05, 0.03, 0.02], 0.25), at, 0.5 * 0.7**j)
        at += r.uniform(0.09, 0.14)
    return k.room(s.x, 0.5, 0.12, 4500)


@sound(-31)
def MenuMove(_):
    return k.room(k.kalimba(72, 0.3, 0.5), 0.3, 0.08)


@sound(-28)
def MenuOk(_):
    s = k.Score(0.9).add(k.kalimba(72, 0.7, 0.5)).add(k.kalimba(77, 0.8, 0.5), 0.07)
    return k.room(s.x, 0.5, 0.12)


@sound(-30)
def MenuBack(_):
    s = k.Score(0.8).add(k.kalimba(72, 0.6, 0.5)).add(k.kalimba(67, 0.7, 0.5), 0.07)
    return k.room(s.x, 0.5, 0.12)


# Umgebung, nahtlos -------------------------------------------------------------


def bird(kind, seed):
    r = k.rng(seed)
    parts = []
    if kind == 0:  # two falling notes, like a tit
        for f0, f1, n in ((4300, 4150, 0.13), (3350, 3300, 0.17)) * 3:
            parts += [(f0, f1, n, 0.0, 0), (0, 0, 0.045, 0, 0)]
    elif kind == 1:  # soft trill
        for i in range(9):
            parts += [(3100 + 60 * i, 3900 + 40 * i, 0.05, 0.0, 0), (0, 0, 0.025, 0, 0)]
    else:  # small melody of a blackbird
        for _ in range(int(r.integers(4, 7))):
            a = r.uniform(1900, 2900)
            parts += [(a, a * r.uniform(0.82, 1.25), r.uniform(0.09, 0.2), 0.02, 24), (0, 0, r.uniform(0.03, 0.08), 0, 0)]
    out = []
    for f0, f1, n, vib, rate in parts:
        t = k.time(n)
        if not f0:
            out.append(np.zeros(len(t)))
            continue
        f = (f0 + (f1 - f0) * (t / n) ** 1.3) * (1 + vib * np.sin(2 * np.pi * rate * t))
        out.append(np.sin(2 * np.pi * np.cumsum(f) / k.RATE) * k.swell(n, n * 0.3, n * 0.5))
    return np.concatenate(out)


@sound(-44, loop=True)
def RoomAir(_):
    """Children's room: air and, far away behind the window, a bird"""
    s = k.Ring(24)
    s.air(90, 420, 401, 1.0).air(400, 1400, 403, 0.25)
    for at, kind, side in ((4.0, 2, 0.6), (15.5, 0, 0.7)):
        s.add(k.band(bird(kind, int(at * 10)), None, 3400), at, 0.35, side)
    return s.room(1.2, 0.4, 3000)


@sound(-43, loop=True)
def HomeAir(_):
    s = k.Ring(20)
    s.air(80, 380, 411, 1.0).air(400, 1600, 413, 0.2)
    s.add(k.band(bird(2, 9), None, 3000), 11.0, 0.28, -0.7)
    return s.room(1.4, 0.4, 3000)


@sound(-33, loop=True)
def GardenAir(_):
    n = 36
    s = k.Ring(n)
    t = k.time(n)
    s.air(180, 900, 421, 0.10 * (1 + 0.4 * np.sin(2 * np.pi * 3 * t / n)))
    s.air(2500, 6500, 423, 0.035 * (1 + 0.6 * np.sin(2 * np.pi * 5 * t / n + 1)))
    for at, kind, side, gain in (
        (1.0, 2, -0.6, 0.45), (4.2, 0, 0.7, 0.22), (7.9, 1, 0.1, 0.20), (10.5, 2, -0.4, 0.40),
        (14.6, 2, 0.6, 0.22), (17.8, 0, -0.8, 0.18), (21.3, 2, 0.3, 0.36), (25.0, 1, 0.8, 0.15),
        (27.4, 0, 0.5, 0.20), (31.0, 2, -0.7, 0.42), (33.6, 2, 0.4, 0.18),
    ):
        s.add(bird(kind, int(at * 10)), at, gain, side)
    return s.room(1.5, 0.35, 5000)


@sound(-33, loop=True)
def PondAir(_):
    n = 14
    s = k.Ring(n)
    r = k.rng(17)
    for _ in range(230):
        f = float(np.exp(r.uniform(np.log(420), np.log(1500))))
        d = r.uniform(0.02, 0.06) * (700 / f) ** 0.4
        s.add(drop(f, d), r.uniform(0, n), 0.05 + 0.20 * r.random() ** 4, r.uniform(-0.7, 0.7))
    s.air(350, 1100, 431, 0.045)
    return s.room(0.8, 0.18, 4500)


def falling(s, n, count, seed, low, high, wide):
    """Drops that fall into water all the time"""
    r = k.rng(seed)
    for _ in range(count):
        f = float(np.exp(r.uniform(np.log(low), np.log(high))))
        d = r.uniform(0.010, 0.030) * (900 / f) ** 0.4
        s.add(drop(f, d), r.uniform(0, n), 0.04 + 0.16 * r.random() ** 3, r.uniform(-wide, wide))


@sound(-33, loop=True)
def TapAir(_):
    """Water runs out of a tap into a basin."""
    n = 7
    s = k.Ring(n)
    t = k.time(n)
    s.air(320, 1100, 2831, 0.22 * (1 + 0.25 * np.sin(2 * np.pi * 9 * t / n)))
    s.air(1500, 5200, 2833, 0.10 * (1 + 0.3 * np.sin(2 * np.pi * 13 * t / n + 1)))
    falling(s, n, 260, 2835, 420, 1500, 0.4)
    return s.room(0.5, 0.18, 6000)


@sound(-31, loop=True)
def ShowerAir(_):
    """Soft warm rain out of the sunflower, with a few bells in it"""
    n = 11
    s = k.Ring(n)
    t = k.time(n)
    s.air(500, 1800, 2841, 0.16 * (1 + 0.2 * np.sin(2 * np.pi * 5 * t / n)))
    s.air(2200, 7000, 2843, 0.13 * (1 + 0.2 * np.sin(2 * np.pi * 7 * t / n + 2)))
    falling(s, n, 620, 2845, 700, 2600, 0.8)
    for i, note in enumerate((77, 81, 84, 89, 86, 81)):
        s.add(k.bell(note, 1.4, 0.035), 0.4 + i * n / 6, side=(-1) ** i * 0.5)
    return s.room(0.9, 0.24, 6500)


@sound(-36, loop=True)
def IslandAir(_):
    """High above the clouds: wide wind, crickets and now and then a star"""
    n = 32
    s = k.Ring(n)
    t = k.time(n)
    s.air(140, 520, 441, 0.30 * (1 + 0.5 * np.sin(2 * np.pi * 3 * t / n)))
    s.air(900, 2600, 443, 0.05 * (1 + 0.6 * np.sin(2 * np.pi * 4 * t / n + 2)))
    r = k.rng(451)
    for i in range(14):
        chirp = np.concatenate([np.concatenate([np.sin(2 * np.pi * 4100 * k.time(0.018)) * np.hanning(int(0.018 * k.RATE)), np.zeros(int(0.016 * k.RATE))]) for _ in range(4)])
        s.add(chirp, i * n / 14 + r.uniform(0, 0.8), 0.06, r.uniform(-0.9, 0.9))
    for i in range(9):
        s.add(k.bell(int(r.choice([86, 90, 93, 98])), 2.0, 0.05), i * n / 9 + r.uniform(0, 1.5), side=r.uniform(-0.9, 0.9))
    return s.room(2.2, 0.45, 6000)


@sound(-32, loop=True)
def GlideAir(_):
    """Wind under the wings while she floats"""
    n = 8
    s = k.Ring(n)
    t = k.time(n)
    s.air(220, 620, 461, 0.6 * (1 - 0.35 * np.sin(2 * np.pi * 2 * t / n)))
    s.air(700, 1700, 463, 0.27 * (1 + 0.6 * np.sin(2 * np.pi * 2 * t / n)))
    for i, note in enumerate((65, 72, 77, 81)):
        # Whole periods per loop keep the chord seamless
        f = round(k.pitch(note) * n) / n
        wave = sum(np.sin(2 * np.pi * (f + d / n) * t + i) for d in (-1, 0, 1))
        s.x += k.pan(wave * (0.6 + 0.4 * np.sin(2 * np.pi * (i % 2 + 1) * t / n + i * 1.7)) * 0.03, np.sin(i * 1.7) * 0.6)
    return s.room(1.2, 0.2, 6000)


@sound(-35, loop=True)
def WoodAir(_):
    """The Whispering Woods: slow leaves far up, a drop, a bird behind many trees"""
    n = 36
    s = k.Ring(n)
    t = k.time(n)
    s.air(150, 620, 1021, 0.22 * (1 + 0.45 * np.sin(2 * np.pi * 3 * t / n)))
    s.air(1300, 4200, 1023, 0.075 * (1 + 0.7 * np.sin(2 * np.pi * 4 * t / n + 1.2)))
    # The whisper: two gusts of leaves talk to each other from left and right.
    for i, at in enumerate((2.0, 5.2, 12.8, 15.6, 23.5, 26.9)):
        m = 2.8
        gust = k.noise(m, 1700, 5200, 1031 + i) * k.swell(m, 1.1, 1.6) * (0.7 + 0.3 * np.sin(2 * np.pi * 5.5 * k.time(m)))
        s.add(gust, at, 0.075, side=(-0.75, 0.75)[i % 2])
    for at, note, side in ((8.4, 74, -0.6), (9.1, 70, -0.6), (20.1, 77, 0.7), (20.7, 74, 0.7), (21.3, 70, 0.7), (32.2, 74, 0.1), (32.9, 70, 0.1)):
        s.add(k.flute(note, 0.55, 0.055), at, side=side)
    r = k.rng(1041)
    for i in range(13):
        s.add(drop(r.uniform(700, 1500), 0.05), i * n / 13 + r.uniform(0, 2), 0.05, r.uniform(-0.8, 0.8))
    return s.room(2.4, 0.5, 4200)


# Die Eule aus dem Bild ---------------------------------------------------------


@sound(-24, 2)
def Hoot(i):
    """Hu-huu! A small owl, more like a wooden flute than like the night"""
    s = k.Score(1.7)
    calls = (((0.0, 67, 66, 0.17, 0.6), (0.27, 65, 64, 0.58, 1.0)), ((0.0, 64, 66, 0.16, 0.6), (0.25, 65, 69, 0.46, 1.0)))[i]
    for at, first, last, long, gain in calls:
        t = k.time(long)
        f = k.pitch(np.interp(t / long, [0, 0.3, 1], [first - 0.8, first, last])) * (1 + 0.010 * np.sin(2 * np.pi * 6.5 * t))
        phase = 2 * np.pi * np.cumsum(f) / k.RATE
        x = np.sin(phase) + 0.16 * np.sin(2 * phase) + 0.05 * np.sin(3 * phase)
        x += 0.5 * k.noise(long, 350, 1300, 1101 + i) * (0.5 + 0.5 * np.sin(phase))
        # Soft feathers in the throat
        x *= 1 - 0.16 * np.clip(np.sin(2 * np.pi * 21 * t), 0, 1)
        s.add(x * k.swell(long, 0.05, long * 0.5), at, 0.6 * gain)
    return k.room(s.x, 1.0, 0.22, 3800)


@sound(-33, 3)
def Wing(i):
    """One stroke of soft wings, nearly without a sound"""
    n = 0.24
    x = k.noise(n, 130, 620, 1111 + i) * k.swell(n, 0.06, 0.16)
    x += 0.30 * k.noise(n, 700, 2300, 1121 + i) * k.swell(n, 0.09, 0.13)
    return k.room(x, 0.4, 0.10, 3200)


@sound(-26)
def PaperStir(_):
    """The sheet crackles, and something on it takes a deep breath."""
    s = k.Score(3.4)
    s.add(rustling(0.55, 1131, 1700, 6800), 0.0, 0.26, -0.3)
    s.add(rustling(1.15, 1133, 1300, 5600), 0.75, 0.34, 0.2)
    for i, note in enumerate((60, 65, 69, 72, 77, 81, 84)):
        s.add(k.string(note, 1.5, 0.22 + 0.02 * i, 0.42), 0.35 + 0.215 * i, side=np.sin(i * 1.7) * 0.6)
    s.add(k.bell(89, 1.3, 0.08), 1.9)
    return k.room(s.x, 1.2, 0.24, 6500)


@sound(-33, loop=True)
def WindAir(_):
    """The warm wind between the yellow and white flowers"""
    n = 9
    s = k.Ring(n)
    t = k.time(n)
    s.air(240, 760, 1051, 0.45 * (1 + 0.4 * np.sin(2 * np.pi * 3 * t / n)))
    s.air(900, 2600, 1053, 0.16 * (1 + 0.6 * np.sin(2 * np.pi * 4 * t / n + 1)))
    for i, note in enumerate((65, 69, 72, 77)):
        f = round(k.pitch(note) * n) / n
        wave = sum(np.sin(2 * np.pi * (f + d / n) * t + i) for d in (-2, 0, 2))
        s.x += k.pan(wave * (0.5 + 0.5 * np.sin(2 * np.pi * (i % 3 + 1) * t / n + i * 2.1)) * 0.025, np.sin(i * 2.3) * 0.7)
    for i, note in enumerate((84, 89, 81, 86, 77)):
        s.add(k.bell(note, 1.6, 0.03), 0.6 + i * n / 5, side=(-1) ** i * 0.6)
    return s.room(1.5, 0.3, 5500)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    total = 0
    for name in sys.argv[1:] or SOUNDS:
        loudness, takes, loop, make = SOUNDS[name]
        for i in range(takes):
            x = np.atleast_2d(make(i))
            x = k.even(x, loudness) if loop else k.finish(x, loudness)
            if not loop:
                x = k.trimmed(x)
            file = OUT / f"{name}{i + 1 if takes > 1 else ''}.ogg"
            sf.write(file, x.T, k.RATE, format="OGG", subtype="VORBIS")
            back, _ = sf.read(file, always_2d=True)
            assert len(back) == x.shape[1], f"{file.name}: {len(back)} statt {x.shape[1]}"
            total += file.stat().st_size
            print(f"{file.name:16} {x.shape[1] / k.RATE:5.2f} s {k.level(x):6.1f} LUFS  Spitze {20 * np.log10(np.abs(back).max()):5.1f} dB  {file.stat().st_size // 1000:4} kB")
    print(f"zusammen {total / 1e6:.2f} MB")


if __name__ == "__main__":
    main()
