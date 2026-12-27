"""Shared toolkit for the soft figures. Runs inside Blender 5.3 (numpy, openvdb).

Bodies and clothes are sculpted as blended distance fields, so shoulders, cheeks
and folds flow into each other instead of meeting as separate primitives. The same
fields place hair, fur and seams on the surface and supply the contact shading.
"""

import math

import bpy
import numpy as np
import openvdb

F32 = np.float32
UP = np.array([0, 0, 1], F32)


def vec(*v):
    return np.array(v, F32)


def srgb(code):
    """Linear colour from a hex code."""
    v = np.array(list(bytes.fromhex(code)), F32) / 255
    return np.where(v <= 0.04045, v / 12.92, ((v + 0.055) / 1.055) ** 2.4).astype(F32)


def step(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def bell(x):
    return np.exp(-x * x)


def unit(v):
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)


# --- distance fields -------------------------------------------------------


def ball(p, c, r):
    return np.linalg.norm(p - vec(*c), axis=1) - r


def egg(p, c, r, turn=None):
    """Ellipsoid. `turn` is a 3x3 matrix whose rows are the local axes."""
    q = p - vec(*c)
    if turn is not None:
        q = q @ np.asarray(turn, F32).T
    r = vec(*r)
    k0 = np.linalg.norm(q / r, axis=1)
    k1 = np.linalg.norm(q / (r * r), axis=1)
    return k0 * (k0 - 1) / np.maximum(k1, 1e-6)


def rod(p, a, b, ra, rb=None):
    rb = ra if rb is None else rb
    a, b = vec(*a), vec(*b)
    d = b - a
    h = np.clip((p - a) @ d / (d @ d), 0, 1)
    return np.linalg.norm(p - a - h[:, None] * d, axis=1) - (ra + (rb - ra) * h)


def chain(p, points, radii, k=0.0):
    """Round rods through all the points."""
    d = None
    for i in range(len(points) - 1):
        e = rod(p, points[i], points[i + 1], radii[i], radii[i + 1])
        d = e if d is None else (join(d, e, k) if k else np.minimum(d, e))
    return d


def box(p, c, half, r=0.0):
    q = np.abs(p - vec(*c)) - (vec(*half) - r)
    return (
        np.linalg.norm(np.maximum(q, 0), axis=1) + np.minimum(q.max(axis=1), 0) - r
    )


def join(a, b, k):
    h = np.maximum(k - np.abs(a - b), 0) / k
    return np.minimum(a, b) - h * h * k * 0.25


def cut(a, b, k):
    """Remove b from a with a rounded edge."""
    return -join(-a, b, k)


def both(a, b, k):
    return -join(-a, -b, k)


def turned(angle_x=0.0, angle_y=0.0, angle_z=0.0):
    cx, sx = math.cos(angle_x), math.sin(angle_x)
    cy, sy = math.cos(angle_y), math.sin(angle_y)
    cz, sz = math.cos(angle_z), math.sin(angle_z)
    x = np.array([[1, 0, 0], [0, cx, -sx], [0, sx, cx]])
    y = np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]])
    z = np.array([[cz, -sz, 0], [sz, cz, 0], [0, 0, 1]])
    return (z @ y @ x).T.astype(F32)


def sample(f, p, block=400_000):
    p = np.asarray(p, F32)
    return np.concatenate(
        [f(p[i : i + block]) for i in range(0, len(p), block)] or [np.zeros(0, F32)]
    ).astype(F32)


def slope(f, p, e=0.0012):
    out = np.empty_like(p, dtype=F32)
    for i in range(3):
        d = np.zeros(3, F32)
        d[i] = e
        out[:, i] = sample(f, p + d) - sample(f, p - d)
    return out / (2 * e)


def settle(f, p, level=0.0, rounds=3, e=0.0012):
    """Move points onto the surface of a field."""
    p = np.array(p, F32)
    for _ in range(rounds):
        g = slope(f, p, e)
        g /= np.maximum((g * g).sum(1, keepdims=True), 0.2)
        p -= g * (sample(f, p) - level)[:, None]
    return p


