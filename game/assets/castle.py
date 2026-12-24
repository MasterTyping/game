"""Title-screen castle: vertical gothic on a fractured cliff. Deterministic, self-contained.
plates.py turns the renders into game/assets/title; lights.json holds the TORCHES and BEACONS of title.rs.
blender --background --factory-startup --python castle.py -- [--res 2048] [--spp 256]
        [--passes base,torch,flash] [--crop x0,y0,x1,y1 (0..1, from top-left)] [--out DIR]
Every stone, slate, needle and ivy leaf is real geometry; colour and micro relief are shader nodes."""
import bpy, sys, os, json, math, time
import numpy as np
from functools import partial
from math import pi, sin, cos, tan, sqrt
from mathutils import Vector
from mathutils.bvhtree import BVHTree

T0 = time.time()
argv = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
def arg(k, d): return argv[argv.index('--' + k) + 1] if '--' + k in argv else d
RES, SPP = int(arg('res', 2048)), int(arg('spp', 256))
PASSES = arg('passes', 'base,torch,flash').split(',')
CROP = arg('crop', '')
OUT = arg('out', os.path.dirname(os.path.abspath(__file__)))
os.makedirs(OUT, exist_ok=True)
rng = np.random.default_rng(1307)
U = lambda a=0., b=1., n=None: rng.uniform(a, b, n)
CAM = np.array([0, -72., 4.])
A3 = np.array

# ------------------------------------------------------------------ mesh accumulator
class Acc:
    def __init__(s): s.V, s.F, s.A, s.UV, s.n = [], [], [], [], 0
M = {}
def add(mat, V, F, attr=None, uv=None):
    """attr per vertex: (random, metres below wall top, metres above wall foot)"""
    a = M.setdefault(mat, Acc())
    V = np.asarray(V, float).reshape(-1, 3); F = np.asarray(F, int)
    n = len(V)
    if attr is None: attr = (U(), 9, 9)
    a.V.append(V); a.F.append(F + a.n)
    a.A.append(np.broadcast_to(np.asarray(attr, float), (n, 3)))
    a.UV.append(np.zeros((n, 2)) if uv is None else np.asarray(uv, float))
    a.n += n

def finish(mat, smooth=False, coll=None):
    a = M.pop(mat)
    V = np.concatenate(a.V); A = np.concatenate(a.A); UV = np.concatenate(a.UV)
    loops = np.concatenate([f.ravel() for f in a.F])
    tot = np.concatenate([np.full(len(f), f.shape[1]) for f in a.F])
    me = bpy.data.meshes.new(mat)
    me.vertices.add(len(V)); me.vertices.foreach_set('co', V.ravel())
    me.loops.add(len(loops)); me.loops.foreach_set('vertex_index', loops)
    me.polygons.add(len(tot)); me.polygons.foreach_set('loop_start', np.r_[0, np.cumsum(tot)[:-1]])
    me.update(calc_edges=True)
    at = me.attributes.new('A', 'FLOAT_VECTOR', 'POINT'); at.data.foreach_set('vector', A.ravel())
    at = me.attributes.new('uvm', 'FLOAT2', 'POINT'); at.data.foreach_set('vector', UV.ravel())
    me.polygons.foreach_set('use_smooth', np.full(len(tot), smooth))
    me.materials.append(MAT[mat.split('.')[0]])
    ob = bpy.data.objects.new(mat, me)
    if coll is None: bpy.context.scene.collection.objects.link(ob)
    print(f'  {mat}: {len(V)} v {len(tot)} f')
    return ob

BOXF = A3([[0,1,2,3],[7,6,5,4],[0,4,5,1],[1,5,6,2],[2,6,7,3],[3,7,4,0]])
def hexa(mat, p8, attr=None): add(mat, p8, BOXF, attr)
def boxes(mat, C, S, R=None, attr=None):
    """n boxes: centres C, half sizes S, optional rotation matrices"""
    C = np.asarray(C, float).reshape(-1, 3); n = len(C); S = np.broadcast_to(S, (n, 3))
    k = A3([[-1,-1,-1],[1,-1,-1],[1,1,-1],[-1,1,-1],[-1,-1,1],[1,-1,1],[1,1,1],[-1,1,1]], float)
    L = k[None] * S[:, None]
    if R is not None: L = np.einsum('nij,nkj->nki', np.broadcast_to(R, (n, 3, 3)), L)
    V = (C[:, None] + L).reshape(-1, 3)
    F = (BOXF[None] + 8 * np.arange(n)[:, None, None]).reshape(-1, 4)
    if attr is None: attr = np.repeat(np.c_[U(n=n), np.full(n, 9), np.full(n, 9)], 8, 0)
    add(mat, V, F, attr)

def unit(v): v = np.asarray(v, float); return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)
def tube(mat, pts, rad, n=5, attr=None):
    pts = np.asarray(pts, float); m = len(pts); rad = np.broadcast_to(rad, m)
    T = unit(np.gradient(pts, axis=0))
    ref = np.where(np.abs(T[:, 2:]) > .9, [[1., 0, 0]], [[0, 0, 1.]])
    a = unit(np.cross(T, ref)); b = np.cross(T, a)
    th = np.arange(n) * 2 * pi / n
    V = pts[:, None] + rad[:, None, None] * (np.cos(th)[None, :, None] * a[:, None] + np.sin(th)[None, :, None] * b[:, None])
    i, j = np.meshgrid(np.arange(m - 1), np.arange(n), indexing='ij'); k = (j + 1) % n
    add(mat, V.reshape(-1, 3), np.stack([i*n+j, i*n+k, (i+1)*n+k, (i+1)*n+j], -1).reshape(-1, 4), attr)
def lathe(mat, x, y, prof, n=10, rot=0., attr=None):
    prof = np.asarray(prof, float); m = len(prof); th = np.arange(n) * 2 * pi / n + rot
    V = np.stack([x + prof[:, :1] * np.sin(th), y - prof[:, :1] * np.cos(th), np.repeat(prof[:, 1:], n, 1)], -1)
    i, j = np.meshgrid(np.arange(m - 1), np.arange(n), indexing='ij'); k = (j + 1) % n
    add(mat, V.reshape(-1, 3), np.stack([i*n+j, i*n+k, (i+1)*n+k, (i+1)*n+j], -1).reshape(-1, 4), attr)

# ------------------------------------------------------------------ wall panels: (u along, v up, d outward)
class Pan:
    def __init__(s, o, phi, hw, miter=0., bat=(0, 0), r=None, inv=False):
        s.inv = inv
        s.o, s.phi, s.hw, s.m, s.bat, s.r = A3(o, float), phi, hw, miter, bat, r
        s.u0, s.u1 = -hw, hw
        s.n = A3([sin(phi), -cos(phi), 0]); s.t = A3([cos(phi), sin(phi), 0])
    def P(s, u, v, d):
        u, v, d = np.broadcast_arrays(np.asarray(u, float), np.asarray(v, float), np.asarray(d, float))
        e = s.bat[1] * np.maximum(0, s.bat[0] - v)
        if s.r:
            g = -1 if s.inv else 1; a = g * u / s.r + s.phi; q = s.r + g * (d + e)
            return np.stack([s.o[0] + q * np.sin(a), s.o[1] - q * np.cos(a), v], -1)
        uu = u * (1 + e * s.m / s.hw); q = d + e
        return np.stack([s.o[0] + uu * s.t[0] + q * s.n[0], s.o[1] + uu * s.t[1] + q * s.n[1], v], -1)
def poly(x, y, ap, n, rot=0., bat=(0, 0)):
    m = tan(pi / n)
    return [Pan((x + ap * sin(p), y - ap * cos(p)), p, ap * m, m, bat) for p in rot + np.arange(n) * 2 * pi / n]
def rect(x, y, wx, wy, bat=(0, 0), rot=0.):
    out = []
    for i in range(4):
        p = rot + i * pi / 2; h, w = ((wy, wx), (wx, wy))[i % 2]
        out.append(Pan((x + h / 2 * sin(p), y - h / 2 * cos(p)), p, w / 2, 1., bat))
    return out
def drum(x, y, r, bat=(0, 0)): return [Pan((x, y), 0., pi * r, 0., bat, r)]
def seg(p, q):
    """free wall from p to q (left to right as seen from outside)"""
    p, q = A3(p, float), A3(q, float); d = q - p; L = np.hypot(*d)
    return Pan((p + q) / 2, math.atan2(d[1], d[0]), L / 2)

def mbox(pan, u0, u1, v0, v1, d0, d1, mat='trim', j=.012, slope=0., attr=None):
    """box in panel space; slope drops the outer top edge (weathering)"""
    n = 1 if not pan.r else max(1, int((u1 - u0) / (pan.r * .22)))
    us = np.linspace(u0, u1, n + 1)
    for a, b in zip(us[:-1], us[1:]):
        V = pan.P([a,b,b,a]*2, [v0,v0,v0,v0,v1,v1-0,v1,v1], [d1,d1,d0,d0]*2)
        V[4:6, 2] -= slope
        hexa(mat, V + rng.normal(0, j, (8, 3)), attr)

def stone(pan, v0, v1, ops=(), clip=None, mat='stone', course=.36, L=.74, dep=.10, u0=None, u1=None, foot=None, top=None):
    """lay every course block by block, leaving the openings free"""
    u0 = pan.u0 if u0 is None else u0; u1 = pan.u1 if u1 is None else u1
    foot = v0 if foot is None else foot; top = v1 if top is None else top
    if pan.r: L = min(L, max(.3, pan.r * .33))
    L = min(L, max(.3, (u1 - u0) * .6))
    B = []; v = v0; row = 0
    while v < v1 - .05:
        h = course * U(.82, 1.2); vb = v + h
        if v1 - vb < .14: vb = v1
        iv = [(u0, u1)] if clip is None else clip(v, vb)
        for o in ops:
            x = o['half'](v + .3 * (vb - v))
            if x <= 0: continue
            a, b = o['u'] - x - .02, o['u'] + x + .02
            iv = [q for (s, e) in iv for q in ((s, min(e, a)), (max(s, b), e)) if q[1] - q[0] > .03]
        for s, e in iv:
            w = e - s
            if w < .03: continue
            # quoins alternate long and short at panel ends
            cuts = [s]; q = L * (.95 if row % 2 else .5)
            if w > 2.2 * L:
                cuts.append(s + q)
                k = max(1, int(round((w - 2 * q) / (L * U(.85, 1.15)))))
                g = np.arange(1, k) / k + rng.uniform(-.28, .28, k - 1) / k
                cuts += list(s + q + np.sort(g) * (w - 2 * q)) + [e - q]
            elif w > L * 1.1: cuts.append(s + w * U(.35, .65))
            cuts.append(e)
            for a, b in zip(cuts[:-1], cuts[1:]):
                B.append((a, b, v, vb, a <= pan.u0 + 1e-6 and not pan.r, b >= pan.u1 - 1e-6 and not pan.r))
        v = vb; row += 1
    if not B: return
    B = A3(B, float); a, b, va, vb, eL, eR = B.T; n = len(B)
    rnd = U(n=n)
    # mortar bed
    Vm = np.stack([pan.P(a, va, 0), pan.P(b, va, 0), pan.P(b, vb, 0), pan.P(a, vb, 0)], 1).reshape(-1, 3)
    at = np.stack([np.repeat(rnd, 4), top - Vm[:, 2], Vm[:, 2] - foot], 1)
    add('mortar', Vm, np.arange(4 * n).reshape(-1, 4), at)
    c = pan.P((a + b) / 2, (va + vb) / 2, 0); nn = pan.P((a + b) / 2, (va + vb) / 2, 1) - c
    keep = (np.einsum('ij,ij->i', nn, CAM - c) > -8) & (U(n=n) > .006)
    a, b, va, vb, eL, eR, rnd = (z[keep] for z in (a, b, va, vb, eL, eR, rnd)); n = len(a)
    if not n: return
    f = dep * (1 + .22 * np.clip(rng.normal(0, 1, n), -2.5, 2.5)) + .035 * ((eL + eR) > 0)
    f = np.where(U(n=n) < .02, dep * .35, f)                    # spalled stones
    bev = U(.025, .06, n); g = .007
    wmax = np.minimum(b - a, vb - va) * .3; bev = np.minimum(bev, wmax)
    rings = []
    for d, ins, jj in ((np.zeros(n), g, 0), (f - bev, g, .006), (f, g + bev, .011)):
        ax, bx = a + np.where(eL > 0, -d * pan.m, ins), b - np.where(eR > 0, -d * pan.m, ins)
        us = np.stack([ax, bx, bx, ax], 1) + rng.normal(0, 1, (n, 4)) * jj
        vs = np.stack([va + ins, va + ins, vb - ins, vb - ins], 1) + rng.normal(0, 1, (n, 4)) * jj
        ds = d[:, None] + rng.normal(0, 1, (n, 4)) * jj * .9
        rings.append(pan.P(us, vs, ds))
    V = np.concatenate(rings, 1).reshape(-1, 3)
    F = [[r*4+i, r*4+(i+1)%4, r*4+4+(i+1)%4, r*4+4+i] for r in (0, 1) for i in range(4)] + [[8, 9, 10, 11]]
    F = (A3(F)[None] + 12 * np.arange(n)[:, None, None]).reshape(-1, 4)
    at = np.stack([np.repeat(rnd, 12), top - V[:, 2], V[:, 2] - foot], 1)
    q = ((eL + eR) > 0) & (pan.hw > .9) & (mat == 'stone')      # corners are laid in pale dressed stone
    for name, k in ((mat, ~q), ('trim', q)):
        if k.any(): add(name, V.reshape(n, 12, 3)[k].reshape(-1, 3), F[:9*k.sum()], at[np.repeat(k, 12)])

def band(pans, v, prof, mat='trim'):
    """moulding (string course, plinth, cornice), jointed about every 0.9 m"""
    prof = np.asarray(prof, float); m = len(prof)
    for p in pans:
        n = max(1, int(round((p.u1 - p.u0) / (.9 if not p.r else min(.9, p.r * .3)))))
        us = np.linspace(p.u0, p.u1, n + 1)
        for i in range(n):
            a = us[i] - (prof[:, 0] * p.m if i == 0 else -.006); b = us[i+1] + (prof[:, 0] * p.m if i == n-1 else -.006)
            jz = rng.normal(0, .008)
            V = np.concatenate([p.P(a, v + prof[:, 1] + jz, prof[:, 0]), p.P(b, v + prof[:, 1] + jz, prof[:, 0])])
            add(mat, V, [[k, k + m, k + m + 1, k + 1] for k in range(m - 1)], (U(), 0.3, 9))
STR = [(0, -.2), (.08, -.17), (.11, -.07), (.2, -.03), (.21, .05), (0, .2)]
THIN = [(0, -.11), (.1, -.06), (.12, .02), (0, .1)]
PLINTH = [(0, -.42), (.2, -.36), (.24, -.05), (.2, .06), (.1, .24), (.1, .34), (0, .5)]
CORN = [(0, -.45), (.07, -.4), (.1, -.25), (.22, -.18), (.24, -.05), (.36, 0), (.38, .12), (0, .2)]
def cap(pans, v, d=0., mat='mortar'):
    pts = []
    for p in pans:
        us = np.linspace(p.u0, p.u1, 25)[:-1] if p.r else [p.u0]
        pts += list(p.P(A3(us) - d * p.m, v, d))
    pts = A3(pts); c = pts.mean(0); n = len(pts)
    add(mat, np.vstack([pts, c]), [[i, (i+1) % n, n] for i in range(n)])

