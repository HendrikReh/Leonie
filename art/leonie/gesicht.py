"""Leonie's head, arms and hands. Metres, front = -Y, her left hand is at +X."""

import numpy as np
from stoff import (
    F32,
    ball,
    bell,
    both,
    cards,
    chain,
    cut,
    egg,
    fibres,
    field,
    image,
    join,
    rod,
    sample,
    settle,
    shade,
    sheet,
    slope,
    solid,
    srgb,
    step,
    tube,
    turned,
    unit,
    vec,
)

SKIN = srgb("ffbe94")
# A large, shallow ball keeps the corners of the eye close to the skin.
EYE = vec(0.0555, -0.0850, 1.013)
R = 0.0500
PAINTED = 0.0345  # half the width of the eye texture
SHUT = 0.64  # turn of the lid joint for a closed eye, see close_weight
SIDES = [(-1, ".L"), (1, ".R")]


# --- eyelids and smile, shared by the sculpture, the paint and the rig --------


WIDE = 0.0304  # half the width of the eye opening
TILT = 0.176  # ten degrees, the outer corner sits higher than the inner one


def almond(u, wide, tip):
    """Full in the middle and pointed at both corners. A higher tip is sharper."""
    return np.clip(1 - (u / wide) ** 2, 0, 1) ** tip


def lid_low(u):
    """The lower lid is deepest towards the outer corner."""
    return -0.0113 * almond(u, WIDE, 0.86) * (1 + 0.16 * u / WIDE) + TILT * u


def lid_open(u):
    """Edge of the open upper lid. The highest point sits towards the nose."""
    return 0.0146 * almond(u, WIDE, 0.80) * (1 - 0.16 * u / WIDE) + TILT * u


def lid_fold(u):
    return 0.0190 * almond(u, WIDE + 0.0020, 0.74) * (1 - 0.12 * u / WIDE) + TILT * u


LIPS = 0.0380  # half the width of the mouth


def smile(x):
    """A gentle smile: almost straight, only the corners rise a little."""
    a = np.abs(x)
    return 0.9226 + 0.0050 * (a / 0.034) ** 2 + 0.0012 * step(0.026, 0.040, a)


def bow(x):
    """A very soft Cupid's bow."""
    return 1 - 0.13 * bell(x / 0.0062) + 0.05 * bell((np.abs(x) - 0.0105) / 0.0075)


def slit(a):
    """Half the height of the gap that keeps the two lips apart in the sculpture."""
    return 0.00092 * np.clip(1.7 - (a / 0.0235) ** 2, 0, 1)


# --- the head -----------------------------------------------------------------


def skull(p):
    d = egg(p, (0, 0.022, 1.092), (0.142, 0.163, 0.150))
    # An oval with full cheeks down to the mouth, then it rounds into a small chin.
    d = join(d, egg(p, (0, -0.031, 0.993), (0.0953, 0.118, 0.126)), 0.050)
    d = join(d, egg(p, (0, -0.047, 0.9418), (0.0799, 0.093, 0.0602)), 0.052)
    return join(d, egg(p, (0, -0.062, 1.095), (0.108, 0.085, 0.080)), 0.05)


