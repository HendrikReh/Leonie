"""The tall carved cat beside the slide, after the wooden figure of the family:
a slim body, black pointed ears, slanted blue eyes, a black muzzle with a white
rim, an open yellow waistcoat, a black belt and red trousers.

Coordinates are those of the game. The body is measured from the floor, the head
from its own middle, because it leans to one side.
"""

import numpy as np

from weich import mat
from werkzeug import (
    F32,
    Ding,
    Profile,
    around,
    ball,
    blend,
    both,
    box,
    chain,
    column,
    cut,
    drift,
    egg,
    egg_mesh,
    join,
    press,
    resample,
    rod,
    shade,
    sheet,
    slope,
    solid,
    spline,
    srgb,
    step,
    tinted,
    turned,
    unit,
    vec,
)

HOME = vec(-1.10, 0.048, -1.51)
SIDES = (-1, 1)
# The head leans towards its left ear.
LEAN = turned(0, 0, np.radians(-9))
HEAD = vec(0.004, 1.435, 0.012)

# The warm light of the room deepens every colour, so these are paler than the figure.
SKIN, GRAIN, PALE, LINE = srgb("9c7053"), srgb("5f3e2c"), srgb("b99373"), srgb("33190f")
YELLOW, OCHRE = srgb("d6b46c"), srgb("ad8747")
RED, LIGHT_RED, DARK_RED = srgb("b93a50"), srgb("cf6b79"), srgb("86243a")
BLACK, SOOT, WHITE = srgb("0d0b0c"), srgb("2f282a"), srgb("fbfaff")
SILVER = srgb("c6c0ba")

# Height, half width, half depth
TROUSERS = Profile(
    [
        (0.030, 0.108, 0.078),
        (0.120, 0.117, 0.082),
        (0.300, 0.134, 0.089),
        (0.460, 0.147, 0.095),
        (0.560, 0.151, 0.096),
        (0.610, 0.145, 0.092),
        (0.645, 0.127, 0.084),
        (0.668, 0.103, 0.074),
        (0.700, 0.098, 0.068),
    ],
    0.012,
)
CHEST = Profile(
    [
        (0.620, 0.092, 0.068),
        (0.700, 0.101, 0.071),
        (0.840, 0.112, 0.078),
        (0.990, 0.122, 0.083),
        (1.090, 0.126, 0.082),
        (1.135, 0.118, 0.077),
        (1.170, 0.099, 0.070),
        (1.200, 0.086, 0.066),
        (1.300, 0.078, 0.064),
    ],
    0.014,
)
# Where the waistcoat opens, from the belt to the shoulder
OPENING = np.array([(0.700, 0.042), (0.722, 0.032), (0.780, 0.0255), (0.860, 0.028), (0.920, 0.035), (0.980, 0.048), (1.040, 0.068), (1.080, 0.084), (1.110, 0.100), (1.135, 0.118), (1.160, 0.140)], F32)

EYE = vec(0.079, 0.010, 0)
EYE_R = 0.075


def mirrored(p):
    q = p.copy()
    q[:, 0] = np.abs(q[:, 0])
    return q


def upright(field):
    """An outline is given over the height."""
    return lambda p, puff=0.0: column(p[:, [0, 2, 1]], field, puff)


trousers_shell, chest_shell = upright(TROUSERS), upright(CHEST)


def whittled(p, seed):
    """Traces of the knife along the grain"""
    return 0.0012 * drift(p * vec(1, 0.3, 1), 44, seed)


# --- shapes -------------------------------------------------------------------


def trousers(p):
    f = both(trousers_shell(p) + whittled(p, 1.0), np.maximum(0.034 - p[:, 1], p[:, 1] - 0.678), 0.012)
    # The legs part in a fine groove at the front and the back.
    groove = box(p, (0, 0.27, 0), (0.0045, 0.265, 0.2), 0.004)
    core = np.abs(p[:, 2]) - 0.074
    return cut(f, both(groove, -core, 0.006), 0.012)


