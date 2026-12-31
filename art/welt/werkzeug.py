"""Builder for props, plush friends and plants in the coordinates of the game:
x to the right, y up, z towards the viewer. Runs inside Blender 5.3.

Shapes come from the distance fields in art/figuren/stoff.py. A `Ding` turns the
axes for Blender while it collects parts and becomes one node of a GLB file.
"""

import sys
from pathlib import Path

import bpy
import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "figuren"))
from stoff import (  # noqa: F401
    F32,
    Figure,
    Profile,
    around,
    ball,
    bell,
    bezier,
    both,
    box,
    cards,
    chain,
    column,
    crease,
    cut,
    drift,
    egg,
    egg_mesh,
    join,
    length,
    merge,
    paint,
    resample,
    rod,
    sample,
    settle,
    shade,
    sheet,
    slope,
    solid,
    image,
    relief,
    spline,
    srgb,
    step,
    stitches,
    tidy,
    tinted,
    tube,
    turned,
    unit,
    vec,
)

WARM = (0.72, 0.88, 0.94)


def fresh():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def to_blender(p):
    p = np.asarray(p, F32)
    return np.stack([p[..., 0], -p[..., 2], p[..., 1]], -1)


class Ding(Figure):
    """One node. The game attaches "Luna.Schweif" to "Luna" at its pivot `at`."""

    def __init__(self, name, at=(0, 0, 0)):
        super().__init__()
        self.name, self.at = name, vec(*at)

    def put(self, shape, mat, color, uv=None, size=0.12, loose=None):
        """`loose` in 0..1 lets the wind move a vertex. It travels in the alpha."""
        v, t, n = shape
        color = np.asarray(color, F32)
        if color.ndim == 1:
            color = np.repeat(color[None], len(v), 0)
        color = np.clip(color, 0, 1)
        if loose is not None:
            loose = np.broadcast_to(np.asarray(loose, F32), len(v))
            color = np.concatenate([color[:, :3], 1 - np.clip(loose, 0, 1)[:, None]], 1)
        self.add((to_blender(v), t, to_blender(n)), mat, color, {}, uv, size)
        return shape

    def sculpt(self, field, box_, cell, count, mat, color, around_=None, reach=0.09, strength=0.75, warmth=WARM, size=0.12, keep=None, loose=None):
        """Mesh a field with contact shading. `color` may be a function(v, n)."""
        lo, hi = box_
        v, t, n = solid(field, lo, hi, cell, count, keep)
        ao = shade(around_ or field, v, n, reach, strength)
        c = color(v, n) if callable(color) else color
        weight = loose(v) if callable(loose) else loose
        self.put((v, t, n), mat, tinted(c, ao, warmth), size=size, loose=weight)
        return v, t, n

    def done(self):
        for part in self.parts:
            part[0][:] -= to_blender(self.at)
        obj = self.mesh(self.name, self.name)
        obj.location = to_blender(self.at).tolist()
        return obj


def copies(obj, placements):
    """Stand `obj` and further instances of its mesh at (position, turn, size)."""
    for i, (at, turn, size) in enumerate(placements):
        o = obj if i == 0 else bpy.data.objects.new(f"{obj.name}.{i}", obj.data)
        if i:
            bpy.context.collection.objects.link(o)
        o.location = to_blender(vec(*at)).tolist()
        o.rotation_euler = (0, 0, float(turn))
        o.scale = (float(size),) * 3


def export(path, blend=None, uv=True):
    """Without textures the coordinates would only cost space."""
    path.parent.mkdir(exist_ok=True, parents=True)
    bpy.ops.export_scene.gltf(
        filepath=str(path),
        export_format="GLB",
        export_extras=True,
        export_texcoords=uv,
        export_vertex_color="ACTIVE",
        export_animations=False,
        export_yup=True,
    )
    sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "spatial"))
    import manifest
    manifest.sidecar(path)
    if blend is not None:
        bpy.context.preferences.filepaths.save_version = 0
        bpy.ops.wm.save_as_mainfile(filepath=str(blend), compress=True)
    print(path.name, path.stat().st_size)