def head(p):
    x, y, z = p.T
    a = np.abs(x)
    q = np.stack([a, y, z], 1)
    d = skull(p)
    d = join(d, ball(q, (0.0420, -0.0788, 0.9851), 0.0561), 0.045)
    d = join(d, ball(p, (0, -0.1130, 0.8849), 0.0241), 0.044)
    # The sockets are shallow, so the lids sit softly between brow and cheek.
    d = cut(d, egg(q, (0.057, -0.174, 1.018), (0.040, 0.036, 0.027)), 0.026)
    # Nose
    d = join(d, rod(p, (0, -0.1335, 1.016), (0, -0.1515, 0.978), 0.0060, 0.0105), 0.034)
    d = join(d, ball(p, (0, -0.1555, 0.9710), 0.0142), 0.013)
    d = join(d, ball(q, (0.0162, -0.1475, 0.9676), 0.0092), 0.0095)
    d = cut(d, egg(q, (0.0084, -0.1570, 0.9582), (0.0040, 0.0052, 0.0019)), 0.0036)
    front = step(-0.06, -0.10, y)
    # Lips. Low relief on the surface with a fold between them.
    v = z - smile(x)
    w = np.clip(1 - (a / LIPS) ** 2, 0, 1)
    tall = 0.0092 * w**0.85 * bow(x) + 1e-5
    upper = np.where(v >= 0, np.clip(1 - (v / tall - 0.36) ** 2 / 0.41, 0, 1), 0)
    full = 0.0124 * w**0.95 + 1e-5
    lower = np.where(v < 0, np.clip(1 - (-v / full - 0.40) ** 2 / 0.36, 0, 1), 0)
    lips = 0.0040 * w**0.5 * upper**0.8 + 0.0056 * w**0.55 * lower**0.8
    lips -= 0.0030 * w**0.4 * bell(v / 0.0016)
    # Soft corners, the hollow under the lower lip and the groove under the nose.
    lips -= 0.0022 * bell((a - LIPS - 0.0030) / 0.0052) * bell((v - 0.0005) / 0.0075)
    lips += 0.0014 * bell((a - LIPS - 0.0125) / 0.013) * bell((v - 0.004) / 0.014)
    lips -= 0.0020 * bell(x / 0.021) * bell((v + 0.0182) / 0.0062)
    lips -= 0.0011 * bell(x / 0.0042) * step(0.005, 0.010, v) * step(0.036, 0.026, v)
    d = d - lips * front
    # The mouth opens at the lip line. The jaw joint only has to move the lower lip.
    gap = np.maximum(np.abs(v) - slit(a), a - 0.0295)
    gap = np.maximum(gap, np.maximum(y + 0.108, -0.19 - y))
    d = cut(d, gap, 0.0006)
    d = np.maximum(d, -egg(p, (0, -0.106, 0.9225), (0.0315, 0.034, 0.0135)))
    # Eyelids wrap around the eyeball.
    e = np.stack([a, y, z], 1)
    d = cut(d, egg(q, (0.0235, -0.1560, 1.0125), (0.0110, 0.0200, 0.0110)), 0.020)
    d = join(d, np.maximum(ball(e, EYE, R + 0.0044), np.abs(a - EYE[0]) - 0.044), 0.0125)
    u, h = a - EYE[0], z - EYE[2]
    gap = np.maximum(h - lid_fold(u), lid_low(u) - h) * 0.75
    gap = np.maximum(gap, np.abs(u) - WIDE)
    d = cut(d, np.maximum(gap, y + 0.1080), 0.0020)
    hollow = np.maximum(ball(e, EYE, R + 0.0026), np.maximum(y + 0.1050, np.abs(u) - WIDE - 0.0050))
    d = np.maximum(d, -np.maximum(hollow, np.abs(h) - 0.024))
    d = join(d, ear(q), 0.0075)
    neck = rod(p, (0, 0.024, 0.735), (0, 0.012, 0.90), 0.0475, 0.0455)
    return join(d, np.maximum(neck, 0.758 - z), 0.030)


def ear(q):
    turn = turned(0.16, 0, 0.42)
    c = vec(0.1455, 0.014, 1.010)
    d = egg(q, c, (0.0098, 0.0235, 0.0325), turn)
    d = join(d, ball(q, (0.1445, 0.004, 0.982), 0.0092), 0.010)
    bowl = egg(q, c + vec(0.0122, -0.0045, 0.0005), (0.0105, 0.0155, 0.0225), turn)
    d = cut(d, bowl, 0.0070)
    fold = chain(
        q,
        [(0.1495, 0.016, 0.995), (0.1530, 0.021, 1.010), (0.1520, 0.017, 1.024)],
        [0.0022, 0.0026, 0.0018],
    )
    d = join(d, fold, 0.0035)
    return join(d, egg(q, (0.1375, -0.0070, 1.003), (0.0045, 0.0050, 0.0080)), 0.016)


