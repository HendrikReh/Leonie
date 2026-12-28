"""Kleiner Klangbaukasten: Saiten, Stäbe, Rauschen, Raum. Alles wird berechnet, nichts ist aufgenommen."""

import numpy as np
from scipy import signal

RATE = 48_000


def time(seconds):
    return np.arange(int(seconds * RATE)) / RATE


def rng(seed):
    return np.random.default_rng(seed)


def pitch(note):
    """MIDI note number to hertz"""
    return 440.0 * 2 ** ((note - 69) / 12)


def band(x, low=None, high=None, order=2):
    if low and high:
        sos = signal.butter(order, [low, high], "bandpass", fs=RATE, output="sos")
    elif low:
        sos = signal.butter(order, low, "highpass", fs=RATE, output="sos")
    else:
        sos = signal.butter(order, high, "lowpass", fs=RATE, output="sos")
    return signal.sosfilt(sos, x)


def noise(seconds, low=None, high=None, seed=1, order=2):
    x = rng(seed).standard_normal(int(seconds * RATE))
    x = band(x, low, high, order) if low or high else x
    return x / (np.abs(x).max() + 1e-9)


def swell(seconds, attack, release, power=2.0):
    """Smooth rise and fall without a click at either end"""
    t = time(seconds)
    up = np.clip(t / attack, 0, 1)
    down = np.clip((seconds - t) / release, 0, 1)
    return np.sin(up * np.pi / 2) ** 2 * np.sin(down * np.pi / 2) ** power


def modes(base, ratios, gains, decays, seconds, attack=0.0008):
    """Struck body as a sum of fading partials"""
    t = time(seconds)
    x = np.zeros_like(t)
    for ratio, gain, decay in zip(ratios, gains, decays):
        if base * ratio < RATE * 0.45:
            x += gain * np.exp(-t / decay) * np.sin(2 * np.pi * base * ratio * t)
    x *= 1 - np.exp(-t / attack)
    # Let the last third die away instead of cutting it
    return x * np.sin(np.clip((seconds - t) / (seconds * 0.35), 0, 1) * np.pi / 2) ** 2


def wood(base, seconds=0.35, seed=1, hard=0.5):
    """Small painted wooden block"""
    ring = 0.055 * (420 / base) ** 0.4
    x = modes(
        base,
        [1, 2.57, 4.42, 6.7],
        [1, 0.55 * hard + 0.1, 0.35 * hard, 0.18 * hard],
        [ring, ring * 0.55, ring * 0.35, ring * 0.2],
        seconds,
    )
    tap = noise(0.012, 900, 5200, seed) * np.exp(-time(0.012) / 0.003)
    x[: len(tap)] += tap * 0.35 * hard
    return x


def musicbox(note, seconds=2.6, gain=1.0):
    """Steel comb of a music box"""
    f = pitch(note)
    ring = 1.1 * (520 / f) ** 0.5
    x = modes(
        f,
        [1, 2.0, 3.01, 5.42, 8.9],
        [1, 0.28, 0.12, 0.10, 0.03],
        [ring, ring * 0.5, ring * 0.35, ring * 0.12, ring * 0.05],
        seconds,
        0.0015,
    )
    return x * gain


def kalimba(note, seconds=1.8, gain=1.0):
    f = pitch(note)
    ring = 0.55 * (400 / f) ** 0.5
    x = modes(
        f,
        [1, 2.0, 5.2, 6.27],
        [1, 0.10, 0.10, 0.05],
        [ring, ring * 0.4, ring * 0.09, ring * 0.07],
        seconds,
        0.002,
    )
    thumb = noise(0.03, 200, 900, note) * np.exp(-time(0.03) / 0.007)
    x[: len(thumb)] += thumb * 0.10
    return x * gain


def bell(note, seconds=2.2, gain=1.0):
    """Glockenspiel, softened"""
    f = pitch(note)
    ring = 0.8 * (1000 / f) ** 0.4
    return gain * modes(
        f, [1, 2.76, 5.4], [1, 0.16, 0.05], [ring, ring * 0.35, ring * 0.12], seconds, 0.0012
    )