# ------------------------------------------------------------------ gothic openings
def arch(w, h, R, e=0., n=7, jamb=5):
    """pointed-arch outline offset outward by e, bottom-left to bottom-right, constant point count"""
    c = R - w / 2; sp = h - sqrt(R * R - c * c); Re = R + e
    a1 = math.acos(np.clip(c / Re, -1, 1))
    th = np.linspace(0, a1, n)
    xr = Re * np.cos(th) - c; yr = sp + Re * np.sin(th)
    ys = np.linspace(0, sp, jamb)[:-1]
    R_ = np.r_[np.c_[np.full(jamb - 1, w / 2 + e), ys], np.c_[xr, yr]]
    return np.r_[R_ * [-1, 1], R_[::-1][1:]]
def half_fn(v, w, h, R):
    c = R - w / 2; sp = h - sqrt(R * R - c * c)
    def f(z):
        y = z - v
        if y < 0 or y > h: return 0
        return w / 2 if y < sp else max(0, sqrt(max(0, R * R - (y - sp) ** 2)) - c)
    return f
def sweep(pan, u, v, w, h, R, prof, mat='trim', n=7, jamb=5, joint=2):
    paths = [arch(w, h, R, e, n, jamb) for e, d in prof]; m = len(prof); N = len(paths[0])
    r = 0
    for i in range(N - 1):
        if i % joint == 0: r = U()
        V = np.concatenate([pan.P(u + A3([q[k, 0] for q in paths]), v + A3([q[k, 1] for q in paths]), A3([d for _, d in prof])) for k in (i, i + 1)])
        add(mat, V, [[k + m, k, k + 1, k + 1 + m] for k in range(m - 1)], (r, .6, 9))
def bar(pan, pts, wd, d0, d1, mat='trim', closed=False):
    """flat stone bar following a 2D path on the panel (tracery, mullions)"""
    pts = np.asarray(pts, float)
    if closed: pts = np.vstack([pts, pts[:1]])
    t = unit(np.gradient(pts, axis=0)); nr = np.c_[-t[:, 1], t[:, 0]] * wd / 2
    L, R = pts + nr, pts - nr; m = len(pts)
    V = np.stack([pan.P(L[:, 0], L[:, 1], d0), pan.P(L[:, 0], L[:, 1], d1 - .03), pan.P(pts[:, 0], pts[:, 1], d1),
                  pan.P(R[:, 0], R[:, 1], d1 - .03), pan.P(R[:, 0], R[:, 1], d0)], 1).reshape(-1, 3)
    add(mat, V, [[5*i+k, 5*i+k+1, 5*i+5+k+1, 5*i+5+k] for i in range(m - 1) for k in range(4)], (U(), 2, 9))
def circ(u, v, r, n=16, foil=0):
    th = np.linspace(0, 2 * pi, n * (1 + (foil > 0)) + 1)[:-1]
    q = r * (1 if not foil else .58 + .42 * np.abs(np.cos(foil * th / 2 + pi / 2)))
    return np.c_[u + q * np.cos(th), v + q * np.sin(th)]
def win(pan, u, v, w, h, lit=0., kind='lancet', k=1.15, hood=True, sill=True, lights=None):
    R = w * k; c = R - w / 2
    if kind == 'slit':
        sweep(pan, u, v, w, h, R, [(.2, 0), (.2, .1), (.05, .1), (0, -.0), (0, -.45)], jamb=3, n=4)
        gd = -.4
    else:
        s = min(1.25, max(.55, w / 1.3))
        prof = [(.30*s, 0), (.30*s, .13), (.24*s, .17), (.19*s, .15), (.15*s, .04), (.09*s, .05), (.05*s, -.04), (.05*s, -.10), (0, -.13), (0, -.42)]
        if hood and w > .7: prof = [(.44*s, 0), (.44*s, .16), (.38*s, .23), (.32*s, .13)] + prof[1:]
        sweep(pan, u, v, w, h, R, prof); gd = -.36
        if sill: mbox(pan, u - w/2 - .32*s, u + w/2 + .32*s, v - .2, v, -.38, .22, slope=.07)
    # glass
    q = arch(w, h, R); n = len(q)
    c0 = A3([[0, h * .45]]); Q = np.vstack([q, c0])
    glass = 'glass' if kind != 'door' else 'timber'
    add(glass, pan.P(u + Q[:, 0], v + Q[:, 1], gd), [[(i+1) % n, i, n] for i in range(n)], (lit, U(), h), np.c_[Q[:, 0], Q[:, 1]])
    # tracery
    lights = lights if lights is not None else (1 if w < .75 else 2 if w < 1.9 else 4)
    if kind == 'lancet' and lights > 1:
        d0, d1 = gd + .02, -.10; th = .11 if w < 1.6 else .15; mull = partial(bar, mat='tracery')
        sp = h - sqrt(R * R - c * c); sw = w / lights; sR = sw * 1.05
        srise = sqrt(sR**2 - (sR - sw/2)**2); hs = sp + srise * (.35 if lights == 2 else .1)
        for i in range(lights + 1):
            if 0 < i < lights: mull(pan, [(u - w/2 + i*sw, v), (u - w/2 + i*sw, v + hs - srise*.6)], th * (1.35 if lights == 4 and i == 2 else 1), d0, d1)
        for i in range(lights):
            q = arch(sw, hs, sR, 0, 6, 2)[1:-1]; mull(pan, q + [u - w/2 + (i+.5)*sw, v], th, d0, d1)
        if lights == 4:
            q = arch(w/2, hs + w*.24, w/2*1.05, 0, 7, 2)[1:-1]
            for s in (-1, 1):
                mull(pan, q + [u + s*w/4, v], th * 1.25, d0, d1 + .03)
                mull(pan, circ(u + s*w/4, v + hs + w*.045, w*.085, 14, 4), th*.8, d0, d1, closed=True)
            rr = w * .2; cy = v + h - w * .36
            mull(pan, circ(u, cy, rr, 24), th * 1.2, d0, d1 + .03, closed=True)
            mull(pan, circ(u, cy, rr*.9, 20, 6), th*.8, d0, d1, closed=True)
        else:
            rr = w * .17; cy = v + h - w * .42
            mull(pan, circ(u, cy, rr, 14), th, d0, d1, closed=True)
            if w > 1.2: mull(pan, circ(u, cy, rr*.85, 12, 4), th*.7, d0, d1, closed=True)
        if h > 2.2:
            for f in (.5,) if h < 3.5 else (.36,) if h < 6 else (.27, .54): mull(pan, [(u - w/2, v + hs*f), (u + w/2, v + hs*f)], th, d0, d1)
    return dict(u=u, half=half_fn(v, w, h, R))
def lit(p=.55):
    """most windows dark or dim, a few bright"""
    return 0. if U() > p else float(rng.choice([.25, .45, .7, 1., 1.25]))

# ------------------------------------------------------------------ battlements
def corbels(pans, v, out, h=1., sp=.85, mat='trim'):
    """stepped corbels carrying small pointed arches; the wall above is 'out' further out"""
    for p in pans:
        w = p.u1 - p.u0; n = max(1, int(round(w / sp))); s = w / n
        for i in range(n + (0 if p.r else 1)):
            u = p.u0 + i * s
            for k in range(3):
                mbox(p, u - .14, u + .14, v + h*k*.24, v + h*(k+1)*.24 + .02, -.05, out * (k+1) / 3, mat, .01, attr=(U(), .4 + k*.2, 9))
        us = np.linspace(-.5, .5, 9); rise = h * .28 * np.sqrt(np.maximum(0, 1 - (2*np.abs(us))**1.6))
        for i in range(n):
            c = p.u0 + (i + .5) * s; uu = c + us * (s - .2); vb = v + h * .72 + rise; m = len(uu)
            V = np.concatenate([p.P(uu, vb, out), p.P(uu, v + h, out), p.P(uu, vb, 0)])
            F = [[j, j+1, m+j+1, m+j] for j in range(m-1)] + [[2*m+j, 2*m+j+1, j+1, j] for j in range(m-1)]
            add(mat, V, F, (U(), .5, 9))
def crenel(pans, v, base=.55, mer=.85, w=.95, gap=.62, th=.42, ruin=.06, cop=True, foot=None):
    """parapet wall with coped merlons; some broken"""
    for p in pans:
        W = p.u1 - p.u0; n = max(1, int(round((W + (0 if p.r else gap)) / (w + gap)))); s = (W + (0 if p.r else gap)) / n
        a0 = p.u0 + (gap / 2 if p.r else 0); mw = s - gap
        iv = [(a0 + i*s, a0 + i*s + mw) for i in range(n)]
        tops = [v + base + (mer * U(.15, .6) if U() < ruin else mer) for _ in iv]
        def clip(va, vb):
            if va < v + base - .05: return [(p.u0, p.u1)]
            return [q for q, t in zip(iv, tops) if (va + vb) / 2 < t]
        stone(p, v, v + base, foot=foot or v - 9, top=v + 2); stone(p, v + base, v + base + mer, clip=clip, foot=v - 9, top=v + base + mer + .2)
        inner = th + .02
        mbox(p, p.u0, p.u1, v, v + base, -th, .0, 'mortar')
        for (a, b), t in zip(iv, tops):
            mbox(p, a, b, v + base - .02, t, -th, .0, 'mortar')
            if cop and t >= v + base + mer:
                mbox(p, a - .07, b + .07, t, t + .13, -th - .06, .15, 'trim', .012)
                mbox(p, a + .02, b - .02, t + .12, t + .26, -th + .05, .04, 'trim', .012, slope=.08)
        for (a, b), (c, d) in zip(iv[:-1], iv[1:]): mbox(p, b, c, v + base, v + base + .08, -th, .12, 'trim', .008)

# ------------------------------------------------------------------ roofs
def tiles(S, Ls, wfn=None, tw=.30, ex=.32, miss=.022, mat='slate', keep_back=False):
    """slates on surface S(a,s), a across 0..1, s from eave 0 to ridge 1, Ls = slope length"""
    n = max(3, int(Ls / ex)); rows = []
    for i in range(n):
        s = i / n; p, q = S(A3([0., 1.]), A3([s, s]))[:2]
        w = np.linalg.norm(q - p) if wfn is None else wfn(s)
        k = int(round(w / tw))
        if k < 1: k = 1
        e = (np.arange(k + 1) - (.5 if i % 2 else 0)) / k
        if i % 2: e = np.r_[e, 1.]
        e = np.clip(e, 0, 1); e[1:-1] += rng.normal(0, .06, len(e) - 2) / k
        for a, b in zip(e[:-1], e[1:]):
            if b - a > .15 / k: rows.append((a, b, s, min(1, (i + 1.55) / n)))
    B = A3(rows); a, b, s0, s1 = B.T; mid = (a + b) / 2; h = 1e-3
    N = unit(np.cross(S(np.minimum(mid + h, 1), s0) - S(np.maximum(mid - h, 0), s0), S(mid, np.minimum(s0 + h, 1)) - S(mid, s0)))
    c = S(mid, s0)
    k = (U(n=len(a)) > miss) & (vnoise(c*[.9, .9, 1.3], 61) < .885)
    if not keep_back: k &= np.einsum('ij,ij->i', N, CAM - c) > -14
    a, b, s0, s1, N = a[k], b[k], s0[k], s1[k], N[k]; m = len(a)
    g = (b - a) * .035; drop = rng.normal(0, .035, m) / Ls * (U(n=m) < .6) - (U(n=m) < .02) * .1 / Ls
    lift = U(.05, .12, m)[:, None]; tk = .05
    j = lambda x: rng.normal(0, x, m)
    p0 = S(a + g, np.maximum(0, s0 + drop + np.abs(j(.02)) / Ls)); p1 = S(b - g, np.maximum(0, s0 + drop + np.abs(j(.02)) / Ls))
    p2, p3 = S(b - g, s1), S(a + g, s1)
    top = [p0 + N * (lift + j(.008)[:, None]), p1 + N * (lift + j(.008)[:, None]), p2 + N * .02, p3 + N * .02]
    V = np.stack(top + [q - N * tk for q in top], 1).reshape(-1, 3)
    F = A3([[0, 1, 2, 3], [4, 5, 1, 0], [5, 6, 2, 1], [7, 4, 0, 3]])
    s = np.repeat(s0, 8); tone = U(n=m); row = np.round(s0 * n)
    tone = np.where(row % 9 >= 7, tone * .22, tone)             # dark courses band the roofs
    add(mat, V, (F[None] + 8 * np.arange(m)[:, None, None]).reshape(-1, 4), np.stack([np.repeat(tone, 8), (1 - s) * Ls, s * Ls], 1))
    ga, gs = np.meshgrid(np.linspace(0, 1, 7), np.linspace(0, 1, 15)); V = S(ga.ravel(), gs.ravel())
    add('under', V, [[r*7+i, r*7+i+1, r*7+i+8, r*7+i+7] for r in range(14) for i in range(6)])

def finial(x, y, z, h, vane=True, s=1.):
    lathe('iron', x, y, [(.13*s, z - .25), (.15*s, z), (.05*s, z + .08), (.05*s, z + h*.2), (.15*s, z + h*.27), (.15*s, z + h*.32), (.04*s, z + h*.4), (.03*s, z + h*.62), (.075*s, z + h*.65), (.02*s, z + h*.7), (.006, z + h)], 8)
    if vane:
        a = U(-.5, .5); d = A3([cos(a), sin(a), 0]) * rng.choice([-1, 1]); o = A3([x, y, z + h*.78]); L = .62 * s
        P2 = [(0, 0), (L*.7, .05*s), (L, .17*s), (L*.72, .16*s), (L, .33*s), (0, .26*s)]
        V = [o + d*p + [0, 0, q] for p, q in P2]; add('iron', V, [[0, 1, 2, 3], [0, 3, 4, 5]])
        tube('iron', [o - d*.3*s + [0, 0, .12*s], o + [0, 0, .12*s]], .022*s, 4)
SPIRES = {}
def spire(x, y, v, ap, h, n=8, rot=0., over=.35, fl=.3, fin=1.2, lean=None, tw=.30, vane=True, name=None, crock=False):
    """slender slate spire with a flared eave, lead hip rolls and a finial"""
    R = ap / cos(pi / n) if n < 12 else ap
    lean = rng.normal(0, .012 * h, 2) if lean is None else lean
    r = lambda s: R * (1 - s) ** 1.04 + over * (1 - s) ** 9 + fl * R * .35 * (1 - s) ** 5 * (1 - s) + .03
    def base(ang, s):
        q = r(s); return np.stack([x + q * np.sin(ang) + lean[0] * s**2, y - q * np.cos(ang) + lean[1] * s**2, v + h * s], -1)
    f = 1 if n >= 12 else n; Ls = sqrt(h*h + R*R)
    if n >= 12:
        S = lambda a, s: base(rot + a * 2 * pi, np.asarray(s)); tiles(S, Ls, lambda s: 2 * pi * r(s), tw)
    else:
        for i in range(n):
            a0 = rot + (i - .5) * 2 * pi / n; a1 = a0 + 2 * pi / n
            S = lambda a, s: base(a0, np.asarray(s)) * (1 - np.asarray(a)[:, None]) + base(a1, np.asarray(s)) * np.asarray(a)[:, None]
            tiles(S, Ls, None, tw)
            ss = np.linspace(0, 1, max(6, int(h / .5)))
            pts = base(a0, ss) * 1.; off = np.stack([np.full_like(ss, sin(a0)), np.full_like(ss, -cos(a0)), ss * 0 + .3], 1) * .05
            if cos(a0) > -.5:
                for q in range(len(ss) - 1): tube('lead', [pts[q] + off[q], pts[q+1] + off[q+1] * .6], [.095, .075], 5)
                if crock:
                    for q in ss[1:-1:2]:
                        c = base(a0, A3([q]))[0] + A3([sin(a0), -cos(a0), .4]) * .16; boxes('lead', [c], [.05, .05, .11], rotz(a0))
    m = 24 if n >= 12 else n; an = rot + (np.arange(m) - .5) * 2 * pi / m
    e = base(an, np.zeros(m)); e[:, 2] -= .05
    add('timber', np.vstack([e, [x, y, v + .1]]), [[(i+1) % m, i, m] for i in range(m)])
    tip = (x + lean[0], y + lean[1], v + h)
    finial(*tip, fin, vane, min(1., .45 + ap * .22))
    if name: SPIRES[name] = [tip[0], tip[2] + fin, -tip[1]]