def solid(f, lo, hi, cell, count=None, keep=None, k=6):
    """Mesh a field. Only blocks close to the surface get the full resolution."""
    lo, hi = vec(*lo), vec(*hi)
    c = cell * k
    n = np.ceil((hi - lo) / c).astype(int)
    axes = [lo[i] + (np.arange(n[i]) + 0.5) * c for i in range(3)]
    p = np.stack(np.meshgrid(*axes, indexing="ij"), -1).reshape(-1, 3)
    d = sample(f, p).reshape(n)
    far = c
    grid = np.where(d > 0, far, -far).astype(F32)
    for axis in range(3):
        grid = np.repeat(grid, k, axis)
    blocks = np.argwhere(np.abs(d) < c * 1.5)
    sub = np.stack(np.meshgrid(*[np.arange(k)] * 3, indexing="ij"), -1).reshape(-1, 3)
    index = (blocks[:, None] * k + sub[None]).reshape(-1, 3)
    values = sample(f, lo + (index + 0.5) * cell)
    grid[tuple(index.T)] = np.clip(values, -far, far)
    volume = openvdb.FloatGrid(far)
    volume.copyFromArray(grid)
    points, quads = volume.convertToQuads(0.0)
    v = (lo + (points + 0.5) * cell).astype(F32)
    t = np.concatenate([quads[:, [0, 1, 2]], quads[:, [0, 2, 3]]]).astype(np.int64)
    v = settle(f, v, rounds=1, e=cell)
    if count and count < len(t):
        v, t = reduce(v, t, count, keep)
        v = settle(f, v, rounds=2, e=cell)
    t = tidy(v, t)
    normal = unit(slope(f, v, max(cell, 0.0011)))
    face = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])
    if (face * normal[t].mean(1)).sum(1).mean() < 0:
        t = t[:, ::-1]
    return v, t, normal


def tidy(v, t):
    """Drop collapsed and doubled triangles."""
    size = np.linalg.norm(
        np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]]), axis=1
    )
    t = t[size > 1e-11]
    _, first = np.unique(np.sort(t, axis=1), axis=0, return_index=True)
    return t[np.sort(first)]


def raw_mesh(v, t, name="Rohling"):
    data = bpy.data.meshes.new(name)
    data.vertices.add(len(v))
    data.vertices.foreach_set("co", np.asarray(v, F32).ravel())
    data.loops.add(t.size)
    data.loops.foreach_set("vertex_index", t.ravel().astype(np.int32))
    data.polygons.add(len(t))
    data.polygons.foreach_set("loop_start", np.arange(0, t.size, 3, dtype=np.int32))
    data.update(calc_edges=True)
    return data


def reduce(v, t, count, keep=None):
    """Quadric reduction. `keep(points)` in 0..1 marks features that stay denser."""
    data = raw_mesh(v, t)
    obj = bpy.data.objects.new("Rohling", data)
    bpy.context.scene.collection.objects.link(obj)
    mod = obj.modifiers.new("Weniger", "DECIMATE")
    mod.ratio = count / len(t)
    if keep is not None:
        group = obj.vertex_groups.new(name="keep")
        level = np.round(np.clip(keep(v), 0, 1) * 20).astype(int)
        for value in np.unique(level):
            weight = 1 - 0.5 * value / 20
            group.add(np.flatnonzero(level == value).tolist(), weight, "REPLACE")
        mod.vertex_group = "keep"
        mod.vertex_group_factor = 0.01
    result = obj.evaluated_get(bpy.context.evaluated_depsgraph_get())
    mesh = result.to_mesh()
    mesh.calc_loop_triangles()
    vv = np.empty(len(mesh.vertices) * 3, F32)
    mesh.vertices.foreach_get("co", vv)
    tt = np.empty(len(mesh.loop_triangles) * 3, np.int32)
    mesh.loop_triangles.foreach_get("vertices", tt)
    result.to_mesh_clear()
    bpy.data.objects.remove(obj)
    bpy.data.meshes.remove(data)
    return vv.reshape(-1, 3), tt.reshape(-1, 3).astype(np.int64)


def shade(f, p, n, reach=0.07, strength=1.0):
    """Contact shading from the distance field itself."""
    total = np.zeros(len(p), F32)
    weight = 0.0
    for i in range(1, 6):
        h = reach * (i / 5) ** 1.6
        w = 0.72**i
        total += w * np.clip((h - sample(f, p + n * h)) / h, 0, 1)
        weight += w
    return 1 - strength * np.clip(total / weight, 0, 1)


# --- cloth ------------------------------------------------------------------


class Profile:
    """Smooth curve through a few measured heights."""

    def __init__(self, rows, soft=0.007):
        rows = np.array(rows, F32)
        self.z = np.arange(rows[0, 0] - 0.04, rows[-1, 0] + 0.04, 0.001)
        size = int(soft / 0.001 * 3)
        kernel = np.exp(-0.5 * (np.arange(-size, size + 1) / (soft / 0.001)) ** 2)
        kernel /= kernel.sum()
        self.rows = []
        for k in range(1, rows.shape[1]):
            raw = np.interp(self.z, rows[:, 0], rows[:, k])
            self.rows.append(np.convolve(np.pad(raw, size, "edge"), kernel, "valid"))

    def __call__(self, z):
        return [np.interp(z, self.z, r).astype(F32) for r in self.rows]


