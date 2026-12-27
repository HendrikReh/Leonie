"""Leonie's soft clothes. Every garment is sculpted with folds, seams and hems."""

import numpy as np
from gesicht import SIDES, arm, head, limb
from stoff import (
    F32,
    Profile,
    around,
    ball,
    bell,
    bezier,
    both,
    box,
    chain,
    column,
    crease,
    cut,
    drift,
    egg,
    egg_mesh,
    join,
    merge,
    pad,
    rod,
    sample,
    settle,
    shade,
    sheet,
    slope,
    solid,
    spline,
    spread,
    srgb,
    step,
    stitches,
    tinted,
    tube,
    unit,
    uv_round,
    vec,
)

ROSE = srgb("f3a0a6")
LINING = srgb("fbcfca")
NAVY = srgb("413e5e")
DRESS = srgb("48456c")
CAPE = srgb("e87f86")
PALE = srgb("ffe2dd")
SOLE = srgb("d3ab80")


# --- everyday outfit --------------------------------------------------------------


HOODIE = Profile(
    [
        (0.440, 0.126, 0.092, 0.002),
        (0.462, 0.130, 0.096, 0.002),
        (0.478, 0.141, 0.106, 0.001),
        (0.510, 0.142, 0.107, 0.001),
        (0.570, 0.130, 0.099, 0.002),
        (0.640, 0.121, 0.093, 0.003),
        (0.710, 0.121, 0.091, 0.004),
        (0.755, 0.112, 0.084, 0.005),
        (0.790, 0.080, 0.067, 0.008),
        (0.820, 0.058, 0.056, 0.010),
    ]
)


def sleeve(p, s):
    d = chain(
        p,
        [(s * 0.118, 0.002, 0.762), (s * 0.150, 0.002, 0.700), (s * 0.1785, 0.002, 0.628), (s * 0.1940, -0.005, 0.553), (s * 0.1975, -0.007, 0.524)],
        [0.0440, 0.0465, 0.0440, 0.0455, 0.0400],
        0.02,
    )
    x, y, z = p.T
    # Fabric gathers above the cuff, creases inside the elbow and pulls at the shoulder.
    d = d + 0.0024 * crease(p, z * 118 + 13 * y, 2.0 + s) * bell((z - 0.552) / 0.030)
    inner = 0.35 + 0.65 * step(0.012, -0.030, y)
    d = d + 0.0030 * crease(p, (z - 0.35 * y) * 88, 5.1 + s) * bell((z - 0.634) / 0.036) * inner
    return d + 0.0020 * crease(p, (z + 0.6 * s * x) * 62, 1.1 + s) * bell((z - 0.715) / 0.032)


HOOD = [
    (0.0, -0.0805, 0.7705), (0.030, -0.0830, 0.7835), (0.0620, -0.0640, 0.8010), (0.0860, -0.0220, 0.8150),
    (0.0900, 0.030, 0.8240), (0.0700, 0.080, 0.8290), (0.0, 0.1030, 0.8310),
]
HOOD_R = [0.0135, 0.0165, 0.0190, 0.0215, 0.0260, 0.0300, 0.0320]


def hood(p):
    q = np.stack([np.abs(p[:, 0]), p[:, 1], p[:, 2]], 1)
    rim = chain(q, HOOD, HOOD_R, 0.012)
    bag = egg(q, (0, 0.1000, 0.7760), (0.0980, 0.0420, 0.0760))
    bag = bag - 0.0040 * np.sin(q[:, 2] * 150 + 9 * q[:, 0] / 0.1) * step(0.05, 0.12, q[:, 1])
    d = join(rim, bag, 0.030)
    return d - 0.0024 * drift(p, 42, 0.4)


def pocket(p):
    """Kangaroo pocket as a soft raised layer with slanted openings."""
    x, y, z = p.T
    half = 0.082 - 0.034 * step(0.520, 0.585, z)
    d = np.maximum(np.abs(x) - half, np.maximum(z - 0.590, 0.492 - z))
    return d, step(-0.03, -0.06, y)


def hoodie(p):
    x, y, z = p.T
    d = column(p, HOODIE)
    q = drift(p, 26, 1.0)
    d = d - 0.0042 * np.sin(x * 92 + 2.6 * q + 26 * z) * bell((z - 0.494) / 0.026)
    d = d - 0.0024 * np.sin((np.abs(x) * 0.7 + z) * 135 + 2.2 * q) * bell((z - 0.690) / 0.045) * step(0.03, 0.10, np.abs(x))
    d = d - 0.0022 * q
    # The neckline is open, so the neck stands freely inside the hood.
    d = cut(d, rod(p, (0, -0.012, 0.790), (0, 0.004, 0.900), 0.0560, 0.0700), 0.010)
    edge, front = pocket(p)
    d = d - front * (0.0034 * step(0.0022, -0.0022, edge) - 0.0015 * bell((edge + 0.0065) / 0.0016))
    d = both(d, 0.452 - z, 0.012)
    for s in (-1, 1):
        # Below the armpit sleeve and body are separate, so a raised arm does not
        # pull the side of the hoodie along.
        arm = sleeve(p, s)
        d = both(d, 0.0036 - arm - 0.06 * step(0.700, 0.728, z), 0.003)
        d = join(d, arm, 0.0008 + 0.042 * step(0.700, 0.765, z))
        d = both(d, np.where(s * x > 0.155, 0.514 - z, -1), 0.006)
    d = join(d, hood(p), 0.009)
    return d