def rotz(a): return A3([[cos(a), -sin(a), 0], [sin(a), cos(a), 0], [0, 0, 1.]])

def slope(p00, p10, p01, p11, sag=.12, fl=.35, **k):
    """roof plane: p00,p10 eave ends, p01,p11 ridge ends"""
    p00, p10, p01, p11 = (A3(p, float) for p in (p00, p10, p01, p11))
    out = unit(((p00 + p10) - (p01 + p11)) * [1, 1, 0])
    def S(a, s):
        a = np.asarray(a, float)[:, None]; s = np.asarray(s, float)[:, None]
        q = (p00*(1-a) + p10*a)*(1-s) + (p01*(1-a) + p11*a)*s
        return q - A3([0, 0, 1.])*(sag*4*a*(1-a)*(.3+.7*s)) - A3([0, 0, 1.])*(np.sin(pi*s)*fl) + out*fl*.0
    tiles(S, np.linalg.norm((p00 + p10 - p01 - p11) / 2), **k)
def ridge(p, q, sag=.12, crest=True):
    p, q = A3(p, float), A3(q, float); L = np.linalg.norm(q - p); n = int(L / .45); t = np.linspace(0, 1, n + 1)
    pts = p + (q - p) * t[:, None]; pts[:, 2] += .06 - sag * 4 * t * (1 - t)
    for i in range(n): tube('lead', [pts[i], pts[i+1] + (pts[i+1]-pts[i])*.05], [.15, .13], 6)
    if crest:
        for i in range(n):
            c = (pts[i] + pts[i+1]) / 2
            if U() > .12: lathe('iron', c[0], c[1], [(.03, c[2]), (.03, c[2]+.25), (.08, c[2]+.33), (.0, c[2]+.52)], 4)

def gable_wall(pan, v0, vapex, hw, v1, ops=(), coping=True, crocks=True):
    """triangular gable above v0 with raked coping, crockets and an apex cross"""
    H = vapex - v0
    f = lambda va, vb: [(-max(.02, hw*(1-((va+vb)/2-v0)/H)), max(.02, hw*(1-((va+vb)/2-v0)/H)))]
    stone(pan, v0, vapex - .15, ops, clip=f, foot=v0 - 9)
    if coping:
        for s in (-1, 1):
            n = max(3, int(sqrt(H*H + hw*hw) / .6)); t = np.linspace(-.04, 1, n + 1)
            for i in range(n):
                a, b = t[i], t[i+1] - .006
                V = [pan.P(s*(hw+.12)*(1-q), v0 + H*q + dz, d) for d in (.22, -.4) for q, dz in ((a, -.12), (b, -.12), (b, .2), (a, .2))]
                hexa('trim', A3(V) + rng.normal(0, .008, (8, 3)), (U(), .1, 9))
                if crocks and i % 2 == 1:
                    c = pan.P(s*(hw+.16)*(1-b), v0 + H*b + .36, 0.); boxes('trim', [c], [.1, .1, .15], rotz(U(0, 1)))
        c = pan.P(0, vapex, -.1); lathe('trim', c[0], c[1], [(.2, vapex), (.22, vapex+.3), (.1, vapex+.42), (.09, vapex+.8), (.2, vapex+.95), (.0, vapex+1.35)], 6)

def pinnacle(x, y, v, w, h, rot=0.):
    """crocketed stone pinnacle"""
    P = rect(x, y, w, w, rot=rot); s = h * .4
    for p in P: stone(p, v, v + s, course=.3, L=w*.6, dep=.03)
    band(P, v + s, THIN)
    R = w * .62
    prof = [(R*1.12, v+s), (R*1.0, v+s+.1), (R*.45, v+s+(h-s)*.5), (.05, v+h-.25), (.11, v+h-.15), (.02, v+h+.12)]
    lathe('trim', x, y, prof, 4, rot + pi/4, (U(), .2, 9))
    for k in range(1, max(3, int((h - s) / .45))):
        t = k * .45 / (h - s)
        if t > .85: break
        for i in range(4):
            a = rot + pi/4 + i*pi/2; q = R*(1-t)*1.02 + .05
            boxes('trim', [[x + q*sin(a), y - q*cos(a), v+s+(h-s)*t]], [.055, .055, .08], rotz(a))
def buttress(pan, u, w, stages, pin=0., foot=None):
    """stepped buttress, stages = [(v0, v1, projection)...] bottom to top"""
    c = lambda d: pan.P(u, 0, d)
    for i, (v0, v1, d) in enumerate(stages):
        o = pan.P(u, v0, d); f = Pan(o[:2], pan.phi, w/2, 1.)
        l = pan.P(u - w/2, v0, d/2); r = pan.P(u + w/2, v0, d/2)
        L = Pan(l[:2], pan.phi - pi/2, d/2, 1.); Rr = Pan(r[:2], pan.phi + pi/2, d/2, 1.)
        for q in (f, L, Rr): stone(q, v0, v1, L=.6, foot=stages[0][0] if foot is None else foot, top=v1)
        nx = stages[i+1][2] if i + 1 < len(stages) else (0. if not pin else d)
        if nx < d:   # weathering
            hh = (d - nx) * 1.25
            V = pan.P([u-w/2-.06, u+w/2+.06]*3, [v1, v1, v1+.14, v1+.14, v1+hh, v1+hh], [d+.1, d+.1, d+.1, d+.1, nx, nx])
            V = np.vstack([V, pan.P([u-w/2-.06, u+w/2+.06], [v1, v1], [nx, nx])])
            add('trim', V, [[0,1,3,2],[2,3,5,4],[0,2,4,6],[1,7,5,3],[0,6,7,1]], (U(), .1, 9))
    if pin:
        d = stages[-1][2]; o = pan.P(u, 0, d/2); pinnacle(o[0], o[1], stages[-1][1], min(w, d)*1.02, pin, pan.phi)

def slab_arch(p, q, y, th, rise, top, n=12, mat='stone'):
    """voussoired half/whole arch in the X-Z plane: p,q springings (x,z), 'top' = straight extrados offset"""
    t = np.linspace(0, 1, n + 1); p, q = A3(p, float), A3(q, float)
    lo = p + (q - p)*t[:, None]; lo[:, 1] += rise(t)
    hi = p + (q - p)*t[:, None]; hi[:, 1] += top(t)
    for i in range(n):
        g = .008
        for a, b, m in ((lo, np.minimum(lo + [0, .42], hi), 'trim'), (np.minimum(lo + [0, .42], hi), hi, mat)):
            A, B, C, D = a[i], a[i+1], b[i+1], b[i]
            if C[1] - B[1] + D[1] - A[1] < .04: continue
            k = 1 if m == 'trim' else max(1, int((C[1]-B[1]+D[1]-A[1]) / 2 / .4))
            for r in range(k):
                f0, f1 = r / k, (r+1) / k; y0 = y - th/2 - U(0, .05); y1 = y + th/2
                a0, b0, b1, a1 = A+(D-A)*f0, B+(C-B)*f0, B+(C-B)*f1, A+(D-A)*f1
                V = [(a0[0]+g, y0, a0[1]+g), (b0[0]-g, y0, b0[1]+g), (b0[0]-g, y1, b0[1]+g), (a0[0]+g, y1, a0[1]+g),
                     (a1[0]+g, y0, a1[1]-g), (b1[0]-g, y0, b1[1]-g), (b1[0]-g, y1, b1[1]-g), (a1[0]+g, y1, a1[1]-g)]
                hexa(m, V, (U(), 1.5, 9))

def chimney(x, y, z0, z1, w=.8, d=.65, pots=2):
    P = rect(x, y, w, d)
    for p in P: stone(p, z0, z1, L=.45, course=.26, dep=.04)
    band(P, z1 - .5, THIN); band(P, z1, [(0, -.1), (.14, 0), (.16, .14), (.0, .2)]); cap(P, z1 + .1)
    for i in range(pots):
        px = x + (i - (pots-1)/2) * .38; h = U(.45, .75)
        lathe('trim', px, y, [(.15, z1), (.11, z1+h*.8), (.15, z1+h*.85), (.14, z1+h), (.08, z1+h), (.07, z1+.2)], 9)
def dormer(x, y, z, w=1.2, h=1.3, dep=1.8, l=0.):
    """front face at depth y, sill height z"""
    f = Pan((x, y), 0., w/2, 1.); rh = w * .95
    o = win(f, 0, z + .25, w*.46, h*.95, l, hood=False)
    stone(f, z, z + h, [o], course=.24, L=.35, dep=.04)
    gable_wall(f, z + h, z + h + rh, w/2, 0, [o], crocks=False)
    for s in (-1, 1):
        p = Pan((x + s*w/2, y + dep/2), s*pi/2, dep/2, 1.); stone(p, z - 1, z + h, course=.24, L=.4, dep=.04)
        e, r = (x + s*(w/2 + .16), z + h - .15), (x, z + h + rh)
        a, b = y - .12, y + dep + .6
        P0, P1 = ((e[0], b, e[1]), (e[0], a, e[1])) if s < 0 else ((e[0], a, e[1]), (e[0], b, e[1]))
        R0, R1 = ((r[0], b, r[1]), (r[0], a, r[1])) if s < 0 else ((r[0], a, r[1]), (r[0], b, r[1]))
        slope(P0, P1, R0, R1, sag=0, fl=.05, tw=.24, ex=.24, keep_back=True)
def balcony(pan, u, v, w=1.9, d=.85):
    for s in (-.36, 0, .36):
        for k in range(3): mbox(pan, u + s*w - .1, u + s*w + .1, v - .75 + k*.2, v - .55 + k*.2 + .02, 0, d*(.35 + .28*k), 'trim')
    mbox(pan, u - w/2, u + w/2, v - .15, v, 0, d + .08, 'trim')
    for z, hh in ((v + .78, .12),):
        mbox(pan, u - w/2, u + w/2, z, z + hh, d - .14, d + .06, 'trim')
        for s in (-1, 1): mbox(pan, u + s*(w/2 - .1) - .09, u + s*(w/2 - .1) + .09, z, z + hh, 0, d, 'trim')
    for i in range(int(w / .2) + 1):
        a = u - w/2 + .08 + i*.2
        if a < u + w/2: mbox(pan, a - .045, a + .045, v, v + .8, d - .09, d, 'trim', .004)
    for s in (-1, 1):
        for q in np.arange(.15, d - .1, .2): mbox(pan, u + s*(w/2-.1) - .04, u + s*(w/2-.1) + .04, v, v + .8, q - .04, q + .04, 'trim', .004)

def gargoyle(pan, u, v, L=1.15, s=1.):
    """winged beast leaning out of a wall top"""
    P = lambda d, z, w=0.: pan.P(u + w, v + z*s, d*L)
    tube('trim', [P(-.15, 0), P(.2, .06), P(.5, .12), P(.78, .24), P(.95, .22), P(1.18, .1)], A3([.2, .22, .19, .13, .15, .05])*s, 7)
    for w in (-1, 1):
        tube('trim', [P(.3, .0, w*.17*s), P(.45, -.24, w*.2*s), P(.62, -.3, w*.17*s)], [.08*s, .06*s, .04*s], 5)
        tube('trim', [P(.93, .32, w*.08*s), P(.86, .56, w*.15*s)], [.05*s, .008], 4)
        a = [P(.25, .15, w*.12*s), P(.02, .85, w*.42*s), P(.32, .62, w*.5*s), P(.42, .3, w*.4*s)]
        add('trim', a + [q - pan.n*.05 for q in a], [[0, 1, 2, 3], [7, 6, 5, 4]])
def statue(pan, u, v, h=1.9, w=.8):
    """robed figure on a corbel, under a spired canopy, against a dark niche"""
    q = arch(w, h*1.12, w*1.05); n = len(q)
    add('under', pan.P(u + np.r_[q[:, 0], 0], v + np.r_[q[:, 1], h*.4], .13), [[(i+1) % n, i, n] for i in range(n)])
    sweep(pan, u, v, w, h*1.12, w*1.05, [(.13, .08), (.13, .3), (.03, .32), (0, .14)], n=6, jamb=3)
    c = pan.P(u, 0, .34); k = h/1.9
    lathe('trim', c[0], c[1], [(.04, v-.62), (.16, v-.45), (.2, v-.3), (.4, v-.12), (.42, v), (.0, v)], 8, pan.phi)
    lathe('trim', c[0], c[1], [(r_*k, v + z_*k) for r_, z_ in ((.27, 0), (.22, .5), (.17, .95), (.25, 1.3), (.2, 1.42), (.07, 1.5), (.12, 1.6), (.12, 1.74), (.03, 1.86))], 9, attr=(.95, 5, 9))
    tube('trim', [c + pan.t*.24*k + [0, 0, v + 1.3*k], c + pan.t*.2*k + pan.n*.2 + [0, 0, v + .95*k], c - pan.t*.02 + pan.n*.24 + [0, 0, v + 1.0*k]], .06*k, 5, (.95, 5, 9))
    tube('iron', [c + pan.n*.27 + [0, 0, v + .02], c + pan.n*.25 + [0, 0, v + 1.2*k]], .03, 4)
    z = v + h*1.12 + .1; lathe('trim', c[0], c[1], [(.0, z), (.44, z), (.46, z+.18), (.22, z+.45), (.08, z+1.0), (.12, z+1.08), (.0, z+1.3)], 6, pan.phi + pi/6)
def banner(pan, u, v, w, h, d=.3):
    """swallow-tailed cloth on a pole, with a gilt border and sun"""
    tube('iron', [pan.P(u - w*.62, v, d), pan.P(u + w*.62, v, d)], .045, 5)
    for s in (-1, 1): tube('iron', [pan.P(u + s*w*.55, v + .1, 0), pan.P(u + s*w*.55, v, d)], .035, 4)
    a, b = np.meshgrid(np.linspace(-.5, .5, 13), np.linspace(0, 1, 19)); a, b = a.ravel(), b.ravel(); F = A3([[r*13+i, r*13+i+1, r*13+i+14, r*13+i+13] for r in range(18) for i in range(12)])
    fold = lambda a, b: d + .07*np.sin(a*15 + b*2)*b**.5 + .05*np.sin(b*7 + u)
    tail = lambda a, b: v - h*b - b**4*(np.abs(a)*2)*.5*w
    add('cloth', pan.P(u + a*w, tail(a, b), fold(a, b)), F, (.5, 9, 9))
    t = np.linspace(0, 1, 15)
    for s in (-1, 1): tube('gilt', pan.P(u + s*.43*w, tail(.43*s, t), fold(.43*s, t) + .03), .035, 4)
    x = np.linspace(-.5, .5, 11); tube('gilt', pan.P(u + x*w, tail(x, .97), fold(x, .97) + .03), .04, 4)
    r_ = np.linspace(0, 2*pi, 13); c, q = .2*np.cos(r_)*w, .30 + .2*np.sin(r_)*w/h
    tube('gilt', pan.P(u + c, v - h*q, fold(c/w, q) + .03), .035, 4)
    for k in range(8):
        y = A3([.0, .15] if k % 2 else [.05, .33])*w; e_ = k*pi/4; tube('gilt', pan.P(u + y*cos(e_), v - h*.30 - y*sin(e_), fold(y*cos(e_)/w, .3 + y*sin(e_)/h) + .03), [.05, .015], 4)