def column(p, profile, puff=0.0):
    """Distance to an upright oval body with a varying outline."""
    x, y, z = p.T
    a, b, *off = profile(z)
    yy = y - off[0] if off else y
    a, b = a + puff, b + puff
    k = np.sqrt((x / a) ** 2 + (yy / b) ** 2)
    g = np.sqrt((x / (a * a)) ** 2 + (yy / (b * b)) ** 2)
    return np.where(k > 1e-4, k * (k - 1) / np.maximum(g, 1e-4), -np.minimum(a, b)) * 0.92


def drift(p, scale, seed):
    """Slow irregular waves that keep folds from repeating."""
    x, y, z = (p * scale).T
    s = seed
    return (
        np.sin(1.3 * x + 0.7 * z + s)
        + np.sin(1.1 * y - 0.9 * x + 2.1 * s)
        + np.sin(1.7 * z + 0.6 * y + 0.4 * s)
    ) / 3


def crease(p, along, seed, scale=24):
    """Pinched folds that start and fade irregularly, as in thick soft cloth."""
    wave = np.sin(along + 2.6 * drift(p, scale, seed))
    fold = 1.15 - 2.0 * np.abs(wave) ** 1.6
    return fold * step(-0.75, 0.55, drift(p, scale * 0.85, seed + 4.3))


def around(*fields):
    """Union used for the contact shading of a complete outfit."""

    def f(p):
        d = fields[0](p)
        for g in fields[1:]:
            d = np.minimum(d, g(p))
        return d

    return f


def tinted(color, ao, warmth=(0.80, 0.94, 0.92)):
    color = np.asarray(color, F32)
    if color.ndim == 1:
        color = np.repeat(color[None], len(ao), 0)
    return color * (1 - (1 - ao[:, None]) * vec(*warmth))


# --- surfaces given directly as grids ---------------------------------------


def sheet(points, wrap=False):
    """Triangles and unit coordinates for a grid of points [rows][columns]."""
    h, w = points.shape[:2]
    i = np.arange(h * w).reshape(h, w)
    if wrap:
        i = np.concatenate([i, i[:, :1]], 1)
    a, b, c, d = i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]
    t = np.concatenate(
        [np.stack([a, b, c], -1).reshape(-1, 3), np.stack([a, c, d], -1).reshape(-1, 3)]
    )
    v = points.reshape(-1, 3).astype(F32)
    return v, tidy(v, t), facing(v, t)


def facing(v, t):
    n = np.zeros_like(v)
    face = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])
    for i in range(3):
        np.add.at(n, t[:, i], face)
    return unit(n)


def frames(path, hint=None):
    """Tangents and two stable normals along a path."""
    path = np.asarray(path, F32)
    d = unit(np.gradient(path, axis=0))
    if hint is None:
        hint = UP if abs(d[0, 2]) < 0.9 else vec(0, 1, 0)
    a = np.empty_like(d)
    last = np.asarray(hint, F32)
    for i, t in enumerate(d):
        last = last - t * (last @ t)
        last = last / max(np.linalg.norm(last), 1e-9)
        a[i] = last
    return d, a, np.cross(d, a)


def tube(path, radii, n=8, flat=1.0, hint=None):
    """Closed sweep. `flat` squeezes the profile along the hinted normal."""
    path = np.asarray(path, F32)
    radii = np.broadcast_to(np.asarray(radii, F32), len(path))
    _, a, b = frames(path, hint)
    angle = np.arange(n) * 2 * np.pi / n
    ring = (
        path[:, None]
        + (np.cos(angle)[None, :, None] * a[:, None] * flat + np.sin(angle)[None, :, None] * b[:, None])
        * radii[:, None, None]
    )
    v, t, _ = sheet(ring, wrap=True)
    m = len(v)
    v = np.concatenate([v, path[:1], path[-1:]])
    j = np.arange(n)
    nxt = (j + 1) % n
    end = (len(path) - 1) * n
    t = np.concatenate(
        [
            t,
            np.stack([np.full(n, m), nxt, j], 1),
            np.stack([np.full(n, m + 1), end + j, end + nxt], 1),
        ]
    )
    normal = facing(v, t)
    out = ((v[:m] - np.repeat(path, n, 0)) * normal[:m]).sum(1).mean()
    if out < 0:
        t, normal = t[:, ::-1], -normal
    return v, t, normal


def bezier(points, n=16):
    p, q, u, v = [vec(*x) for x in points]
    t = np.linspace(0, 1, n, dtype=F32)[:, None]
    return p * (1 - t) ** 3 + 3 * q * t * (1 - t) ** 2 + 3 * u * t**2 * (1 - t) + v * t**3