# --- soft bodies --------------------------------------------------------------


def short_pile(columns=8, seed=19):
    """Clumps of short plush. Hairs thin out at both ends, so no clump shows a cut."""
    w = h = 1024
    rng = np.random.default_rng(seed)
    cell = w // columns
    light, height, alpha = (np.zeros((h, w), F32) for _ in range(3))
    rows = np.arange(h)
    s = 1 - np.linspace(0, 1, h, dtype=F32)
    for c in range(columns):
        sway = rng.uniform(-1, 1)
        for _ in range(64):
            root = rng.uniform(0.06, 0.94)
            tip = 0.5 + 0.14 * sway + (root - 0.5) * rng.uniform(0.35, 1.0)
            away = abs(root - 0.5) * 2
            start = 0.02 + rng.uniform(0, 0.34) + 0.20 * away**2
            end = min(0.99, start + rng.uniform(0.40, 0.72) * (1 - 0.25 * away))
            u = np.clip((s - start) / (end - start), 0, 1)
            line = root + (tip - root) * s**1.3 + 0.03 * np.sin(s * 5 + sway * 3) * s
            line += rng.uniform(0.003, 0.012) * np.sin(s * rng.uniform(8, 15) + rng.uniform(0, 6.3))
            center = (c + np.clip(line, 0.03, 0.97)) * cell
            body = np.maximum(np.sin(np.pi * u), 0) ** 0.45 * ((s > start) & (s < end))
            thick = rng.uniform(1.6, 3.2) * (0.25 + 0.75 * body)
            shine, z = rng.uniform(0.84, 1.0), rng.uniform(0.2, 1)
            for o in range(-5, 6):
                fall = np.exp(-((o / np.maximum(thick, 0.3)) ** 2))
                px = np.clip((center + o).astype(int), c * cell + 1, (c + 1) * cell - 2)
                value = z * fall * (body > 0.05)
                m = value > height[rows, px]
                height[rows[m], px[m]] = value[m]
                light[rows[m], px[m]] = shine * (0.86 + 0.14 * fall[m]) * (0.90 + 0.10 * u[m])
                alpha[rows, px] = np.maximum(alpha[rows, px], fall * step(0.0, 0.55, body))
    for _ in range(6):
        near = np.maximum(np.roll(light, 1, 1), np.roll(light, -1, 1))
        light = np.where(light == 0, near, light)
    light[light == 0] = 0.88
    rgba = np.stack([light, light, light, alpha], -1)
    return image("Kurzflor", rgba), image("Kurzflor Relief", relief(height, 0.8), False)


def scatter(rng, shape, count, keep=None):
    """Points spread evenly over the surface of a mesh."""
    v, t, _ = shape
    p = v[t]
    area = np.linalg.norm(np.cross(p[:, 1] - p[:, 0], p[:, 2] - p[:, 0]), axis=1)
    if keep is not None:
        area = area * np.clip(keep(p.mean(1)), 0, 1)
    pick = rng.choice(len(t), count, p=area / area.sum())
    a, b = rng.random((2, count, 1)).astype(F32)
    flip = a + b > 1
    a, b = np.where(flip, 1 - a, a), np.where(flip, 1 - b, b)
    q = p[pick]
    return q[:, 0] + (q[:, 1] - q[:, 0]) * a + (q[:, 2] - q[:, 0]) * b