def chain(p, q, sag=.5, r=.045):
    p, q = A3(p, float), A3(q, float); n = int(np.linalg.norm(q - p)/.17); t = np.linspace(0, 1, n + 1)[:, None]
    c = p + (q - p)*t - A3([0, 0, 1.])*4*sag*t*(1 - t); d = unit(np.gradient(c, axis=0)); side = unit(np.cross(d, [0, 0, 1.])); up = np.cross(side, d); a = np.arange(9)*pi/4
    for i in range(n + 1):
        w = side[i] if i % 2 else up[i]; tube('iron', [c[i] + d[i]*.12*cos(x) + w*.065*sin(x) for x in a], r*.6, 4)
def frieze(pan, v, s=.62, d=.0):
    """row of carved quatrefoils"""
    n = max(1, int((pan.u1 - pan.u0 - .1)/s)); g = (pan.u1 - pan.u0)/n
    for i in range(n):
        u = pan.u0 + (i + .5)*g; bar(pan, circ(u, v, s*.38, 12), .07, d, d + .12, closed=True); bar(pan, circ(u, v, s*.3, 6, 4), .05, d, d + .1, closed=True)

TORCH = []
def torch(pan, u, v, e=1., d=.5, hang=False):
    p = pan.P(u, v, d); w = pan.P(u, v, 0.05)
    if hang:
        tube('iron', [pan.P(u, v + .75, .0), pan.P(u, v + .8, d)], .03, 5); tube('iron', [pan.P(u, v + .35, .0), pan.P(u, v + .78, d*.75)], .02, 4)
        tube('iron', [p + [0, 0, .78], p + [0, 0, .3]], .015, 4)
        lathe('iron', p[0], p[1], [(.0, p[2]+.34), (.05, p[2]+.3), (.17, p[2]+.17), (.15, p[2]+.14)], 6)
        lathe('iron', p[0], p[1], [(.14, p[2]-.14), (.15, p[2]-.18), (.0, p[2]-.22)], 6)
        for i in range(6):
            a = i*pi/3; q = p + A3([sin(a), -cos(a), 0])*.14; tube('iron', [q + [0, 0, -.15], q + [0, 0, .15]], .012, 3)
    else:
        tube('iron', [pan.P(u, v - .75, .02), pan.P(u, v - .35, d*.8), p - [0, 0, .12]], [.03, .035, .05], 6)
        lathe('iron', p[0], p[1], [(.04, p[2]-.3), (.13, p[2]-.12), (.14, p[2]-.04), (.1, p[2]-.06)], 8)
    lathe('flame', p[0], p[1], [(.02, p[2]-.08), (.075, p[2]+.0), (.055, p[2]+.1), (.0, p[2]+.24)], 7)
    TORCH.append((p + [0, 0, .06], e))

def ivy(pan, u, v0, h, spread=1.2, n=2600, stems=7, dmin=.09):
    """climbing stems with overlapping leaves"""
    for k in range(stems):
        m = int(h / .18 * U(.45, 1.)); a = np.cumsum(rng.normal(0, .075, m)) + U(-.35, .35)*spread; z = v0 + np.arange(m)*.18
        a = a * (1 + .5*np.arange(m)/m)
        if m < 3: continue
        tube('bark', pan.P(u + a, z, dmin), np.linspace(.035, .012, m), 4)
        c = n // stems; i = (np.abs(rng.normal(0, .42, c)) * m).astype(int) % m; f = 1 - i/m*.55
        uu = u + a[i] + rng.normal(0, .2, c)*f*spread; vv = z[i] + rng.normal(0, .2, c); dd = dmin + .02 + U(0, .15, c)*f
        leaves('ivy', pan.P(uu, vv, dd), pan.P(uu, vv, dd + 1) - pan.P(uu, vv, dd), U(.055, .115, c))
def leaves(mat, C, N, sz):
    c = len(C); N = unit(N + rng.normal(0, .55, (c, 3))); T = unit(np.cross(N, rng.normal(0, 1, (c, 3)))); B = np.cross(N, T); s = np.asarray(sz)[:, None]
    V = np.stack([C - B*s*1.1, C + T*s*.85 + N*s*.2, C + B*s*1.2, C - T*s*.85 + N*s*.2], 1).reshape(-1, 3)
    add(mat, V, np.arange(4*c).reshape(-1, 4), np.repeat(np.c_[U(n=c), U(n=c), U(n=c)], 4, 0))

# ------------------------------------------------------------------ rock
def h01(i, s):
    i = i.astype(np.int64); h = (i[..., 0]*73856093) ^ (i[..., 1]*19349663) ^ (i[..., 2]*83492791) ^ (s*2654435761 % (1 << 31))
    h = (h ^ (h >> 13)) * 1274126177; h = (h ^ (h >> 16)) & 0x7fffffff; h = (h * 48271) % 2147483647
    return h / 2147483647.
def shard(p, size, seed, tilt=1.):
    """Voronoi blocks with tilted flat faces: gives planes and sharp breaks rather than bumps"""
    q = p / size; I = np.floor(q); best = np.full(len(p), 1e9); val = np.zeros(len(p))
    for dx in (-1, 0, 1):
        for dy in (-1, 0, 1):
            for dz in (-1, 0, 1):
                J = I + [dx, dy, dz]; r = [h01(J, seed + k) for k in range(7)]
                D = q - J - np.stack(r[:3], -1); d = (D*D).sum(-1); m = d < best
                best = np.where(m, d, best)
                val = np.where(m, r[3] - .5 + tilt*(D[:, 0]*(r[4]-.5) + D[:, 1]*(r[5]-.5) + D[:, 2]*(r[6]-.5)), val)
    return val
def vnoise(p, seed=0):
    I = np.floor(p); f = p - I; f = f*f*(3 - 2*f); o = 0
    for c in range(8):
        b = A3([c & 1, c >> 1 & 1, c >> 2]); o = o + h01(I + b, seed)*np.prod(np.where(b, f, 1 - f), -1)
    return o
TILT = A3([[.978, 0, .208], [.03, .99, -.14], [-.206, .143, .968]])
def disp(p):
    q = p @ TILT.T + (vnoise(p*.35, 3)[:, None] - .5)*.9
    f = 3.0*shard(q, A3([4.5, 4.5, 7.]), 11, .9) + 1.5*shard(q, A3([2., 2., 2.6]), 23)
    z0 = q[:, 2:]*A3([[1., 0, 0]]); k = q[:, 2]/1.3 + 1.5*vnoise(z0*.55, 9) + .5*vnoise(q*.4, 19); l = np.floor(k); g = np.stack([l, l*0, l*0], -1)   # uneven strata shelves
    w = np.clip((vnoise(p*.21, 31) - .3)*2.4, 0, 1)
    return f + w*(1.5*(h01(g, 77) - .5) + .6*h01(g, 78)*(k - l))
def disp_fine(p):
    q = p @ TILT.T + (vnoise(p*.35, 3)[:, None] - .5)*.9
    return .8*shard(q, A3([1.1, 1.1, .8]), 37, 1.3) + .36*shard(q, A3([.5, .5, .34]), 51, 1.4) + .16*shard(q, A3([.24, .24, .16]), 63, 1.4)
def facet(p, seed):
    """fractured blocks: every Voronoi cell is its own tilted plane"""
    ip = np.floor(p); best = np.full(len(p), 9e9); out = np.zeros(len(p))
    for dx in (-1, 0, 1):
        for dy in (-1, 0, 1):
            for dz in (-1, 0, 1):
                c = ip + A3([dx, dy, dz]); e = p - c - np.stack([h01(c, seed + k) for k in range(3)], -1); d2 = (e*e).sum(-1)
                n = np.stack([h01(c, seed + 3 + k) for k in range(3)], -1)*2 - 1; val = h01(c, seed + 7) - .5 + (e*n).sum(-1)*.9
                m = d2 < best; best = np.where(m, d2, best); out = np.where(m, val, out)
    return out
def disp_cliff(p):
    """tall split faces cut by dipping beds that step in and out"""
    vn = lambda q, k: vnoise(q, k)*2 - 1
    bed = p[:, 2] + .22*p[:, 0] - .12*p[:, 1] + .5*(vn(p*.12, 31) + .5*vn(p*.24, 32))
    row = lambda i, k: h01(np.stack([i, 0*i, 0*i], -1), k) - .5
    i = np.floor(bed/1.15); step = row(i, 41) + .3*(bed/1.15 - i - .5)
    q = p + .35*np.stack([vn(p*.7, 61 + k) for k in range(3)], -1)
    g = 3.6*facet(q*[.17, .17, .11], 71) + 1.3*facet(q*[.62, .62, .36], 81) + .46*facet(q*[1.7, 1.7, 1.05], 91) + .16*facet(q*4.3, 101)
    return g + .9*step + 1.6*row(np.floor(bed/3.7 + .3), 47), g