def ribbed(z0, z1, center, axes, ribs, depth, roll=0.0035, rows=9, tilt=None):
    """Knitted cuff. `center(z)` and `axes(z)` describe the oval it sits on."""
    n = ribs * 4
    t = np.arange(n) * 2 * np.pi / n
    wave = depth * (np.abs(np.cos(t * ribs / 2)) ** 0.7 - 0.5)
    out = []
    # Outside surface from top to bottom, then rolled under to the inside.
    steps = [(f, 0.0) for f in np.linspace(0, 1, rows)] + [(1.02, -0.45), (0.97, -1.0), (0.6, -1.3)]
    for f, inside in steps:
        z = z1 + (z0 - z1) * f
        c = center(z)
        a, b = axes(z)
        swell = roll * np.sin(np.clip(f, 0, 1) * np.pi) ** 0.8
        off = wave + swell + inside * 0.0042
        ring = np.stack([c[0] + (a + off) * np.cos(t), c[1] + (b + off) * np.sin(t), np.full(n, z)], 1)
        out.append(ring)
    v, tri, normal = sheet(np.array(out, F32), wrap=True)
    mid = np.array([*center((z0 + z1) / 2), (z0 + z1) / 2], F32)
    lead = (normal[: n * 4] * (v[: n * 4] - mid)).sum(1).mean()
    if lead < 0:
        tri, normal = tri[:, ::-1], -normal
    tint = np.tile(0.80 + 0.20 * np.abs(np.cos(t * ribs / 2)) ** 0.7, len(steps))
    return (v, tri, normal), tint.astype(F32)


def torso_weights(v, t, rounds=26, lowest=0.0, cut_out=None):
    """Arms, spine and elbows, relaxed along the cloth."""
    x, y, z = v.T
    out = {}
    rest = np.ones(len(v), F32)
    for s, side in SIDES:
        on = np.where((s * x > 0.1165 + 0.030 * step(0.70, 0.60, z)) & (z < 0.800) & (z > lowest), 1.0, 0.0)
        if cut_out:
            on = np.where(z < 0.722, (cut_out(v, s) < 0.0016) * 1.0, on)
        w = spread(v, t, on, rounds)
        low = step(0.660, 0.596, z)
        out["Arm" + side] = w * (1 - low)
        out["Fore" + side] = w * low
        rest -= w
    out["Spine"] = np.clip(rest, 0, 1)
    return out


def add_day(fig, mats):
    whole = around(hoodie, leggings, head)
    v, t, n = solid(hoodie, (-0.25, -0.125, 0.446), (0.25, 0.165, 0.868), 0.0019, 20000)
    x, y, z = v.T
    ao = shade(whole, v, n, 0.055, 0.95)
    color = np.repeat(ROSE[None], len(v), 0)
    # The brushed lining shows on the inner side of the hood.
    q = np.stack([np.abs(x), y, z], 1)
    curve = spline(HOOD, 60)
    gap = np.linalg.norm(q[:, None] - curve[None], axis=2)
    near = curve[gap.argmin(1)]
    axis = vec(0, 0.014, 0.0)
    inward = ((q - near)[:, :2] * unit((axis - near)[:, :2])).sum(1)
    lining = step(0.0035, 0.0065, inward + 0.35 * (z - near[:, 2])) * step(0.045, 0.034, gap.min(1)) * step(0.755, 0.768, z)
    color = color * (1 - lining[:, None]) + LINING * lining[:, None]
    seam = bell((inward + 0.35 * (z - near[:, 2]) - 0.0045) / 0.0014) * step(0.045, 0.034, gap.min(1)) * step(0.755, 0.768, z)
    color *= (1 - 0.30 * seam)[:, None]
    edge, front = pocket(v)
    color *= (1 - 0.22 * front * bell(edge / 0.0018))[:, None]
    weights = torso_weights(v, t, 22, cut_out=sleeve)
    fig.add((v, t, n), mats["fleece"], tinted(color, ao), weights, size=0.115)
    # Cuffs and hem
    for s, side in SIDES:
        shape, rib = ribbed(
            0.4860,
            0.5235,
            lambda z, s=s: (s * (0.1990 - (z - 0.486) * 0.05), -0.0085 + (z - 0.486) * 0.03),
            lambda z: (0.0300 + 0.05 * (z - 0.486), 0.0292 + 0.05 * (z - 0.486)),
            30,
            0.0026,
        )
        ao = shade(whole, shape[0], shape[2], 0.03, 0.6)
        color = tinted(ROSE * vec(0.96, 0.90, 0.92), ao * rib)
        uv = uv_round(shape[0], shape[1], 0.115, (s * 0.199, -0.008, 0.48), (s * 0.198, -0.007, 0.53), 0.03)
        fig.add(shape, mats["fleece"], color, limb(shape[0], side, 0.628, "Arm", "Fore"), uv)
    shape, rib = ribbed(
        0.4230, 0.4690, lambda z: (0, 0.002), lambda z: (0.1235 + 0.10 * (z - 0.423), 0.0900 + 0.10 * (z - 0.423)), 74, 0.0028, 0.0040
    )
    ao = shade(whole, shape[0], shape[2], 0.03, 0.6)
    uv = uv_round(shape[0], shape[1], 0.115, (0, 0, 0.42), (0, 0, 0.47), 0.11)
    fig.add(shape, mats["fleece"], tinted(ROSE * vec(0.96, 0.90, 0.92), ao * rib), "Spine", uv)
    # Pocket seams and soft cords
    line = [(-0.044, 0.5845), (0.044, 0.5845)]
    front_path = [np.array([[x0, -0.12, z0] for x0, z0 in line], F32)]
    for s in (-1, 1):
        front_path.append(np.array([[s * 0.0465, -0.12, 0.5830], [s * 0.0625, -0.12, 0.5520], [s * 0.0750, -0.12, 0.5250]], F32))
    for path in front_path:
        dense = spline(path, 40)
        dense = settle(hoodie, dense, 0.0003, 5)
        fig.add(stitches(dense, 0.0048, 0.0030, 0.00065), mats["glatt"], LINING, "Spine")
    for s in (-1, 1):
        cord = spline([(s * 0.026, -0.103, 0.7765), (s * 0.029, -0.106, 0.752), (s * 0.031, -0.108, 0.722), (s * 0.028, -0.108, 0.690)], 26)
        cord = settle(lambda p: np.minimum(hoodie(p), 9), cord, 0.0030, 3)
        fig.add(tube(cord, 0.0025, 8), mats["filz"], LINING * 1.02, "Spine", size=0.09)
        knot = cord[-1]
        fig.add(egg_mesh(knot, (0.0042, 0.0042, 0.0062)), mats["filz"], LINING * 0.94, "Spine", size=0.09)
    add_leggings(fig, mats, whole)
    add_socks(fig, mats)