def coat(ding, field, shape, mat, color, count, long=0.04, lift=0.015, width=0.012, keep=None, flow=None, seed=1, steps=4, root=0.62, mess=0.45, shadow=None):
    """Clumps of plush that rise from the cloth and lean over each other."""
    rng = np.random.default_rng(seed)
    p = settle(field, scatter(rng, shape, count, keep), 0.0, 2)
    n = unit(slope(field, p))
    d = flow(p, n) if flow else np.stack([0.7 * p[:, 0], np.full(count, -1.0), 0.25 * np.ones(count)], 1)
    d = unit(d - n * (d * n).sum(1, keepdims=True) + 1e-6)
    side = unit(np.cross(d, n))
    d = unit(d + side * rng.normal(0, mess, (count, 1)))
    side = unit(np.cross(d, n))
    reach = long * rng.uniform(0.7, 1.25, count)
    rise = lift * rng.uniform(0.7, 1.3, count)
    s = np.linspace(0, 1, steps, dtype=F32)[None, :, None]
    arc = np.sin(np.clip(s * 1.15, 0, 1) * np.pi / 2) ** 0.8 - 0.40 * step(0.55, 1.0, s)
    path = p[:, None] - n[:, None] * 0.002 + d[:, None] * s**1.2 * reach[:, None, None] + n[:, None] * arc * rise[:, None, None]
    path = path + side[:, None] * rng.normal(0, 0.20, (count, 1, 1)) * s**1.6 * reach[:, None, None]
    wide = np.interp(s[0, :, 0], [0, 0.35, 0.8, 1], [0.8, 1.05, 0.9, 0.5])[None] * width * rng.uniform(0.8, 1.25, (count, 1))
    across = np.repeat(side[:, None], steps, 1)
    normal = np.repeat(n[:, None], steps, 1)
    cloth, uv = cards(path.astype(F32), across.astype(F32), normal.astype(F32), wide.astype(F32), rng.integers(0, 8, count), 8, 0.0, 0.995)
    own = color(p, n) if callable(color) else np.repeat(np.asarray(color, F32)[None], count, 0)
    own = own * rng.uniform(0.90, 1.12, (count, 1))
    fade = root + (1 - root) * step(0.0, 0.8, s)
    ao = shade(shadow or field, p + n * 0.01, n, 0.09, 0.45)
    tone = own[:, None] * fade * (1 - (1 - ao[:, None, None]) * vec(*WARM))
    ding.put(cloth, mat, np.repeat(tone[:, :, None], 2, 2).reshape(-1, 3), uv)


def press(field, points, level=0.0, along=(0, 0, 1), start=1.4):
    """Drop points onto the surface against a direction, as seen by the viewer."""
    go = unit(vec(*along))
    p = np.asarray(points, F32)
    p = p - go * (p @ go)[:, None] + go * start
    for _ in range(90):
        p = p - go * np.maximum(sample(field, p) - level, -0.01)[:, None] * 0.85
    return p.astype(F32)


def thread(ding, field, points, r, mat, color, level=0.0006, n=40, taper=True, along=(0, 0, 1)):
    """An embroidered line on the surface."""
    line = press(field, resample(np.asarray(points, F32), n), level, along)
    radii = r * (0.45 + 0.55 * np.sin(np.linspace(0.12, np.pi - 0.12, n)) ** 0.5) if taper else r
    ding.put(tube(line, radii, 6), mat, color)


def seam(ding, field, points, mat, color, r=0.0022, dash=0.017, gap=0.012, along=(0, 0, 1), level=0.0006, n=90):
    line = press(field, resample(np.asarray(points, F32), n), level, along)
    ding.put(stitches(line, dash, gap, r), mat, color)


def ring(ding, field, level_y, mat, color, r=0.0022, dash=0.017, gap=0.012, n=160, center=(0, 0)):
    """Stitches once around an upright body."""
    a = np.linspace(0, 2 * np.pi, n)
    p = np.stack([center[0] + 0.02 * np.cos(a), np.full(n, level_y), center[1] + 0.02 * np.sin(a)], 1).astype(F32)
    out = np.stack([np.cos(a), 0 * a, np.sin(a)], 1).astype(F32)
    for _ in range(80):
        p = p - out * np.minimum(sample(field, p), -0.0002)[:, None] * 0.85
    ding.put(stitches(p + out * 0.0008, dash, gap, r), mat, color)


def frame(n):
    """Two directions across a normal, with the second one pointing up."""
    n = unit(vec(*n))
    a = unit(np.cross(vec(0, 1, 0), n))
    return np.stack([a, np.cross(n, a), n])


