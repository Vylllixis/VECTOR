"""Modèle 3D de la Razer Wolverine V4 Pro, construit par Blender puis exporté en GLB.

Usage : blender -b --factory-startup -P construire.py -- <sortie.glb> [dossier de rendus]

Aucune image, aucun fichier et aucun logo de Razer ou de Microsoft n'est utilisé : les marquages sont
propres à VECTOR. Les cotes ci-dessous ont été relevées à l'œil et à la règle sur la photo de face du
fabricant (401 px pour 156,7 mm), les profondeurs sont estimées sur des vues de côté et de dos.
Repère : X à droite, Y vers la prise USB, Z vers le joueur, en mm.

Principe : chaque pièce est un volume implicite (distance signée) évalué par numpy, maillé par
« surface nets », allégé par Blender, puis habillé des normales exactes du volume.
Couleurs de sommet : R = occlusion ambiante, V = grip texturé (ou V sombre du bouton central).
"""
import json
import math
import struct
import sys

import bmesh
import bpy
import numpy as np

S = 0.3908
ARGS = sys.argv[sys.argv.index("--") + 1:]


def mm(u, v):
    return ((u - 250) * S, (249 - v) * S)


# --- Cotes relevées (pixels de la photo de face, moitié gauche, symétrisée) ---------------------
EDGE_TOP = [(250, 123.5), (232, 123.8), (206, 125.5), (180, 128), (152, 132.3), (128, 139), (108, 149), (98, 157)]
# Relevé au demi-pixel près : un polynôme pair en retire le bruit, sinon la tranche reflète des facettes.
_x = np.array([p[0] - 250 for p in EDGE_TOP], float)
_fit = np.polyfit((_x / 152) ** 2, [p[1] for p in EDGE_TOP], 3)
EDGE_TOP = [(250 + x, float(np.polyval(_fit, (x / 152) ** 2))) for x in np.linspace(0, -152, 17)]
EDGE_SIDE = [(93, 163), (89, 171), (84, 186), (78, 202), (73, 218), (68, 234), (63, 250), (59, 266), (56, 282),
             (53, 298), (51, 314), (50, 328), (51, 341), (54, 354), (60, 366), (70, 376), (84, 382.5), (100, 384.5),
             (114, 381.5), (127, 374), (139, 362), (148, 350), (157, 338), (165, 329.5), (176, 322), (190, 317.8),
             (210, 316), (250, 315.5)]
SEAM = [(96.5, 160), (94.5, 176), (91, 196), (86, 222), (82, 246), (80.5, 264), (81, 277), (85, 288), (95, 299),
        (112, 310), (136, 321.5), (163, 334)]
STICK_L, STICK_R, DPAD = mm(139.4, 206), mm(309.8, 267.4), mm(192, 267)
FACE = {"A": mm(362, 232.8), "B": mm(389, 206), "X": mm(335.3, 206), "Y": mm(362, 179.2)}
VIEW, MENU = mm(212.6, 181.6), mm(289, 181.6)
CENTRE, LED = mm(250.6, 149.7), mm(250.6, 171)
SHARE, PROFILE = mm(250.8, 243.8), mm(250.8, 267.2)


def catmull(pts, closed=False, k=8):
    p = np.array(pts, float)
    n = len(p)
    out = []
    for i in range(n if closed else n - 1):
        a, b, c, d = (p[(i + j) % n] if closed else p[min(max(i + j, 0), n - 1)] for j in (-1, 0, 1, 2))
        for t in np.arange(k) / k:
            out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3))
    if not closed:
        out.append(p[-1])
    return np.array(out)


def smooth(e0, e1, x):
    t = np.clip((x - e0) / (e1 - e0), 0, 1)
    return t * t * (3 - 2 * t)


def mix(a, b, t):
    return a + (b - a) * t


def seg_dist(x, y, pts, closed=False):
    """Distance non signée à une ligne brisée ; x et y sont des tableaux de même forme."""
    q = np.asarray(pts, float)
    ends = np.roll(q, -1, 0) if closed else q[1:]
    best = np.full(np.broadcast(x, y).shape, 1e9, np.float32)
    for (ax, ay), (bx, by) in zip(q, ends):
        vx, vy = bx - ax, by - ay
        t = np.clip(((x - ax) * vx + (y - ay) * vy) / max(vx * vx + vy * vy, 1e-12), 0, 1)
        best = np.minimum(best, (x - ax - t * vx) ** 2 + (y - ay - t * vy) ** 2)
    return np.sqrt(best)


def poly_sdf(x, y, pts):
    q = np.asarray(pts, float)
    ins = np.zeros(np.broadcast(x, y).shape, bool)
    for (ax, ay), (bx, by) in zip(q, np.roll(q, -1, 0)):
        if ay == by:
            continue
        ins ^= ((ay > y) != (by > y)) & (x < (bx - ax) * (y - ay) / (by - ay) + ax)
    d = seg_dist(x, y, q, True)
    return np.where(ins, -d, d)


def rmax(a, b, r):
    """Intersection à arête arrondie de rayon r."""
    return np.minimum(np.maximum(a, b), -r) + np.hypot(np.maximum(a + r, 0), np.maximum(b + r, 0))


def smin(a, b, k):
    h = np.clip(0.5 + 0.5 * (b - a) / k, 0, 1)
    return mix(b, a, h) - k * h * (1 - h)