def spline(points, n):
    """Catmull-Rom through all the points with even spacing."""
    p = np.asarray(points, F32)
    p = np.concatenate([2 * p[:1] - p[1:2], p, 2 * p[-1:] - p[-2:-1]])
    out = []
    for i in range(1, len(p) - 2):
        t = np.linspace(0, 1, 24, endpoint=False, dtype=F32)[:, None]
        a, b, c, d = p[i - 1 : i + 3]
        out.append(
            0.5
            * (
                2 * b
                + (c - a) * t
                + (2 * a - 5 * b + 4 * c - d) * t**2
                + (3 * b - a - 3 * c + d) * t**3
            )
        )
    out = np.concatenate([*out, p[-2:-1]])
    return resample(out, n)


def resample(path, n):
    gap = np.linalg.norm(np.diff(path, axis=0), axis=1)
    s = np.concatenate([[0], np.cumsum(gap)])
    at = np.linspace(0, s[-1], n)
    return np.stack([np.interp(at, s, path[:, i]) for i in range(3)], 1).astype(F32)


def length(path):
    return float(np.linalg.norm(np.diff(path, axis=0), axis=1).sum())


def egg_mesh(c, r, n=12, rings=8):
    polar = np.linspace(0.001, np.pi - 0.001, rings)
    turn = np.arange(n) * 2 * np.pi / n
    d = np.stack(
        [np.sin(polar)[:, None] * np.cos(turn), np.sin(polar)[:, None] * np.sin(turn), np.cos(polar)[:, None] * np.ones(n)], -1
    )
    v, t, _ = sheet((d * vec(*r) + vec(*c)).astype(F32), wrap=True)
    normal = unit((v - vec(*c)) / vec(*r) ** 2)
    face = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])
    if (face * normal[t[:, 0]]).sum() < 0:
        t = t[:, ::-1]
    return v, t, normal


def pad(outline_, thick, rows=6):
    """A stuffed felt patch from a closed 2D outline."""
    c = outline_.mean(0)
    grid = []
    for k in range(rows + 1):
        f = k / rows
        scale = np.cos(f * np.pi / 2) ** 0.55 if k < rows else 0.0
        lift = np.sin(f * np.pi / 2) ** 0.6
        flat = c + (outline_ - c) * scale
        grid.append(np.concatenate([flat, np.full((len(flat), 1), lift * thick)], 1))
    return np.array(grid, F32)


# --- texture coordinates ------------------------------------------------------


def uv_box(v, t, size):
    """Fabric grain projected along the dominant axis of each triangle."""
    p = v[t]
    n = np.abs(np.cross(p[:, 1] - p[:, 0], p[:, 2] - p[:, 0]))
    axis = n.argmax(1)
    uv = np.empty((len(t), 3, 2), F32)
    for k, (i, j) in enumerate([(1, 2), (0, 2), (0, 1)]):
        m = axis == k
        uv[m, :, 0] = p[m][:, :, i] + 0.37 * k * size
        uv[m, :, 1] = p[m][:, :, j] + 0.61 * k * size
    return uv / size


def uv_round(v, t, size, axis_a, axis_b, radius, turns=None):
    """Cylindrical grain around an axis. The seam sits at the back."""
    a, b = vec(*axis_a), vec(*axis_b)
    d = unit(b - a)
    side = unit(np.cross(d, vec(0, 1, 0)))
    back = np.cross(side, d)
    if back[1] < 0:
        side, back = -side, -back
    q = v - a
    angle = np.arctan2(q @ side, -(q @ back))[t] / (2 * np.pi)
    wrap = angle.max(1) - angle.min(1) > 0.5
    angle[wrap] = np.where(angle[wrap] < 0, angle[wrap] + 1, angle[wrap])
    around = turns or max(1, round(2 * np.pi * radius / size))
    return np.stack([angle * around, (q @ d)[t] / size], -1).astype(F32)


# --- collected meshes ---------------------------------------------------------