def chest(p):
    return both(chest_shell(p) + whittled(p, 2.0), np.maximum(0.66 - p[:, 1], p[:, 1] - 1.19), 0.02)


def neck(p):
    return rod(p * vec(1, 1, 1.25), (0.0, 1.13, -0.004), (-0.014, 1.29, -0.012), 0.085, 0.080)


def torso(p):
    return join(chest(p), neck(p), 0.045)


def opening(y):
    return np.interp(y, OPENING[:, 0], OPENING[:, 1]).astype(F32)


def waistcoat(p):
    s = mirrored(p)
    # It covers the shoulders and narrows in front of the arms.
    cap = egg(s, (0.107, 1.030, 0.004), (0.043, 0.112, 0.046), turned(0, 0, 0.07))
    # The cloth runs out thinly towards the neck.
    bare = join(torso(p), cap, 0.03)
    body = both(bare - 0.0065 * step(1.150, 1.095, p[:, 1]), -0.010 - bare, 0.002)
    front = step(-0.035, 0.005, p[:, 2])
    side = (opening(p[:, 1]) * front - 0.3 * (1 - front) - s[:, 0]) * 0.9
    ends = np.maximum(0.704 - p[:, 1], p[:, 1] - 1.150)
    return both(both(body, side, 0.007), ends, 0.004)


ARM = spline([(0.127, 1.075, 0.000), (0.136, 0.985, 0.006), (0.134, 0.890, 0.018), (0.119, 0.785, 0.052), (0.097, 0.700, 0.079), (0.083, 0.655, 0.093)], 12)
WRIST = 10


def arms(p):
    """They hang down, and the hands meet in the middle."""
    f = chain(mirrored(p), ARM, np.linspace(0.0265, 0.0185, len(ARM)))
    return join(both(f, p[:, 1] - 1.085, 0.01), hands(p), 0.012)


ALONG, ACROSS = unit(vec(-0.36, -0.93, 0.03)), unit(vec(0.93, -0.36, 0.0))
PALM, GAP = vec(0.0745, 0.628, 0.099), 0.0122


def hands(p):
    s = mirrored(p)
    q = s - PALM
    turn = np.stack([ACROSS, -ALONG, np.cross(ACROSS, -ALONG)])
    f = egg(q @ turn.T, (0, 0.004, 0), (0.0245, 0.036, 0.0135))
    for i, long in enumerate((0.071, 0.080, 0.082, 0.073)):
        root = PALM + ACROSS * (i - 1.5) * GAP * 0.94 + ALONG * 0.012 - vec(0, 0, 0.001)
        tip = PALM + ACROSS * (i - 1.5) * GAP + ALONG * long
        f = join(f, rod(s, root, tip, 0.0070, 0.0050), 0.003)
    return f


def shoes(p):
    s = mirrored(p)
    f = join(egg(s, (0.055, 0.018, 0.045), (0.046, 0.034, 0.088)), egg(s, (0.054, 0.025, -0.02), (0.044, 0.034, 0.055)), 0.02)
    return both(f, -p[:, 1], 0.006)


def eyeball():
    """Middle of the ball that carries the painted eye and its direction"""
    face = lambda p: skull(p, False)
    at = press(face, [EYE])[0]
    out = unit(slope(face, at[None]))[0]
    return at - out * (EYE_R - 0.0065), out


def skull(p, eyes=True):
    s = mirrored(p)
    f = egg(p, (0, 0.022, 0), (0.162, 0.174, 0.120))
    f = join(f, egg(p, (0, -0.085, 0.012), (0.131, 0.132, 0.098)), 0.045)
    # Cheeks run straight down to the muzzle.
    f = join(f, egg(s, (0.095, -0.035, 0.018), (0.064, 0.085, 0.075)), 0.04)
    f = join(f, egg(p, (0, -0.112, 0.074), (0.096, 0.112, 0.068)), 0.028)
    if eyes:
        f = join(f, ball(s, BALL, EYE_R), 0.010)
    return f