def string(note, seconds=2.0, gain=1.0, soft=0.55, seed=1):
    """Plucked nylon string after Karplus and Strong"""
    f = pitch(note)
    size = RATE / f
    n = int(size - 0.5)
    frac = size - 0.5 - n
    start = band(rng(seed + note).uniform(-1, 1, n * 3), None, 1200 + 5200 * (1 - soft))[n : 2 * n]
    start -= start.mean()
    pick = max(1, n // 5)
    start = start - np.roll(start, pick) * 0.6
    total = int(seconds * RATE)
    # y[t] = x[t] + loss * interpolated average of the last period
    loss = 0.5 ** (1 / (f * (0.55 * (220 / f) ** 0.35)))
    a = np.zeros(n + 3)
    a[0] = 1
    taps = np.convolve([1 - frac, frac], [0.5, 0.5]) * loss
    a[n : n + 3] -= taps
    x = np.zeros(total)
    x[:n] = start
    y = signal.lfilter([1], a, x)
    y /= np.abs(y).max() + 1e-9
    t = time(seconds)[:total]
    y *= np.clip(t / 0.0025, 0, 1)
    return gain * y * np.sin(np.clip((seconds - t) / (seconds * 0.35), 0, 1) * np.pi / 2) ** 2


def flute(note, seconds=1.0, gain=1.0):
    """Wooden flute with a breath at the start and a late vibrato"""
    t = time(seconds)
    late = np.clip((t - 0.25) / 0.4, 0, 1)
    f = pitch(note) * (1 + 0.004 * late * np.sin(2 * np.pi * 5.1 * t)) * (1 - 0.012 * np.exp(-t / 0.03))
    phase = 2 * np.pi * np.cumsum(f) / RATE
    x = np.sin(phase) + 0.32 * np.sin(2 * phase) + 0.16 * np.sin(3 * phase) + 0.05 * np.sin(4 * phase)
    x += 0.10 * noise(seconds, 1500, 5000, note) * (0.4 + np.exp(-t / 0.05))
    return gain * x * swell(seconds, 0.045, min(0.12, seconds * 0.4)) * (1 + 0.08 * late * np.sin(2 * np.pi * 5.1 * t))


def reed(note, seconds=1.0, gain=1.0):
    """Clarinet: mostly odd partials"""
    t = time(seconds)
    late = np.clip((t - 0.3) / 0.4, 0, 1)
    phase = 2 * np.pi * np.cumsum(pitch(note) * (1 + 0.0025 * late * np.sin(2 * np.pi * 4.8 * t))) / RATE
    x = sum(g * np.sin(h * phase) for h, g in ((1, 1), (2, 0.06), (3, 0.46), (4, 0.05), (5, 0.22), (7, 0.10), (9, 0.04)))
    x += 0.03 * noise(seconds, 1200, 4000, note)
    return gain * 0.8 * x * swell(seconds, 0.035, min(0.10, seconds * 0.35))


def bows(note, seconds, gain=1.0):
    """Soft string section"""
    t = time(seconds)
    x = np.zeros_like(t)
    for i, off in enumerate((-0.0031, -0.0012, 0.0009, 0.0028)):
        phase = pitch(note) * (1 + off) * t + i * 0.27 + 0.004 * np.sin(2 * np.pi * (4.6 + i * 0.3) * t + i)
        x += 2 * (phase % 1) - 1
    return gain * 0.25 * band(x, 90, 1900) * swell(seconds, 0.28, 0.5)


def room(x, seconds=1.1, wet=0.2, bright=5200, seed=7, early=0.012):
    """Stereo tail of a small soft room. Accepts mono or stereo."""
    x = np.atleast_2d(x)
    x = np.vstack([x[0], x[-1]])
    t = time(seconds)
    out = []
    for side in range(2):
        tail = rng(seed + side).standard_normal(len(t)) * np.exp(-t / (seconds / 5.5))
        tail = band(band(tail, None, bright), 180)
        tail[: int(early * RATE)] = 0
        tail /= np.sqrt((tail**2).sum())
        wetted = signal.fftconvolve(x[side], tail)
        dry = np.pad(x[side], (0, len(wetted) - len(x[side])))
        out.append(dry + wet * wetted)
    return np.array(out)


def pan(x, side):
    """-1 left, 1 right, equal power"""
    a = (side + 1) * np.pi / 4
    return np.vstack([x * np.cos(a), x * np.sin(a)]) * 2**0.5


class Score:
    """Mixes sounds at times in seconds"""

    def __init__(self, seconds):
        self.x = np.zeros((2, int(seconds * RATE)))

    def add(self, sound, at=0.0, gain=1.0, side=0.0):
        y = pan(sound, side) if sound.ndim == 1 else sound
        i = int(at * RATE)
        n = min(y.shape[1], self.x.shape[1] - i)
        if n > 0:
            self.x[:, i : i + n] += y[:, :n] * gain
        return self


def weighted(x):
    """Power of every 400 ms as the ear weighs it, after ITU BS.1770"""
    x = np.atleast_2d(x)
    shelf = signal.tf2sos(
        [1.53512485958697, -2.69169618940638, 1.19839281085285],
        [1, -1.69065929318241, 0.73248077421585],
    )
    cut = signal.tf2sos([1, -2, 1], [1, -1.99004745483398, 0.99007225036621])
    y = signal.sosfilt(cut, signal.sosfilt(shelf, x, axis=1), axis=1)
    # Loudest 400 ms, or the whole sound if it is shorter
    n = min(y.shape[1], int(0.4 * RATE))
    power = np.array([np.convolve(c**2, np.ones(n) / n, "valid") for c in y]).sum(0)
    return power


def level(x):
    """Loudness of the loudest 400 ms, good for short sounds"""
    return -0.691 + 10 * np.log10(weighted(x).max() + 1e-12)


def loudness(x):
    """Loudness of a whole piece, its quiet passages gated"""
    power = weighted(x)[:: RATE // 10]
    power = power[power > 10 ** ((-70 + 0.691) / 10)]
    return -0.691 + 10 * np.log10(power[power > power.mean() / 10].mean())


def finish(x, loudness=-20.0, peak=-3.0):
    """Common loudness, no clicks, no clipping"""
    x = np.atleast_2d(x) - np.atleast_2d(x).mean(axis=1, keepdims=True)
    x = x * 10 ** ((loudness - level(x)) / 20)
    top = np.abs(x).max()
    limit = 10 ** (peak / 20)
    if top > limit:
        x = x * limit / top
    fade = min(int(0.004 * RATE), x.shape[1] // 4)
    x[:, -fade:] *= np.linspace(1, 0, fade)
    x[:, : fade // 8] *= np.linspace(0, 1, fade // 8)
    return x


def even(x, loudness):
    """Set the loudness only. A loop must not get fades at its ends."""
    x = np.atleast_2d(x)
    x = x * 10 ** ((loudness - level(x)) / 20)
    assert np.abs(x).max() < 0.7
    return x


def trimmed(x, floor=-66):
    """Cut the silent rest of a tail, with a short fade"""
    loud = np.where(np.abs(x).max(axis=0) > 10 ** (floor / 20))[0]
    x = x[:, : min(x.shape[1], loud[-1] + int(0.03 * RATE))].copy()
    n = min(int(0.03 * RATE), x.shape[1] // 3)
    x[:, -n:] *= np.cos(np.linspace(0, np.pi / 2, n)) ** 2
    return x


class Ring(Score):
    """A mix whose end runs seamlessly into its beginning"""

    def add(self, sound, at=0.0, gain=1.0, side=0.0):
        y = pan(sound, side) if sound.ndim == 1 else sound
        i = (int(at * RATE) + np.arange(y.shape[1])) % self.x.shape[1]
        np.add.at(self.x, (slice(None), i), y * gain)
        return self

    def air(self, low, high, seed, gain):
        """Periodic noise: shaped in the spectrum, so it has no seam"""
        n = self.x.shape[1]
        f = np.fft.rfftfreq(n, 1 / RATE)
        shape = np.exp(-0.5 * (np.log(np.maximum(f, 1) / np.sqrt(low * high)) / (np.log(high / low) / 2)) ** 2)
        for side in range(2):
            wave = np.fft.irfft(np.fft.rfft(rng(seed + side).standard_normal(n)) * shape, n)
            self.x[side] += wave / np.abs(wave).max() * gain
        return self

    def room(self, seconds, wet, bright):
        """Reverb that wraps around as well"""
        n = self.x.shape[1]
        full = room(self.x, seconds, wet, bright)
        out = full[:, :n].copy()
        rest = full[:, n:]
        out[:, : rest.shape[1]] += rest
        return out