class Figure:
    """Gathers parts with normals, colours, coordinates and joint weights."""

    def __init__(self):
        self.parts = []

    def add(self, shape, mat, color, weights, uv=None, size=0.12, normal=None):
        v, t, n = shape
        kept = tidy(v, t)
        if uv is not None and uv.ndim == 3 and len(kept) != len(t):
            raise ValueError("Tidy the triangles before unwrapping them")
        t = kept
        if normal is not None:
            n = normal
        color = np.asarray(color, F32)
        if color.ndim == 1:
            color = np.repeat(color[None], len(v), 0)
        if color.shape[1] == 3:
            color = np.concatenate([color, np.ones((len(v), 1), F32)], 1)
        if isinstance(weights, str):
            weights = {weights: np.ones(len(v), F32)}
        if uv is None:
            uv = uv_box(v, t, size)
        elif uv.shape[0] == len(v) and uv.ndim == 2:
            uv = uv[t]
        self.parts.append((v, t, n, mat, color, weights, uv))
        return v

    def mesh(self, name, key):
        count = sum(len(p[0]) for p in self.parts)
        start = 0
        faces, normals, slots, colors, uvs, points = [], [], [], [], [], []
        joints = {}
        mats = list(dict.fromkeys(p[3] for p in self.parts))
        for v, t, n, mat, color, weights, uv in self.parts:
            points.append(v)
            faces.append(t + start)
            normals.append(n)
            colors.append(color)
            uvs.append(uv.reshape(-1, 2))
            slots.append(np.full(len(t), mats.index(mat), np.int32))
            for joint, w in weights.items():
                w = np.broadcast_to(np.asarray(w, F32), len(v))
                joints.setdefault(joint, np.zeros(count, F32))[start : start + len(v)] = w
            start += len(v)
        t = np.concatenate(faces)
        data = raw_mesh(np.concatenate(points), t, name)
        for mat in mats:
            data.materials.append(mat)
        data.polygons.foreach_set("material_index", np.concatenate(slots))
        data.polygons.foreach_set("use_smooth", np.ones(len(t), bool))
        layer = data.uv_layers.new(name="Stoff")
        layer.data.foreach_set("uv", np.concatenate(uvs).ravel())
        tint = data.color_attributes.new(name="Farbe", type="BYTE_COLOR", domain="POINT")
        tint.data.foreach_set("color", np.concatenate(colors).ravel())
        data.color_attributes.active_color = tint
        data.normals_split_custom_set_from_vertices(np.concatenate(normals).tolist())
        data.update()
        obj = bpy.data.objects.new(name, data)
        bpy.context.scene.collection.objects.link(obj)
        obj["game_id"] = key
        total = np.maximum(sum(joints.values()), 1e-6)
        for joint, w in joints.items():
            group = obj.vertex_groups.new(name=joint)
            level = np.round(w / total * 200).astype(int)
            for value in np.unique(level[level > 0]):
                group.add(np.flatnonzero(level == value).tolist(), value / 200, "REPLACE")
        print(f"{name}: {len(t)} triangles, {count} vertices, {len(mats)} materials")
        return obj


def spread(v, t, value, rounds):
    """Relax a per-vertex value along the surface. Never leaks across a gap."""
    key = np.round(v * 20000).astype(np.int64)
    _, first, weld = np.unique(key, axis=0, return_index=True, return_inverse=True)
    weld = weld.ravel()
    e = np.concatenate([t[:, [0, 1]], t[:, [1, 2]], t[:, [2, 0]]])
    e = weld[e]
    e = np.concatenate([e, e[:, ::-1]])
    n = len(first)
    degree = np.maximum(np.bincount(e[:, 0], minlength=n), 1)
    x = value[first].astype(np.float64)
    for _ in range(rounds):
        x = 0.5 * x + 0.5 * np.bincount(e[:, 0], x[e[:, 1]], n) / degree
    return x[weld].astype(F32)


# --- stitches, hair and fur -----------------------------------------------------


def stitches(path, dash, gap, r, lift=None, n=4):
    """Short thread capsules along a path."""
    total = length(path)
    count = max(1, int(total / (dash + gap)))
    dense = resample(np.asarray(path, F32), count * 6 + 1)
    shapes = []
    use = max(3, round(6 * dash / (dash + gap)) + 1)
    for i in range(count):
        part = dense[i * 6 : i * 6 + use]
        bow = np.sin(np.linspace(0.12, np.pi - 0.12, use))
        shapes.append(tube(part, r * (0.45 + 0.55 * bow), n))
    return merge(shapes)


def merge(shapes):
    vs, ts, ns, start = [], [], [], 0
    for v, t, n in shapes:
        vs.append(v)
        ts.append(t + start)
        ns.append(n)
        start += len(v)
    return np.concatenate(vs), np.concatenate(ts), np.concatenate(ns)