BALL, GAZE = eyeball()


def tilted(field):
    """A field of the head in the coordinates of the body"""
    return lambda p: field((p - HEAD) @ LEAN.T)


# --- colours ------------------------------------------------------------------


def brushed(p, base, dark, amount=0.8, light=None, seed=1.0):
    """Long strokes of the grain and the brush"""
    q = p * vec(1, 0.11, 1)
    wave = drift(q, 58, seed) + 0.6 * drift(q, 131, seed + 2.7)
    c = blend(np.repeat(base[None], len(p), 0), dark, amount * step(0.05, 0.95, wave))
    if light is not None:
        c = blend(c, light, amount * step(-0.25, -1.0, wave))
    return c


def skin(p, n=None):
    c = brushed(p, SKIN, GRAIN, 0.80, PALE)
    return blend(c, GRAIN, 0.30 * step(0.2, -0.6, drift(p, 9.0, 4.0)))


# --- paint on the surface -------------------------------------------------------


class Painter:
    """Flat patches and strokes that lie on a field and keep crisp edges"""

    def __init__(self, ding, field, turn=None, at=(0, 0, 0)):
        self.ding, self.field, self.at = ding, field, vec(*at) + HOME
        self.turn = np.eye(3, dtype=F32) if turn is None else turn

    def lay(self, points, name, color, level, wrap=False, bulge=None):
        """`points` is a grid [rows][columns][x, y], `color` one value or a row each."""
        rows, columns = points.shape[:2]
        flat = np.concatenate([points.reshape(-1, 2), np.zeros((rows * columns, 1))], 1).astype(F32)
        p = press(self.field, flat, 0.0)
        n = unit(slope(self.field, p))
        # Paint that reaches past the outline of the body has nothing to lie on.
        held = np.abs(self.field(p)) < 0.004
        lift = level if bulge is None else level + bulge.reshape(-1, 1)
        v, t, own = sheet((p + n * lift).reshape(rows, columns, 3), wrap)
        if (own * n).sum() < 0:
            t, own = t[:, ::-1], -own
        t = t[held[t].all(1)]
        n = n if bulge is None else own
        self.ding.put(((v @ self.turn + self.at).astype(F32), t, unit(n @ self.turn).astype(F32)), mat(name), color)

    def patch(self, outline, name, color, level, middle=None, rings=4, puff=0.0):
        """Fill a closed outline. `color(xy, r)` may depend on the way to its rim."""
        outline = np.asarray(outline, F32)
        c = outline.mean(0) if middle is None else np.asarray(middle, F32)
        r = np.linspace(0, 1, rings + 1, dtype=F32)
        grid = c + (outline - c)[None] * r[:, None, None]
        way = np.repeat(r, len(outline))
        color = color(grid.reshape(-1, 2), way) if callable(color) else color
        self.lay(grid, name, color, level, True, puff * np.sqrt(1 - way**2) if puff else None)

    def stroke(self, points, width, name, color, level=0.0016, n=18, ends=(0.15, 0.15)):
        """One pull of the brush that swells and thins out"""
        line = spline([(*p, 0) for p in points], n)[:, :2]
        u = np.linspace(0, 1, n, dtype=F32)
        w = np.interp(u, np.linspace(0, 1, np.size(width)), np.ravel(width)) * 0.5
        w = w * np.minimum(ends[0] + (1 - ends[0]) * step(0, 0.25, u), ends[1] + (1 - ends[1]) * step(1, 0.75, u))
        go = unit(np.gradient(line, axis=0))
        side = np.stack([-go[:, 1], go[:, 0]], 1)
        self.lay(line[:, None] + side[:, None] * np.array([-1, 0, 1], F32)[None, :, None] * w[:, None, None], name, color, level)

    def dot(self, at, r, color, level=0.0020, name="lack"):
        a = np.arange(9) * 2 * np.pi / 9
        self.patch(np.stack([np.cos(a), np.sin(a)], 1) * r + np.asarray(at), name, color, level, rings=1)