def leg(p, s, extra=0.0, foot=True):
    d = chain(
        p,
        [(s * 0.0640, 0.004, 0.440), (s * 0.0740, -0.002, 0.355), (s * 0.0770, -0.004, 0.263), (s * 0.0770, 0.005, 0.195), (s * 0.0770, 0.004, 0.095), (s * 0.0770, 0.003, 0.055)],
        [0.0640 + extra, 0.0560 + extra, 0.0430 + extra, 0.0400 + extra, 0.0295 + extra, 0.0290 + extra],
        0.025,
    )
    x, y, z = p.T
    q = drift(p, 30, 3 + s)
    d = d + 0.0015 * crease(p, (z + 0.2 * y) * 92, 3 + s, 28) * bell((z - 0.263) / 0.032) * (0.4 + 0.6 * step(-0.02, 0.03, y))
    d = d + 0.0014 * crease(p, z * 130 + 14 * x, 6 + s, 30) * bell((z - 0.115) / 0.022)
    return d - 0.0012 * q


def leggings(p):
    x, y, z = p.T
    hip = egg(p, (0, 0.004, 0.462), (0.1160, 0.0880, 0.0720))
    d = np.minimum(leg(p, 1), leg(p, -1))
    d = join(d, hip, 0.040)
    crotch = 0.006 * bell(x / 0.006) * step(0.43, 0.40, z)
    return d + crotch


def leg_weights(v, t):
    x, y, z = v.T
    out = {}
    root = np.where(z > 0.436 - 0.10 * np.clip(0.07 - np.abs(x), 0, 1), 1.0, 0.0)
    root = spread(v, t, root, 22)
    for s, side in SIDES:
        half = step(-0.007, 0.007, s * x)
        low = step(0.292, 0.234, z)
        out["Thigh" + side] = (1 - root) * half * (1 - low)
        out["Shin" + side] = (1 - root) * half * low
    out["Root"] = root
    return out


def add_leggings(fig, mats, whole, cut_at=0.092):
    def f(p):
        return both(leggings(p), cut_at - p[:, 2], 0.004)

    v, t, n = solid(f, (-0.155, -0.10, 0.082), (0.155, 0.105, 0.545), 0.0021, 9000)
    ao = shade(whole, v, n, 0.050, 0.90)
    fig.add((v, t, n), mats["trikot"], tinted(NAVY, ao, (0.92, 0.88, 0.80)), leg_weights(v, t), size=0.10)
    if cut_at > 0.08:
        for s, side in SIDES:
            for z0 in (0.0985, 0.1015):
                turn = np.linspace(0, 2 * np.pi, 60)
                ring = np.stack([s * 0.077 + 0.032 * np.cos(turn), 0.004 + 0.032 * np.sin(turn), np.full(60, z0)], 1)
                ring = settle(leggings, ring.astype(F32), 0.0001, 4)
                fig.add(stitches(ring, 0.0034, 0.0022, 0.00045), mats["glatt"], NAVY * 1.5, "Shin" + side)


def foot(p, s):
    x, y, z = p.T
    d = rod(p, (s * 0.077, 0.004, 0.128), (s * 0.077, 0.008, 0.055), 0.0290, 0.0315)
    d = join(d, ball(p, (s * 0.077, 0.0230, 0.0340), 0.0315), 0.020)
    tread = chain(
        p,
        [(s * 0.077, 0.010, 0.0400), (s * 0.0785, -0.036, 0.0360), (s * 0.0810, -0.080, 0.0285)],
        [0.0330, 0.0320, 0.0270],
        0.02,
    )
    d = join(d, tread, 0.022)
    d = both(d, 0.0022 - z, 0.012)
    q = drift(p, 60, s)
    d = d - 0.0016 * np.sin((z - 0.8 * y) * 320 + 2 * q) * bell((z - 0.072) / 0.018) * step(0.01, -0.02, y)
    return d - 0.0008 * q


def add_socks(fig, mats):
    base, light = srgb("e27788"), srgb("f6b3b8")
    for s, side in SIDES:

        def f(p, s=s):
            return both(foot(p, s), p[:, 2] - 0.1240, 0.005)

        lo = (s * 0.077 - 0.042, -0.116, -0.002)
        hi = (s * 0.077 + 0.042, 0.064, 0.130)
        v, t, n = solid(f, lo, hi, 0.0016, 7000)
        x, y, z = v.T
        # Rings around the ankle fan out over the instep into rings around the foot.
        cy, cz, r = -0.050, 0.098, 0.062
        fan = np.clip(np.arctan2(cz - z, np.maximum(y - cy, 1e-4)), 0, np.pi / 2)
        fan = np.where((z < cz) & (y < cy), np.pi / 2, fan)
        along = np.maximum(z - cz, 0) - fan * r - np.maximum(cy - y, 0) * (z < cz)
        stripe = step(-0.22, 0.22, np.sin(along * 2 * np.pi / 0.0205))
        toe = step(-0.078, -0.085, y)
        heel = step(0.030, 0.036, y - 0.45 * (z - 0.03))
        top = step(0.108, 0.111, z)
        plain = np.clip(toe + heel + top, 0, 1)
        stripe = stripe * (1 - plain)
        color = base * (1 - stripe[:, None]) + light * stripe[:, None]
        rib = 0.90 + 0.10 * np.cos(np.arctan2(y - 0.004, x - s * 0.077) * 34) * top
        ao = shade(f, v, n, 0.03, 0.6) * (0.62 + 0.38 * step(0.0, 0.022, z)) * rib
        fig.add((v, t, n), mats["fleece"], tinted(color, ao), "Shin" + side, size=0.10)


# --- witch outfit ------------------------------------------------------------------


BODICE = Profile(
    [
        (0.560, 0.112, 0.087, 0.003),
        (0.610, 0.107, 0.084, 0.003),
        (0.660, 0.108, 0.085, 0.004),
        (0.715, 0.112, 0.085, 0.004),
        (0.758, 0.106, 0.078, 0.005),
        (0.792, 0.072, 0.061, 0.008),
        (0.812, 0.055, 0.052, 0.010),
    ]
)
SKIRT = Profile(
    [
        (0.355, 0.2120, 0.1840, 0.008),
        (0.380, 0.2040, 0.1760, 0.007),
        (0.430, 0.1860, 0.1580, 0.006),
        (0.500, 0.1560, 0.1290, 0.005),
        (0.560, 0.1260, 0.1000, 0.003),
        (0.600, 0.1100, 0.0860, 0.003),
        (0.650, 0.1060, 0.0830, 0.004),
    ],
    0.010,
)