def bead(ding, field, x, y, r, mat, color, flat=0.5, along=(0, 0, 1), sink=0.25, tall=1.0, offset=(0, 0, 0), n=22, level=0.0):
    """A domed bead or patch that sits on the surface and faces its normal."""
    c = press(field, [[x, y, 0]], level, along)[0]
    out = unit(slope(field, c[None]))[0]
    place = frame(out)
    v, t, normal = egg_mesh((0, 0, 0), (r, r * tall, r * flat), n, 12)
    mid = c + out * r * flat * (0.5 - sink) + vec(*offset) @ place
    ding.put(((v @ place + mid).astype(F32), t, unit(normal @ place)), mat, color)
    return c, place


def eye(ding, field, x, y, r, mats, color=(0.012, 0.008, 0.009), iris=None, tall=1.05, white=None, along=(0, 0, 1)):
    """A glossy eye with two painted lights, optionally with a coloured iris."""
    rise = 0.0

    def dome(size, tint, flat, dy=0.0, lift=0.0, mat="knopf"):
        out = bead(ding, field, x, y, r * size, mats[mat], tint, flat, tall=tall, offset=(0, r * dy, rise + r * lift), along=along)
        return out, lambda d: rise + r * lift + r * size * flat * (0.25 + np.sqrt(max(0.0, 1 - (d / size) ** 2)))

    if white is not None:
        _, top = dome(1.24, white, 0.30, mat="glatt")
        rise = top(0.9)
    if iris is not None:
        iris = np.asarray(iris, F32)
        dome(1.0, iris * 0.38, 0.40)
        dome(0.88, iris, 0.42, -0.03, 0.035)
        dome(0.70, np.minimum(iris * 1.7 + 0.02, 1), 0.44, -0.14, 0.075)
        (c, place), top = dome(0.62, color, 0.52, 0.02, 0.12)
    else:
        (c, place), top = dome(1.0, color, 0.55)
    for dx, dy, size in [(-0.30, 0.34, 0.25), (0.26, -0.30, 0.12)]:
        v, t, n = egg_mesh((0, 0, 0), (r * size, r * size * 1.15, r * 0.09), 14, 8)
        mid = c + vec(dx * r, dy * r * tall, top(np.hypot(dx, dy)) + r * 0.03) @ place
        ding.put(((v @ place + mid).astype(F32), t, unit(n @ place)), mats["glatt"], vec(1, 0.99, 0.95))


def heart_field(p, c, s, thick, turn=None):
    """A plump heart in the plane of the viewer, `s` wide."""
    q = (p - vec(*c)) / s
    if turn is not None:
        q = q @ np.asarray(turn, F32).T
    x, y, z = np.abs(q[:, 0]), q[:, 1] + 0.06, q[:, 2]
    # Two lobes that run together in one point
    lobe = np.hypot(x - 0.235, y - 0.16) - 0.262
    a = vec(0.0, -0.50, 0)
    d = join(lobe, rod(np.stack([x, y, 0 * z], 1), (0.235, 0.13, 0), a, 0.235, 0.03), 0.10)
    puff = np.sqrt(np.clip(-d, 0, None) / 0.26 + 1e-6)
    h = thick / s
    return np.where(d < 0, np.abs(z) - h * puff, np.hypot(d, np.abs(z))) * s * 0.55


# --- plants -------------------------------------------------------------------


def axes(up, spin, hint=(0.12, 0.05, 1.0)):
    """Rows x, y, z per item, y along `up`, turned around it by `spin`."""
    up = unit(np.asarray(up, F32))
    x = unit(np.cross(up, np.broadcast_to(vec(*hint), up.shape)) + 1e-6)
    z = np.cross(x, up)
    c, s = np.cos(spin)[:, None], np.sin(spin)[:, None]
    return np.stack([x * c + z * s, up, z * c - x * s], 1).astype(F32)