def flip(points, s):
    return [(x * s, y) for x, y in points]


def almond(scale=1.0, n=44):
    """A full round eye that ends in a point at its upper outer corner"""
    line = [(0.119, 0.051), (0.106, 0.057), (0.086, 0.056), (0.061, 0.042), (0.043, 0.015), (0.038, -0.013), (0.053, -0.027), (0.077, -0.0325), (0.098, -0.024), (0.112, 0.003), (0.119, 0.051)]
    line = spline([(*q, 0) for q in line], n + 1)[:-1, :2]
    return EYE[:2] + (line - EYE[:2]) * scale


def oval(rx, top, bottom, n=48, square=0.0):
    a = np.arange(n) * 2 * np.pi / n
    y = np.cos(a)
    mid, ry = (top + bottom) / 2, (top - bottom) / 2
    x = np.sin(a) * (1 + square * np.sin(2 * a) ** 2)
    return np.stack([x * rx, mid + y * ry], 1).astype(F32)


NOSE = [(0, -0.0165), (0.013, -0.0175), (0.024, -0.022), (0.0290, -0.030), (0.0255, -0.041), (0.0155, -0.055), (0.006, -0.068), (0, -0.0715)]
WHISKERS = [
    [(0.019, -0.063), (0.033, -0.060), (0.043, -0.049)],
    [(0.021, -0.070), (0.043, -0.075), (0.066, -0.064)],
    [(0.024, -0.086), (0.049, -0.101), (0.073, -0.094)],
    [(0.026, -0.105), (0.048, -0.128), (0.074, -0.126)],
    [(0.022, -0.125), (0.037, -0.147), (0.060, -0.153)],
]
DOTS = [(0.009, -0.079), (0.018, -0.084), (0.010, -0.094), (0.021, -0.100), (0.010, -0.107), (0.017, -0.113), (0.012, -0.123)]
BROWS = [
    [(0.021, 0.040), (0.034, 0.072), (0.064, 0.092), (0.092, 0.086), (0.113, 0.068)],
    [(0.017, 0.096), (0.031, 0.121), (0.060, 0.136), (0.090, 0.124), (0.112, 0.100)],
]