ROCKS = []
def crag(cx, cy, rx, ry, ztop, zbot, spread=.16, nt=1700, nz=820, seed=0, amp=1., dome=.0, sup=2.6, rim=.9):
    th = np.linspace(0, 2*pi, nt, endpoint=False); th = th - .45*np.sin(th)   # twice as dense on the visible front
    t = np.r_[np.linspace(.02, 1, nz//3)[:-1], 1 + np.linspace(0, 1, nz - nz//3)**1.15]
    TH, TT = np.meshgrid(th, t); TH, TT = TH.ravel(), TT.ravel()
    c, s = np.sin(TH), -np.cos(TH); R = (np.abs(c/rx)**sup + np.abs(s/ry)**sup)**(-1/sup)
    R = R*(1 + .13*(vnoise(np.stack([c*2.3 + 7 + seed, s*2.3, 0*c], -1), 5) - .5)*2)
    dz = np.maximum(0, TT - 1)*(ztop - zbot); k = np.minimum(TT, 1)
    z = ztop - dz + dome*(1 - k**2) + rim*(vnoise(np.stack([c*2.7 + 3 + seed, s*2.7, 0*c], -1), 15) - .5)*2*k**4*np.exp(-dz*.25)
    rr = R*k + spread*(dz + 6*(1 - np.exp(-dz*.3)))*(1 + .5*np.sin(TH*5 + seed))
    p = np.stack([cx + rr*c, cy + rr*s, z], -1); e = (disp(p + seed*13.7)*amp).reshape(len(t), nt)
    for _ in range(2):   # one-cell blur keeps the breaks but removes grid saw-teeth
        e = (np.roll(e, 1, 1) + 2*e + np.roll(e, -1, 1))/4
        e[1:-1] = (e[:-2] + 2*e[1:-1] + e[2:])/4
    e = e.ravel() + disp_fine(p + seed*13.7)*(.45 + .55*amp)
    w = np.clip((k - .75)/.25, 0, 1); d, g = disp_cliff(p + seed*13.7); d = d*(.35 + .65*amp); g = g*amp
    p[:, 0] += c*d*w*.8; p[:, 1] += s*d*w; p[:, 2] += e*(1 - w)*.5 + .22*g*w
    lim = 27.6*np.minimum(1, (72 + p[:, 1])/72); x = p[:, 0]                # keep off the picture border
    p[:, 0] = np.where(np.abs(x) > lim - 1.5, np.sign(x)*(lim - 1.5 + 1.5*np.tanh((np.abs(x) - lim + 1.5)/1.5)), x)
    n = len(t); i, j = np.meshgrid(np.arange(n - 1), np.arange(nt), indexing='ij'); q = (j + 1) % nt
    F = np.stack([i*nt+j, (i+1)*nt+j, (i+1)*nt+q, i*nt+q], -1).reshape(-1, 4)
    add('rock', p, F); ROCKS.append((p, F))

# ------------------------------------------------------------------ vegetation
def bare_tree(mat, p, h, seed, lean=(0., 0.), r0=None):
    g = np.random.default_rng(seed)
    def grow(p, d, L, r, lev):
        n = max(4, int(L / .22)); pts = [p]; ds = [d]
        for i in range(n):
            d = unit(d + g.normal(0, .17 + .05*lev, 3) + A3([lean[0], lean[1], .05 if lev < 3 else -.02])*.35); p = p + d*L/n; pts.append(p); ds.append(d)
        rr = r*np.linspace(1, .42 if lev < 4 else .2, n + 1); tube(mat, pts, rr, 6 if lev < 2 else 4)
        if lev >= 5 or r < .012: return
        k = g.integers(2, 4) + (lev == 0)*2
        for j in range(k):
            i = int(n*(g.uniform(.45, 1) if j else 1)); a = unit(g.normal(0, 1, 3)); q = unit(ds[i] + a*g.uniform(.55, 1.05))
            grow(pts[i], q, L*g.uniform(.5, .78), rr[i]*.72, lev + 1)
    grow(A3(p, float), unit([lean[0]*.4, lean[1]*.4, 1.]), h*.42, r0 or h*.035, 0)
def fir(mat, h, seed):
    g = np.random.default_rng(seed); n = 14; bend = g.normal(0, .03, 2)*h
    c = lambda t: A3([bend[0]*sin(t*2.6), bend[1]*t*t, h*t])
    tube('bark' + mat, [c(t) for t in np.linspace(-.12, 1, n)], np.linspace(.03*h, .006, n), 6)
    C, D, SZ = [], [], []; t = .14; side = g.uniform(0, 6.28)
    while t < .985:
        for a in g.uniform(0, 2*pi) + np.arange(5)*2*pi/5 + g.normal(0, .25, 5):
            wind = .75 + .35*cos(a - side)
            if g.uniform() < .16 + .25*(t < .35): continue
            L = h*.235*(1 - t)**.8*g.uniform(.6, 1.15)*wind + .06; m = max(3, int(L / .1)); o = c(t); q = np.linspace(0, 1, m)
            dr = -.42*q**1.2 + .22*q**3.2 - .1*q
            B = o + np.stack([cos(a)*L*q, sin(a)*L*q, L*dr], 1); tube('bark' + mat, B, np.linspace(.012*h*(1-t)+.006, .004, m), 3)
            ax = A3([cos(a), sin(a), -.35]); sd = A3([-sin(a), cos(a), 0])
            for i in range(m):
                for s in (-1, 1):
                    for r in range(4):
                        dd = unit(ax*g.uniform(.4, 1) + sd*s*g.uniform(.3, 1.1) + [0, 0, g.uniform(-.75, .1)])
                        C.append(B[i]); D.append(dd); SZ.append((.1 + .26*L*(1 - q[i]*.75))*g.uniform(.6, 1.1))
        t += .025 + .010*(1 - t)
    C, D, SZ = A3(C), A3(D), A3(SZ)[:, None]; sd = unit(np.cross(D, g.normal(0, 1, D.shape))); m = len(C); w = .035 + SZ*.09
    V = np.stack([C, C + D*SZ*.5 + sd*w, C + D*SZ, C + D*SZ*.5 - sd*w], 1).reshape(-1, 3)
    add('needle' + mat, V, np.arange(4*m).reshape(-1, 4), np.repeat(np.c_[g.uniform(0, 1, m), np.ones(m), np.ones(m)], 4, 0))
def shrub(p, r, n=260):
    d = unit(rng.normal(0, 1, (n, 3))); d[:, 2] = np.abs(d[:, 2])*.8
    leaves('ivy', p + d*r*U(.35, 1, n)[:, None], d, U(.05, .11, n))
    for k in range(5): tube('bark', [p - [0, 0, .1], p + d[k]*r*.5, p + d[k+9]*r*.3 + d[k]*r*.6], [.03, .02, .008], 4)

# ------------------------------------------------------------------ materials
MAT = {}; GLOW = []; FLAME = []
class NT:
    def __init__(s, name):
        s.m = bpy.data.materials.new(name); s.m.use_nodes = True; s.t = s.m.node_tree; s.t.nodes.clear(); MAT[name] = s.m
    def n(s, typ, ins=(), out=0, **pr):
        nd = s.t.nodes.new('ShaderNode' + typ)
        for k, v in pr.items(): setattr(nd, k, v)
        for k, v in (ins.items() if isinstance(ins, dict) else enumerate(ins)):
            if v is None: continue
            if isinstance(v, bpy.types.NodeSocket): s.t.links.new(v, nd.inputs[k])
            else: nd.inputs[k].default_value = v
        s.last = nd; return nd.outputs[out] if len(nd.outputs) else None
    def m_(s, op, a, b=None, c=None, clamp=False): return s.n('Math', [a, b, c], operation=op, use_clamp=clamp)
    def ramp(s, f, stops, interp='LINEAR'):
        o = s.n('ValToRGB', [f]); cr = s.last.color_ramp; cr.interpolation = interp
        while len(cr.elements) < len(stops): cr.elements.new(.5)
        for e, (p, c) in zip(cr.elements, stops): e.position = p; e.color = (*c, 1) if len(c) == 3 else c
        return o
    def mix(s, f, a, b, bt='MIX'):
        conv = lambda c: (*c, 1) if isinstance(c, tuple) and len(c) == 3 else c
        return s.n('Mix', {0: f, 6: conv(a), 7: conv(b)}, out=2, data_type='RGBA', blend_type=bt)
    def step(s, x, a, b): return s.n('MapRange', [x, a, b, 0., 1.], interpolation_type='SMOOTHSTEP')
    def noise(s, vec, sc, det=5., rough=.6, dist=0.): return s.n('TexNoise', {'Vector': vec, 'Scale': sc, 'Detail': det, 'Roughness': rough, 'Distortion': dist})
    def attr(s):
        s.n('Attribute', attribute_name='A'); return [s.n('SeparateXYZ', [s.last.outputs['Vector']])] and list(s.last.outputs)
    def pos(s, sc=(1, 1, 1)):
        p = s.n('NewGeometry'); return s.n('VectorMath', [p, sc], operation='MULTIPLY')
    def nz(s): s.n('NewGeometry'); return s.n('SeparateXYZ', [s.last.outputs['Normal']], out=2)
    def ao(s, d): return s.n('AmbientOcclusion', {'Distance': d}, out=1, samples=4, only_local=False)
    def out(s, col, rough=.8, bump=None, spec=.3, metal=0., emis=None, es=0., bd=.02, bs=1.):
        i = {'Base Color': (*col, 1) if isinstance(col, tuple) and len(col) == 3 else col, 'Roughness': rough, 'Specular IOR Level': spec, 'Metallic': metal}
        if bump is not None: i['Normal'] = s.n('Bump', {'Strength': bs, 'Distance': bd, 'Height': bump})
        if emis is not None: i['Emission Color'] = emis; i['Emission Strength'] = es
        s.n('OutputMaterial', [s.n('BsdfPrincipled', i)]); return s

def masonry(name, stops, mort=False):
    s = NT(name); r, top, bot = s.attr(); p = s.pos()
    big = s.noise(p, .16, 3); mid = s.noise(p, .9, 5, .65); fine = s.noise(p, 9., 6, .7)
    col = s.ramp(r, stops)
    col = s.mix(1., col, s.ramp(big, [(.32, (.42, .37, .36)), (.48, (.95, .95, .95)), (.68, (1.32, 1.16, .98))]), 'MULTIPLY')
    col = s.mix(1., col, s.ramp(fine, [(.25, (.55, .52, .5)), (.5, (1, 1, 1)), (.75, (1.25, 1.2, 1.15))]), 'MULTIPLY')
    # patches of paler limewash / repaired work
    pt = s.step(s.noise(s.pos((1, 1, 1.4)), .33, 6, .68), .60, .66); col = s.mix(s.m_('MULTIPLY', pt, .62), col, s.mix(fine, (.26, .17, .10), (.50, .36, .23)))
    # soot and rain streaks under ledges
    st = s.step(s.noise(s.pos((2.6, 2.6, .16)), 1., 4, .6), .38, .62)
    d = s.m_('EXPONENT', s.m_('MULTIPLY', top, -.30)); k = s.m_('MULTIPLY', s.m_('ADD', s.m_('MULTIPLY', d, .95), .26), st, clamp=True)
    col = s.mix(s.m_('MULTIPLY', k, .84), col, (.022, .018, .017))
    # damp and moss at the foot, on ledges and in the lower ward
    z = s.n('SeparateXYZ', [s.n('NewGeometry')], out=2)
    lo = s.m_('ADD', s.m_('EXPONENT', s.m_('MULTIPLY', bot, -.75)), s.m_('MULTIPLY', s.n('MapRange', [z, -9., 4., 1., 0.]), .34))
    up = s.m_('MULTIPLY', s.step(s.nz(), .35, .9), .75)
    w = s.step(s.m_('ADD', s.m_('MULTIPLY', s.m_('ADD', lo, up), .62), s.m_('SUBTRACT', mid, .5)), .32, .62)
    col = s.mix(s.m_('MULTIPLY', w, .68), col, s.ramp(fine, [(.3, (.018, .019, .010)), (.6, (.052, .054, .022)), (.8, (.095, .085, .040))]))
    a = s.ao(.9); col = s.mix(1., col, s.ramp(a, [(.2, (.20, .17, .16)), (.55, (.74, .70, .68)), (.9, (1.12, 1.12, 1.12))]), 'MULTIPLY')
    if mort: col = s.mix(.45, col, (.035, .026, .020))
    s.n('TexVoronoi', {'Vector': p, 'Scale': 5.5}); pit = s.last.outputs[0]
    b = s.m_('ADD', s.m_('MULTIPLY', fine, .7), s.m_('ADD', s.m_('MULTIPLY', s.noise(p, 32., 3), .3), s.m_('MULTIPLY', s.m_('MINIMUM', pit, .35), .6)))
    s.out(col, .88, b, .22, bd=.045)
masonry('stone', [(0, (.10, .040, .020)), (.10, (.20, .066, .025)), (.30, (.33, .108, .032)), (.60, (.52, .180, .046)), (.85, (.66, .250, .064)), (.95, (.62, .32, .125)), (1, (.40, .27, .17))])
masonry('mortar', [(0, (.040, .024, .015)), (1, (.075, .042, .025))], True)
masonry('trim', [(0, (.33, .195, .110)), (.5, (.50, .315, .185)), (1, (.64, .43, .270))])

def mk_slate():
    s = NT('slate'); r, dr, de = s.attr(); p = s.pos(); f = s.noise(p, 7., 6, .7); m = s.noise(p, .55, 5, .65)
    c = s.ramp(r, [(0, (.006, .020, .030)), (.22, (.012, .050, .062)), (.55, (.030, .112, .118)), (.82, (.065, .195, .185)), (.93, (.120, .215, .215)), (.97, (.095, .070, .055)), (1, (.045, .032, .028))])
    c = s.mix(1., c, s.ramp(m, [(.3, (.55, .6, .65)), (.55, (1, 1, 1)), (.75, (1.2, 1.25, 1.1))]), 'MULTIPLY')
    c = s.mix(s.m_('MULTIPLY', s.step(s.noise(p, 1.5, 6, .72), .56, .66), .75), c, (.085, .125, .035))
    st = s.step(s.noise(s.pos((3., 3., .22)), 1., 4), .52, .72); c = s.mix(s.m_('MULTIPLY', st, .5), c, (.012, .018, .02))
    a = s.ao(.4); c = s.mix(1., c, s.ramp(a, [(.25, (.16, .17, .2)), (.8, (1, 1, 1))]), 'MULTIPLY')
    s.out(c, s.n('MapRange', [f, .3, .7, .38, .75]), s.m_('ADD', f, s.m_('MULTIPLY', s.noise(p, 26., 3), .4)), .45, bd=.02)
mk_slate()
def simple(name, c0, c1, rough, metal=0., sc=5., bd=.015, sq=(1, 1, 1), spec=.3):
    s = NT(name); f = s.noise(s.pos(sq), sc, 5, .65); r = s.attr()[0]
    c = s.mix(s.m_('MULTIPLY_ADD', r, .4, s.m_('SUBTRACT', f, .2), True), c0, c1); s.out(c, rough, f, spec, metal, bd=bd)
simple('lead', (.018, .036, .042), (.075, .12, .125), .5, .3)
simple('iron', (.010, .010, .012), (.04, .03, .026), .5, .7)
simple('tracery', (.050, .028, .016), (.13, .075, .042), .85)
simple('cloth', (.13, .006, .008), (.30, .018, .020), .8, sq=(4, 4, .3)); simple('gilt', (.42, .22, .05), (.75, .45, .12), .4, .5)
simple('timber', (.016, .010, .007), (.062, .038, .023), .75, sq=(5, 5, .5))
simple('under', (.006, .009, .011), (.014, .02, .022), .9)
simple('bark', (.018, .015, .013), (.06, .05, .042), .9, sq=(3, 3, .7), sc=6, bd=.03)
MAT['bark1'] = MAT['bark2'] = MAT['bark3'] = MAT['bark']
simple('needle', (.006, .015, .013), (.026, .05, .034), .75); MAT['needle1'] = MAT['needle2'] = MAT['needle3'] = MAT['needle']
simple('ivy', (.010, .022, .007), (.055, .085, .024), .55)
def mk_rock():
    s = NT('rock'); p = s.pos(); n1 = s.noise(p, .5, 8, .6); n2 = s.noise(s.pos((1, 1, 2.2)), 3.2, 9, .68)
    c = s.ramp(n1, [(.3, (.040, .050, .070)), (.5, (.090, .108, .140)), (.7, (.170, .192, .228))])
    c = s.mix(s.m_('MULTIPLY', s.m_('SUBTRACT', 1., s.step(n2, .35, .6)), .65), c, (.022, .027, .039))
    c = s.mix(s.m_('MULTIPLY', s.step(s.noise(p, .27, 4), .55, .7), .25), c, (.085, .066, .052))
    g = s.m_('MULTIPLY', s.step(s.nz(), .45, .85), s.step(n1, .35, .55)); c = s.mix(g, c, s.mix(n2, (.022, .032, .016), (.06, .07, .03)))
    c = s.mix(s.m_('MULTIPLY', s.m_('SUBTRACT', 1., s.step(s.ao(1.4), .3, .95)), .78), c, (.007, .009, .015))
    s.n('TexVoronoi', {'Vector': s.pos((1.1, 1.1, .6)), 'Scale': 1.6}, feature='DISTANCE_TO_EDGE'); cr = s.m_('MULTIPLY', s.m_('MINIMUM', s.last.outputs[0], .06), 5.8)
    s.out(c, .85, s.m_('ADD', n2, cr), .3, bd=.18, bs=.85)
mk_rock()
def mk_glass():
    s = NT('glass'); r, q, h = s.attr(); s.n('Attribute', attribute_name='uvm'); s.n('SeparateXYZ', [s.last.outputs['Vector']]); u, v = s.last.outputs[0], s.last.outputs[1]
    L = None
    for op in ('ADD', 'SUBTRACT'):
        x = s.m_('ABSOLUTE', s.m_('SUBTRACT', s.m_('FRACT', s.m_('MULTIPLY', s.m_(op, s.m_('MULTIPLY', u, 1.5), v), 2.3)), .5))
        e = s.step(x, .5, .42); L = e if L is None else s.m_('MULTIPLY', L, e)
    p = s.pos(); n = s.noise(p, 1.3, 3); pane = s.n('TexWhiteNoise', [s.n('VectorMath', [p, (.2, .2, .2)], operation='SNAP')])
    t = s.m_('DIVIDE', v, h); g = s.ramp(t, [(0, (.35, .35, .35)), (.22, (1, 1, 1)), (.55, (.62, .62, .62)), (1, (.2, .2, .2))])
    e = s.m_('MULTIPLY', s.m_('MULTIPLY', s.m_('MULTIPLY', L, g), s.n('MapRange', [n, .35, .65, .35, 1.25])), s.m_('MULTIPLY_ADD', pane, .5, .7))
    c = s.ramp(s.m_('MULTIPLY', e, r, clamp=True), [(0, (1, .20, .035)), (.5, (1, .36, .085)), (1, (1, .55, .20))])
    hue = s.ramp(s.n('TexWhiteNoise', [s.n('VectorMath', [p, (.42, 9., .42)], operation='SNAP')]), [(0, (1, 1, 1)), (.70, (1, .22, .16)), (.80, (.25, .85, .75)), (.88, (1, 1, .35))], 'CONSTANT')
    c = s.mix(s.m_('MULTIPLY', s.m_('GREATER_THAN', h, 4.), .45), c, s.mix(1., c, hue, 'MULTIPLY'))   # stained panes, big windows only
    k = s.n('Value'); GLOW.append(s.last)
    s.out((.012, .016, .02), .18, None, .6, emis=c, es=s.m_('MULTIPLY', s.m_('MULTIPLY', e, r), k))
mk_glass()
def mk_emit(name, col, lst):
    s = NT(name); k = s.n('Value'); lst.append(s.last); s.out((.02, .015, .01), .6, emis=col, es=k)
mk_emit('flame', (1, .45, .12, 1), FLAME)
def mk_dial():
    s = NT('dial'); f = s.noise(s.pos(), 4., 5); c = s.ramp(f, [(.3, (.30, .22, .13)), (.7, (.55, .45, .30))]); k = s.n('Value'); GLOW.append(s.last)
    s.out(c, .6, emis=(1, .50, .17, 1), es=s.m_('MULTIPLY', s.m_('MULTIPLY', k, f), .16))
mk_dial()

# ------------------------------------------------------------------ BUILD
print('build'); 
# rock first, so everything else can be dropped on to it
crag(-1.8, 2.5, 16.6, 12.2, -3.9, -21, spread=.17, seed=0, dome=1.2, rim=1.8)
crag(25.0, 2.6, 1.75, 2.6, -2.9, -21, spread=.09, nt=420, nz=380, seed=3, amp=.42, rim=.5)              # stack of the outlying tower
crag(-17.0, 4.2, 3.4, 3.4, 1.2, -7, spread=.22, nt=420, nz=240, seed=5, amp=.62)                # knoll under the flyer pier
crag(-20.4, -.8, 2.3, 3.0, -1.6, -18, spread=.15, nt=420, nz=360, seed=8, amp=.55)
crag(16.9, -3.8, 2.3, 2.0, -1.8, -18, spread=.16, nt=380, nz=300, seed=9, amp=.55)
crag(-9.0, -8.3, 2.2, 1.3, -3.0, -12, spread=.28, nt=340, nz=220, seed=12, amp=.5)
crag(-6.5, -11.2, 6.5, 1.9, -7.6, -19, spread=.22, nt=600, nz=260, seed=14, amp=.6)
crag(5.4, -10.8, 3.2, 1.7, -4.9, -19, spread=.24, nt=440, nz=300, seed=17, amp=.6)
off = 0; VV, FF = [], []
for p, F in ROCKS: VV.append(p); FF.append(F + off); off += len(p)
BVH = BVHTree.FromPolygons(np.concatenate(VV).tolist(), np.concatenate(FF).tolist())
def drop(x, y, z=30.):
    h = BVH.ray_cast(Vector((x, y, z)), Vector((0, 0, -1)))[0]; return A3(h) if h else None

def curtain(p, q, v0, vt, wins=(), foot=-5.):
    w = seg(p, q); ops = [win(w, u, v, .24, 1.5, 0, 'slit') for u, v in wins]
    stone(w, v0, vt, ops, foot=foot); band([w], vt, STR); crenel([w], vt + .15, foot=foot, ruin=.14)
    b = seg(q, p); add('mortar', b.P([b.u0, b.u1, b.u1, b.u0], [v0, v0, vt + .7, vt + .7], .42), [[0, 1, 2, 3]]); return w

# --- outer ward
A, B, C, DD, E, F_ = (-18.2, -2.2), (-12.6, -7.0), (-.6, -8.0), (6.2, -8.0), (14.9, -5.6), (18.6, -1.6)
w1 = curtain(A, B, -8, .7, [(-1.2, -1.4), (1.6, -1.4)]); w2 = curtain(B, C, -8, 1.7, [(-3.6, -.9), (-.6, -.9), (2.5, -.9)])
w3 = curtain(DD, E, -8, 2.6, [(-1.6, -1.1), (1.8, -1.1)]); w4 = curtain(E, F_, -8, 1.3, [(-.8, -1.6), (2.0, -1.6)])
for w, u in ((w2, -2.1), (w2, 1.0), (w2, 4.2), (w3, 0.1), (w1, .3)): buttress(w, u, .85, [(-8, -2.2, 1.15), (-2.2, .3, .7)], foot=-5)
for w in (w1, w2, w3, w4): band([w], -3.6, PLINTH)
# ruined drum at the far left
R0 = drum(-19.6, -1.6, 2.35, (1, .05)); jag = [U(-.35, .35) for _ in range(64)]
def ruin_top(va, vb):
    out = []; P = R0[0]
    for i in range(64):
        o_ = .16*sin(va*41); a, b = P.u0 + i*(P.u1-P.u0)/64 + o_*(i > 0), P.u0 + (i+1)*(P.u1-P.u0)/64 + o_*(i < 63); m = (a+b)/2/2.35
        t = 4.3 + 3.0*sin(m*.9 - 1.3)*1. + 1.1*sin(m*3.1 + .6) + jag[i]*2.0
        if (va+vb)/2 < t: out.append((a, b))
    o = []
    for q in out:
        if o and abs(o[-1][1] - q[0]) < 1e-6: o[-1] = (o[-1][0], q[1])
        else: o.append(q)
    return o
ops = [win(R0[0], .5, -.6, .26, 1.6, 0, 'slit'), win(R0[0], -1.6, 1.6, .7, 1.7, 0, hood=False), win(R0[0], 1.9, 1.3, .7, 1.7, 0, hood=False)]
stone(R0[0], -9, 9, ops, clip=ruin_top, foot=-5, top=5.5); band(R0, -3.4, PLINTH); band(R0, .6, STR)
R1 = Pan((-19.6, -1.6), 0., pi*1.8, r=1.8, inv=True); stone(R1, -4, 9, clip=lambda a, b: [(-y*1.8/2.35, -x*1.8/2.35) for x, y in ruin_top(a + .25, b + .25)][::-1])
cap(R0, .4)
for i in range(4): # surviving roof timbers
    a = .8 + i*.5; tube('timber', [(-19.6 + 2*sin(a), -1.6 - 2*cos(a), 4.2 + .3*i), (-19.6 + .4*sin(a), -1.6 - .4*cos(a), 7.6 + rng.normal(0, .5))], .09, 4)
# corner turret B, slender with a slate spire
def turret(x, y, ap, n, v0, vt, h, wins=(), strs=(), corb=True, rot=0., bat=0., foot=None, name=None, fin=1.1, over=.32, lean=None, crock=False):
    P = poly(x, y, ap, n, rot, (vt - 2, bat)) if n < 12 else drum(x, y, ap, (vt - 2, bat)); by = {}
    for i, u, v, w, hh, l in wins: by.setdefault(i, []).append(win(P[i], u, v, w, hh, l, 'slit' if w < .3 else 'lancet', hood=False))
    top = vt - (.75 if corb else 0)
    for i, p in enumerate(P): stone(p, v0, top, by.get(i, ()), foot=foot if foot is not None else v0, L=.62)
    for v in strs: band(P, v, STR if ap > 1 else THIN)
    if corb:
        corbels(P, top, .22, .75, .5); Q = poly(x, y, ap + .22, n, rot) if n < 12 else drum(x, y, ap + .22)
        band(Q, vt + .12, CORN); 
    spire(x, y, vt + .22, ap + (.22 if corb else .05), h, n if n < 12 else 18, rot, over=over, name=name, fin=fin, lean=lean, crock=crock)
    return P
turret(*B, 1.5, 8, -9, 4.9, 6.0, [(0, 0, 2.4, .5, 1.6, .7), (7, 0, .2, .24, 1.3, 0), (1, 0, 2.4, .5, 1.6, 0), (0, 0, -2.6, .24, 1.3, 0)], [1.7, -.6], bat=.03, foot=-5)
# right drum with a timber hoarding
P = drum(*E, 2.0, (2, .05)); ops = [win(P[0], -.5, .1, .24, 1.4, 0, 'slit'), win(P[0], .9, -2.2, .24, 1.4, 0, 'slit')]
stone(P[0], -9, 2.0, ops, foot=-5); band(P, -3.6, PLINTH); band(P, .3-.6, STR); corbels(P, 1.5, .5, .8, .8)
H = drum(*E, 2.55); band(H, 2.35, THIN, 'timber')
for a in np.linspace(-1.9, 1.9, 44):
    u = a*2.55; mbox(H[0], u - .105, u + .105, 2.35 + rng.normal(0, .03), 3.95, -.08, .02 + U(0, .03), 'timber')
for a in np.linspace(-1.75, 1.75, 8): mbox(H[0], a*2.55 - .3, a*2.55 + .3, 3.0, 3.35, .02, .045, 'iron')
for z in (2.6, 3.75): band(H, z, [(.0, -.07), (.09, -.06), (.09, .06), (0, .07)], 'timber')
spire(*E, 3.95, 2.6, 4.0, 18, over=.4, fl=.35, name=None, lean=(.15, 0))
FT = drum(*F_, 1.5, (2, .05)); stone(FT[0], -9, 1.0, [win(FT[0], -.3, -1.6, .24, 1.3, 0, 'slit')], foot=-4); corbels(FT, .6, .3, .7, .6); FT = drum(*F_, 1.8); band(FT, 1.4, STR); crenel(FT, 1.5, .4, .7, .75, .5, .35, ruin=.2)

# --- gatehouse
gx, gy = 2.8, -8.6; G = rect(gx, gy + 1.8, 4.6, 4.4); f = G[0]; gz = -3.6
gate = dict(u=0, half=half_fn(gz, 2.7, 4.3, 2.7*.85))
ow = [win(f, -1.35, 2.7, .5, 1.7, .6, hood=False), win(f, 1.35, 2.7, .5, 1.7, 1., hood=False), win(f, 0, 2.5, .85, 2.3, 1.1)]
stone(f, -8, 5.4, [gate] + ow, foot=-4.4)
for p in G[1:]: stone(p, -8, 5.4, foot=-5)
for e0, dd in ((.95, .22), (.62, .02), (.32, -.45), (0., -.95)):  # four receding orders
    sweep(f, 0, gz, 2.7, 4.3, 2.7*.85, [(e0, 0 if dd > 0 else dd), (e0, dd + .06), (e0 - .08, dd + .1), (e0 - .2, dd + .08), (e0 - .28, dd), (e0 - .33, dd - .52)], n=9)
q = arch(2.7, 4.3, 2.7*.85); n = len(q)
add('under', f.P(np.r_[q[:, 0], 0], gz + np.r_[q[:, 1], 1.8], -3.2), [[(i+1) % n, i, n] for i in range(n)])
hf = gate['half']
for u in np.arange(-1.2, 1.21, .3):
    zt = max([z for z in np.arange(gz, gz + 4.3, .05) if hf(z) > abs(u)], default=gz); zb = gz + 1.75
    mbox(f, u - .045, u + .045, zb, zt, -1.55, -1.45, 'iron', .003)
    c = f.P(u, 0, -1.5); lathe('iron', c[0], c[1], [(0, zb - .28), (.055, zb), (.045, zb + .05)], 4)
for z in np.arange(gz + 1.95, gz + 4.2, .36):
    x = hf(z); mbox(f, -x, x, z - .04, z + .04, -1.6, -1.5, 'iron', .003)
band(G, 2.0, STR); band(G, -3.7, PLINTH[2:])
corbels(G, 4.6, .5, .85, .72); GP = rect(gx, gy + 1.8, 5.6, 5.4); band(GP, 5.5, STR); crenel(GP, 5.6, .5, .8, .75, .5, ruin=0)
c = f.P(0, 5.1, .52) ; mbox(f, -.42, .42, 1.15, 2.15, 0, .16, 'trim'); mbox(f, -.28, .28, 1.27, 2.03, .15, .22, 'iron')
for s, hh, sp in ((-1, 7.3, 6.4), (1, 5.9, 5.2)):
    turret(gx + s*3.05, gy + .2, 1.12, 8, -9, hh, sp, [(0, 0, 3.6, .24, 1.3, 0), (0, 0, -.4, .24, 1.3, 0), (7, 0, 1.2, .24, 1.3, 0)] + ([(0, 0, 5.2, .24, 1., 0)] if s < 0 else []), [2.0, 5.0] if s < 0 else [2.0], bat=.03, foot=-4.4, name='gate' if s < 0 else None)
hx, hy = 2.0, 1.9; cx, cy = gx, gy + 2.2
a, b, c_, d = (cx-hx, cy-hy, 6.1), (cx+hx, cy-hy, 6.1), (cx+hx, cy+hy, 6.1), (cx-hx, cy+hy, 6.1); r0, r1 = (cx-.5, cy, 10.2), (cx+.5, cy, 10.2)
slope(a, b, r0, r1); slope(b, c_, r1, r1); slope(d, a, r0, r0); slope(c_, d, r1, r0); ridge(r0, r1, .02)
for p_, r_ in ((a, r0), (b, r1)): tube('lead', [p_, r_], .1, 5)
for s in (-.5, .5): finial(cx + s, cy, 10.2, .9, s > 0, .6)
# landing and stair winding down to the left
def steps(x0, y, z0, n, w, sx, run=.42, rise=.2):
    for i in range(n):
        x = x0 + sx*i*run; z = z0 - i*rise
        boxes('trim', [[x + sx*run/2, y, z - .1]], [run/2 + .04, w/2, .1 + U(0, .008)], rotz(rng.normal(0, .008)))
        boxes('mortar', [[x + sx*run/2, y, z - 3.2]], [run/2 + .01, w/2 - .12, 3.05])
boxes('trim', [[gx + i*.8 - 1.6, gy - 1.6 - j*.8 + 1.0, gz - .1] for i in range(5) for j in range(5)], [.385, .385, .09])
boxes('mortar', [[gx, gy - 1.6, gz - 3.2]], [2.0, 1.6, 3.08])
steps(gx - 2.0, gy - 2.1, gz, 21, 2.2, -1)
S0 = seg((gx - 2 - 21*.42, gy - 3.45), (gx + 2.1, gy - 3.45)); Lx = S0.hw
def stair_line(u): return gz - max(0, (Lx - 4.1 - (u - 0) - 0) if u < Lx - 4.1 else 0)*(.2/.42)
def st_clip(off):
    def g(va, vb):
        us = np.linspace(S0.u0, S0.u1, 60); ok = [u for u in us if stair_line(u) + off > (va + vb)/2]
        return [(min(ok), S0.u1)] if ok else []
    return g
stone(S0, -11, gz + .55, clip=st_clip(.55), foot=-6)
us = np.linspace(S0.u0, S0.u1, 17)
for a, b in zip(us[:-1], us[1:]):
    za, zb = stair_line(a) + .6, stair_line(b) + .6
    V = [S0.P(u, z, d) for z_ in (0, .17) for u, z, d in ((a+.01, za + z_, .16), (b-.01, zb + z_, .16), (b-.01, zb + z_, -.36), (a+.01, za + z_, -.36))]
    hexa('trim', A3(V) + rng.normal(0, .01, (8, 3)), (U(), .3, 9))
for u in (S0.u1 - .2, S0.u1 - 4.0, S0.u0 + 4.6):   # lamp piers
    z = stair_line(u); c = S0.P(u, 0, -.1); PP = rect(c[0], c[1], .62, .62)
    for p in PP: stone(p, z - 1.5, z + 1.25, L=.4, dep=.03)
    band(PP, z + 1.3, [(0, -.12), (.12, 0), (.12, .1), (0, .22)]); lathe('trim', c[0], c[1], [(.3, z+1.45), (.1, z+1.75), (0, z+1.8)], 4, pi/4)

# --- lodging, lower left: steep roof, dormers, chimneys
lx, ly = -12.6, -2.9; W = rect(lx, ly, 6.4, 3.6); lw = [win(W[0], u, 1.6, .9, 1.75, l, hood=True) for u, l in ((-2.2, .7), (-.75, 0), (.75, 1.1), (2.2, .1))]
stone(W[0], -5, 4.2, lw, foot=-2)
stone(W[3], -5, 4.2, [win(W[3], 0, 1.6, .8, 1.8, .45)], foot=-2); stone(W[1], -5, 4.2); stone(W[2], -5, 4.2)
band(W, .9, STR); band(W, 4.2, CORN)
for u in (-3.05, -1.48, 0, 1.48, 3.05): buttress(W[0], u, .5, [(-4, .9, .7), (.9, 3.2, .42)])
e = .42; z0 = 4.15; zr = 9.2; x0, x1 = lx - 3.2 - .1, lx + 3.2 + .1; y0, y1 = ly - 1.8 - e, ly + 1.8 + e
slope((x0, y0, z0), (x1, y0, z0), (x0, ly, zr), (x1, ly, zr)); slope((x1, y1, z0), (x0, y1, z0), (x1, ly, zr), (x0, ly, zr)); ridge((x0, ly, zr), (x1, ly, zr))
gable_wall(W[3], 4.2, zr + .3, 1.95, 0, [win(W[3], 0, 5.2, .55, 1.5, .7, hood=False)]); gable_wall(W[1], 4.2, zr + .3, 1.95, 0)
dormer(lx - 1.55, ly - 1.75, 4.7, 1.1, 1.05, 1.9, .9); dormer(lx + 1.2, ly - 1.75, 4.7, 1.1, 1.05, 1.9, 0.)
chimney(lx - 2.6, ly + .3, 6, 11.3, .95, .7, 2); chimney(lx + .1, ly + .7, 7, 10.6, .7, .6, 1)

# --- the keep: battered octagon, machicolated gallery, lantern stage, needle spire
kx, ky = -6.4, 3.4
K = poly(kx, ky, 3.45, 8, 0, (12, .045)); by = {i: [] for i in range(8)}
by[0] += [win(K[0], 0, 6.6, 1.25, 3.7, .75), win(K[0], 0, 13.2, 1.25, 4.4, 1.15), win(K[0], 0, 19.2, .7, 2.2, .55)]
by[1] += [win(K[1], 0, 10.2, .7, 2.2, 0), win(K[1], 0, 16.4, .7, 2.4, .7), win(K[1], .2, 20.0, .24, 1.3, 0, 'slit')]
by[7] += [win(K[7], 0, 8.8, .7, 2.2, .45), win(K[7], 0, 14.4, .7, 2.4, 0), win(K[7], 0, 19.4, .7, 2.2, 1.)]
by[2] += [win(K[2], 0, 13, .7, 2.2, 0)]; by[6] += [win(K[6], 0, 17.6, .7, 2.2, .7)]
for i, p in enumerate(K): stone(p, -4, 23.2, by[i], foot=0)
for v in (5.4, 12.2, 18.3): band(K, v, STR)
for i in (0, 1, 7, 2, 6):   # corner shafts
    p = K[i]
    for u in ((p.u0 + .02,) if i in (1, 2) else (p.u1 - .02,) if i in (7, 6) else (p.u0 + .02, p.u1 - .02)):
        for k, (a, b, dd) in enumerate(((0, 9.6, .62), (9.6, 16.6, .42), (16.6, 21.2, .24))):
            c = p.P(u, 0, dd*.4); an = p.phi + (-1 if u < 0 else 1)*pi/8; Q = rect(c[0], c[1], .62, dd + .35, rot=an)
            for q_ in Q: stone(q_, a, b, L=.5, dep=.05, foot=0, top=b)
            t = Q[0]; V = t.P([-.36, .36, .36, -.36]*2, [b, b, b, b, b + .1, b + .1, b + .75, b + .75], [.06, .06, -.75, -.75]*2); hexa('trim', V, (U(), .1, 9))
balcony(K[0], 0, 13.05, 2.1, .95); balcony(K[7], 0, 19.2, 1.4, .7)
corbels(K, 22.3, .85, 1.25, .82); K2 = poly(kx, ky, 4.3, 8); band(K2, 23.7, STR); crenel(K2, 23.8, .75, .95, .8, .55, ruin=.05, foot=0); cap(K2, 23.9)
K3 = poly(kx, ky, 2.35, 8)
for i, p in enumerate(K3): stone(p, 23.8, 30.4, [win(p, 0, 25.4, .85, 3.9, [1.2, .9, .4, 0, 0, 0, .6, 1.0][i], hood=False, lights=2)] if i in (0, 1, 2, 6, 7) else (), foot=10)
for i in (0, 1, 2, 7, 6):
    for u in (K3[i].u0, K3[i].u1):
        c = K3[i].P(u, 0, .12); pinnacle(c[0], c[1], 24, .42, 8.6 - .2*U(), K3[i].phi)
band(K3, 25.0, STR); corbels(K3, 29.7, .3, .75, .5); K4 = poly(kx, ky, 2.65, 8); band(K4, 30.5, CORN)
spire(kx, ky, 30.65, 2.6, 10.6, 8, over=.35, fl=.28, fin=1.5, lean=(.06, 0), crock=True)
for i, ang in enumerate((0, pi/4, -pi/4)):  # lucarnes on the big spire
    f_ = Pan((kx + 2.15*sin(ang), ky - 2.15*cos(ang)), ang, .4, 1.)
    stone(f_, 32., 33.1, [win(f_, 0, 32.2, .36, 1.05, .8 if i == 0 else 0, hood=False, sill=False)], course=.22, L=.3, dep=.03); gable_wall(f_, 33.1, 34.3, .42, 0, crocks=False)
    for s in (-1, 1): mbox(f_, s*.38 - .03, s*.38 + .03, 32., 33.1, -1., 0, 'mortar')
# corbelled bartizan (left) and stair turret (right front)
bx, by_ = -10.45, 1.9
lathe('trim', bx, by_, [(r_, z_ + 4.6) for r_, z_ in ((.05, 12.6), (.22, 12.9), (.28, 13.3), (.5, 13.5), (.52, 13.9), (.8, 14.1), (.84, 14.5), (1.1, 14.75), (1.18, 15.1), (1.05, 15.25))], 16)
turret(bx, by_, 1.08, 16, 19.7, 25.4, 6.9, [(0, .1, 22.0, .5, 1.6, .9), (0, -1.1, 22.0, .24, 1.2, 0)], [21.4], foot=10, name='bartizan', lean=(-.08, 0))
sx_, sy_ = -2.75, 1.3
turret(sx_, sy_, 1.2, 8, -2, 26.2, 8.6, [(0, 0, 9.4 + 4.1*i, .3 if i % 2 else .55, 1.7, [.8, 0, 1.0, .5][i]) for i in range(4)] + [(1, 0, 11.6, .24, 1.3, 0), (1, 0, 19.7, .24, 1.3, 0), (7, 0, 15.6, .24, 1.3, 0)], [8.2, 12.2, 16.4, 20.6], foot=0, name='stair', lean=(.1, 0))

# --- flying buttresses, open to the sky on the left
for (px, py, zt, k) in ((-17.4, 3.2, 13.0, 0), (-16.4, 7.4, 15.2, 1)):
    Q = rect(px, py, 1.25, 1.7, (6, .04))
    for p in Q: stone(p, -4, zt, foot=.5, L=.6)
    band(Q, 5.6, STR); band(Q, 10.2, STR); band(Q, zt, CORN); band(Q, 1.0, PLINTH)
    pinnacle(px, py, zt + .15, 1.1, 5.6)
    for s in (-1, 1): pinnacle(px + s*.52, py - .75, zt - 1.8, .36, 3.2)
    xa, xb = px + .6, kx - 3.35
    slab_arch((xa, 8.6), (xb, 14.6), py, .75, lambda t: 1.25*np.sin(pi*t*.62)*(1 - .25*t), lambda t: 1.75 + .35*(2*t - 1)**2, 13)
    if k == 0: slab_arch((xa, 3.0), (xb, 7.6), py, .75, lambda t: 1.1*np.sin(pi*t*.62)*(1 - .25*t), lambda t: 1.6 + .3*(2*t - 1)**2, 13)
    for t in np.linspace(.03, .97, 11):    # coping
        boxes('trim', [[xa + (xb-xa)*t, py, 8.6 + 6.0*t + 1.82 + .35*(2*t - 1)**2]], [.42, .48, .085], A3([[cos(.68), 0, -sin(.68)], [0, 1, 0], [sin(.68), 0, cos(.68)]]))

# --- great hall with aisle, clerestory and pinnacled buttresses
hx0, hx1, hyf, hyb = -1.6, 9.7, 1.0, 9.0; hc = (hx0 + hx1)/2
HL = rect(hc, (hyf + hyb)/2, hx1 - hx0, hyb - hyf); bay = (hx1 - hx0)/4
ops = [win(HL[0], (i - 1.5)*bay, 8.6, 1.62, 4.7, l) for i, l in enumerate((.55, 1.15, .75, .3))]
stone(HL[0], 0, 14.0, ops, foot=0)
for p in HL[1:]: stone(p, 0, 14.0, foot=0)
band(HL, 8.2, THIN); corbels([HL[0]], 13.2, .28, .8, .7); band(rect(hc, 5., hx1-hx0+.5, 8.5), 14.05, CORN)
crenel([Pan((hc, hyf - .3), 0, (hx1-hx0)/2)], 14.15, .35, .5, .5, .4, .3, ruin=.05)
for i in range(1, 5): buttress(HL[0], (i - 2)*bay, .72, [(4, 11., 1.15), (11., 13.7, .75)], pin=3.7, foot=0)
z0, zr = 14.3, 22.0; yr = 5.; a0, a1 = hx0 - .1, hx1 + .1
slope((a0, hyf - .2, z0), (a1, hyf - .2, z0), (a0, yr, zr), (a1, yr, zr), sag=.22, fl=.55); slope((a1, hyb + .3, z0), (a0, hyb + .3, z0), (a1, yr, zr), (a0, yr, zr))
ridge((a0, yr, zr), (a1, yr, zr), .22); gable_wall(HL[3], 14., 22.3, 4.1, 0); gable_wall(HL[1], 14., 22.3, 4.1, 0)
for i, l in enumerate((.8, 0, .45)): dormer(hc + (i - 1)*bay*1.18 + .3, hyf + .72, 15.6, 1.15, 1.25, 2.2, l)
chimney(hx1 - 1.1, 6.6, 17, 24.6, 1.0, .8, 3)
# fleche on the ridge
fx = 3.6; FL = poly(fx, yr, .72, 8, 0)
for i, p in enumerate(FL): stone(p, 21.1, 22.5, course=.25, L=.4, dep=.03)
band(FL, 22.5, THIN)
for i in range(8):
    c = FL[i].P(FL[i].u0, 0, 0); tube('lead', [(c[0], c[1], 22.5), (c[0], c[1], 24.8)], .075, 5)
    bar(FL[i], arch(FL[i].hw*2 - .1, 2.1, FL[i].hw*2.1) + [0, 22.6], .06, -.05, .04, 'lead')
band(FL, 24.8, [(0, -.15), (.1, 0), (.1, .1), (0, .15)], 'lead'); spire(fx, yr, 24.9, .78, 7.4, 8, over=.2, fin=1.2, name='fleche', lean=(.05, 0), crock=True, tw=.2)
# aisle
ay = -2.6; AI = Pan((hc, ay), 0, (hx1 - hx0)/2, 1.)
ops = [win(AI, (i - 1.5)*bay, 1.8, 1.15, 2.7, l) for i, l in enumerate((.4, .8, .25, .9))]
stone(AI, -5, 5.3, ops, foot=-1); band([AI], 1.1, STR); band([AI], 5.4, CORN)
for i in range(0, 5): buttress(AI, (i - 2)*bay + (.35 if i == 0 else 0), .72, [(-4, 1.1, 1.4), (1.1, 4., .9), (4., 5.8, .6)], pin=2.5, foot=-1)
slope((a0, ay - .35, 5.5), (a1, ay - .35, 5.5), (a0, hyf, 8.1), (a1, hyf, 8.1), sag=.05, fl=.08)

# --- transept front: the great traceried window
tx, ty = 12.55, -2.8; tw_ = 5.6; TR = rect(tx, ty + 6, tw_, 12)
big = win(TR[0], 0, 5.0, 3.5, 8.3, .95, k=.95)
door = win(TR[0], 0, -.6, 1.7, 3.6, 0, 'door'); 
stone(TR[0], -5, 15, [big, door] + [win(TR[0], s*2.15, 2.2, .5, 1.9, l, hood=False) for s, l in ((-1, .6), (1, 0))], foot=-1)
for p in TR[1:]: stone(p, -5, 15, foot=-1)
band(TR, 3.7, STR); band([TR[0]], 4.3, THIN)
for i in range(9):   # blind arcade under the window
    u = -2.4 + i*.6; bar(TR[0], arch(.46, .5, .5, 0, 5, 2) + [u, 3.8], .07, 0, .1)
band([TR[0]], 14.5, STR); band([TR[1], TR[3]], 15., CORN)
gable_wall(TR[0], 15, 22.6, tw_/2 + .15, 0, [win(TR[0], 0, 16.3, .95, 2.6, .6)])
bar(TR[0], circ(0, 20.2, .42, 16), .14, 0, .12, closed=True)
slope((tx + tw_/2 + .35, ty + .2, 15), (tx + tw_/2 + .35, ty + 12, 15), (tx, ty + .2, 22.3), (tx, ty + 12, 22.3), sag=.1); slope((tx - tw_/2 - .35, ty + 12, 15), (tx - tw_/2 - .35, ty + .2, 15), (tx, ty + 12, 22.3), (tx, ty + .2, 22.3), sag=.1)
ridge((tx, ty + .4, 22.3), (tx, ty + 12, 22.3), .1)
for s, vt, hh in ((-1, 17.4, 5.4), (1, 16.2, 4.2)):
    turret(tx + s*(tw_/2 + .1), ty + .05, .78, 8, -5, vt, hh, [(0, 0, 8.5, .22, 1.2, 0), (0, 0, 13., .22, 1.2, 0), (0, 0, vt - 2.8, .22, 1.3, .8 if s < 0 else 0)], [3.7, 9.5, 14.5], foot=-1, over=.22, fin=.9, crock=True, lean=(0, 0))

# --- clock tower
cx, cy = 18.7, 3.4; cw = 3.7; CT = rect(cx, cy, cw, cw, (8, .035)); f = CT[0]
ops = [win(f, 0, 8.8, .95, 3.0, .7), win(f, 0, 3.0, .7, 2.0, 0), win(f, .9, .2, .24, 1.3, 0, 'slit')]
stone(f, -6, 18.2, ops, foot=-1); stone(CT[1], -6, 18.2, [win(CT[1], 0, 9, .7, 2.4, .5)], foot=-1); stone(CT[3], -6, 18.2, [win(CT[3], 0, 14, .7, 2.4, 0)], foot=-1); stone(CT[2], -6, 18.2)
for v in (2.0, 7.6, 12.8): band(CT, v, STR)
for s in (-1, 1): buttress(f, s*(cw/2 - .32), .72, [(-6, 5.6, .85), (5.6, 11.6, .5), (11.6, 17.0, .26)], foot=-1)
buttress(CT[1], -(cw/2 - .32), .72, [(-6, 5.6, .85), (5.6, 11.6, .5), (11.6, 17., .26)], foot=-1)
zc = 15.4; o = f.P(0, zc, 0); rad = 1.15
def ring(prof, mat, n=36):
    prof = A3(prof); th = np.arange(n)*2*pi/n; m = len(prof)
    V = np.stack([o[0] + prof[:, :1]*np.sin(th), np.repeat(o[1] - prof[:, 1:], n, 1), o[2] + prof[:, :1]*np.cos(th)], -1).reshape(-1, 3)
    i, j = np.meshgrid(np.arange(m-1), np.arange(n), indexing='ij'); k = (j+1) % n
    add(mat, V, np.stack([i*n+j, i*n+k, (i+1)*n+k, (i+1)*n+j], -1).reshape(-1, 4))
ring([(rad + .42, 0), (rad + .42, .2), (rad + .3, .3), (rad + .18, .28), (rad + .1, .16), (rad, .14)], 'trim'); ring([(rad + .02, .13), (.001, .13)], 'dial')
ring([(rad - .06, .14), (rad - .06, .165), (rad - .1, .165), (rad - .1, .14)], 'iron'); ring([(rad*.62, .14), (rad*.62, .16), (rad*.58, .16), (rad*.58, .14)], 'iron')
def rad_box(a, r0, r1, w, d): # radial strip on the dial
    t = A3([sin(a), 0, cos(a)]); n_ = A3([cos(a), 0, -sin(a)]); q = o + [0, -d, 0]
    hexa('iron', [q + t*r + n_*x*w/2 + [0, y, 0] for y in (0, -.03) for r, x in ((r0, -1), (r0, 1), (r1, 1), (r1, -1))])
for i in range(12): rad_box(i*pi/6, rad*.66, rad*.9, .1 if i % 3 == 0 else .055, .14)
rad_box(-pi*.36, -.18, rad*.55, .11, .17); rad_box(pi*.12, -.2, rad*.86, .07, .2); ring([(.1, .16), (.1, .24), (.001, .25)], 'iron')
corbels(CT, 17.4, .32, .8, .62); C2 = rect(cx, cy, cw + .64, cw + .64); band(C2, 18.25, CORN)
BF = rect(cx, cy, cw - .3, cw - .3)   # belfry with louvred lights
for i, p in enumerate(BF):
    ops = [win(p, s*.78, 19.2, .95, 2.7, 0., hood=False, lights=1) for s in (-1, 1)] if i != 2 else []
    if i != 2:
        for s in (-1, 1):
            for z in np.arange(19.4, 21.2, .3): mbox(p, s*.78 - .45, s*.78 + .45, z, z + .06, -.34, -.08, 'timber', slope=.09)
    stone(p, 18.3, 22.6, ops, foot=5)
band(BF, 22.65, CORN)
for s in (-1, 1):
    for q in (-1, 1): pinnacle(cx + s*1.92, cy + q*1.92, 18.4, .62, 6.2)
spire(cx, cy, 22.8, 1.8, 8.6, 4, over=.4, fl=.3, fin=1.4, name='clock', lean=(.12, 0), crock=True)
dormer(cx, cy - 1.72, 23.3, .8, .9, 1.4, .7)

# --- covered bridge to the outlying tower
bx0, bx1, byy = cx + cw/2 - .1, 23.7, 3.0; BR = Pan(((bx0 + bx1)/2, byy - .95), 0, (bx1 - bx0)/2)
slab_arch((bx0, .4), (bx1, .4), byy, 1.9, lambda t: 1.75*np.sqrt(np.maximum(0, 1 - np.abs(2*t - 1)**1.7)), lambda t: 2.35 + 0*t, 13)
band([BR], 2.75, STR); mbox(BR, BR.u0, BR.u1, 2.7, 2.8, -1.9, 0)
stone(BR, 2.8, 5.0, [win(BR, u, 3.35, .5, 1.35, l, hood=False, sill=False) for u, l in ((-1.05, .9), (0, .5), (1.05, 1.))], foot=-3)
b2 = Pan((BR.o[0], byy + .95), pi, BR.hw); stone(b2, 2.8, 5.0); band([BR], 5.0, THIN)
slope((bx0, byy - 1.35, 4.95), (bx1, byy - 1.35, 4.95), (bx0, byy, 7.3), (bx1, byy, 7.3), sag=.18, fl=.1); slope((bx1, byy + 1.35, 4.95), (bx0, byy + 1.35, 4.95), (bx1, byy, 7.3), (bx0, byy, 7.3)); ridge((bx0, byy, 7.3), (bx1, byy, 7.3), .18)
T = turret(25.0, 3.0, 1.45, 16, -10, 9.4, 7.0, [(0, 0, 6.6, .5, 1.6, .9), (0, -.8, 1.6, .24, 1.3, 0), (0, .8, 3.8, .24, 1.3, 0)], [5.6, 0.2], bat=.045, foot=-4.5, name='outlying', lean=(.1, 0)); band(T, -3.2, PLINTH)

# --- lamps
torch(G[0], -1.95, -.7, 1.); torch(G[0], 1.95, -.7, 1.)
for u in (S0.u1 - 4.0, S0.u0 + 4.6):
    p = Pan(S0.P(u, 0, -.1)[:2], 0, 1); z = stair_line(u) + 2.05; torch(p, 0, z, .8, .02)
torch(w2, -4.9, .55, .8); torch(w2, 2.6, .8, .75, hang=True); torch(w3, -.9, .4, .9); torch(w4, .6, -.2, .6)
torch(W[0], 0., 3.2, .8, .85); torch(K3[0], -.62, 25.9, .42, 1.1); torch(TR[0], -2.12, 5.6, .8, .55); torch(TR[0], 2.12, 5.6, .8, .55)
torch(K[0], -1.15, 14.6, 1.); torch(f, -.0, 7.15, .75, hang=True); torch(BR, -.52, 3.7, .5, .3); torch(R0[0], .2, 2.2, .55)

# --- carving, cloth and chains
for i in (0, 1, 7, 2, 6): gargoyle(K2[i], K2[i].u0, 23.75, 1.5, 1.25)
for i in (0, 1, 7): frieze(K2[i], 24.25, .62, .1)
for s in (-1, 1): gargoyle(CT[0], s*2.1, 18.3, 1.35, 1.1); gargoyle(TR[0], s*2.2, 14.9, 1.2)
for i in range(1, 4): gargoyle(HL[0], (i - 2)*bay, 13.3, 1.9, .9)
for u in (-2.6, .9, 4.0): gargoyle(AI, u, 5.5, 1.3, .85)
for u in (-1.75, 1.75): gargoyle(GP[0], u, 5.3, 1.1, .9)
frieze(GP[0], 5.95, .6, .1); frieze(G[0], 2.33, .5, .02)
for s in (-1, 1): statue(TR[0], s*2.2, 8.0, 1.9, .72); statue(G[0], s*2.02, .15, 1.45, .55)
statue(TR[0], 0, 19.5, 1.3, .55)
for u in (-1.02, 1.02): statue(K[0], u, 9.6, 1.6, .5)
for p in (K[1], K[7]): frieze(p, 12.75, .55, .02)
for v in (6.1, 17.7): frieze(K[0], v, .55, .02)
bn = [(w2, 3.35, .95, 1.15, 3.3), (w3, -2.75, 1.9, 1.15, 3.3), (K[0], 0, 23.55, 1.25, 2.1), (CT[0], 0, 6.75, 1.2, 2.6)]
for p, u, v, w, h in bn: banner(p, u, v, w, h, .95 if p is K[0] else .34)
for s in (-1, 1):   # chains of the drawbridge
    lathe('iron', *G[0].P(s*1.75, 0, .12)[:2], [(0, 1.0), (.17, 1.05), (.17, 1.3), (0, 1.35)], 8); chain(G[0].P(s*1.75, 1.15, .2), G[0].P(s*1.8, gz + .1, 2.6), .45)
balcony(K[1], 0, 16.2, 1.5, .75); balcony(TR[0], 0, 16.1, 1.7, .7); balcony(R0[0], -1.6, 1.4, 1.3, .6)
# lanterns hung on chains
for p, u, v in ((w2, 5.2, .3), (w3, 3.2, 1.2), (CT[0], 1.2, 2.2), (K[7], 0, 7.4), (T[0], 0, .4)): torch(p, u, v, .6, .55, hang=True)
# roots running down the rock
front = lambda x, z: BVH.ray_cast(Vector((x, -40., z)), Vector((0, 1, 0)))[0]
for k in range(34):
    x, z = U(-21, 21), U(-7.5, -4.2); pts = []
    for i in range(int(U(9, 24))):
        q = front(x, z)
        if q is None or (pts and abs(q[1] - pts[-1][1]) > 1.1): break
        pts.append(A3(q) - [0, .05, 0]); x += rng.normal(0, .16); z -= U(.12, .34)
    if len(pts) > 4: tube('bark', pts, np.linspace(U(.09, .17), .015, len(pts)), 5)

# --- ivy, trees, shrubs
ivy(G[0], 2.0, -4.2, 7.5, .5, 2600, 6, .12); ivy(w2, -.6, -5, 6.5, 1.4, 5200, 10); ivy(w3, 1.4, -5, 7., 1.6, 4800, 9); ivy(w1, -1.8, -5, 6, 1.1, 2600, 7)
ivy(R0[0], .9, -5, 9, 1.5, 6000, 12, .14); ivy(K[1], .1, 0, 9.5, .7, 3200, 7); ivy(K[7], .6, 0, 13., .8, 3000, 6)
ivy(TR[0], 2.55, -1, 11., .25, 2600, 6); ivy(AI, 4.9, -1, 7.5, .8, 2600, 7); ivy(CT[0], -.7, -1, 9., .9, 3800, 8, .14); ivy(T[0], .5, -4, 8.5, .9, 3200, 8, .14); ivy(S0, -1.2, -8, 5.0, 1.8, 5200, 9); ivy(S0, 3.4, -8, 4.6, .9, 2200, 6); ivy(HL[0], -5.0, 5, 8, .4, 1800, 4); ivy(W[0], -2.8, -2, 7., .4, 1800, 5, .12)
gn = [(-22.2, -1.4, 7.6, 5, (-.16, 0)), (-14.6, -8.6, 6.0, 11, (-.1, -.1)), (13.6, -9.4, 6.4, 21, (.15, -.1)), (6.6, -11.4, 4.6, 33, (.15, 0)), (20.2, -2.6, 5.2, 41, (.12, 0))]
for x, y, h, sd, l in gn:
    p = drop(x, y, 2.)
    if p is not None: bare_tree('bark', p - [0, 0, .25], h, sd, l)
vars_ = []
for i, h in ((1, 6.), (2, 6.), (3, 6.)):
    fir(str(i), h, 100 + i); vars_.append(i)
FIRS = [(-19.4, -6.0, 7.4, 1), (-17.7, -6.9, 5.4, 2), (-21.6, -3.9, 5.2, 3), (-16.2, -8.4, 4.0, 3), (-10.4, -9.4, 5.6, 3), (-9.0, -9.9, 3.8, 1), (9.4, -10.0, 6.4, 2), (10.8, -9.7, 4.4, 1), (8.1, -11.0, 3.4, 3), (17.8, -5.6, 7.0, 3), (19.3, -4.4, 5.0, 2), (16.2, -6.6, 4.2, 1), (-17.2, -.4, 5.4, 2), (-13.2, .9, 6.5, 1), (26.2, .8, 2.6, 1), (-3.4, -10.6, 3.2, 2)]
for k in range(210):
    x, y = U(-23, 24), U(-12.5, -5); p = drop(x, y, 1.)
    if p is not None and p[2] > -9: shrub(p, U(.18, .5), 170)

COLL = bpy.data.collections.new('variants')
objs = {}
for i in vars_:
    objs[i] = [finish(f'bark{i}', True, COLL), finish(f'needle{i}', False, COLL)]
for x, y, h, v in FIRS:
    p = drop(x, y, 3.)
    if p is None: continue
    for o_ in objs[v]:
        q = bpy.data.objects.new('fir', o_.data); q.location = p - [0, 0, .1]; q.scale = [h/6*U(.9, 1.1)]*2 + [h/6]; q.rotation_euler = (rng.normal(0, .03), rng.normal(0, .04), x); bpy.context.scene.collection.objects.link(q)
for m in list(M): finish(m, m in ('rockx', 'bark', 'dial', 'cloth'))
for r in ROCKS: assert np.all(np.abs(r[0][:, 0])*72/(72 + np.minimum(0, r[0][:, 1])) < 28.01), 'crag touches the frame'

# ------------------------------------------------------------------ camera, lights, render
sc = bpy.context.scene
for o_ in list(sc.objects):
    if o_.name in ('Cube', 'Light', 'Camera'): bpy.data.objects.remove(o_)
cd = bpy.data.cameras.new('cam'); cam = bpy.data.objects.new('cam', cd); sc.collection.objects.link(cam); sc.camera = cam
cam.location = CAM; cam.rotation_euler = (pi/2, 0, 0); cd.sensor_width = 36; cd.lens = 40.5; cd.shift_y = .15625; cd.clip_end = 400
def sun(name, d, e, col, ang):
    l = bpy.data.lights.new(name, 'SUN'); l.energy = e; l.color = col; l.angle = ang; ob = bpy.data.objects.new(name, l)
    ob.rotation_euler = Vector(d).to_track_quat('Z', 'Y').to_euler(); sc.collection.objects.link(ob); return ob
# game (x,y,z) -> blender (x,-z,y)
LB = [sun('rim', (.62, .25, .62), 11., (.66, .80, 1.), .02), sun('key', (.72, -.42, .62), 3.0, (.60, .76, 1.), .012)]
LF = [sun('bolt', (-.66, .28, .62), 9., (.74, .85, 1.), .006), sun('boltf', (-.52, -.62, .55), 3.2, (.74, .85, 1.), .006)]
LT = []
for p, e in TORCH:
    l = bpy.data.lights.new('torch', 'POINT'); l.energy = 860*e; l.color = (1., .47, .15); l.shadow_soft_size = .09
    ob = bpy.data.objects.new('torch', l); ob.location = p - A3([0, .12, -.05]); sc.collection.objects.link(ob); LT.append(ob)
wd = bpy.data.worlds.new('w'); sc.world = wd; wd.use_nodes = True; bg = next(n for n in wd.node_tree.nodes if n.type == 'BACKGROUND'); bg.inputs[0].default_value = (.20, .36, .72, 1)
sc.render.engine = 'CYCLES'; cy_ = sc.cycles
pr = bpy.context.preferences.addons['cycles'].preferences
for dt in ('OPTIX', 'CUDA'):
    try:
        pr.compute_device_type = dt; pr.get_devices(); break
    except Exception: pass
for d_ in pr.devices: d_.use = d_.type == pr.compute_device_type
cy_.device = 'GPU'; cy_.samples = SPP; cy_.use_adaptive_sampling = True; cy_.adaptive_threshold = .015; cy_.use_denoising = True
cy_.denoiser = 'OPENIMAGEDENOISE'; cy_.denoising_prefilter = 'ACCURATE'; cy_.max_bounces = 4; cy_.diffuse_bounces = 3; cy_.caustics_reflective = cy_.caustics_refractive = False
cy_.sample_clamp_indirect = 4; cy_.seed = 7; cy_.use_auto_tile = True; cy_.tile_size = 1024; cy_.pixel_filter_type = 'BLACKMAN_HARRIS'; cy_.filter_width = 1.3
sc.render.use_persistent_data = True
sc.render.resolution_x = sc.render.resolution_y = RES; sc.render.resolution_percentage = 100
sc.view_settings.view_transform = 'Standard'; sc.view_settings.look = 'None'; sc.display_settings.display_device = 'sRGB'
sc.render.image_settings.file_format = 'PNG'; sc.render.image_settings.color_depth = '8'
if CROP:
    x0, y0, x1, y1 = map(float, CROP.split(',')); r = sc.render; r.use_border = r.use_crop_to_border = True
    r.border_min_x, r.border_max_x, r.border_min_y, r.border_max_y = x0, x1, 1 - y1, 1 - y0
if '--save' in argv: bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT, 'castle.blend'))
top4 = [SPIRES[k] for k in ('clock', 'stair', 'bartizan', 'fleche')]
json.dump({'torches': [[round(float(p[0]), 3), round(float(p[2]), 3), round(float(-p[1]), 3)] for p, _ in TORCH], 'spires': [[round(float(v), 3) for v in s] for s in top4]}, open(os.path.join(OUT, 'lights.json'), 'w'), indent=1)
print('built in %.0fs' % (time.time() - T0), len(TORCH), 'lamps')
for ps in PASSES:
    for o_ in LB: o_.hide_render = ps != 'base'
    for o_ in LF: o_.hide_render = ps != 'flash'
    for o_ in LT: o_.hide_render = ps != 'torch'
    bg.inputs[1].default_value = {'base': .42, 'torch': 0., 'flash': .0}[ps]
    for n_ in GLOW: n_.outputs[0].default_value = 2.2 if ps == 'base' else 0.
    for n_ in FLAME: n_.outputs[0].default_value = 9. if ps == 'torch' else 0.
    sc.render.film_transparent = ps == 'base'; sc.render.image_settings.color_mode = 'RGBA' if ps == 'base' else 'RGB'
    sc.render.filepath = os.path.join(OUT, ps + '.png'); t = time.time(); bpy.ops.render.render(write_still=True); print('RENDER %s %.0fs' % (ps, time.time() - t))