def hairline(y):
    """Lowest hair on the scalp, measured from the forehead to the nape."""
    return np.interp(
        y,
        [-0.20, -0.139, -0.125, -0.105, -0.080, -0.055, -0.034, -0.018, 0.0, 0.034, 0.058, 0.10, 0.2],
        [1.150, 1.147, 1.131, 1.104, 1.072, 1.043, 1.028, 1.036, 1.052, 1.040, 0.978, 0.945, 0.935],
    )


def jaw(p):
    """How far each point follows the lower jaw."""
    x, y, z = p.T
    a = np.abs(x)
    v = z - smile(x)
    soft = 0.0002 + 0.012 * step(0.0150, 0.0310, a)
    below = step(soft, -soft, v)
    side = 1 - step(0.014, 0.074, a)
    deep = step(-0.035, -0.092, y)
    return below * side * deep


def closed(p):
    """Lay the lips on each other at rest. The jaw joint still parts them."""
    x, y, z = p.T
    v = z - smile(x)
    open_ = slit(np.abs(x)) * (np.abs(x) < 0.0300)
    near = bell(np.maximum(np.abs(v) - open_, 0) / 0.0042) * step(-0.100, -0.112, y)
    out = p.copy()
    out[:, 2] -= np.sign(v) * np.maximum(open_ - 0.00010, 0) * near
    return out


def lift(p):
    """How far the skin follows a raised brow. The painted strokes then stay under
    the hairs, and the hairs do not sink into the forehead."""
    x, y, z = p.T
    t = (np.abs(x) - BROW[0]) / BROW[1]
    d = z - brow_line(t)
    far = np.maximum(np.abs(d) - 0.007, 0) / np.where(d > 0, 0.022, 0.006)
    return bell(far) * step(-0.35, 0.0, t) * step(1.35, 1.0, t) * step(-0.02, -0.06, y)


def arm(p, s):
    """Bare arm and a relaxed hand with its palm towards the body."""
    d = chain(
        p,
        [(s * 0.116, 0, 0.750), (s * 0.149, 0.003, 0.700), (s * 0.177, 0.003, 0.628), (s * 0.1965, -0.007, 0.510), (s * 0.199, -0.009, 0.488)],
        [0.030, 0.0305, 0.0270, 0.0200, 0.0192],
        0.012,
    )
    turn = turned(0, -s * 0.05, 0)
    palm = egg(p, (s * 0.2035, -0.0115, 0.4585), (0.0135, 0.0245, 0.0305), turn)
    d = join(d, palm, 0.020)
    for i, (y, long, thick) in enumerate(
        [(-0.0320, 0.039, 0.0072), (-0.0168, 0.044, 0.0075), (-0.0014, 0.041, 0.0072), (0.0126, 0.032, 0.0064)]
    ):
        fan = (i - 1.4) * 0.0017
        root = (s * 0.2050, y * 0.86 - 0.002, 0.4470)
        a = (s * 0.2065, y + fan * 0.6, 0.4470 - long * 0.42)
        b = (s * 0.2035, y + fan * 1.3, 0.4470 - long * 0.74)
        c = (s * 0.1970, y + fan * 1.7, 0.4470 - long)
        finger = chain(p, [root, a, b, c], [thick * 1.08, thick, thick * 0.96, thick * 0.84], 0.003)
        d = join(d, finger, 0.0040)
    thumb = chain(
        p,
        [(s * 0.2010, -0.0250, 0.4720), (s * 0.1960, -0.0430, 0.4530), (s * 0.1905, -0.0480, 0.4320)],
        [0.0118, 0.0092, 0.0070],
        0.004,
    )
    return join(d, thumb, 0.008)


# --- paint --------------------------------------------------------------------


FACE_X, FACE_Z, FACE_W, FACE_H = -0.20, 0.80, 0.40, 0.50


def face_uv(v, t):
    uv = np.stack([(v[:, 0] - FACE_X) / FACE_W, (v[:, 2] - FACE_Z) / FACE_H], 1)
    back = v[:, 1] > 0.03
    uv[back] = (0.5, 0.30)
    return np.clip(uv, 0.002, 0.998)[t]