# --- Maillage --------------------------------------------------------------------------------
class Volume:
    def __init__(self, f, lo, hi, h):
        self.lo, self.h = np.array(lo, float), h
        n = np.ceil((np.array(hi) - lo) / h).astype(int) + 1
        ax = [np.float32(lo[i] + np.arange(n[i]) * h) for i in range(3)]
        self.F = np.asarray(f(ax[0][:, None, None], ax[1][None, :, None], ax[2][None, None, :]), np.float32)
        self.F = np.broadcast_to(self.F, n).copy()

    def grad(self, p):
        """Normale unitaire du volume aux points donnés (différences centrées, interpolation trilinéaire)."""
        out = np.zeros((len(p), 3))
        for a in range(3):
            e = np.zeros(3)
            e[a] = 1.1 * self.h
            out[:, a] = self.at(p + e) - self.at(p - e)
        return out / np.maximum(np.linalg.norm(out, axis=1, keepdims=True), 1e-9)

    def at(self, p):
        g = np.clip((p - self.lo) / self.h, 0, np.array(self.F.shape) - 1.001)
        i = g.astype(int)
        f = g - i
        r = 0
        for c in range(8):
            o = [(c >> k) & 1 for k in range(3)]
            w = np.prod([f[:, k] if o[k] else 1 - f[:, k] for k in range(3)], axis=0)
            r = r + w * self.F[i[:, 0] + o[0], i[:, 1] + o[1], i[:, 2] + o[2]]
        return r

    def surface(self, axis, sign, a, b):
        """Surface la plus extérieure vue le long d'un axe, aux coordonnées (a, b) des deux autres axes."""
        n = self.F.shape[axis]
        t = self.lo[axis] + np.arange(n) * self.h
        p = np.empty((len(a) * n, 3))
        o = [i for i in range(3) if i != axis]
        p[:, axis] = np.tile(t, len(a))
        p[:, o[0]], p[:, o[1]] = np.repeat(a, n), np.repeat(b, n)
        v = self.at(p).reshape(len(a), n)
        if sign > 0:
            v, t = v[:, ::-1], t[::-1]
        i = np.maximum(np.argmax(v < 0, axis=1), 1)
        k = np.arange(len(a))
        v0, v1 = v[k, i - 1], v[k, i]
        return t[i - 1] + (t[i] - t[i - 1]) * v0 / np.where(v0 == v1, 1, v0 - v1)

    def mesh(self):
        F = self.F
        neg = F < 0
        c = [neg[(slice(None, -1) if not k & 1 else slice(1, None)), (slice(None, -1) if not k & 2 else slice(1, None)),
                 (slice(None, -1) if not k & 4 else slice(1, None))] for k in range(8)]
        act = np.logical_or.reduce(c) & ~np.logical_and.reduce(c)
        idx = np.argwhere(act)
        num = np.full(act.shape, -1, np.int32)
        num[act] = np.arange(len(idx))
        corner = np.array([[(k >> b) & 1 for b in range(3)] for k in range(8)])
        val = np.stack([F[tuple((idx + corner[k]).T)] for k in range(8)], 1)
        pos, cnt = np.zeros((len(idx), 3)), np.zeros(len(idx))
        for a in range(8):
            for b in range(a + 1, 8):
                if bin(a ^ b).count("1") != 1:
                    continue
                hit = (val[:, a] < 0) != (val[:, b] < 0)
                t = val[hit, a] / (val[hit, a] - val[hit, b])
                pos[hit] += corner[a] + t[:, None] * (corner[b] - corner[a])
                cnt[hit] += 1
        v = (idx + pos / cnt[:, None]) * self.h + self.lo
        quads = []
        for a in range(3):
            u, w = (a + 1) % 3, (a + 2) % 3
            s0, s1 = [slice(None)] * 3, [slice(None)] * 3
            s0[a], s1[a] = slice(None, -1), slice(1, None)
            n0, n1 = neg[tuple(s0)], neg[tuple(s1)]
            e = np.argwhere(n0 != n1)
            e = e[(e[:, u] > 0) & (e[:, w] > 0) & (e[:, u] < num.shape[u]) & (e[:, w] < num.shape[w])]
            flip = n0[tuple(e.T)]
            q = []
            for du, dw in ((1, 1), (0, 1), (0, 0), (1, 0)):
                p = e.copy()
                p[:, u] -= du
                p[:, w] -= dw
                q.append(num[tuple(p.T)])
            q = np.stack(q, 1)
            q[~flip] = q[~flip][:, ::-1]
            quads.append(q)
        return v, np.concatenate(quads)


MATERIALS = {}
VOLUMES = {}


def material(name, color, rough, metal=0.0, coat=0.0, emit=0.0):
    if name not in MATERIALS:
        m = MATERIALS[name] = bpy.data.materials.new(name)
        m.use_nodes = True
        b = m.node_tree.nodes["Principled BSDF"]
        b.inputs["Base Color"].default_value = (*color, 1)
        b.inputs["Roughness"].default_value = rough
        b.inputs["Metallic"].default_value = metal
        b.inputs["Coat Weight"].default_value = coat
        if emit:
            b.inputs["Emission Color"].default_value = (*color, 1)
            b.inputs["Emission Strength"].default_value = emit
    return MATERIALS[name]


def plastic():
    return material("plastique", (0.018, 0.019, 0.022), 0.52)


def gloss():
    return material("brillant", (0.006, 0.006, 0.007), 0.08, coat=0.6)


def relax(me, n, rounds):
    """Moyenne les normales entre voisins presque parallèles : efface les facettes des contours relevés, garde les arêtes."""
    e = np.empty(len(me.edges) * 2, np.int32)
    me.edges.foreach_get("vertices", e)
    a, b = e.reshape(-1, 2).T
    n = np.array(n, float)
    n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-9)
    for _ in range(rounds):
        w = np.exp(-(1 - np.einsum("ij,ij->i", n[a], n[b])) / 0.003)[:, None]
        s = n.copy()
        for c in range(3):
            s[:, c] += np.bincount(a, (w * n[b])[:, c], len(n)) + np.bincount(b, (w * n[a])[:, c], len(n))
        n = s / np.maximum(np.linalg.norm(s, axis=1, keepdims=True), 1e-9)
    return n


def refine(me, longest):
    """Coupe les longues arêtes laissées sur les surfaces planes : une ombre par sommet s'y étalerait."""
    bm = bmesh.new()
    bm.from_mesh(me)
    for _ in range(4):
        long = [e for e in bm.edges if e.calc_length() > longest]
        if not long:
            break
        bmesh.ops.subdivide_edges(bm, edges=long, cuts=1)
        bmesh.ops.triangulate(bm, faces=[f for f in bm.faces if len(f.verts) > 3])
    bm.to_mesh(me)
    bm.free()


def add(name, v, faces, mat, pivot=(0, 0, 0), normals=None, vol=None, tris=None, masks=None, parent=None):
    """Crée l'objet, l'allège au besoin et lui pose des normales lisses. `masks(p)` renvoie la voie verte."""
    pivot = np.array(pivot, float)
    me = bpy.data.meshes.new(name)
    me.from_pydata((np.asarray(v) - pivot).tolist(), [], [list(map(int, f)) for f in faces])
    ob = bpy.data.objects.new(name, me)
    ob.location = pivot
    bpy.context.collection.objects.link(ob)
    if tris:
        m = ob.modifiers.new("d", "DECIMATE")
        m.ratio = min(1, tris / (2 * len(faces)))
        m.use_collapse_triangulate = True
        bpy.context.view_layer.objects.active = ob
        bpy.ops.object.modifier_apply(modifier="d")
        refine(ob.data, 2.6)
    me = ob.data
    me.shade_smooth()
    p = np.empty(len(me.vertices) * 3, np.float32)
    me.vertices.foreach_get("co", p)
    p = p.reshape(-1, 3) + pivot
    if vol is not None:
        normals = relax(me, vol.grad(p), 40 if name == "corps" else 12)
    if normals is not None:
        me.normals_split_custom_set_from_vertices(np.asarray(normals, float).tolist())
    a = me.attributes.new("masque", "FLOAT", "POINT")
    a.data.foreach_set("value", np.asarray(masks(p) if masks else np.zeros(len(p)), np.float32))
    me.materials.append(mat)
    if parent:
        ob.parent = parent
        ob.location = pivot - np.array(parent["pivot"])
    ob["pivot"] = [float(c) for c in pivot]
    return ob