def folds(p):
    """Uneven tucks that grow towards the hem."""
    angle = np.arctan2(p[:, 1], p[:, 0])
    f = np.cos(7 * angle + 0.6) + 0.55 * np.cos(11 * angle - 1.1 + 0.8 * np.cos(angle)) + 0.45 * np.cos(4 * angle + 2.0)
    return f / 2.0


def hem(p):
    return 0.3760 + 0.0060 * np.cos(4 * np.arctan2(p[:, 1], p[:, 0]) + 1.2) + 0.005 * folds(p)


def skirt(p):
    z = p[:, 2]
    grow = step(0.590, 0.385, z)
    d = column(p, SKIRT) - 0.0150 * folds(p) * grow
    d = np.maximum(np.abs(d) - 0.0030, -9)
    d = np.where(z > 0.585, np.maximum(column(p, SKIRT), z - 0.635), d)
    return both(d, hem(p) - z, 0.004)


def short_sleeve(p, s):
    d = chain(p, [(s * 0.112, 0.002, 0.758), (s * 0.140, 0.002, 0.712), (s * 0.160, 0.002, 0.668)], [0.0420, 0.0445, 0.0460], 0.02)
    x, y, z = p.T
    d = d - 0.0024 * np.sin((z + 0.5 * s * x) * 150 + 2.6 * drift(p, 30, s)) * bell((z - 0.715) / 0.035)
    plane = (p - vec(s * 0.1520, 0, 0.690)) @ unit(vec(-s * 0.36, 0, 1))
    d = both(d, -plane, 0.004)
    band = np.maximum(np.abs(plane - 0.0065) - 0.0060, 0)
    d = d - 0.0016 * np.where(band == 0, 1, 0) * 1.0
    return np.maximum(d, -np.maximum(arm(p, s) - 0.0075, plane - 0.020))


def dress(p):
    x, y, z = p.T
    d = column(p, BODICE)
    d = np.maximum(d, 0.565 - z)
    d = both(d, z - 0.796, 0.008)
    d = d - 0.0018 * drift(p, 30, 4.0)
    d = d - 0.0020 * np.sin((np.abs(x) * 0.8 - z) * 150 + 2 * drift(p, 26, 1.7)) * bell((z - 0.635) / 0.04)
    d = join(d, skirt(p), 0.012)
    for s in (-1, 1):
        d = join(d, short_sleeve(p, s), 0.004 + 0.034 * step(0.700, 0.770, z))
    return d


def skirt_weights(v, base=None):
    """The hem gives way to the legs, so knees never push through it."""
    x, y, z = v.T
    out = dict(base) if base else {"Spine": np.ones(len(v), F32)}
    follow = 0.62 * step(0.520, 0.400, z)
    right = step(-0.090, 0.090, x)
    rest = out["Spine"]
    out["Spine"] = rest * (1 - follow)
    out["Thigh.L"] = rest * follow * (1 - right)
    out["Thigh.R"] = rest * follow * right
    return out


def asterisk(fig, mats, field_, center, r, turn, color, weight):
    shapes = []
    g = unit(slope(field_, center[None]))[0]
    a = unit(np.cross(vec(0, 0, 1), g))
    b = np.cross(g, a)
    for k in range(3):
        angle = turn + k * np.pi / 3
        d = np.cos(angle) * a + np.sin(angle) * b
        path = np.stack([center + d * r * q for q in np.linspace(-1, 1, 7)])
        path = settle(field_, path, 0.0006 + 0.0003 * k, 3)
        shapes.append(tube(path, 0.00155 * np.array([0.55, 0.95, 1, 1, 1, 0.95, 0.55], F32), 6, 0.7, g))
    shape = merge(shapes)
    fig.add(shape, mats["glatt"], color, weight(shape[0]))


def add_witch(fig, mats):
    whole = around(dress, leggings, head)
    v, t, n = solid(dress, (-0.250, -0.225, 0.350), (0.250, 0.235, 0.830), 0.0021, 23000)
    x, y, z = v.T
    inside = (z < 0.57) & ((n[:, 0] * x + n[:, 1] * y) < 0)
    ao = shade(whole, v, n, 0.060, 0.90)
    grow = step(0.585, 0.40, z)
    ao = ao * (1 - 0.20 * grow * step(0.2, -0.9, folds(v)))
    ao = np.where(inside, ao * 0.42, ao)
    fig.add((v, t, n), mats["filz"], tinted(DRESS, ao, (0.92, 0.90, 0.78)), skirt_weights(v, torso_weights(v, t, 20, 0.640)), size=0.105)
    # Hand-sewn stars and a running stitch along the hem.
    count = 24
    for i in range(count):
        angle = 2 * np.pi * i / count + 0.1
        lift = 0.030 if i % 2 else 0.041
        c = np.array([[0.19 * np.cos(angle), 0.16 * np.sin(angle), hem(np.array([[np.cos(angle), np.sin(angle), 0]]))[0] + lift]], F32)
        outer = lambda p: column(p, SKIRT) - 0.0150 * folds(p) * step(0.590, 0.385, p[:, 2]) - 0.0030
        for _ in range(3):
            c = settle(outer, c, 0.0, 3)
        asterisk(fig, mats, outer, c[0], 0.0125 if i % 2 == 0 else 0.0095, 0.25 * np.sin(i * 2.3), srgb("f0828e"), skirt_weights)
    ring = np.linspace(0, 2 * np.pi, 400)
    path = np.stack([0.205 * np.cos(ring), 0.178 * np.sin(ring), np.zeros(400)], 1).astype(F32)
    path[:, 2] = hem(path) + 0.0095
    path = settle(outer, path, 0.0003, 4)
    shape = stitches(path, 0.0085, 0.0060, 0.00075)
    fig.add(shape, mats["glatt"], srgb("a9a7d6"), skirt_weights(shape[0]))
    add_leggings(fig, mats, whole, 0.070)
    add_cape(fig, mats, whole)
    add_boots(fig, mats)
    add_hat(fig, mats)