def cards(paths, side, normal, width, column, columns, v0=0.0, v1=1.0, bow=0.0):
    """Batched ribbons. paths [count][steps][3], width [count][steps]."""
    count, steps = paths.shape[:2]
    lift = np.cross(side, unit(np.gradient(paths, axis=1)))
    lift = lift * np.sign((lift * normal).sum(-1, keepdims=True) + 1e-9)
    if bow:
        off = np.array([-1.0, 0.0, 1.0], F32)
    else:
        off = np.array([-1.0, 1.0], F32)
    k = len(off)
    p = paths[:, :, None] + side[:, :, None] * (off[:, None] * width[:, :, None, None])
    if bow:
        crown = (1 - off * off)[:, None]
        p = p + lift[:, :, None] * (crown * width[:, :, None, None] * bow)
    n = np.repeat(normal[:, :, None], k, 2)
    lean = off[:, None] * side[:, :, None] * 0.28
    n = unit(n + lean)
    u = (column[:, None, None] + (off * 0.5 + 0.5) * 0.94 + 0.03) / columns
    u = np.broadcast_to(u, (count, steps, k))
    s = np.linspace(v0, v1, steps, dtype=F32)[None, :, None]
    uv = np.stack([u, np.broadcast_to(1 - s, u.shape)], -1)
    i = np.arange(count * steps * k).reshape(count, steps, k)
    a, b, c, d = i[:, :-1, :-1], i[:, :-1, 1:], i[:, 1:, 1:], i[:, 1:, :-1]
    t = np.concatenate(
        [np.stack([a, b, c], -1).reshape(-1, 3), np.stack([a, c, d], -1).reshape(-1, 3)]
    )
    v = p.reshape(-1, 3).astype(F32)
    face = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])
    flip = (face * n.reshape(-1, 3)[t[:, 0]]).sum(1) < 0
    t[flip] = t[flip][:, ::-1]
    return (v, t, n.reshape(-1, 3).astype(F32)), uv.reshape(-1, 2).astype(F32)


# --- tileable textiles --------------------------------------------------------


def field(size, seed, blur):
    """Smooth periodic noise in 0..1 with features of about `blur` pixels."""
    rng = np.random.default_rng(seed)
    f = np.fft.rfftfreq(size)[None] ** 2 + np.fft.fftfreq(size)[:, None] ** 2
    spectrum = np.fft.rfft2(rng.normal(size=(size, size))) * np.exp(-f * (blur * 2.7) ** 2)
    out = np.fft.irfft2(spectrum, (size, size))
    out = (out - out.mean()) / out.std()
    return np.clip(0.5 + out * 0.21, 0, 1)


def soften(a, blur):
    size = a.shape[0]
    f = np.fft.rfftfreq(size)[None] ** 2 + np.fft.fftfreq(size)[:, None] ** 2
    return np.fft.irfft2(np.fft.rfft2(a) * np.exp(-f * (blur * 4.4) ** 2), a.shape)


def fibres(size, count, long, curl, thick, seed, angle=None, spread_angle=np.pi):
    """Height map of short curled threads lying across each other. Periodic."""
    rng = np.random.default_rng(seed)
    big = size * 2
    steps = max(6, int(long * 2 * 1.3))
    a = (rng.uniform(-1, 1, count) * spread_angle) + (0 if angle is None else angle)
    turn = rng.normal(0, curl, (count, 1)) / steps + rng.normal(0, curl * 0.6, (count, steps)) / steps**0.5 * 0.4
    a = a[:, None] + np.cumsum(np.broadcast_to(turn, (count, steps)), 1)
    hop = long * 2 / steps * rng.uniform(0.6, 1.25, (count, 1))
    x = rng.uniform(0, big, (count, 1)) + np.cumsum(np.cos(a) * hop, 1)
    y = rng.uniform(0, big, (count, 1)) + np.cumsum(np.sin(a) * hop, 1)
    level = rng.uniform(0.25, 1, (count, 1)) * np.sin(np.linspace(0.1, np.pi - 0.1, steps)) ** 0.5
    out = np.zeros((big, big), F32)
    r = max(1, int(math.ceil(thick * 2)))
    for oy in range(-r, r + 1):
        for ox in range(-r, r + 1):
            fall = math.exp(-(ox * ox + oy * oy) / (thick * thick * 2.2))
            if fall < 0.05:
                continue
            np.maximum.at(
                out,
                ((y + oy).astype(int) % big, (x + ox).astype(int) % big),
                (level * fall).astype(F32),
            )
    return out.reshape(size, 2, size, 2).mean((1, 3))


def relief(height, strength):
    """Tangent-space normal map from a periodic height map (v points up)."""
    dx = (np.roll(height, -1, 1) - np.roll(height, 1, 1)) * strength
    dy = (np.roll(height, -1, 0) - np.roll(height, 1, 0)) * strength
    n = unit(np.stack([-dx, -dy, np.ones_like(dx)], -1))
    return n * 0.5 + 0.5


def image(name, pixels, color=True):
    """Pack an array [row from below][column][1, 3 or 4] as a PNG."""
    pixels = np.asarray(pixels, F32)
    if pixels.ndim == 2:
        pixels = np.repeat(pixels[..., None], 3, 2)
    h, w, c = pixels.shape
    if c == 3:
        pixels = np.concatenate([pixels, np.ones((h, w, 1), F32)], 2)
    img = bpy.data.images.new(name, w, h, alpha=c == 4)
    img.colorspace_settings.name = "sRGB" if color else "Non-Color"
    img.file_format = "PNG"
    img.pixels.foreach_set(np.clip(pixels, 0, 1).ravel())
    img.update()
    img.pack()
    return img