def face_paint(size=2048):
    """Hand-tinted look. Everything multiplies the skin colour, so 1 is bare skin."""
    v, u = np.mgrid[0:size, 0:size].astype(F32)
    x = FACE_X + (u + 0.5) / size * FACE_W
    z = FACE_Z + (v + 0.5) / size * FACE_H
    a = np.abs(x)
    grain = field(512, 71, 5)
    fine = fibres(512, 9000, 7, 1.2, 0.5, 72)
    tile = np.tile(0.6 * grain + 0.4 * fine / fine.max(), (size // 512,) * 2)
    out = np.ones((size, size, 3), F32) * (0.965 + 0.035 * tile)[..., None]

    def glaze(amount, code):
        nonlocal out
        amount = np.clip(amount, 0, 1)[..., None]
        out = out * (1 - amount) + out * vec(*code) * amount

    # Warm blood under the skin of cheeks, nose, chin and ears.
    glaze(0.42 * bell((a - 0.070) / 0.030) * bell((z - 0.970) / 0.025), (1.0, 0.72, 0.67))
    glaze(0.38 * bell(x / 0.017) * bell((z - 0.970) / 0.013), (1.0, 0.76, 0.70))
    glaze(0.24 * bell(x / 0.030) * bell((z - 0.872) / 0.018), (1.0, 0.82, 0.76))
    glaze(0.55 * step(0.136, 0.150, a) * bell((z - 1.010) / 0.05), (0.98, 0.70, 0.62))
    # Soft shadows beside the nose, under the lip and around the eyes.
    glaze(0.24 * bell((a - 0.0262) / 0.0055) * bell((z - 0.968) / 0.010), (0.88, 0.68, 0.60))
    glaze(0.55 * bell(x / 0.013) * bell((z - 0.9565) / 0.0042), (0.84, 0.62, 0.56))
    glaze(0.46 * bell((a - 0.0084) / 0.0042) * bell((z - 0.9590) / 0.0022), (0.62, 0.38, 0.32))
    glaze(0.26 * bell(x / 0.020) * bell((z - smile(x) + 0.0192) / 0.0050), (0.86, 0.68, 0.62))
    e_u, e_h = a - EYE[0], z - EYE[2]
    around = bell(e_u / 0.030) * bell((e_h - 0.004) / 0.021)
    glaze(0.34 * around, (0.93, 0.72, 0.66))
    fold = np.where(np.abs(e_u) < WIDE + 0.0032, bell((e_h - lid_fold(e_u) - 0.0006) / 0.0013), 0)
    glaze(0.62 * fold * step(WIDE + 0.0032, 0.022, np.abs(e_u)), (0.52, 0.31, 0.25))
    rim = np.where(np.abs(e_u) < WIDE + 0.001, bell((e_h - lid_low(e_u) + 0.0004) / 0.0011), 0)
    glaze(0.50 * rim, (0.68, 0.42, 0.36))
    glaze(0.20 * bell(e_u / 0.021) * bell((e_h + 0.0195) / 0.0042), (0.88, 0.70, 0.64))
    # Natural rose lips with a soft edge and fine creases.
    w = np.clip(1 - (a / (LIPS + 0.0007)) ** 2, 0, 1)
    vv = z - smile(x)
    top = 0.0090 * w**0.85 * bow(x)
    low = 0.0120 * w**0.95
    lip = np.where(vv >= 0, step(1.22, 0.62, vv / (top + 1e-5)), step(1.22, 0.62, -vv / (low + 1e-5)))
    lip = lip * step(0.0, 0.16, w)
    crease = 0.5 + 0.5 * np.sin(x * 2600 + 2.2 * np.sin(x * 420) + 60 * vv)
    glaze(lip * (0.85 - 0.04 * crease), (0.86, 0.54, 0.70))
    glaze(lip * 0.26 * np.where(vv >= 0, 1, 0), (0.88, 0.78, 0.80))
    glaze(0.80 * step(0.0, 0.10, w) * bell(vv / 0.00095), (0.56, 0.34, 0.36))
    glaze(0.26 * bell((a - LIPS - 0.0007) / 0.0030) * bell(vv / 0.0030), (0.72, 0.48, 0.44))
    # A brushed fade instead of a hard hairline.
    y_front = -np.sqrt(np.clip(1 - (a / 0.143) ** 2, 0, 1)) * 0.142
    above = z - hairline(y_front)
    streak = np.tile(fibres(1024, 5200, 60, 0.5, 0.8, 73, angle=np.pi / 2, spread_angle=0.35), (2, 2))
    streak = streak[:size, :size] / streak.max()
    fade = step(-0.014, 0.012, above + 0.022 * (streak - 0.42)) * step(0.985, 1.04, z)
    glaze(0.92 * fade, (0.27, 0.17, 0.14))
    glaze(0.30 * step(-0.030, 0.002, above) * step(1.0, 1.06, z), (0.80, 0.62, 0.54))
    # Strokes under the raised brow hairs keep the brows soft from afar.
    t = (a - BROW[0]) / BROW[1]
    thick = brow_width(t)
    glaze(0.90 * step(-0.04, 0.22, t) * step(1.02, 0.7, t) * bell((z - brow_line(t)) / (thick * 0.95 + 1e-4)), (0.34, 0.22, 0.18))
    return image("Gesicht", out)


BROW = (0.0235, 0.066)


def brow_line(t):
    t = np.clip(t, 0, 1)
    return 1.0525 + 0.0092 * np.sin(t * 2.05) - 0.0082 * t**2


def brow_width(t):
    return 0.0060 * np.clip(np.sin(np.clip(t * 0.90 + 0.16, 0, 1) * np.pi), 0, 1) ** 0.75


def eye_paint(size=512):
    v, u = np.mgrid[0:size, 0:size].astype(F32)
    x = (u + 0.5) / size * 2 - 1
    y = (v + 0.5) / size * 2 - 1
    r = np.hypot(x, y)
    angle = np.arctan2(y, x)
    white = np.ones((size, size, 3), F32) * vec(0.985, 0.955, 0.930)
    white *= (1 - 0.20 * step(0.55, 1.0, r))[..., None]
    white *= (1 - 0.34 * step(0.05, 0.52, y))[..., None]
    white = white * (1 - 0.10 * step(0.65, 0.95, np.abs(x))[..., None] * vec(0, 1, 1))
    iris = 0.600
    ray = np.zeros_like(r)
    rng = np.random.default_rng(8)
    for k in range(1, 15):
        ray += rng.normal() * np.cos(angle * rng.integers(9, 74) + rng.uniform(0, 6.3))
    ray = 0.5 + 0.13 * ray
    depth = np.clip(r / iris, 0, 1)
    ring = vec(*srgb("2a160f")) * (0.62 + 0.9 * np.clip(ray, 0, 1)[..., None])
    glow = step(0.15, -0.75, y / iris) * step(0.42, 0.72, depth) * step(1.0, 0.84, depth)
    ring = ring + glow[..., None] * vec(0.090, 0.037, 0.016)
    ring *= (1 - 0.80 * step(0.80, 1.0, depth))[..., None]
    ring *= (1 - 0.45 * step(-0.1, 0.9, y / iris))[..., None]
    pupil = step(0.300, 0.262, r)[..., None]
    ring = ring * (1 - pupil) + vec(0.006, 0.004, 0.005) * pupil
    m = step(iris + 0.018, iris - 0.018, r)[..., None]
    out = white * (1 - m) + ring * m
    for cx, cy, rad, level in [(-0.165, 0.185, 0.088, 1.0), (0.170, -0.205, 0.040, 0.38)]:
        spot = step(rad * 1.14, rad * 0.86, np.hypot(x - cx, (y - cy) * 0.94))[..., None] * level
        out = out * (1 - spot) + spot
    linear = np.clip(out, 0, 1)
    return image("Auge", np.where(linear <= 0.0031308, linear * 12.92, 1.055 * linear ** (1 / 2.4) - 0.055))


# --- assembled pieces -----------------------------------------------------------


def add_head(fig, mats, count=30000):
    def keep(p):
        face = step(-0.095, -0.125, p[:, 1]) * step(0.89, 0.905, p[:, 2]) * step(1.055, 1.04, p[:, 2])
        return face * step(0.094, 0.078, np.abs(p[:, 0]))

    v, t, n = solid(head, (-0.17, -0.19, 0.752), (0.17, 0.20, 1.252), 0.00105, count, keep)
    color = np.repeat(SKIN[None], len(v), 0)
    ao = shade(head, v, n, 0.030, 0.72)
    color = color * (1 - (1 - ao[:, None]) * vec(0.62, 0.86, 0.95))
    x, y, z = v.T
    inside = egg(v, (0, -0.106, 0.9225), (0.0315, 0.034, 0.0135)) < 0.0012
    color[inside] = srgb("4a171a")
    cavity = np.linalg.norm(np.stack([np.abs(x), y, z], 1) - EYE, axis=1) < R + 0.0031
    cavity &= (np.abs(np.abs(x) - EYE[0]) < WIDE + 0.0056) & (np.abs(z - EYE[2]) < 0.0246)
    color[cavity] = srgb("cf8a6e")
    move = jaw(v)
    neck = step(0.868, 0.805, z) * step(-0.112, -0.060, y)
    up = lift(v)
    weights = {"Jaw": move * (1 - neck), "Spine": neck, "Head": (1 - move) * (1 - neck) * (1 - up)}
    for s, side in SIDES:
        weights["Brow" + side] = up * (s * x > 0)
    v = closed(v)
    fig.add((v, t, n), mats["haut"], color, weights, face_uv(v, t))


def add_mouth(fig, mats):
    # A gently curved row of milk teeth and a tongue that follows the jaw.
    rows = []
    for h, back in [(0.0, 0.0035), (0.0006, 0.0), (0.0052, 0.0), (0.0092, 0.0016)]:
        q = np.linspace(-1, 1, 49)
        x = 0.0225 * q
        notch = 0.0007 * np.abs(np.sin(q * np.pi * 3.5)) ** 0.4
        y = -0.1368 + 0.0110 * q**2 + back + 0.0007 * (1 - np.abs(np.sin(q * np.pi * 3.5)) ** 0.35)
        rows.append(np.stack([x, y, smile(x) - 0.0046 + h - notch * (h < 0.002)], 1))
    shape = sheet(np.array(rows, F32)[::-1])
    fig.add(shape, mats["glatt"], srgb("fff6ea"), "Head")
    v, t, n = solid(
        lambda p: egg(p, (0, -0.112, 0.9135), (0.0185, 0.021, 0.0052)),
        (-0.022, -0.137, 0.904),
        (0.022, -0.088, 0.923),
        0.0012,
        900,
    )
    fig.add((v, t, n), mats["glatt"], srgb("d8737a"), "Jaw")


def add_eyes(fig, mats):
    for s, side in SIDES:
        c = EYE * vec(s, 1, 1)
        rows = []
        for i in range(13):
            polar = 0.001 + 0.84 * i / 12
            turn = np.arange(32) * np.pi / 16
            rows.append(
                np.stack(
                    [np.sin(polar) * np.cos(turn), -np.cos(polar) * np.ones(32), np.sin(polar) * np.sin(turn)], 1
                )
            )
        d = np.array(rows, F32)
        v, t, _ = sheet(c + d * R, wrap=True)
        n = unit(v - c)
        t = outward(v, t, n)
        uv = 0.5 + 0.5 * (v - c)[:, [0, 2]] / PAINTED
        fig.add((v, t, n), mats["auge"], vec(1, 1, 1), "Ball" + side, uv)
        add_lid(fig, mats, s, side, c)


def outward(v, t, n):
    face = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])
    return t[:, ::-1] if (face * n[t[:, 0]]).sum() < 0 else t