def cape_point(u, t):
    """u runs from one front edge to the other, t from the collar to the hem."""
    knots = [0.0, 0.08, 0.18, 0.30, 0.45, 0.70, 1.0]
    reach = np.interp(t, knots, [0.066, 0.100, 0.140, 0.166, 0.182, 0.205, 0.232])
    deep = np.interp(t, knots, [0.060, 0.080, 0.104, 0.128, 0.142, 0.172, 0.208])
    z = np.interp(t, knots, [0.812, 0.803, 0.783, 0.745, 0.680, 0.560, 0.415])
    limit = np.interp(t, knots, [2.72, 2.62, 2.42, 2.02, 1.58, 1.30, 1.24])
    y0 = np.interp(t, knots, [0.010, 0.010, 0.008, 0.010, 0.020, 0.030, 0.042])
    a = u * limit
    wave = np.cos(4.0 * np.pi * u) + 0.5 * np.cos(7.3 * np.pi * u + 1.0)
    swell = 0.0165 * step(0.18, 1.0, t) * wave
    x = (reach + swell) * np.sin(a)
    y = y0 + (deep + swell) * np.cos(a)
    z = z + 0.010 * t * np.cos(5 * np.pi * u + 0.5) - 0.012 * t * np.abs(u) ** 3
    return np.stack([x, y, z], -1)


def cape_weights(v):
    """The cloth swings from the back and gives way a little over the upper arms.
    Three joints below each other let a wave run down to the hem."""
    x, y, z = v.T
    swing = step(0.795, 0.670, z)
    middle = swing * step(0.700, 0.610, z)
    hem = middle * step(0.580, 0.490, z)
    out = {"Cape": swing - middle, "CapeMid": middle - hem, "CapeHem": hem}
    rest = 1 - swing
    for s, side in SIDES:
        lift = 0.45 * step(0.095, 0.150, s * x) * step(0.10, 0.03, y) * step(0.62, 0.70, z)
        out["Arm" + side] = lift * rest
    out["Spine"] = rest - out["Arm.L"] - out["Arm.R"]
    return out


def add_cape(fig, mats, whole):
    rows, cols = 44, 67
    fine = np.linspace(0, 1, 200)
    t = np.interp(np.linspace(0, 1, rows), fine, fine)
    kernel = np.ones(7) / 7
    grid = cape_point(np.linspace(-1, 1, cols)[None, :], t[:, None])
    for k in range(3):
        for _ in range(2):
            pad = np.concatenate([np.repeat(grid[:1, :, k], 3, 0), grid[:, :, k], np.repeat(grid[-1:, :, k], 3, 0)])
            line = np.apply_along_axis(lambda c: np.convolve(c, kernel, "valid"), 0, pad)
            edge = np.minimum(np.arange(rows), np.arange(rows)[::-1])[:, None]
            grid[:, :, k] = np.where(edge > 2, line, grid[:, :, k])
    # Drape over shoulders and sleeves instead of cutting through them.
    grid = grid.astype(F32)
    flat = grid.reshape(-1, 3)
    for _ in range(4):
        gap = sample(dress, flat)
        near = gap < 0.0085
        flat[near] += unit(slope(dress, flat[near])) * (0.0085 - gap[near])[:, None]
    grid = flat.reshape(rows, cols, 3)
    for _ in range(2):
        grid[1:-1] = 0.25 * grid[:-2] + 0.5 * grid[1:-1] + 0.25 * grid[2:]
        grid[:, 1:-1] = 0.25 * grid[:, :-2] + 0.5 * grid[:, 1:-1] + 0.25 * grid[:, 2:]
    _, _, normal = sheet(grid)
    normal = normal.reshape(rows, cols, 3)
    out = np.stack([np.zeros((rows, cols)), np.full((rows, cols), 1.0), np.full((rows, cols), 0.4)], -1)
    if (normal * out).sum() < 0:
        normal = -normal
    thick = 0.0042
    # A closed ring per row. The rim is rounded by an extra point on each edge.
    left = (grid[:, :1] + grid[:, :1] - grid[:, 1:2]) * 0.35 + grid[:, :1] * 0.65
    right = (grid[:, -1:] + grid[:, -1:] - grid[:, -2:-1]) * 0.35 + grid[:, -1:] * 0.65
    ring = np.concatenate([left, grid + normal * thick * 0.5, right, (grid - normal * thick * 0.5)[:, ::-1]], 1)
    last = ring[-1:].copy()
    middle = np.concatenate([left[-1:], grid[-1:], right[-1:], grid[-1:, ::-1]], 1)
    down = middle * 0.75 + last * 0.25 + vec(0, 0.001, -0.0022)
    closed = middle + vec(0, 0.0012, -0.0030)
    ring = np.concatenate([ring, down, closed])
    v, tri, n = sheet(ring, wrap=True)
    face_out = (n[1 : cols + 1] * normal[0]).sum()
    if face_out < 0:
        tri, n = tri[:, ::-1], -n
    tt = np.repeat(np.concatenate([t, [1, 1]]), ring.shape[1])
    inside = np.tile(np.concatenate([np.zeros(cols + 2), np.ones(cols)]), len(ring))
    ao = shade(whole, v, n, 0.05, 0.75)
    ao = ao * (1 - 0.24 * inside)
    fig.add((v, tri, n), mats["filz"], tinted(CAPE, ao), cape_weights(v), size=0.115)
    # Running stitch along all three open edges.
    border = [grid[4:-2, 2], grid[-3, 2:-2], grid[4:-2, -3][::-1]]
    lift = [normal[4:-2, 2], normal[-3, 2:-2], normal[4:-2, -3][::-1]]
    path = np.concatenate(border) + np.concatenate(lift) * (thick * 0.5 + 0.0006)
    shape = stitches(path, 0.0105, 0.0070, 0.00095)
    fig.add(shape, mats["glatt"], PALE, cape_weights(shape[0]))
    add_collar(fig, mats, whole)


COLLAR = [
    (0.0, -0.0850, 0.7720), (0.0300, -0.0830, 0.7850), (0.0610, -0.0600, 0.8000), (0.0800, -0.0170, 0.8110),
    (0.0800, 0.0320, 0.8180), (0.0580, 0.0740, 0.8210), (0.0, 0.0920, 0.8220),
]