def solid(name, f, lo, hi, h, mat, tris, **k):
    vol = Volume(f, lo, hi, h)
    v, q = vol.mesh()
    VOLUMES[name] = vol
    ob = add(name, v, q, mat, vol=vol, tris=tris, **k)
    print(f"{name:14} {len(ob.data.vertices):7} sommets")
    return ob


def lathe(name, prof, at, mat, n=96, bump=None, **k):
    """Solide de révolution. `prof` : liste (r, z). `bump(theta, i)` déplace le rayon."""
    p = np.array(prof, float)
    th = np.arange(n) * math.tau / n
    r = np.repeat(p[:, 0][:, None], n, 1)
    z = np.repeat(p[:, 1][:, None], n, 1)
    if bump is not None:
        dr, dz = bump(th[None, :], p[:, 0][:, None], p[:, 1][:, None])
        r, z = r + dr, z + dz
    v = np.stack([r * np.cos(th) + at[0], r * np.sin(th) + at[1], z], 2).reshape(-1, 3)
    m = len(p)
    i, j = np.meshgrid(np.arange(m - 1), np.arange(n), indexing="ij")
    a, b = i * n + j, i * n + (j + 1) % n
    return add(name, v, np.stack([a, b, b + n, a + n], 2).reshape(-1, 4), mat, **k)


# --- Gravures : lettres au trait, tracées ici (aucune police embarquée) ----------------------------
def arc(cx, cy, rx, ry, a0, a1, n=8):
    t = np.radians(np.linspace(a0, a1, n + 1))
    return [(cx + rx * math.cos(q), cy + ry * math.sin(q)) for q in t]


G = {
    "A": [[(0, 0), (.5, 1), (1, 0)], [(.2, .36), (.8, .36)]],
    "B": [[(0, 0), (0, 1), (.55, 1), *arc(.55, .76, .32, .24, 90, -90), (0, .52)], [(.55, .52), *arc(.6, .26, .36, .26, 90, -90), (0, 0)]],
    "X": [[(0, 0), (.95, 1)], [(0, 1), (.95, 0)]],
    "Y": [[(0, 1), (.5, .5), (1, 1)], [(.5, .5), (.5, 0)]],
    "R": [[(0, 0), (0, 1), (.55, 1), *arc(.55, .74, .32, .26, 90, -90), (0, .48)], [(.45, .48), (.88, 0)]],
    "L": [[(0, 1), (0, 0), (.75, 0)]],
    "C": [arc(.45, .5, .45, .5, 50, 310, 14)],
    "T": [[(0, 1), (.9, 1)], [(.45, 1), (.45, 0)]],
    "M": [[(0, 0), (0, 1), (.5, .35), (1, 1), (1, 0)]],
    "W": [[(0, 1), (.25, 0), (.55, .8), (.85, 0), (1.1, 1)]],
    "O": [arc(.45, .5, .45, .5, 0, 360, 16)],
    "V": [[(0, 1), (.45, 0), (.9, 1)]],
    "E": [[(.75, 1), (0, 1), (0, 0), (.75, 0)], [(0, .5), (.65, .5)]],
    "I": [[(.1, 0), (.1, 1)]],
    "N": [[(0, 0), (0, 1), (.85, 0), (.85, 1)]],
    "P": [[(0, 0), (0, 1), (.55, 1), *arc(.55, .74, .32, .26, 90, -90), (0, .48)]],
    "Z": [[(0, 1), (.85, 1), (0, 0), (.85, 0)]],
    "1": [[(.1, .8), (.4, 1), (.4, 0)]],
    "2": [[*arc(.4, .7, .38, .3, 170, -20), (0, 0), (.8, 0)]],
    "0": [arc(.4, .5, .4, .5, 0, 360, 16)],
    "-": [[(.05, .45), (.55, .45)]],
    "3": [[*arc(.38, .75, .34, .25, 150, -90)], [*arc(.38, .25, .38, .25, 90, -150)]],
    "4": [[(.62, 0), (.62, 1), (0, .3), (.85, .3)]],
    "5": [[(.75, 1), (.1, 1), (.05, .55), *arc(.38, .32, .38, .32, 110, -150)]],
    "6": [[(.6, 1), *arc(.4, .31, .38, .31, 150, 510, 16)]],
    " ": [],
}


def strokes(text, size, at=(0, 0), track=.38):
    adv = [max([x for s in G[c] for x, _ in s], default=.4) for c in text]
    total = sum(adv) + track * (len(text) - 1)
    x, out = -total / 2, []
    for c, w in zip(text, adv):
        out += [[(at[0] + (x + a) * size, at[1] + (b - .5) * size) for a, b in s] for s in G[c]]
        x += w + track
    return out


# --- Corps ------------------------------------------------------------------------------------
def mirrored(pts):
    left = [mm(*p) for p in pts]
    return left + [(-x, y) for x, y in reversed(left[:-1])]


half = [mm(*p) for p in EDGE_TOP[1:] + EDGE_SIDE]
OUTLINE = catmull([mm(*EDGE_TOP[0])] + half + [(-x, y) for x, y in reversed(half[:-1])], True, 24)
TOP = catmull(list(reversed([(-x, y) for x, y in [mm(*p) for p in EDGE_TOP[1:]]])) + [mm(*p) for p in EDGE_TOP], k=24)
SEAM_L = catmull([mm(*p) for p in SEAM])
SEAM_R = SEAM_L * [-1, 1]


def top_y(x):
    """Ordonnée du bord supérieur de la plaque."""
    o = np.argsort(TOP[:, 0])
    return np.interp(x, TOP[o, 0], TOP[o, 1])


def rad(x, y, c):
    return np.hypot(x - c[0], y - c[1])


def face_z(x, y, collars=True):
    """Altitude de la face avant."""
    ax = np.abs(x)
    lat = smooth(16, 46, ax)
    z = 0.6 - 0.00075 * x**2 - 0.0008 * (y - 5) ** 2 - lat * 14 * np.clip((10 - y) / 64, 0, 1.2) ** 2.1
    if collars:
        for c in (STICK_L, STICK_R):
            z = z + 2.3 * smooth(15.6, 12.9, rad(x, y, c))
        z = z + 1.1 * smooth(15.6, 14.4, rad(x, y, DPAD))
    return z


def back_z(x, y):
    lat = smooth(6, 52, np.abs(x))
    return -26.0 + 0.0008 * x**2 * (1 - lat) - lat * 13.5 * smooth(20, -24, y)


def grip_line(y):
    """Abscisse du joint entre le panneau arrière et les poignées texturées."""
    return np.interp(y, [-34, -20, 0, 20, 40], [32.5, 33.5, 36, 39.5, 43.5])