def load(n):
    im = bpy.data.images.load(os.path.join(OUT, n + '.png'), check_existing=False); w, h = im.size
    a = np.empty(w*h*im.channels, np.float32); im.pixels.foreach_get(a); return a.reshape(h, w, -1)
lin = lambda c: np.where(c <= .04045, c/12.92, ((c + .055)/1.055)**2.4)
srgb = lambda c: np.where(c <= .0031308, c*12.92, 1.055*np.maximum(c, 1e-9)**(1/2.4) - .055)
if all(os.path.exists(os.path.join(OUT, n + '.png')) for n in ('base', 'torch', 'flash')):
    b, t, f = load('base'), load('torch'), load('flash')
    if b.shape[:2] == t.shape[:2] == f.shape[:2]:
        h, w = b.shape[:2]; g = np.linspace(1, 0, h)[:, None, None]    # row 0 is the bottom
        hexc = lambda s: A3([int(s[i:i+2], 16)/255 for i in (0, 2, 4)])
        sky = srgb(lin(hexc('1d3b52'))*g + lin(hexc('06101f'))*(1 - g))
        al = b[..., 3:4]; o_ = lin(b[..., :3])*al + lin(sky)*(1 - al) + .85*lin(t[..., :3]) + .25*lin(f[..., :3])
        im = bpy.data.images.new('preview', w, h, alpha=False); px = np.ones((h, w, 4), np.float32); px[..., :3] = np.clip(srgb(np.clip(o_, 0, 1)), 0, 1)
        im.pixels.foreach_set(px.ravel()); im.filepath_raw = os.path.join(OUT, 'preview.png'); im.file_format = 'PNG'; im.save()
        for n_, a in (('base', b[..., :3][al[..., 0] > .5]), ('torch', t[..., :3]), ('flash', f[..., :3])): print('clipped %s %.3f%%' % (n_, 100*np.mean((a >= .996).all(-1))))
print('total %.0fs' % (time.time() - T0))