def tone(height, low, high, mottle=None, amount=0.0):
    """Lift the threads and keep the gaps between them darker."""
    a, b = np.quantile(height, [0.02, 0.98])
    h = np.clip((height - a) / (b - a), 0, 1)
    out = low + (high - low) * h
    if mottle is not None:
        out = out * (1 - amount + 2 * amount * mottle)
    return out


def paint(name, albedo=None, normal=None, roughness=0.9, depth=1.0, cutout=None, blend=False):
    """Material whose colour is the vertex colour times a neutral textile."""
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    tree = mat.node_tree
    nodes, links = tree.nodes, tree.links
    shader = nodes.get("Principled BSDF")
    shader.inputs["Roughness"].default_value = roughness
    shader.inputs["Metallic"].default_value = 0.0
    tint = nodes.new("ShaderNodeVertexColor")
    tint.layer_name = "Farbe"
    if albedo is None:
        links.new(tint.outputs["Color"], shader.inputs["Base Color"])
    else:
        tex = nodes.new("ShaderNodeTexImage")
        tex.image = albedo
        mix = nodes.new("ShaderNodeMix")
        mix.data_type, mix.blend_type = "RGBA", "MULTIPLY"
        mix.inputs["Factor"].default_value = 1.0
        links.new(tex.outputs["Color"], mix.inputs[6])
        links.new(tint.outputs["Color"], mix.inputs[7])
        links.new(mix.outputs[2], shader.inputs["Base Color"])
        if cutout is not None:
            clip = nodes.new("ShaderNodeMath")
            clip.operation = "GREATER_THAN"
            clip.inputs[1].default_value = cutout
            links.new(tex.outputs["Alpha"], clip.inputs[0])
            links.new(clip.outputs[0], shader.inputs["Alpha"])
        elif blend:
            links.new(tex.outputs["Alpha"], shader.inputs["Alpha"])
            mat.surface_render_method = "BLENDED"
    if normal is not None:
        tex = nodes.new("ShaderNodeTexImage")
        tex.image = normal
        bump = nodes.new("ShaderNodeNormalMap")
        bump.inputs["Strength"].default_value = depth
        links.new(tex.outputs["Color"], bump.inputs["Color"])
        links.new(bump.outputs["Normal"], shader.inputs["Normal"])
    mat.use_backface_culling = cutout is None and not blend
    return mat


def fleece():
    """Brushed hoodie fleece. Lumpy pile with loose curled threads."""
    pile = fibres(512, 9000, 15, 2.6, 0.9, 11) * 0.62 + field(512, 5, 7) * 0.62
    fine = fibres(512, 9000, 8, 1.8, 0.55, 12)
    h = pile + 0.36 * fine
    return (
        image("Fleece", tone(h, 0.80, 1.0, field(512, 6, 26), 0.05)),
        image("Fleece Relief", relief(soften(h, 0.55), 2.7), False),
    )


def felt():
    """Pressed wool felt with fine crossing hairs."""
    h = fibres(512, 15000, 13, 0.9, 0.5, 21) + 0.33 * field(512, 22, 4)
    return (
        image("Filz", tone(h, 0.80, 1.0, field(512, 23, 21), 0.045)),
        image("Filz Relief", relief(soften(h, 0.5), 1.5), False),
    )


def herringbone():
    """Woven scarf wool. One tile holds two mirrored columns of twill."""
    size = 512
    y, x = np.mgrid[0:size, 0:size].astype(F32) / size
    column = np.floor(x * 4)
    inside = x * 4 - column
    slant = np.where(column % 2 == 0, inside, 1 - inside)
    phase = y * 13 + slant * 3.2 + column * 0.5
    wave = 0.5 + 0.5 * np.cos(phase * 2 * np.pi)
    thread = step(0.30, 0.62, wave)
    fuzz = fibres(size, 7000, 10, 1.2, 0.5, 31)
    ridge = 0.75 * thread + 0.35 * fuzz
    edge = 1 - 0.10 * bell((np.abs(inside - 0.5) - 0.5) / 0.05)
    color = (0.24 + 0.76 * thread) * (0.84 + 0.16 * fuzz / fuzz.max()) * edge
    return (
        image("Fischgrat", color),
        image("Fischgrat Relief", relief(soften(ridge * edge, 0.7), 3.2), False),
    )