def pill(x, y, c, w, h):
    return np.hypot(np.maximum(np.abs(x - c[0]) - (w - h) / 2, 0), y - c[1]) - h / 2


PADDLES = {"M4": (34.5, 1.5), "M6": (32.5, -13.5)}
PADDLE_ANGLE = math.radians(-16)


def paddle_uv(x, y, c, s):
    u, v = s * x - c[0], y - c[1]
    ca, sa = math.cos(PADDLE_ANGLE), math.sin(PADDLE_ANGLE)
    return u * ca + v * sa, -u * sa + v * ca


def body(x, y, z):
    X, Y = x[:, :, 0], y[:, :, 0]
    X, Y = np.broadcast_arrays(X, Y)
    ds = poly_sdf(X, Y, OUTLINE)
    lat = smooth(20, 44, np.abs(X))
    near_top = smooth(9, 3, seg_dist(X, Y, TOP))
    r = mix(mix(8.0, 10.5, lat), 14.2, lat * smooth(8, -26, Y))
    r = mix(r, 2.0, near_top)
    T0, T, B = face_z(X, Y, False), face_z(X, Y), back_z(X, Y)
    e = lambda a: a[:, :, None]
    mid, hlf = (T0 + B) / 2, (T0 - B) / 2
    r = np.minimum(r, hlf - 0.5)
    f = rmax(e(ds), np.abs(z - e(mid)) - e(hlf), e(r))
    # Collerettes des sticks et de la croix, posées sur la face.
    col = np.maximum(z - e(T), np.maximum(e(T0) - 3 - z, e(np.minimum(np.minimum(rad(X, Y, STICK_L), rad(X, Y, STICK_R)), rad(X, Y, DPAD)) - 16)))
    f = np.minimum(f, col)
    up = smooth(-1.5, 1.5, z - e(mid))
    # Joint de la plaque magnétique : gorge large garnie d'un jonc noir brillant.
    seam = np.minimum(seg_dist(X, Y, SEAM_L), seg_dist(X, Y, SEAM_R))
    f = f + 1.25 * e(1 - smooth(0.5, 1.15, seam)) * up
    # Tranche supérieure : ombre sous la plaque et joint de coque à mi-hauteur.
    wall = e(near_top)
    wall = wall * smooth(57, 55, np.abs(x))
    f = f + wall * (0.9 * (1 - smooth(0.25, 0.6, np.abs(z + 3.4))) + 0.35 * (1 - smooth(0.12, 0.4, np.abs(z + 14.2))))
    # Poignées : joint avec le panneau arrière, puis avec la coque avant.
    gl = np.abs(X) - grip_line(Y)
    low = e(smooth(30, 26, Y))  # les joints s'arrêtent avant les gâchettes
    f = f + (1 - up) * 0.5 * e(1 - smooth(0.2, 0.6, np.abs(gl)))
    f = f + low * e(smooth(0, 1, gl)) * 0.45 * (1 - smooth(0.2, 0.6, np.abs(z - e(mid) - 1)))
    # Logements.
    cut = lambda d, bottom: np.maximum(e(d), e(T) + bottom - z)
    holes = [cut(np.minimum(rad(X, Y, STICK_L), rad(X, Y, STICK_R)) - 11.9, -9), cut(rad(X, Y, DPAD) - 13.95, -4.5)]
    small = np.minimum.reduce([rad(X, Y, c) - 5.45 for c in FACE.values()] + [rad(X, Y, c) - 3.4 for c in (VIEW, MENU)]
                              + [rad(X, Y, CENTRE) - 5.45, pill(X, Y, SHARE, 8.4, 4.9), pill(X, Y, PROFILE, 8.4, 4.9), pill(X, Y, LED, 4.7, 2.3)])
    holes.append(cut(small, -2.5))
    # Prise USB-C, prise casque, niches des gâchettes et des palettes, verrous arrière.
    ty = top_y(X)
    usb = np.hypot(np.maximum(np.abs(x) - 4.1, 0), np.maximum(np.abs(z + 10.2) - 1.0, 0)) - 1.6
    holes.append(np.maximum(usb, e(ty) - 6 - y))
    holes.append(np.maximum(np.hypot(x, z + 13) - 1.9, y + 16))
    ax = np.abs(x)
    niche = np.maximum.reduce(np.broadcast_arrays(np.broadcast_to(ax - 57.6, f.shape), np.broadcast_to(33.5 - ax, f.shape), np.broadcast_to(z + 4.4, f.shape), e(ty - 6.5) - y))
    for c in (17.5, -17.5):
        holes.append(np.maximum(e(pill(X, Y, (c, 33), 10, 4.2)), z - (-26 + 2.2)))
    for s in (1, -1):
        for c in PADDLES.values():
            u, v = paddle_uv(X, Y, c, s)
            d = np.hypot(np.maximum(np.abs(u) - 4.6, 0), v) - 4.9
            f = f + (1 - up) * 0.6 * e(1 - smooth(0.15, 0.55, np.abs(d)))
    f = np.maximum(f, -np.minimum.reduce(np.broadcast_arrays(*holes)))
    f = rmax(f, -niche, 0.7)
    # Étiquette arrière, en très léger retrait.
    lab = np.maximum(np.abs(X) - 23.5, np.abs(Y - 23) - 12.5)
    lab = np.maximum(lab, (np.abs(X) + np.abs(Y - 23) - 33) * 0.7071)
    f = f + (1 - up) * 0.3 * e(1 - smooth(-0.2, 0.2, lab))
    # Bague saillante de la prise USB.
    ring = np.hypot(np.maximum(ax - 4.6, 0), np.maximum(np.abs(z + 10.2) - 1.0, 0)) - 2.9
    ring = rmax(np.broadcast_to(ring, f.shape), y - e(ty) - 3.2, 0.7)
    ring = np.maximum(np.maximum(ring, -np.broadcast_to(usb, f.shape)), e(ty) - 4 - y)
    return np.minimum(f, ring)


def body_masks(p):
    x, y, z = p.T
    T0, B = face_z(x, y, False), back_z(x, y)
    mid = (T0 + B) / 2
    grip = smooth(0.5, 1.1, np.abs(x) - grip_line(y)) * smooth(mid + 0.6, mid - 0.2, z) * (1 - (top_y(np.clip(x, -62, 62)) - y < 1.5))
    for s in (1, -1):
        for c in PADDLES.values():
            u, v = paddle_uv(x, y, c, s)
            grip = np.minimum(grip, smooth(-0.2, 0.4, np.hypot(np.maximum(np.abs(u) - 4.6, 0), v) - 4.9))
    return grip


# --- Pièces mobiles ------------------------------------------------------------------------------
def bumper_outline():
    inner = [mm(178, 129.6), mm(152, 133.5), mm(128, 140.5), mm(109, 150.5)]
    outer = [mm(107, 147), mm(107.5, 140.5), mm(114, 134), mm(124, 127), mm(138, 121.8), mm(152, 119.3), mm(166, 118), mm(173, 119), mm(177.5, 125)]
    return [(x, y - 3) for x, y in inner] + outer