def strew(ding, shape, mat, tint, places, frames, scales, shade_=None, mask=None, own=(1, 0.76, 0.25), loose=None, tip=None, soft=None, softness=0.8):
    """Many copies of one small shape. `shade_` darkens and `mask` recolours its
    vertices, `loose` and `tip` give the wind weight of the copy and its ends,
    `soft` replaces the normals, so a crown shades like one body."""
    v, t, n = shape
    m, k = len(places), len(v)
    scales = np.asarray(scales, F32)
    scales = np.repeat(np.broadcast_to(scales, m)[:, None], 3, 1) if scales.ndim < 2 else scales
    p = np.einsum("mkj,mji->mki", v[None] * scales[:, None], frames) + places[:, None]
    normal = np.einsum("kj,mji->mki", n, frames)
    if soft is not None:
        normal = unit(normal * (1 - softness) + np.asarray(soft, F32)[:, None] * softness)
    tint = np.broadcast_to(np.asarray(tint, F32), (m, 3))
    c = np.repeat(tint[:, None], k, 1)
    if mask is not None:
        c = c * (1 - mask[None, :, None]) + vec(*own) * mask[None, :, None]
    if shade_ is not None:
        c = c * shade_[None, :, None]
    weight = None
    if loose is not None:
        weight = np.broadcast_to(np.asarray(loose, F32), m)[:, None]
        weight = (weight + (0 if tip is None else tip[None])).clip(0, 1)
        weight = np.broadcast_to(weight, (m, k)).reshape(-1)
    faces = (t[None] + (np.arange(m) * k)[:, None, None]).reshape(-1, 3)
    ding.put((p.reshape(-1, 3).astype(F32), faces, normal.reshape(-1, 3).astype(F32)), mat, c.reshape(-1, 3), loose=weight)


def leaf_shape(width=0.34, fold=0.20, droop=0.16, rows=4):
    """One folded leaf along +y, one unit long, facing +z"""
    u = np.linspace(0, 1, rows + 1, dtype=F32)
    w = width * np.sin(np.pi * np.clip(u, 0.03, 0.985) ** 0.82) ** 0.85
    grid = np.zeros((rows + 1, 3, 3), F32)
    for j, side in enumerate((-1, 0, 1)):
        grid[:, j, 0] = side * w
        grid[:, j, 1] = u
        grid[:, j, 2] = abs(side) * fold * w / width * 0.5 - droop * u**2
    v, t, n = sheet(grid)
    if n[:, 2].mean() < 0:
        t, n = t[:, ::-1], -n
    shade_ = np.repeat(0.62 + 0.48 * u, 3) * np.tile([0.92, 1.08, 0.92], rows + 1)
    return (v, t, n), shade_.astype(F32), np.repeat(u * 0.35, 3).astype(F32)


def flower_shape(petals=5, cup=0.35, wide=0.42, rows=3, notch=0.08, layers=1, across=(-1, -0.5, 0, 0.5, 1), bead=(8, 5)):
    """An open blossom of radius 1 around +y with a button of pollen"""
    parts, shades, masks = [], [], []
    for layer in range(layers):
        size = 1 - 0.34 * layer
        for i in range(petals):
            a = 2 * np.pi * (i + 0.5 * layer) / petals
            u = np.linspace(0.10, 1, rows + 1, dtype=F32)
            w = wide * np.sin(np.pi * np.clip(u * 0.80 + 0.06, 0, 1)) ** 0.75
            grid = np.zeros((rows + 1, len(across), 3), F32)
            for j, side in enumerate(across):
                out = u - notch * (1 - abs(side)) * u**6 - 0.12 * abs(side) ** 2 * u
                grid[:, j, 0] = side * w
                grid[:, j, 2] = out
                grid[:, j, 1] = (cup + 0.45 * layer) * u**1.7 + 0.16 * side**2 * w + 0.05 * layer
            grid *= size
            c, s = np.cos(a), np.sin(a)
            grid = np.stack([grid[..., 0] * c + grid[..., 2] * s, grid[..., 1], grid[..., 2] * c - grid[..., 0] * s], -1)
            v, t, n = sheet(grid.astype(F32))
            if n[:, 1].mean() < 0:
                t, n = t[:, ::-1], -n
            parts.append((v, t, n))
            shades.append(np.repeat(0.66 + 0.44 * u, len(across)) * (1 + 0.10 * layer))
            masks.append(np.zeros(len(v)))
    v, t, n = egg_mesh((0, 0.10, 0), (0.21, 0.15, 0.21), *bead)
    parts.append((v, t, n))
    shades.append(0.8 + 0.3 * (v[:, 1] > 0.12))
    masks.append(np.ones(len(v)))
    return merge(parts), np.concatenate(shades).astype(F32), np.concatenate(masks).astype(F32)