def lid_point(u, h, radius):
    ring = np.sqrt(np.maximum(radius**2 - u * u, 1e-8))
    angle = np.arcsin(np.clip(h / ring, -1, 1))
    return ring, angle


def close_weight(u):
    """Share of the lid joint per column. The edge of the closed lid then follows
    the lower rim exactly, although the open edge has a different curve."""
    _, top = lid_point(u, lid_open(u), R + 0.0025)
    _, low = lid_point(u, lid_low(u) + 0.0012, R + 0.0025)
    turn = np.tan(np.clip(top - low, 0, SHUT))
    return np.clip(turn / (np.sin(SHUT) + turn * (1 - np.cos(SHUT))), 0, 1).astype(F32)


def bulge(w):
    """Blending two joints pulls points towards the eyeball, so start further out."""
    return 0.0020 * 4 * w * (1 - w)


def add_lid(fig, mats, s, side, c):
    """A real eyelid. Its joint turns it about the centre of the eyeball."""

    def cover(w):
        return {"Cover" + side: w, "Head": 1 - w}

    u = np.linspace(-WIDE - 0.0042, WIDE + 0.0042, 41)
    rows = []
    for radius, lift in [(R + 0.0003, 0.0), (R + 0.0011, -0.012), (R + 0.0019, 0.0)] + [
        (R + 0.0021, 0.052 * k) for k in range(1, 20)
    ]:
        ring, angle = lid_point(u, lid_open(u), radius)
        ring = ring + bulge(close_weight(u))
        angle = angle + lift
        rows.append(np.stack([c[0] + s * u, c[1] - ring * np.cos(angle), c[2] + ring * np.sin(angle)], 1))
    grid = np.array(rows, F32)
    v, t, _ = sheet(grid)
    n = unit(v - c)
    n[:41] = unit(n[:41] * 0.4 + vec(0, -0.2, -0.9))
    t = outward(v, t, unit(v - c))
    shade_ = np.ones(len(v), F32)
    shade_[:82] = 0.74
    color = SKIN * vec(0.985, 0.90, 0.88) * shade_[:, None]
    uv = np.full((len(v), 2), 0.5, F32)
    uv[:, 1] = 0.30
    fig.add((v, t, n), mats["haut"], color, cover(np.tile(close_weight(u), len(rows))), uv)
    # Lash line and a few soft lashes towards the outer corner.
    k = np.linspace(-WIDE - 0.0005, WIDE + 0.0009, 34)
    ring, angle = lid_point(k, lid_open(k), R + 0.0030)
    ring = ring + bulge(close_weight(k))
    path = np.stack([c[0] + s * k, c[1] - ring * np.cos(angle), c[2] + ring * np.sin(angle)], 1)
    grow = np.sin(np.linspace(0.02, np.pi - 0.10, 34)) ** 0.55
    outer = step(-0.02, 0.02, k)
    line = tube(path, 0.0003 + grow * (0.00095 + 0.0009 * outer), 6)
    fig.add(line, mats["glatt"], srgb("2b1812"), cover(close_weight(s * (line[0][:, 0] - c[0]))))
    for i in range(11):
        at = -0.013 + 0.0430 * i / 10
        ring, angle = lid_point(np.array([at]), lid_open(np.array([at])), R + 0.0031)
        p = np.array([c[0] + s * at, c[1] - ring[0] * np.cos(angle[0]), c[2] + ring[0] * np.sin(angle[0])])
        long = 0.0034 + 0.0040 * step(-0.012, 0.024, at)
        aside = s * (0.12 + 0.75 * step(-0.012, 0.026, at))
        go = unit(vec(aside, -0.62, 0.10))
        path = np.array([p, p + go * long * 0.5, p + go * long + vec(0, 0, long * 0.42)], F32)
        hair = tube(path, [0.00052, 0.00036, 0.00006], 5)
        w = np.full(len(hair[0]), close_weight(np.array([at]))[0], F32)
        fig.add(hair, mats["glatt"], srgb("22130f"), cover(w))