def bumper(side, text):
    out = catmull(bumper_outline(), True, 6) * [-side, 1]

    def f(x, y, z):
        d = poly_sdf(x[:, :, 0], y[:, :, 0], out)[:, :, None]
        return rmax(d, np.abs(z + 6.4) - 3.1, 1.7)

    lo, hi = out.min(0) - 1, out.max(0) + 1
    ob = solid(text, f, (*lo, -10.5), (*hi, -2.3), 0.22, plastic(), 7000, pivot=(side * 62, 30, -6))
    decal(f"{text}-nom", strokes(text, 2.2, at=(side * 34.5, 6.2)), .4, engraved(), ob, 1, 1, v_sign=-1)


def macro_bumper(side, text):

    def f(x, y, z):
        u = side * x
        w = np.maximum(np.maximum(u - 30.2 + 0.25 * (z + 11.5), 18.2 - u), y - (52.7 - 0.22 * np.maximum(np.abs(u - 25) - 3, 0) ** 2))
        w = np.maximum(w, 40 - y)
        return rmax(w, np.abs(z + 11.6 + 0.10 * (y - 48)) - 3.2, 1.5)

    a, b = sorted((side * 17.5, side * 31.5))
    ob = solid(text, f, (a, 39, -16.5), (b, 54, -6.5), 0.22, plastic(), 5000, pivot=(side * 24, 42, -11))
    decal(f"{text}-nom", strokes(text, 1.9, at=(side * 24.2, 11.9)), .36, engraved(), ob, 1, 1, v_sign=-1)


def trigger(side, text):
    def f(x, y, z):
        u = side * x
        k = np.clip((-z - 10) / 23, 0, 1)
        front = top_y(-u) + 2.6 + 3.4 * np.sin(np.pi * np.clip(k, 0, 1) ** 1.25 * 0.86) - 5.0 * smooth(.74, 1, k)
        front = front - 0.035 * np.maximum(u - 47, 0) ** 2
        side_in = 34.4 + 6.0 * k**1.3 - u
        side_out = u - (57.1 - 2.5 * k**2)
        w = np.maximum(side_in, side_out)
        d = rmax(w, (y - front) * 0.92, 2.6)
        d = np.maximum(d, front - 13 - y)
        d = rmax(d, np.abs(z + 21.6) - 11.4, 1.6)
        return d

    a, b = sorted((side * 33, side * 62))
    ob = solid(text, f, (a, 22, -34.5), (b, 58, -9), 0.3, plastic(), 9000, pivot=(side * 47, 30, -8))
    decal(f"{text}-nom", strokes(text, 2.2, at=(side * 40.6, 14.2)), .4, engraved(), ob, 1, 1, v_sign=-1)


def paddle(side, text, c):
    x0 = side * c[0]
    z0 = float(back_z(np.array(c[0]), np.array(c[1])))

    def f(x, y, z):
        u, v = paddle_uv(x, y, c, side)
        plan = np.hypot(np.maximum(np.abs(u) - 4.8, 0), v) - 4.1
        base = back_z(x, y)
        # La languette se relève vers l'intérieur, là où le doigt l'accroche.
        lift = 1.6 + 3.4 * smooth(5, -6, u) + 0.05 * v**2
        d = rmax(plan, base - lift - z, 1.0)
        return np.maximum(d, z - base - 0.6)

    def masks(p):
        u, v = paddle_uv(p[:, 0], p[:, 1], c, side)
        return smooth(-0.6, -1.4, np.hypot(np.maximum(np.abs(u) - 4.8, 0), v) - 4.1)

    ob = solid(text, f, (x0 - 11, c[1] - 8, z0 - 8), (x0 + 11, c[1] + 8, z0 + 6), 0.22, plastic(), 5000, pivot=(x0 + side * 7, c[1], z0), masks=masks)
    lines = strokes(text, 1.9, at=(-(x0 - side * 2.4), c[1] + 0.9))
    decal(f"{text}-nom", lines, .34, engraved(), ob, 2, -1, u_sign=-1, lift=0.1)


def face_button(name, c, r, top, lines, w, mat, h=0.1, shape=None, tris=4500):
    z0 = float(face_z(np.array(c[0]), np.array(c[1])))

    def f(x, y, z):
        d = shape(x, y) if shape else rad(x, y, c) - r
        dome = z - z0 - top + 0.016 * ((x - c[0]) ** 2 + (y - c[1]) ** 2)
        g = rmax(d, dome, 0.55)
        return np.maximum(g, z0 - 3 - z)

    ob = solid(name, f, (c[0] - r - .6, c[1] - r - .6, z0 - 3.3), (c[0] + r + .6, c[1] + r + .6, z0 + top + .6), h, mat, tris, pivot=(*c, z0))
    if lines:
        decal(f"{name}-nom", [[(x + c[0], y + c[1]) for x, y in l] for l in lines], w, engraved(), ob, 2, 1)


def dpad():
    z0 = float(face_z(np.array(DPAD[0]), np.array(DPAD[1]), False))

    def f(x, y, z):
        X, Y = x - DPAD[0], y - DPAD[1]
        ax, ay, r = np.abs(X), np.abs(Y), np.hypot(X, Y)
        dish = 3.4 - 0.9 * np.exp(-(r / 6.0) ** 2)  # creux central où se pose le pouce
        arm = np.minimum(ax, ay)
        cross = 1 - smooth(2.85, 3.35, arm)
        quad = 2.55 - 0.028 * np.maximum(r - 4, 0) ** 1.6
        ridge = 0.25 * np.exp(-((arm - 2.75) / 0.35) ** 2) * smooth(3, 5, r)
        top = mix(quad, dish, cross) + ridge
        d = rmax(r - 13.5, z - z0 - top, 0.9)
        d = d + 0.35 * (1 - smooth(.05, .3, np.abs(arm - 3.2))) * (z > z0)
        return np.maximum(d, z0 - 3 - z)

    return solid("croix", f, (DPAD[0] - 14.2, DPAD[1] - 14.2, z0 - 3.4), (DPAD[0] + 14.2, DPAD[1] + 14.2, z0 + 4.6), 0.2, plastic(), 14000, pivot=(*DPAD, z0 - 2))