def collar(p):
    q = np.stack([np.abs(p[:, 0]), p[:, 1], p[:, 2]], 1)
    d = chain(q, COLLAR, [0.0110, 0.0150, 0.0180, 0.0200, 0.0220, 0.0235, 0.0240], 0.012)
    d = join(d, egg(q, (0, 0.092, 0.792), (0.070, 0.028, 0.040)), 0.022)
    d = d - 0.0026 * np.sin(q[:, 2] * 210 + 40 * q[:, 0] + 3 * drift(p, 34, 0.8))
    return d


def add_collar(fig, mats, whole):
    v, t, n = solid(collar, (-0.115, -0.108, 0.738), (0.115, 0.130, 0.860), 0.0018, 7000)
    ao = shade(around(collar, dress, head), v, n, 0.040, 0.95)
    fig.add((v, t, n), mats["filz"], tinted(CAPE, ao), "Spine", size=0.115)
    # A tied fabric bow with rounded loops.
    c = vec(0, -0.1010, 0.7700)
    shapes = []
    for s in (-1, 1):
        loop = spline(
            [c, c + vec(s * 0.017, -0.006, 0.0110), c + vec(s * 0.036, -0.003, 0.0120), c + vec(s * 0.043, 0.001, 0.0010), c + vec(s * 0.032, -0.004, -0.0090), c + vec(s * 0.014, -0.006, -0.0045), c],
            30,
        )
        shapes.append(tube(loop, 0.0046, 10, 0.55, vec(0, 1, 0)))
        tail = spline([c, c + vec(s * 0.010, -0.004, -0.018), c + vec(s * 0.015, -0.003, -0.040), c + vec(s * 0.022, -0.005, -0.063)], 18)
        shapes.append(tube(tail, 0.0050 * np.append(np.ones(17), 0.8), 10, 0.45, vec(0, 1, 0)))
    shapes.append(egg_mesh(c + vec(0, -0.0050, 0), (0.0082, 0.0066, 0.0092)))
    v, t, n = merge(shapes)
    ao = 0.82 + 0.18 * np.clip(-n[:, 1], 0, 1)
    fig.add((v, t, n), mats["filz"], tinted(CAPE * 1.05, ao), "Spine", size=0.09)


def boot(p, s):
    x, y, z = p.T
    xx = x - s * 0.077
    d = rod(p, (s * 0.077, 0.006, 0.050), (s * 0.077, 0.004, 0.175), 0.0440, 0.0485)
    tread = chain(p, [(s * 0.077, 0.014, 0.050), (s * 0.0790, -0.040, 0.0480), (s * 0.0815, -0.0780, 0.0440)], [0.0450, 0.0430, 0.0405], 0.03)
    d = join(d, tread, 0.030)
    d = both(d, 0.012 - z, 0.010)
    d = both(d, z - 0.1720 - 0.05 * y, 0.010)
    # Padded bands. The seams between them sink in and the cloth swells around them.
    level = z + 0.20 * y + 0.002 * drift(p, 40, s)
    up = step(0.066, 0.078, level)
    for z0 in (0.0860, 0.1270):
        d = d + up * (0.0034 * bell((level - z0) / 0.0030))
    d = d - up * 0.0013 * np.cos((level - 0.1065) / 0.0410 * 2 * np.pi)
    d = d + up * 0.0013 * crease(p, level * 95, 2 + s, 32)
    vamp = y + 0.052 + 0.45 * (z - 0.05)
    d = d + 0.0030 * bell(vamp / 0.0022) * step(0.088, 0.072, z)
    side = np.where(s * xx > 0, y - 0.016 - 0.0030 * np.sin(z * 90), 9)
    d = d + 0.0026 * bell(side / 0.0020)
    d = d - 0.0009 * drift(p, 70, s)
    well = rod(p, (s * 0.077, 0.004, 0.120), (s * 0.077, 0.004, 0.210), 0.0355, 0.0410)
    return cut(d, well, 0.006)


def outline(p, s):
    q = p.copy()
    q[:, 2] = 0
    return chain(q, [(s * 0.077, 0.014, 0), (s * 0.0790, -0.040, 0), (s * 0.0815, -0.0780, 0)], [0.0475, 0.0455, 0.0435], 0.03)


def sole(p, s):
    d = both(outline(p, s), np.abs(p[:, 2] - 0.0105) - 0.0100, 0.0045)
    lip = 0.0016 * bell((p[:, 2] - 0.0165) / 0.0024)
    d = d - lip
    y = p[:, 1]
    notch = np.abs(((y + 0.2) % 0.0225) - 0.01125) - 0.0021
    ring = np.abs(outline(p, s)) - 0.0050
    return np.maximum(d, -np.maximum(np.maximum(notch, p[:, 2] - 0.0070), ring))


def add_boots(fig, mats):
    pink = srgb("e88089")
    for s, side in SIDES:

        def f(p, s=s):
            return boot(p, s)

        def g(p, s=s):
            return sole(p, s)

        lo, hi = (s * 0.079 - 0.062, -0.130, -0.003), (s * 0.079 + 0.062, 0.070, 0.190)
        v, t, n = solid(f, lo, hi, 0.0018, 10000)
        ao = shade(around(f, g, leggings), v, n, 0.026, 1.15)
        fig.add((v, t, n), mats["fleece"], tinted(pink, ao), "Shin" + side, size=0.085)
        v, t, n = solid(g, lo, (hi[0], hi[1], 0.026), 0.0015, 3200)
        ao = shade(around(f, g), v, n, 0.016, 0.8)
        fig.add((v, t, n), mats["filz"], tinted(SOLE, ao), "Shin" + side, size=0.12)
        # Light seams
        shapes = []
        turn = np.linspace(0, 2 * np.pi, 90)
        for level, r in ((0.1630, 0.052), (0.1235, 0.050), (0.0825, 0.050)):
            ring = np.stack([s * 0.077 + r * np.cos(turn), 0.004 + r * np.sin(turn), level - 0.20 * r * np.sin(turn) * (level < 0.16)], 1)
            ring = settle(f, ring.astype(F32), 0.0004, 4)
            shapes.append(stitches(ring, 0.0052, 0.0034, 0.00062))
        toe = np.linspace(-1.25, 1.25, 50)
        arch = np.stack([s * 0.0795 + 0.045 * np.sin(toe), -0.0580 - 0.012 * np.cos(toe), 0.036 + 0.042 * np.cos(toe)], 1)
        arch = settle(f, arch.astype(F32), 0.0004, 4)
        shapes.append(stitches(arch, 0.0052, 0.0034, 0.00062))
        fig.add(merge(shapes), mats["glatt"], srgb("f9c3c4"), "Shin" + side)