def paint_face(d):
    face = Painter(d, skull, LEAN, HEAD)

    def rim(p, r):
        c = blend(np.repeat(WHITE[None], len(p), 0), srgb("d6cdc6"), step(0.86, 0.92, r) * 0.5)
        q = np.concatenate([p, np.zeros((len(p), 1))], 1)
        return blend(c, skin(q), step(0.90, 1.0, r))

    face.patch(oval(0.104, 0.004, -0.2150, 56), "holz", rim, 0.0008, rings=14)

    def dark(p, r):
        c = np.repeat(srgb("15110f")[None], len(p), 0)
        return blend(c, srgb("33302c"), 0.8 * step(0.35, 0.85, np.abs(p[:, 0]) / 0.085) * step(-0.15, -0.06, p[:, 1]))

    face.patch(oval(0.0845, -0.012, -0.1985, 52), "lack", dark, 0.0019, rings=12)
    chin = [(0, -0.137), (0.020, -0.146), (0.040, -0.160), (0.047, -0.171), (0.036, -0.187), (0.018, -0.195), (0, -0.1970)]
    chin = np.array(chin + [(-x, y) for x, y in chin[-2:0:-1]], F32)
    face.patch(chin, "lack", lambda p, r: blend(np.repeat(srgb("2a2b31")[None], len(p), 0), srgb("0e0d10"), step(0.1, 0.9, r)), 0.0022, rings=5)

    lips = srgb("9a3048")
    face.stroke([(0, -0.066), (0.001, -0.095), (0, -0.136)], [0.008, 0.0065, 0.011], "lack", lips, 0.0030, 14, (0.8, 0.9))
    for s in SIDES:
        face.stroke(flip([(0.0, -0.131), (0.029, -0.147), (0.058, -0.176)], s), [0.010, 0.010, 0.0075], "lack", lips, 0.0031 + 0.0002 * s, 18, (0.7, 0.3))
        face.stroke(flip([(0.055, -0.173), (0.063, -0.182), (0.069, -0.195)], s), [0.003, 0.0018], "lack", LINE, 0.0028, 8)
        for i, line in enumerate(WHISKERS):
            a, b, c = np.array(line, F32)
            t = np.linspace(0, 1, 7)[:, None]
            arc = a * (1 - t) ** 2 + (2 * b - (a + c) / 2) * 2 * t * (1 - t) + c * t**2
            face.stroke(flip(arc, s), [0.0020, 0.0029, 0.0019], "lack", WHITE, 0.0032, 14, (0.5, 0.35))
        for i, (x, y) in enumerate(DOTS):
            face.dot((s * x, y), 0.0023 if i % 3 else 0.0029, WHITE, 0.0034)
        for i, line in enumerate(BROWS):
            face.stroke(flip(line, s), [0.0026, 0.0034, 0.0024], "holz", LINE, 0.0012, 28, (0.4, 0.25))

    nose = np.array(NOSE + [(-x, y) for x, y in NOSE[-2:0:-1]], F32)
    nose = resample(np.concatenate([np.concatenate([nose, nose[:1]]), np.zeros((len(nose) + 1, 1), F32)], 1), 37)[:-1, :2]
    face.patch((nose - vec(0, -0.040)) * 1.10 + vec(0, -0.0385), "lack", BLACK, 0.0026, rings=2)
    face.patch(nose, "lack", lambda p, r: blend(np.repeat(srgb("a9263e")[None], len(p), 0), srgb("cb5566"), step(-0.045, -0.022, p[:, 1]) * 0.6), 0.0034, rings=6, puff=0.0065)

    for s in SIDES:
        side = vec(s, 1)
        turn = 1 if s > 0 else -1

        def iris(p, r):
            # The light gathers at the lower rim, as in a glass marble.
            q = (p * side - EYE[:2]) / 0.036
            c = np.repeat(srgb("1b3d52")[None], len(p), 0)
            c = blend(c, srgb("447893"), 0.75 * step(0.15, 0.95, r) * step(0.15, -0.75, q[:, 1] - 0.15 * q[:, 0]))
            c = blend(c, srgb("0c1e29"), 0.85 * step(0.0, 0.8, q[:, 1]))
            return c

        face.patch((almond() * side)[::turn], "lack", srgb("0b1014"), 0.0012, EYE[:2] * side, rings=5)
        face.patch((almond(0.82) * side)[::turn], "lack", iris, 0.0022, EYE[:2] * side, rings=8)


def ears(d):
    """Two hollow blades that meet in a crease, open to the front"""
    outer = spline([(0.128, -0.045, 0), (0.166, 0.034, 0), (0.181, 0.120, 0), (0.182, 0.205, 0), (0.173, 0.310, 0), (0.154, 0.430, 0)], 16)
    inner = spline([(-0.020, 0.120, 0), (0.018, 0.192, 0), (0.062, 0.273, 0), (0.109, 0.357, 0), (0.154, 0.430, 0)], 16)
    fold = resample(np.array([(0.075, 0.060, 0), (0.104, 0.150, 0), (0.154, 0.430, 0)], F32), 16)
    u = np.linspace(0, 1, 16, dtype=F32)
    slim = (1 - u) ** 0.7
    for edge in (outer, inner):
        edge[:, 2] = 0.026 * slim + 0.004
    fold[:, 2] = -0.012 * slim + 0.002
    back = (outer + inner) / 2
    back[:, 2] = -0.048 * slim - 0.004
    for s in SIDES:
        def face(a, b, color, inside=None):
            w = np.linspace(0, 1, 5, dtype=F32)[None, :, None]
            grid = a[:, None] * (1 - w) + b[:, None] * w
            if inside is not None:
                grid[..., 2] += inside * (slim[:, None] * 4 * w[..., 0] * (1 - w[..., 0]))
            v, t, n = sheet((grid * vec(s, 1, 1)).astype(F32))
            way = vec(0, 0, 1) if inside is None else (v - np.repeat((fold * vec(s, 1, 1))[:, None], 5, 1).reshape(-1, 3))
            if (n * way).sum() < 0:
                t, n = t[:, ::-1], -n
            d.put(((v @ LEAN + HEAD + HOME).astype(F32), t, (n @ LEAN).astype(F32)), mat("lack"), color)

        # The window lights the left half of either ear.
        face(outer, fold, SOOT if s < 0 else BLACK)
        face(fold, inner, BLACK if s < 0 else SOOT)
        face(outer, back, BLACK, -0.012)
        face(back, inner, BLACK, -0.012)