def stick(name, c):
    z0 = float(face_z(np.array(c[0]), np.array(c[1]), False))
    lathe(f"{name}-bague", [(12.6, z0 + 2.2), (12.3, z0 + 2.75), (11.9, z0 + 2.7), (11.2, z0 + 1.7), (10.5, z0 + 0.2), (10.4, z0 - 8.4), (0.01, z0 - 8.5)], c, gloss())
    piv = (*c, z0 - 7)
    root = bpy.data.objects.new(name, None)
    root["pivot"] = list(map(float, piv))
    root.location = piv
    bpy.context.collection.objects.link(root)
    a = np.linspace(8, 90, 14)
    dome = [(9.4 * math.sin(math.radians(q)), z0 - 8.2 + 9.4 * math.cos(math.radians(q)) * 0.92) for q in a[::-1]]
    lathe(f"{name}-dome", dome, c, gloss(), pivot=piv, parent=root)
    lathe(f"{name}-tige", [(5.4, z0 - 0.4), (4.7, z0 + 0.6), (4.45, z0 + 2), (4.4, z0 + 6.8), (4.9, z0 + 7.9), (6.6, z0 + 8.7)], c, gloss(), pivot=piv, parent=root)
    prof = [(4.5, 8.3), (6.9, 8.55), (7.9, 8.85)]
    rim = [(8.62 - 0.75 * abs(t) ** 2.6, 10.55 + 1.65 * t) for t in np.linspace(-1, 1, 34)]
    prof += rim + [(7.45, 12.55), (7.0, 12.72), (6.5, 12.7), (6.25, 12.45), (6.1, 12.05)]
    prof += [(q, 11.35 + 0.7 * (q / 6.1) ** 2) for q in np.linspace(5.8, 0.02, 12)]
    prof = [(r, zz + z0) for r, zz in prof]

    def knurl(th, r, z):
        # Moletage en losanges : relief réel, 72 dents sur le tour.
        k = np.clip(1.45 - np.abs(z - z0 - 10.55), 0, .3) / .3 * (r > 7.6)
        u, v = th * 72, (z - z0 - 10.55) * math.tau / 0.86
        b = np.maximum(np.cos((u + v) / 2) * np.cos((u - v) / 2), -0.2)
        return 0.17 * k * np.abs(b), 0 * u

    lathe(f"{name}-capuchon", prof, c, material("gomme", (0.013, 0.013, 0.014), 0.72), n=288, bump=knurl, pivot=piv, parent=root)


def engraved():
    return material("marquage", (.10, .105, .115), .45)


def decal(name, lines, w, mat, on, axis, sign, lift=0.03, u_sign=1, v_sign=1):
    """Marquage : rubans projetés sur la surface réelle de la pièce `on`, le long d'un axe.

    `u_sign` et `v_sign` donnent le sens de lecture ; `w` est une largeur ou une fonction de l'abscisse 0–1.
    """
    vol = VOLUMES[on.name]
    o = [i for i in range(3) if i != axis]
    uv, q = [], []
    for l in lines:
        p = np.array(l, float)
        dense = [p[0]]
        for a, b in zip(p[:-1], p[1:]):
            n = max(1, int(np.hypot(*(b - a)) / 0.5))
            dense += [a + (b - a) * t for t in np.arange(1, n + 1) / n]
        p = np.array(dense)
        tan = np.gradient(p, axis=0)
        tan /= np.maximum(np.linalg.norm(tan, axis=1, keepdims=True), 1e-9)
        s = np.linspace(0, 1, len(p))
        width = (w(s) if callable(w) else np.full(len(p), w))[:, None] / 2
        nor = np.stack([-tan[:, 1], tan[:, 0]], 1) * width
        if not callable(w):
            p[0] -= tan[0] * width[0]
            p[-1] += tan[-1] * width[-1]
        base = len(uv)
        for a, b in zip(p + nor, p - nor):
            uv += [a, b]
        q += [[base + 2 * i, base + 2 * i + 1, base + 2 * i + 3, base + 2 * i + 2] for i in range(len(p) - 1)]
    uv = np.array(uv) * [u_sign, v_sign]
    v = np.empty((len(uv), 3))
    v[:, o[0]], v[:, o[1]] = uv.T
    v[:, axis] = vol.surface(axis, sign, uv[:, 0], uv[:, 1])
    n = vol.grad(v)
    if callable(w):  # ruban brillant : le moindre bruit de maillage s'y refléterait
        for l in np.split(np.arange(len(uv)), np.flatnonzero(np.linalg.norm(np.diff(uv[::2], axis=0), axis=1) > 5) * 2 + 2):
            for side in (0, 1):
                k = l[side::2]
                for a in (v[:, axis], n[:, 0], n[:, 1], n[:, 2]):
                    a[k] = np.convolve(np.pad(a[k], 6, mode="edge"), np.ones(13) / 13, "valid")
        n /= np.linalg.norm(n, axis=1, keepdims=True)
    v += n * lift
    f = np.array(q)
    side = np.einsum("ij,ij->i", np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]]), n[f[:, 0]])
    f[side < 0] = f[side < 0][:, ::-1]
    moving = on.name != "corps"
    ob = add(name, v, f, mat, normals=n, pivot=on["pivot"], parent=on if moving else None)
    ob["encre"] = 1
    return ob


def centre_button():
    c = CENTRE
    z0 = float(face_z(np.array(c[0]), np.array(c[1])))
    curves = []
    curves.append(np.array([(-2.3, 2.0), (0, -2.4), (2.3, 2.0)]))  # « V » de VECTOR
    n, m = 160, 40
    th = np.arange(n) * math.tau / n
    v, col = [], []
    for i in range(m + 1):
        r = 5.2 * i / m
        for q in th:
            x, y = r * math.cos(q), r * math.sin(q)
            v.append((c[0] + x, c[1] + y, z0 + 0.95 - 0.022 * r * r - (0.5 * max(0, r - 4.9) / .3)))
    v = np.array(v)
    x, y = v[:, 0] - c[0], v[:, 1] - c[1]
    d = np.full(len(v), 1e9)
    for cu in curves:
        d = np.minimum(d, seg_dist(x, y, cu) - 0.5)
    dark = 1 - smooth(-.06, .06, d)
    q = [[i * n + j, (i + 1) * n + j, (i + 1) * n + (j + 1) % n, i * n + (j + 1) % n] for i in range(m) for j in range(n)]
    q = [f[::1] for f in q]
    return add("centre", v, q, material("logo", (0.86, 0.87, 0.88), 0.35, emit=0.25), pivot=(*c, z0), masks=lambda p: dark)