# --- hat ------------------------------------------------------------------------------


HAT_UP = unit(vec(0, 0.235, 1.0))
HAT_SIDE = vec(1, 0, 0)
HAT_BACK = np.cross(HAT_UP, HAT_SIDE)
HAT_AT = vec(0, 0.028, 1.146)


def brim_point(angle, w):
    """w runs from the head (0) to the outer edge (1). -Y is the front."""
    c, s = np.cos(angle), np.sin(angle)
    a = 0.1540 + (0.3080 - 0.1540) * w
    b = 0.1735 + (0.3000 - 0.1735) * w
    curl = w**1.7
    lift = (
        0.030 * curl * np.cos(angle + 1.02)
        + 0.026 * curl * np.sin(2 * angle + 0.35)
        + 0.010 * curl * np.cos(3 * angle)
        - 0.020 * w
        + 0.016 * curl * np.clip(-s, 0, 1)
    )
    p = (
        HAT_AT
        + (a * c)[..., None] * HAT_SIDE
        + (b * s)[..., None] * HAT_BACK
        + lift[..., None] * HAT_UP
    )
    return p.astype(F32)


HAT_SPINE = [
    (0.000, 0.028, 1.146), (0.000, 0.046, 1.215), (-0.002, 0.058, 1.285), (-0.018, 0.070, 1.350), (-0.055, 0.080, 1.405),
    (-0.108, 0.086, 1.432), (-0.160, 0.086, 1.422), (-0.198, 0.080, 1.386), (-0.215, 0.072, 1.345),
]
HAT_R = [1.0, 0.955, 0.80, 0.605, 0.440, 0.318, 0.220, 0.135, 0.050]


def add_hat(fig, mats):
    n = 90
    angle = np.arange(n) * 2 * np.pi / n
    w = np.linspace(0, 1, 18)
    grid = brim_point(np.repeat(angle[None], len(w), 0), np.repeat(w[:, None], n, 1))
    _, _, normal = sheet(grid, wrap=True)
    normal = normal.reshape(len(w), n, 3)
    if (normal @ HAT_UP).mean() < 0:
        normal = -normal
    thick = 0.0052
    top = grid + normal * thick * 0.5
    low = grid - normal * thick * 0.5
    edge = grid[-1:] + (grid[-1:] - grid[-2:-1]) * 0.20
    upper = np.concatenate([top, edge])
    lower = np.concatenate([edge, low[::-1]])
    for part, color, sign in ((upper, NAVY, 1), (lower, CAPE * vec(0.96, 0.92, 0.95), -1)):
        v, t, nn = sheet(part, wrap=True)
        if (nn @ HAT_UP).mean() * sign < 0:
            t, nn = t[:, ::-1], -nn
        near = np.linalg.norm((v - HAT_AT) / vec(1, 1.08, 1), axis=1)
        ao = step(0.135, 0.215, near) * 0.42 + 0.58
        if sign < 0:
            ao = ao * 0.92
        fig.add((v, t, nn), mats["filz" if sign > 0 else "futter"], tinted(color, ao, (0.92, 0.90, 0.80)), "Head", size=0.115)
    # Crown with soft dents and a curled, floppy tip.
    rows = 60
    spine = spline(HAT_SPINE, rows)
    s = np.linspace(0, 1, rows)
    knots = np.linspace(0, 1, len(HAT_R))
    dense = spline([(k, r, 0) for k, r in zip(knots, HAT_R, strict=True)], 300)
    size = np.interp(s, dense[:, 0], dense[:, 1])
    d = unit(np.gradient(spine, axis=0))
    d[0] = HAT_UP
    ax = np.empty_like(d)
    last = HAT_SIDE.copy()
    for i in range(rows):
        last = unit(last - d[i] * (last @ d[i]))
        ax[i] = last
    ay = np.cross(d, ax)
    crown = np.empty((rows, n, 3), F32)
    for i in range(rows):
        f = s[i]
        dent = (
            0.075 * np.sin(f * 34 + 1.7 * np.sin(angle + 0.4)) * bell((f - 0.44) / 0.16) * (0.55 + 0.45 * np.cos(angle - 2.6))
            + 0.055 * np.cos(3 * angle + 7 * f) * bell((f - 0.36) / 0.22)
            + 0.060 * np.sin(f * 58 + np.cos(angle * 2)) * bell((f - 0.72) / 0.13)
        )
        r = size[i] * (1 + dent)
        blend = step(0, 0.35, f)
        a = r * 0.1560
        b = r * (0.1750 * (1 - blend) + 0.1560 * blend)
        crown[i] = spine[i] + (a * np.cos(angle))[:, None] * ax[i] + (b * np.sin(angle))[:, None] * ay[i]
    v, t, nn = sheet(crown, wrap=True)
    if (nn[: n * 20] * (v[: n * 20] - np.repeat(spine[:20], n, 0))).sum() < 0:
        t, nn = t[:, ::-1], -nn
    m = len(v)
    v = np.concatenate([v, spine[-1:] + d[-1:] * 0.004])
    nn = np.concatenate([nn, d[-1:]])
    ring = np.arange(n) + (rows - 1) * n
    cap = np.stack([ring, np.roll(ring, -1), np.full(n, m)], 1)
    face = np.cross(v[cap[:, 1]] - v[cap[:, 0]], v[cap[:, 2]] - v[cap[:, 0]])
    if (face * d[-1]).sum() < 0:
        cap = cap[:, ::-1]
    t = np.concatenate([t, cap])
    f = np.append(np.repeat(s, n), 1)
    ao = 0.62 + 0.38 * step(0.0, 0.085, f)
    ao = ao * (1 - 0.18 * step(0.0, 1.0, -np.append(np.zeros(m), 0)))
    tip = step(0.42, 0.68, f)
    fig.add((v, t, nn), mats["filz"], tinted(NAVY * 1.03, ao, (0.92, 0.90, 0.80)), {"Head": 1 - tip, "HatTip": tip}, size=0.115)
    # Running stitches on both sides of the brim
    ring_angle = np.linspace(0, 2 * np.pi, 500)
    for level, sign, color in ((0.925, 1, srgb("f3a0a6")), (0.925, -1, PALE)):
        path = brim_point(ring_angle, np.full(500, level))
        path = path + HAT_UP * sign * (thick * 0.5 + 0.0009)
        fig.add(stitches(path, 0.0120, 0.0085, 0.00105), mats["glatt"], color, "Head")
    # Dark lining, so nobody looks through the hat from below
    k = 22
    inner = crown[: k + 1] * 0.97 + spine[: k + 1, None] * 0.03
    lid = np.repeat(spine[k : k + 1], n, 0)[None]
    v, t, nn = sheet(np.concatenate([inner, lid]).astype(F32), wrap=True)
    if (nn[:n] * (v[:n] - spine[0])).sum() > 0:
        t, nn = t[:, ::-1], -nn
    fig.add((v, t, nn), mats["futter"], CAPE * 0.34, "Head", size=0.115)
    add_butterfly(fig, mats, crown, spine)