def add_brows(fig, mats, seed=17):
    """Short locks lying on the skin, so the brow can still lift."""
    rng = np.random.default_rng(seed)
    count, steps = 58, 5
    for s, side in SIDES:
        t = np.sort(rng.uniform(0, 1, count)) ** 0.95
        x = BROW[0] + BROW[1] * t * 0.95
        z = brow_line(t) + rng.uniform(-0.75, 0.75, count) * brow_width(t) - 0.0010
        rise = 0.95 * (1 - t) ** 1.7 - 0.20 * t + rng.normal(0, 0.10, count)
        long = rng.uniform(0.0085, 0.0125, count) * (1 - 0.30 * t)
        f = np.linspace(0, 1, steps)[None]
        paths = np.stack(
            [
                s * (x[:, None] + np.cos(rise)[:, None] * long[:, None] * f),
                np.full((count, steps), -0.15),
                z[:, None] + np.sin(rise)[:, None] * long[:, None] * f - 0.0012 * f * f,
            ],
            -1,
        ).astype(F32)
        flat = paths.reshape(-1, 3)
        flat = settle(skull_face, flat, 0.0007, 4)
        normals = unit(slope(skull_face, flat)).reshape(count, steps, 3)
        paths = flat.reshape(count, steps, 3)
        across = unit(np.cross(unit(np.gradient(paths, axis=1)), normals))
        width = np.array([0.0010, 0.0017, 0.0018, 0.0014, 0.0007], F32)[None] * np.ones((count, 1), F32)
        column = rng.integers(0, 8, count)
        shape, uv = cards(paths, across.astype(F32), normals.astype(F32), width, column, 8, 0.02, 0.97)
        tone = srgb("6b4838") * rng.uniform(0.75, 1.25, (count, 1))
        fig.add(shape, mats["haar"], np.repeat(tone, steps * 2, 0).astype(F32), "Brow" + side, uv)