def strands(columns=8, seed=41):
    """Hair locks for the cards. Alpha thins out towards the tips."""
    w, h = 1024, 1024
    rng = np.random.default_rng(seed)
    cell = w // columns
    light = np.zeros((h, w), F32)
    height = np.zeros((h, w), F32)
    alpha = np.zeros((h, w), F32)
    y = np.linspace(0, 1, h, dtype=F32)  # 0 at the tip (bottom row), 1 at the root
    rows = np.arange(h)
    for c in range(columns):
        thin = c >= columns - 2
        count = 26 if thin else 78
        order = rng.permutation(count)
        for i in order:
            base = rng.uniform(0.07, 0.93)
            base = 0.5 + (base - 0.5) * (1 if not thin else 0.93)
            wave = rng.uniform(0.004, 0.022) * np.sin(y * rng.uniform(3, 9) + rng.uniform(0, 6.3))
            pull = 0.5 + (base - 0.5) * (0.42 + 0.58 * step(0.0, 0.55, y))
            center = (c + np.clip(pull + wave, 0.03, 0.97)) * cell
            start = rng.beta(1.3, 3.2) * 0.62
            stop = 1.0 if rng.random() < 0.8 else rng.uniform(0.86, 1)
            taper = step(start, start + 0.22, y) * (1 - step(stop - 0.03, stop + 0.001, y) * (stop < 1))
            thick = rng.uniform(0.8, 1.9) * (0.35 + 0.65 * taper)
            tone_ = rng.uniform(0.44, 1.0)
            z = rng.uniform(0.2, 1)
            for o in range(-3, 4):
                fall = np.exp(-((o / np.maximum(thick, 0.3)) ** 2))
                px = np.clip((center + o).astype(int), c * cell + 1, (c + 1) * cell - 2)
                value = z * fall * (taper > 0.02)
                m = value > height[rows, px]
                height[rows[m], px[m]] = value[m]
                light[rows[m], px[m]] = tone_ * (0.78 + 0.22 * fall[m])
                alpha[rows, px] = np.maximum(alpha[rows, px], fall * step(0.0, 0.5, taper))
    # Bleed the tones sideways so that smaller mip levels stay brown.
    for _ in range(5):
        empty = light == 0
        near = np.maximum(np.roll(light, 1, 1), np.roll(light, -1, 1))
        light = np.where(empty, near, light)
    light[light == 0] = 0.6
    rgba = np.stack([light, light, light, alpha], -1)
    n = relief(height, 1.35)
    return image("Strähnen", rgba), image("Strähnen Relief", n, False)


def tufts(columns=8, seed=61):
    """Curly plush clumps for Ina's coat."""
    w = h = 1024
    rng = np.random.default_rng(seed)
    cell = w // columns
    light = np.zeros((h, w), F32)
    height = np.zeros((h, w), F32)
    alpha = np.zeros((h, w), F32)
    y = np.linspace(0, 1, h, dtype=F32)
    rows = np.arange(h)
    for c in range(columns):
        sway = rng.uniform(-1, 1)
        for _ in range(58):
            root = rng.uniform(0.10, 0.90)
            tip = 0.5 + 0.17 * sway + (root - 0.5) * rng.uniform(0.25, 0.95)
            s = 1 - y
            lean = root + (tip - root) * s**1.4
            wave = 0.045 * np.sin(s * 5.2 + sway * 3 + root * 2.0) * s
            curl = rng.uniform(0.004, 0.018) * np.sin(s * rng.uniform(8, 15) + rng.uniform(0, 6.3)) * s
            center = (c + np.clip(lean + wave + curl, 0.03, 0.97)) * cell
            reach = 1 - abs(root - 0.5) * rng.uniform(0.5, 1.15) - rng.uniform(0, 0.34)
            taper = 1 - step(reach - 0.3, reach, s)
            thick = rng.uniform(1.3, 2.7) * (0.3 + 0.7 * taper)
            tone_ = rng.uniform(0.74, 1.0)
            z = rng.uniform(0.2, 1)
            for o in range(-4, 5):
                fall = np.exp(-((o / np.maximum(thick, 0.3)) ** 2))
                px = np.clip((center + o).astype(int), c * cell + 1, (c + 1) * cell - 2)
                value = z * fall * (taper > 0.02)
                m = value > height[rows, px]
                height[rows[m], px[m]] = value[m]
                light[rows[m], px[m]] = tone_ * (0.80 + 0.20 * fall[m])
                alpha[rows, px] = np.maximum(alpha[rows, px], fall * step(0.0, 0.5, taper))
    for _ in range(5):
        near = np.maximum(np.roll(light, 1, 1), np.roll(light, -1, 1))
        light = np.where(light == 0, near, light)
    light[light == 0] = 0.75
    s = (1 - y)[:, None]
    light = light * (0.66 + 0.34 * step(0.0, 0.6, s))
    rgba = np.stack([light, light, light, alpha], -1)
    return image("Flor", rgba), image("Flor Relief", relief(height, 1.1), False)