def add_butterfly(fig, mats, crown, spine):
    pink = srgb("ef8a94")
    row, at = 17, 71
    here = crown[row, at]
    out = unit(np.cross(crown[row, at + 2] - crown[row, at - 2], crown[row + 3, at] - crown[row - 3, at]))
    out = out * np.sign(out @ (here - spine[row]))
    side = unit(np.cross(vec(0, 0, 1), out))
    up = np.cross(out, side)
    turn = 0.24
    side, up = side * np.cos(turn) + up * np.sin(turn), up * np.cos(turn) - side * np.sin(turn)
    place = np.stack([side, up, out])
    base = here + out * 0.0034
    for s in (-1, 1):
        for upper in (True, False):
            a = np.linspace(0, 2 * np.pi, 44, endpoint=False)
            if upper:
                r = 0.0245 * (1 + 0.16 * np.cos(2 * a) + 0.07 * np.cos(3 * a + 0.5))
                c, lean = np.array([0.0265, 0.0165]), 0.72
            else:
                r = 0.0175 * (1 + 0.14 * np.cos(2 * a) + 0.05 * np.cos(3 * a))
                c, lean = np.array([0.0205, -0.0175]), -0.80
            q = np.stack([r * np.cos(a) * 1.18, r * np.sin(a) * 0.84], 1)
            q = np.stack([q[:, 0] * np.cos(lean) - q[:, 1] * np.sin(lean), q[:, 0] * np.sin(lean) + q[:, 1] * np.cos(lean)], 1) + c
            q[:, 0] *= s
            grid = pad(q, 0.0070)
            grid[..., 2] -= 4.2 * grid[..., 0] ** 2 - 0.0002
            v, t, n = sheet(grid, wrap=True)
            v, n = v @ place, n @ place
            if (n @ out).mean() < 0:
                t, n = t[:, ::-1], -n
            fig.add((v + base, t, n), mats["filz"], pink * (0.97 if upper else 0.92), "Head", size=0.075)
            line = pad(c * [s, 1] + (q - c * [s, 1]) * 0.80, 0.0070)[0]
            line = np.concatenate([line, line[:1]])
            line[:, 2] = 0.0069 - 4.2 * line[:, 0] ** 2
            fig.add(stitches((line @ place + base).astype(F32), 0.0048, 0.0032, 0.00072), mats["glatt"], PALE, "Head")
    body = np.array([[0, -0.021, 0.0062], [0, -0.008, 0.0092], [0, 0.006, 0.0095], [0, 0.021, 0.0068]], F32) @ place + base
    fig.add(tube(spline(body, 12), 0.0040 * np.array([0.5, 0.8, 1, 1, 1, 1, 1, 1, 1, 1, 0.8, 0.45], F32), 9), mats["filz"], pink * 0.80, "Head")
    for s in (-1, 1):
        feel = np.array([[0, 0.020, 0.0070], [s * 0.004, 0.029, 0.0085], [s * 0.011, 0.036, 0.0080]], F32) @ place + base
        fig.add(tube(spline(feel, 10), 0.0008, 5), mats["glatt"], srgb("7d3f4b"), "Head")


def add_bracelet(fig, mats):
    """Beads and a heart charm on her right wrist, as on the reference sheet."""
    s, side = -1, ".L"
    c = vec(s * 0.1985, -0.0085, 0.4915)
    count = 17
    tones = [srgb(k) for k in ("ee6f93", "f7b6c6", "8fc4ee", "e98fb0", "d9e8f6")]
    for i in range(count):
        a = 2 * np.pi * i / count
        p = c + vec(0.0262 * np.cos(a), 0.0255 * np.sin(a), 0.0012 * np.sin(3 * a))
        r = 0.0046 if i % 3 else 0.0054
        fig.add(egg_mesh(p, (r, r, r), 10, 7), mats["perle"], tones[i % 5], "Hand" + side)
    # The charm sits on the outer side of the wrist and catches the light.
    a = np.linspace(0, 2 * np.pi, 40, endpoint=False)
    heart = np.stack([16 * np.sin(a) ** 3, 13 * np.cos(a) - 5 * np.cos(2 * a) - 2 * np.cos(3 * a) - np.cos(4 * a)], 1) / 16
    out = unit(vec(s * 0.80, -0.60, 0))
    across = np.cross(vec(0, 0, 1), out)
    place = np.stack([across, vec(0, 0, 1), out])
    at = c + out * 0.0290
    for r, tall, lift, color in ((0.0130, 0.0050, 0.0, srgb("ec6f98")), (0.0090, 0.0050, 0.0026, srgb("86c8f4"))):
        grid = pad(heart * r, tall)
        grid[..., 2] += lift
        v, t, n = sheet(grid, wrap=True)
        v, n = v @ place, n @ place
        if (n @ out).mean() < 0:
            t, n = t[:, ::-1], -n
        fig.add((v + at, t, n), mats["perle"], color, "Hand" + side)