def build():
    shell = solid("corps", body, (-80, -55, -42), (80, 56, 5), 0.36, plastic(), 150000, masks=body_masks)
    # Jonc noir brillant au fond de la gorge, plus large au genou qu'aux extrémités.
    inside = [l[poly_sdf(l[:, 0], l[:, 1], OUTLINE) < -1.2] for l in (SEAM_L, SEAM_R)]
    decal("jonc", inside, lambda t: 0.8 + 0.7 * np.sin(np.pi * t) ** 1.5, gloss(), shell, 2, 1, lift=0.4)
    for s, (b, t, m, pads) in {-1: ("LB", "LT", "M1", ("M3", "M5")), 1: ("RB", "RT", "M2", ("M4", "M6"))}.items():
        bumper(s, b)
        trigger(s, t)
        macro_bumper(s, m)
        for text, c in zip(pads, PADDLES.values()):
            paddle(s, text, c)
    for k, c in FACE.items():
        face_button(k, c, 5.1, 2.5, strokes(k, 4.0), .5, plastic())
    face_button("vue", VIEW, 3.1, 1.2, [[(-1.5, 1.1), (.4, 1.1), (.4, -.1), (-1.5, -.1), (-1.5, 1.1)], [(-.5, -.1), (-.5, -1.1), (1.5, -1.1), (1.5, .3), (.4, .3)]], .2, plastic(), tris=2500)
    face_button("menu", MENU, 3.1, 1.2, [[(-1.3, k), (1.3, k)] for k in (.9, 0, -.9)], .24, plastic(), tris=2500)
    for n, c, ic in (("partage", SHARE, [[(-1.6, .1), (-1.6, -.9), (1.6, -.9), (1.6, .1)], [(0, -.3), (0, 1.1)], [(-.6, .5), (0, 1.1), (.6, .5)]]), ("profil", PROFILE, [arc(0, 0, .9, .9, 0, 360, 20)])):
        face_button(n, c, 4.2, 1.2, ic, .2, plastic(), shape=lambda x, y, c=c: pill(x, y, c, 7.9, 4.4), tris=2500)
    face_button("temoin", LED, 2.4, .25, [], .2, material("temoin", (.75, .85, 1), .3, emit=1.0), shape=lambda x, y: pill(x, y, LED, 4.4, 2.0), tris=800)
    centre_button()
    dpad()
    stick("stick-gauche", STICK_L)
    stick("stick-droit", STICK_R)
    # Prise USB-C : languette métallique au fond du logement.
    ty = float(top_y(np.array(0.0)))
    metal = material("metal", (.55, .56, .58), .28, metal=1)
    solid("usb", lambda x, y, z: np.minimum(
        np.maximum(np.abs(np.hypot(np.maximum(np.abs(x) - 2.9, 0), z + 10.2) - 1.45) - .16, np.abs(y - ty + 2.2) - 2.6),
        np.maximum(np.maximum(np.abs(x) - 3.2, np.abs(z + 10.2) - .32), np.abs(y - ty + 3.0) - 1.9)),
        (-5, ty - 6, -12.4), (5, ty + 1, -8), .12, metal, 3000)
    nom = [[(x + LED[0], y + VIEW[1]) for x, y in l] for l in strokes("VECTOR", 2.7, track=.33)]
    decal("nom", nom, .42, engraved(), shell, 2, 1)
    grey = material("etiquette", (.32, .33, .35), .5)
    # Vu de dos, X est inversé. Ni marque, ni référence, ni numéro de série, ni homologation.
    text = strokes("VECTOR", 1.45, (0, 32.0), .42)
    decal("etiquette", text, .2, grey, shell, 2, -1, u_sign=-1)
    for s in (17.5, -17.5):
        solid(f"verrou-{'d' if s > 0 else 'g'}", lambda x, y, z, s=s: rmax(pill(x, y, (s * 1.09, 33), 4.4, 3.2), np.abs(z + 24.6) - 1.7, .5),
              (s - 6, 30, -27), (s + 6, 36, -22), .2, gloss(), 1200)


def occlusion():
    """Occlusion ambiante calculée par Cycles, au repos, rangée avec les masques dans une couleur de sommet."""
    sc = bpy.context.scene
    sc.render.engine = "CYCLES"
    sc.cycles.samples = 96
    sc.world = sc.world or bpy.data.worlds.new("m")
    sc.world.light_settings.distance = 9.0
    obs = [o for o in bpy.data.objects if o.type == "MESH"]
    for o in obs:  # un ruban posé sur une surface la noircirait
        o.hide_render = "encre" in o
    for o in obs:
        a = o.data.color_attributes.new("ao", "FLOAT_COLOR", "POINT")
        o.data.color_attributes.active_color = a
    for o in obs:
        if "encre" in o:
            o.data.color_attributes["ao"].data.foreach_set("color", np.ones(len(o.data.vertices) * 4, np.float32))
            continue
        bpy.ops.object.select_all(action="DESELECT")
        o.select_set(True)
        bpy.context.view_layer.objects.active = o
        bpy.ops.object.bake(type="AO", target="VERTEX_COLORS")
    for o in obs:
        me = o.data
        n = len(me.vertices)
        c, m = np.empty(n * 4, np.float32), np.empty(n, np.float32)
        me.color_attributes["ao"].data.foreach_get("color", c)
        me.attributes["masque"].data.foreach_get("value", m)
        c = c.reshape(-1, 4)
        e = np.empty(len(me.edges) * 2, np.int32)
        me.edges.foreach_get("vertices", e)
        a, b = e.reshape(-1, 2).T
        deg = np.maximum(np.bincount(a, minlength=n) + np.bincount(b, minlength=n), 1)
        for k in range(3):  # d'abord les points isolés, noircis par une facette dégénérée, puis un léger adoucissement
            near = (np.bincount(a, c[b, 0], n) + np.bincount(b, c[a, 0], n)) / deg
            c[:, 0] = np.where(c[:, 0] < near - 0.25, near, c[:, 0]) if k == 0 else (c[:, 0] + near) / 2
        c[:, 1], c[:, 2], c[:, 3] = m, 0, 1
        me.color_attributes["ao"].data.foreach_set("color", c.ravel())
        me.attributes.remove(me.attributes["masque"])
        me.color_attributes["ao"].name = "Color"
        o.hide_render = False


UNIT = 400  # positions entières au 1/400 mm