def grass(ding, mat, p, high, tint, rng, width=0.011, lean=0.45, soft=0.80, wind=1.0, base=0.50, tipped=1.28):
    """Tapered blades with two bends. The tint is given for every blade."""
    m = len(p)
    a = rng.uniform(0, 2 * np.pi, m)
    out = np.stack([np.cos(a), 0 * a, np.sin(a)], 1)
    side = np.stack([-np.sin(a), 0 * a, np.cos(a)], 1)
    k = (lean * rng.uniform(0.35, 1.3, m))[:, None]
    high = np.asarray(high)[:, None]
    wide = width * rng.uniform(0.7, 1.35, m)[:, None] * (0.6 + 0.4 * high / high.mean())
    up = vec(0, 1, 0)
    mid = p + up * high * 0.55 + out * high * k * 0.30
    top = p + up * high * (1 - 0.18 * k) + out * high * k * 0.95
    v = np.stack([p - side * wide, p + side * wide, mid - side * wide * 0.78, mid + side * wide * 0.78, top], 1)
    n = unit(up * soft + out[:, None] * (1 - soft) * -0.9)
    t = np.array([[0, 1, 3], [0, 3, 2], [2, 3, 4]])
    faces = (t[None] + (np.arange(m) * 5)[:, None, None]).reshape(-1, 3)
    shade_ = np.array([base, base, 0.88, 0.88, tipped], F32)
    c = np.asarray(tint, F32)[:, None] * shade_[None, :, None]
    # Tall blades travel further.
    loose = np.array([0, 0, 0.32, 0.32, 1.0], F32)[None] * np.clip(high / 0.20, 0.25, 1.0) * wind
    ding.put((v.reshape(-1, 3).astype(F32), faces, np.repeat(n, 5, 1).reshape(-1, 3).astype(F32)), mat, c.reshape(-1, 3), loose=loose.reshape(-1))


def crown(ding, mat, centers, radii, count, tints, rng, size=0.16, shape=None, loose=0.35, inner=0.62, light=0.55, fall=0.2):
    """A tree crown of folded leaves around soft bodies of foliage"""
    centers, radii = np.asarray(centers, F32), np.asarray(radii, F32)
    shape, shade_, tip = shape or leaf_shape()
    weight = (radii.prod(1)) ** (2 / 3)
    pick = rng.choice(len(centers), count, p=weight / weight.sum())
    d = unit(rng.normal(size=(count, 3)) + 1e-6)
    deep = rng.uniform(inner, 1.04, count)[:, None]
    p = centers[pick] + d * radii[pick] * deep
    # Leaves inside another cushion are never seen.
    away = np.min(np.linalg.norm((p[:, None] - centers[None]) / radii[None], axis=-1) + 9 * (np.arange(len(centers))[None] == pick[:, None]), 1)
    keep = away > 0.80
    p, d, deep, pick = p[keep], d[keep], deep[keep], pick[keep]
    m = len(p)
    middle = centers.mean(0)
    soft = unit(d * 0.75 + unit(p - middle) * 0.45 + vec(0, 0.15, 0))
    go = unit(d * 0.8 + rng.normal(0, 0.55, (m, 3)) - vec(0, fall, 0))
    frames = axes(go, rng.uniform(0, 2 * np.pi, m))
    tints = np.asarray(tints, F32)
    tone = tints[rng.integers(0, len(tints), m)] * rng.uniform(0.82, 1.18, (m, 1))
    high = np.clip((p[:, 1] - centers[:, 1].min()) / max(np.ptp(centers[:, 1]) + radii[:, 1].mean(), 0.1), 0, 1)
    tone = tone * (0.60 + 0.40 * step(inner, 1.0, deep)) * (1 - light * 0.5 + light * (0.5 * high[:, None] + 0.5 * (d[:, 1:2] * 0.5 + 0.5)))
    strew(ding, shape, mat, tone, p, frames, size * rng.uniform(0.7, 1.3, m), shade_, loose=loose * rng.uniform(0.7, 1.2, m), tip=tip * 0.4, soft=soft, softness=0.82)