def skull_face(p):
    return head(p)


def add_hands(fig, mats):
    """Hands and wrists belong to every outfit."""
    add_arms(fig, mats, lambda z: z < CUFF)


def add_bare_arms(fig, mats):
    """Only for short sleeves. Under the hoodie they would poke through the elbow."""
    add_arms(fig, mats, lambda z: z >= CUFF)


CUFF = 0.514


def add_arms(fig, mats, part):
    for s, side in SIDES:
        lo = (min(s * 0.09, s * 0.235), -0.062, 0.395)
        hi = (max(s * 0.09, s * 0.235), 0.04, 0.80)

        def f(p, s=s):
            return arm(p, s)

        def keep(p):
            return step(0.50, 0.47, p[:, 2])

        v, t, n = solid(f, lo, hi, 0.0013, 7000, keep)
        t = t[part(v[t][..., 2].mean(1))]
        used, t = np.unique(t, return_inverse=True)
        v, t, n = v[used], t.reshape(-1, 3), n[used]
        ao = shade(f, v, n, 0.018, 0.75)
        warm = step(0.475, 0.40, v[:, 2]) * 0.22
        color = SKIN * (1 - (1 - ao[:, None]) * vec(0.60, 0.86, 0.95))
        color = color * (1 - warm[:, None] * vec(0.02, 0.42, 0.46))
        uv = np.full((len(v), 2), 0.5, F32)
        uv[:, 1] = 0.30
        uv += np.stack([v[:, 1] * 0.4, (v[:, 2] - 0.6) * 0.10], 1)
        fig.add((v, t, n), mats["haut"], color, limb(v, side, 0.628, "Arm", "Fore", 0.488, "Hand"), uv)


def limb(v, side, bend, upper, lower, wrist=None, end=None, soft=0.032):
    """Smooth hinge weights along a hanging limb."""
    z = v[:, 2]
    low = step(bend + soft, bend - soft, z)
    out = {upper + side: 1 - low, lower + side: low}
    if end:
        hand = step(wrist + 0.014, wrist - 0.014, z)
        out[lower + side] = low * (1 - hand)
        out[end + side] = low * hand
    return out