def export(path):
    """GLB compact : positions sur 16 bits, normales sur 16 bits, couleurs sur 8 bits (KHR_mesh_quantization)."""
    blob, views, acc, meshes, nodes = bytearray(), [], [], [], []
    mats = [m for m in MATERIALS]

    def push(a, comp, kind, target, norm=False, bounds=False):
        while len(blob) % 4:
            blob.append(0)
        views.append({"buffer": 0, "byteOffset": len(blob), "byteLength": a.nbytes, "target": target})
        if target == 34962:
            views[-1]["byteStride"] = a.itemsize * a.shape[1]
        d = {"bufferView": len(views) - 1, "componentType": comp, "count": len(a), "type": kind}
        if norm:
            d["normalized"] = True
        if bounds:
            d["min"], d["max"] = a[:, :3].min(0).tolist(), a[:, :3].max(0).tolist()
        acc.append(d)
        blob.extend(a.tobytes())
        return len(acc) - 1

    index = {}
    for o in bpy.data.objects:
        index[o.name] = len(nodes)
        n = {"name": o.name, "translation": [round(c * UNIT, 2) for c in o.location]}
        nodes.append(n)
        if o.type != "MESH":
            continue
        me = o.data
        me.calc_loop_triangles()
        nv = len(me.vertices)
        p, nl = np.empty(nv * 3, np.float32), np.empty(len(me.loops) * 3, np.float32)
        me.vertices.foreach_get("co", p)
        me.corner_normals.foreach_get("vector", nl)
        lv, tri = np.empty(len(me.loops), np.int32), np.empty(len(me.loop_triangles) * 3, np.int32)
        me.loops.foreach_get("vertex_index", lv)
        me.loop_triangles.foreach_get("vertices", tri)
        c = np.empty(nv * 4, np.float32)
        me.color_attributes["Color"].data.foreach_get("color", c)
        nrm = np.zeros((nv, 3), np.float32)
        np.add.at(nrm, lv, nl.reshape(-1, 3))
        nrm /= np.maximum(np.linalg.norm(nrm, axis=1, keepdims=True), 1e-9)
        pad = lambda a, t: np.concatenate([a, np.zeros((nv, 1))], 1).round().astype(t)
        tri = tri.astype(np.uint16 if nv < 65536 else np.uint32).reshape(-1, 1)
        meshes.append({"name": o.name, "primitives": [{
            "attributes": {
                "POSITION": push(pad(p.reshape(-1, 3) * UNIT, np.int16), 5122, "VEC3", 34962, bounds=True),
                "NORMAL": push(pad(nrm * 32767, np.int16), 5122, "VEC3", 34962, norm=True),
                "COLOR_0": push((np.clip(c.reshape(-1, 4), 0, 1) * 255).round().astype(np.uint8), 5121, "VEC4", 34962, norm=True)},
            "indices": push(tri, 5123 if tri.itemsize == 2 else 5125, "SCALAR", 34963),
            "material": mats.index(me.materials[0].name)}]})
        n["mesh"] = len(meshes) - 1
    for o in bpy.data.objects:
        if o.parent:
            nodes[index[o.parent.name]].setdefault("children", []).append(index[o.name])
    nodes.append({"name": "manette", "scale": [1 / UNIT] * 3, "children": [index[o.name] for o in bpy.data.objects if not o.parent]})
    out = []
    for name, m in MATERIALS.items():
        b = m.node_tree.nodes["Principled BSDF"].inputs
        out.append({"name": name, "pbrMetallicRoughness": {"baseColorFactor": [round(c, 4) for c in b["Base Color"].default_value], "metallicFactor": b["Metallic"].default_value, "roughnessFactor": round(b["Roughness"].default_value, 3)}})
    while len(blob) % 4:
        blob.append(0)
    doc = {"asset": {"version": "2.0", "generator": "VECTOR construire.py"}, "extensionsUsed": ["KHR_mesh_quantization"], "extensionsRequired": ["KHR_mesh_quantization"],
           "scene": 0, "scenes": [{"nodes": [len(nodes) - 1]}], "nodes": nodes, "meshes": meshes, "materials": out, "accessors": acc, "bufferViews": views, "buffers": [{"byteLength": len(blob)}]}
    js = json.dumps(doc, separators=(",", ":"), ensure_ascii=True).encode()
    js += b" " * (-len(js) % 4)
    with open(path, "wb") as f:
        f.write(struct.pack("<III", 0x46546C67, 2, 28 + len(js) + len(blob)))
        f.write(struct.pack("<II", len(js), 0x4E4F534A) + js)
        f.write(struct.pack("<II", len(blob), 0x004E4942) + blob)
    print("GLB :", round((28 + len(js) + len(blob)) / 1e6, 2), "Mo")


def renders(folder):
    """Vues de contrôle, aux mêmes angles que les photos de référence."""
    sc = bpy.context.scene
    try:
        prefs = bpy.context.preferences.addons["cycles"].preferences
        prefs.compute_device_type = "OPTIX"
        prefs.get_devices()
        for d in prefs.devices:
            d.use = d.type == "OPTIX"
        sc.cycles.device = "GPU"
    except Exception as e:  # sans carte compatible, le processeur suffit
        print("Rendu sur processeur :", e)
    sc.cycles.samples = 96
    sc.cycles.use_denoising = True
    sc.render.resolution_x, sc.render.resolution_y = 1200, 900
    sc.view_settings.exposure = 0.6
    for name, mat in MATERIALS.items():
        nt = mat.node_tree
        b = nt.nodes["Principled BSDF"]
        col = nt.nodes.new("ShaderNodeVertexColor")
        col.layer_name = "Color"
        sep = nt.nodes.new("ShaderNodeSeparateColor")
        nt.links.new(col.outputs[0], sep.inputs[0])
        if name == "logo":
            mx = nt.nodes.new("ShaderNodeMix")
            mx.data_type = "RGBA"
            mx.inputs[6].default_value, mx.inputs[7].default_value = (.86, .87, .88, 1), (.01, .01, .01, 1)
            nt.links.new(sep.outputs[1], mx.inputs[0])
            nt.links.new(mx.outputs[2], b.inputs["Base Color"])
            b.inputs["Emission Strength"].default_value = 0
    w = sc.world
    w.use_nodes = True
    w.node_tree.nodes["Background"].inputs[0].default_value = (.05, .055, .065, 1)
    for loc, size, power in (((-150, 120, 260), 160, 9e5), ((200, 60, 180), 110, 6e5), ((0, -260, 120), 160, 3e5), ((0, 60, -260), 200, 7e5), ((0, 300, 20), 160, 5e5)):
        l = bpy.data.lights.new("l", "AREA")
        l.size, l.energy = size, power
        o = bpy.data.objects.new("l", l)
        o.location = loc
        o.rotation_euler = (-o.location).to_track_quat("-Z", "Y").to_euler()
        bpy.context.collection.objects.link(o)
    cam = bpy.data.objects.new("c", bpy.data.cameras.new("c"))
    cam.data.lens = 85
    cam.data.clip_end = 5000
    bpy.context.collection.objects.link(cam)
    sc.camera = cam
    from mathutils import Matrix, Vector
    for name, loc, up in (("face", (0, -5, 480), (0, 1, 0)), ("trois-quarts", (-110, -330, 300), (0, 0, 1)), ("tranche", (170, 330, 130), (0, 0, 1)), ("dos", (0, 60, -470), (0, 1, 0)), ("gachettes", (-190, 330, -200), (0, 0, 1))):
        d = Vector(loc)
        z = d.normalized()
        x = Vector(up).cross(z).normalized()
        cam.matrix_world = Matrix((x, z.cross(x), z)).transposed().to_4x4()
        cam.location = d + Vector((0, 0, -10 if name != "face" else 0))
        sc.render.filepath = f"{folder}/{name}.png"
        bpy.ops.render.render(write_still=True)


bpy.ops.wm.read_factory_settings(use_empty=True)
build()
occlusion()
export(ARGS[0])
if len(ARGS) > 1:
    renders(ARGS[1])