def rock(p, scale=1.0, seed=0.0, strength=0.16):
    """Layered, chipped relief to subtract from a rock's distance field"""
    q = p * scale + seed
    a = drift(q * vec(1, 1.8, 1), 2.1, 1.0) * 0.5
    b = np.abs(drift(q * vec(1, 1.4, 1), 4.7, 5.0))
    c = np.abs(drift(q, 10.5, 9.0))
    layers = np.sin(q[:, 1] * 9 + 2.2 * drift(q, 1.4, 3.0)) * 0.30
    return strength * (a + 0.55 * b + 0.22 * c + layers * 0.35)


def crystal(ding, mat, foot, tip, r, color, sides=6, seed=0):
    """A faceted crystal with a sloped point. Every face keeps its own normal."""
    rng = np.random.default_rng(seed)
    foot, tip = vec(*foot), vec(*tip)
    go = tip - foot
    long = np.linalg.norm(go)
    frame_ = axes(go[None] / long, np.array([rng.uniform(0, 6)]))[0]
    a = np.arange(sides) * 2 * np.pi / sides + rng.uniform(-0.12, 0.12, sides)
    ringed = np.stack([np.cos(a), 0 * a, np.sin(a)], 1)
    rows = [ringed * r * 0.62, ringed * r + vec(0, long * 0.18, 0), ringed * r * 0.86 + vec(0, long * 0.74, 0) + vec(0, 1, 0) * rng.uniform(-0.07, 0.07, sides)[:, None] * long]
    point = vec(rng.uniform(-0.25, 0.25) * r, long, rng.uniform(-0.25, 0.25) * r)
    v, c = [], []
    for low, high in zip(rows, rows[1:]):
        for i in range(sides):
            j = (i + 1) % sides
            tone_ = rng.uniform(0.78, 1.15)
            v += [low[i], high[i], high[j], low[i], high[j], low[j]]
            c += [0.45 * tone_, 0.95 * tone_, 0.95 * tone_, 0.45 * tone_, 0.95 * tone_, 0.45 * tone_]
    for i in range(sides):
        tone_ = rng.uniform(0.95, 1.35)
        v += [rows[2][i], point, rows[2][(i + 1) % sides]]
        c += [tone_, 1.25 * tone_, tone_]
    v = (np.array(v, F32) @ frame_ + foot).astype(F32)
    t = np.arange(len(v)).reshape(-1, 3)
    n = unit(np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]]))
    middle = (foot + tip) / 2
    if (n * (v[t].mean(1) - middle)).sum() < 0:
        t, n = t[:, ::-1], -n
    normal = np.zeros_like(v)
    normal[t.reshape(-1)] = np.repeat(n, 3, 0)
    ding.put((v, t, normal.astype(F32)), mat, np.asarray(color, F32)[None] * np.array(c, F32)[:, None])


def blend(a, b, w):
    """Rows of colour `a` turn into `b` where `w` is 1."""
    w = np.asarray(w, F32)
    return np.asarray(a, F32) * (1 - w[:, None]) + np.asarray(b, F32) * w[:, None]


def flecks(p, scale, seed):
    """Soft spots between 0 and 1"""
    return step(-0.35, 0.55, drift(p, scale, seed) + 0.4 * drift(p, scale * 2.7, seed + 3))