def cat():
    d = Ding("Holzkatze", HOME)
    head = tilted(skull)
    wood = lambda p: join(torso(p), head(p), 0.016)
    parts = [trousers, wood, waistcoat, arms, shoes]
    whole = around(*parts)

    def carve(field, lo, hi, cell, count, name, color, reach=0.07, strength=0.65, keep=None):
        """Mesh one part. What lies inside of the others is left out."""
        v, t, n = solid(field, lo, hi, cell, count, keep)
        rest = around(*[f for f in parts if f is not field])
        t = t[(rest(v) > -0.004)[t].any(1) & (rest(v[t].mean(1)) > -0.006)]
        used, t = np.unique(t, return_inverse=True)
        v, t, n = v[used], t.reshape(-1, 3), n[used]
        c = color(v, n) if callable(color) else color
        d.put((v + HOME, t, n), mat(name), tinted(c, shade(whole, v, n, reach, strength)))

    def cloth(p, n):
        c = brushed(p, RED, DARK_RED, 0.75, LIGHT_RED, 3.0)
        return blend(c, LIGHT_RED, 0.35 * step(0.40, 0.62, p[:, 1]) * step(0.08, 0.02, np.abs(p[:, 0])))

    def vest(p, n):
        c = brushed(p, YELLOW, OCHRE, 0.65, srgb("e6cd94"), 5.0)
        return blend(c, OCHRE, 0.5 * step(0.0, -0.6, n[:, 2]))

    def face(p, n):
        c = skin(p)
        q = (p - HEAD) @ LEAN.T
        # Worn, lighter wood on the crown and warm cheeks
        c = blend(c, srgb("d3b596"), 0.55 * step(0.150, 0.192, q[:, 1]) * step(0.07, 0.0, np.abs(q[:, 0])))
        return blend(c, srgb("b37f52"), 0.40 * step(0.05, -0.02, np.abs(q[:, 1] - 0.02) - 0.05) * step(0.04, 0.10, np.abs(q[:, 0])))

    carve(shoes, (-0.13, -0.02, -0.11), (0.13, 0.08, 0.16), 0.008, 1300, "lack", BLACK)
    carve(trousers, (-0.18, 0.0, -0.13), (0.18, 0.75, 0.13), 0.0085, 6500, "holz", cloth)
    carve(wood, (-0.20, 0.64, -0.15), (0.20, 1.66, 0.18), 0.0075, 11500, "holz", face)
    carve(waistcoat, (-0.19, 0.68, -0.12), (0.19, 1.20, 0.12), 0.0052, 13000, "holz", vest)
    carve(arms, (-0.20, 0.53, -0.05), (0.20, 1.12, 0.14), 0.0038, 9500, "holz", skin, 0.04, 0.75, lambda v: step(0.68, 0.64, v[:, 1]))
    for s in SIDES:
        for i in (-1, 0, 1):
            gap = [PALM + ACROSS * i * GAP + ALONG * way for way in (0.020, 0.045, 0.072)]
            Painter(d, arms).stroke(flip([g[:2] for g in gap], s), 0.0030, "holz", LINE, 0.0018, 9, (0.3, 0.8))

    # Belt, buckle and the band around one wrist
    belt = lambda p: both(chest_shell(p, 0.0095), np.abs(p[:, 1] - 0.683) - 0.0215, 0.005)
    carve(belt, (-0.13, 0.64, -0.11), (0.13, 0.73, 0.11), 0.0065, 1500, "lack", srgb("15151a"), strength=0.4)
    front = press(belt, [[0.004, 0.683, 0]])[0]
    buckle = lambda p: cut(box(p, front, (0.0175, 0.0165, 0.004), 0.0025), box(p, front + vec(0, 0, 0.0045), (0.0095, 0.0085, 0.003), 0.001), 0.001)
    carve(buckle, front - 0.026, front + 0.026, 0.0024, 700, "lack", SILVER, 0.01, 0.6)
    d.put(egg_mesh(HOME + front + vec(0.001, 0, 0.0018), (0.0035, 0.0035, 0.002), 9, 5), mat("lack"), srgb("4a4038"))
    go = unit(ARM[WRIST + 1] - ARM[WRIST - 1]) * vec(-1, 1, 1)
    hold = ARM[WRIST - 1] * vec(-1, 1, 1)
    cuff = lambda p: both(rod(p, hold - go * 0.06, hold + go * 0.06, 0.0262, 0.0240), np.abs((p - hold) @ go) - 0.0205, 0.004)
    carve(cuff, hold - 0.045, hold + 0.045, 0.0042, 1000, "lack", srgb("cbc4bc"), 0.03, 0.4)

    # Dark lines: the edges of the waistcoat and the seam of the trousers
    edge = np.stack([opening(np.linspace(0.708, 1.135, 40)), np.linspace(0.708, 1.135, 40)], 1)
    for s in SIDES:
        Painter(d, wood, at=(0, 0, 0)).stroke(flip([tuple(e) for e in edge[::3] - vec(0.0015, 0)], s), 0.0085, "holz", LINE, 0.0014, 44, (0.6, 0.5))
    legs = Painter(d, trousers_shell)
    legs.stroke([(0, 0.545), (0, 0.42), (0, 0.24), (0, 0.045)], [0.008, 0.013, 0.012, 0.010], "holz", BLACK, 0.0012, 26, (0.6, 0.9))
    for s in SIDES:
        legs.stroke(flip([(0, 0.541), (0.013, 0.552), (0.030, 0.574)], s), [0.008, 0.005], "holz", BLACK, 0.0013, 10, (0.9, 0.4))

    paint_face(d)
    ears(d)
    objects = [d.done()]

    # The pupils glide over the eyeballs around their middle.
    for s, side in ((-1, "L"), (1, "R")):
        mid = (BALL * vec(s, 1, 1)) @ LEAN + HEAD + HOME
        out = unit((GAZE * vec(s, 1, 1)) @ LEAN)
        x = unit(np.cross(vec(0, 1, 0), out))
        way = np.stack([x, np.cross(out, x), out])
        d = Ding(f"Auge.{side}", mid)
        for r, lift, color, at in [(0.0160, 0.0034, srgb("081219"), (0, 0)), (0.0029, 0.0044, vec(1, 1, 1), (0.001, 0.002))]:
            a = np.arange(20) * 2 * np.pi / 20
            k = np.linspace(0, 1, 4, dtype=F32)[:, None, None]
            flat = np.stack([np.cos(a), np.sin(a)], 1)[None] * k * r + np.asarray(at)
            z = np.sqrt(EYE_R**2 - (flat**2).sum(-1, keepdims=True)) + lift
            v, t, n = sheet(np.concatenate([flat, z], -1).astype(F32), True)
            if n[:, 2].mean() < 0:
                t, n = t[:, ::-1], -n
            d.put(((v @ way + mid).astype(F32), t, (n @ way).astype(F32)), mat("lack"), color)
        objects.append(d.done())
    return objects
