"""장면을 바꿀 때 화면을 덮는 성문. 시작 화면의 성과 같은 돌과 쇠와 빛으로 조각한다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/door.py -- --out <폴더> [--res 1536] [--spp 192] [--only frame,leaf]
python3 game/assets/door_plates.py <폴더> game/assets/door

문짝(leaf)과 문틀(frame)을 따로, 달빛(moon)과 횃불(torch)과 가운데 문장의 빛(crest)을 따로 그린다. 섞고 여닫는 일은 `door.wgsl`이 한다.
정면에서 원근 없이 그리고 깊이(depth)를 함께 남겨, 셰이더가 비스듬히 볼 때 돋을새김을 되살린다.
길이는 미터이고 셰이더의 1은 여기의 2.5m다.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
# 돌을 쌓는 도구와 재질은 성의 것을 그대로 쓴다. 성을 세우기 전까지만 읽는다.
source = open(os.path.join(HERE, 'castle.py'), encoding='utf-8').read()
exec(compile(source[:source.index('# ------------------------------------------------------------------ BUILD')], 'castle.py', 'exec'))
ONLY = arg('only', 'frame,leaf').split(',')

UNIT = 2.5
WALL = Pan((0, 0), 0, 6.4)
W, FOOT, TOP = 5.0, -3.4, 1.82          # 문의 너비와 발과 꼭대기
H, R = TOP - FOOT, W*.62
half = half_fn(FOOT, W, H, R)
C = R - W/2; SPRING = TOP - sqrt(R*R - C*C)
DEEP = -.75                               # 문짝의 앞면
def roof(u, inset=0.):
    """문짝이 `u`에서 닿는 높이"""
    x = abs(u) + C
    return SPRING + sqrt(max(0, (R - inset)**2 - x*x)) if abs(u) + inset < W/2 else SPRING

# ------------------------------------------------------------------ 재질
def wood(name, dark, light, rough=.52):
    s = NT(name); r, _, _ = s.attr(); p = s.pos((7, 7, .55)); f = s.noise(p, 2.2, 8, .62, .6); g = s.noise(s.pos((38, 38, 1.1)), 1.6, 4, .6)
    c = s.ramp(s.m_('ADD', s.m_('MULTIPLY', f, .72), s.m_('MULTIPLY', r, .28)), [(.28, dark), (.52, tuple((a + b)/2 for a, b in zip(dark, light))), (.78, light)])
    c = s.mix(1., c, s.ramp(g, [(.32, (.42, .38, .36)), (.55, (1, 1, 1)), (.8, (1.18, 1.12, 1.05))]), 'MULTIPLY')
    c = s.mix(1., c, s.ramp(s.ao(.35), [(.25, (.16, .13, .12)), (.85, (1.05, 1.05, 1.05))]), 'MULTIPLY')
    s.out(c, s.n('MapRange', [f, .3, .7, rough + .14, rough - .08]), s.m_('ADD', s.m_('MULTIPLY', f, .5), s.m_('MULTIPLY', g, .8)), .42, bd=.022, bs=.9)
wood('oak', (.034, .013, .006), (.225, .098, .036))
wood('carved', (.055, .022, .009), (.330, .155, .058), .46)
def metal(name, dark, light, rough, worn=.5):
    s = NT(name); p = s.pos(); f = s.noise(p, 6., 7, .68); h = s.noise(p, 26., 4, .6)
    c = s.mix(s.step(f, .38, .68), dark, light); a = s.ao(.18)
    c = s.mix(1., c, s.ramp(a, [(.2, (.18, .14, .12)), (.8, (1.1, 1.1, 1.1))]), 'MULTIPLY')
    s.out(c, s.n('MapRange', [f, .3, .7, rough + .16, rough - .1]), s.m_('ADD', f, s.m_('MULTIPLY', h, worn)), .5, .82, bd=.012)
metal('wrought', (.050, .046, .050), (.165, .150, .148), .46)
metal('bronze', (.150, .078, .026), (.520, .330, .120), .36, .3)

# ------------------------------------------------------------------ 도구
def dome(mat, u, v, d, r, h, n=12):
    """판에서 볼록하게 나온 못머리"""
    prof = [(1.0, 0), (.96, .35), (.72, .78), (.38, .97), (.0, 1.0)]; th = np.arange(n)*2*pi/n
    V = np.concatenate([WALL.P(u + r*a*np.cos(th), v + r*a*np.sin(th), d + h*b) for a, b in prof]); m = len(prof)
    add(mat, V, [[i*n+j, i*n+(j+1) % n, (i+1)*n+(j+1) % n, (i+1)*n+j] for i in range(m-1) for j in range(n)], (U(), 5, 9))
def ring(mat, u, v, prof, n=72, a0=0., a1=2*pi):
    """(반지름, 앞으로 나온 만큼)의 단면을 돌린 테"""
    th = np.linspace(a0, a1, n + 1); m = len(prof)
    V = np.concatenate([WALL.P(u + r*np.cos(th), v + r*np.sin(th), d) for r, d in prof])
    add(mat, V, [[i*(n+1)+j+1, i*(n+1)+j, (i+1)*(n+1)+j, (i+1)*(n+1)+j+1] for i in range(m-1) for j in range(n)], (U(), 5, 9))
def spiral(u, v, r, turn, a0, way, n=34):
    t = np.linspace(0, 1, n); a = a0 + way*turn*2*pi*t; q = r*(1 - .80*t)
    return np.c_[u + q*np.cos(a), v + q*np.sin(a)]
def forged(pts, wide, d, thick):
    """끝으로 갈수록 가늘어지는 쇠띠"""
    pts = np.asarray(pts, float); wide = np.broadcast_to(wide, len(pts)); t = unit(np.gradient(pts, axis=0)); nr = np.c_[-t[:, 1], t[:, 0]]
    rows = [(-1, 0), (-.86, .8), (-.4, 1), (.4, 1), (.86, .8), (1, 0)]; k = len(rows)
    V = np.stack([WALL.P(*(pts + nr*(wide*s/2)[:, None]).T, d + thick*z) for s, z in rows], 1).reshape(-1, 3)
    add('wrought', V, [[k*i+j, k*i+j+1, k*i+k+j+1, k*i+k+j] for i in range(len(pts)-1) for j in range(k-1)], (U(), 5, 9))

# ------------------------------------------------------------------ 문틀
def frame():
    gate = dict(u=0, half=half_fn(FOOT, W + 1.5, H + .82, (W + 1.5)*.62))
    windows = [win(WALL, s*4.92, -1.30, 1.10, 2.75, .9, hood=False, sill=False) for s in (-1, 1)]
    stone(WALL, FOOT, 3.4, [gate] + windows, foot=-4.2, top=4.2, course=.29, L=.62, dep=.08)
    # 안으로 층층이 물러나는 다섯 겹의 아치
    for n, (e, d) in enumerate(((.80, .20), (.60, .06), (.42, -.12), (.24, -.32), (.08, -.52))):
        sweep(WALL, 0, FOOT, W, H, R, [(e + .10, d - .25), (e + .10, d), (e + .06, d + .07), (e, d + .10), (e - .05, d + .05), (e - .07, d - .02), (e - .12, d - .06), (e - .16, d - .24)], n=22, jamb=12, joint=3)
    sweep(WALL, 0, FOOT, W, H, R, [(.04, -.40), (.02, -.46), (.0, -.50), (.0, -1.2)], n=22, jamb=12, joint=3)
    # 아치의 골을 따라 박은 꽃봉오리
    for e, d, step in ((.70, .16, .30), (.33, -.24, .24)):
        q = arch(W, H, R, e, 60, 30); L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]
        for s in np.arange(step/2, L[-1], step):
            u, v = np.interp(s, L, q[:, 0]), np.interp(s, L, q[:, 1]) + FOOT
            if v < SPRING + .12: continue
            for a in range(4): dome('trim', u + .042*cos(a*pi/2 + .8), v + .042*sin(a*pi/2 + .8), d - .02, .045, .07, 7)
            dome('trim', u, v, d + .02, .026, .06, 7)
    # 문 안쪽으로 늘어진 갈래 무늬
    q = arch(W, H, R, -.02, 90, 4); q = q[(q[:, 1] + FOOT) > SPRING - .05]; L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]; k = 14
    for i in range(k):
        s = np.linspace(i, i + 1, 19)*L[-1]/k; m = np.c_[np.interp(s, L, q[:, 0]), np.interp(s, L, q[:, 1])]; t = unit(np.gradient(m, axis=0)); nr = np.c_[t[:, 1], -t[:, 0]]
        x = np.linspace(-1, 1, 19); drop = .30*np.abs(x)**1.7 + .02
        p = m + nr*drop[:, None]; bar(WALL, p + [0, FOOT], .085, -.84, -.60)
        c = m[9] + nr[9]*.10; bar(WALL, circ(c[0], c[1] + FOOT, .085, 14), .045, -.84, -.62, closed=True)
    for i in range(1, k):   # 갈래가 만나는 끝의 잎
        s = i*L[-1]/k; u, v = np.interp(s, L, q[:, 0]), np.interp(s, L, q[:, 1]) + FOOT; c = A3([0, -.6]) - [u, v]; c = c/np.linalg.norm(c)
        dome('trim', u + c[0]*.33, v + c[1]*.33, -.70, .062, .13, 9)
    # 문설주의 가는 기둥
    for s in (-1, 1):
        for x, d, r in ((2.62, -.40, .095), (2.84, -.18, .11), (3.08, .04, .12), (3.32, .20, .10)):
            c = WALL.P(s*x, 0, d)[:2]; a = (U(), .8, 9)
            lathe('trim', *c, [(r, FOOT), (r, SPRING - .30)], 16, attr=a)
            lathe('trim', *c, [(r, SPRING - .34), (r*1.35, SPRING - .31), (r*1.05, SPRING - .27), (r*1.25, SPRING - .12), (r*1.75, SPRING - .03), (r*1.85, SPRING + .04), (0, SPRING + .05)], 16, attr=a)
            for z in (-1.95,): lathe('trim', *c, [(r, z - .06), (r*1.3, z - .03), (r*1.3, z + .03), (r, z + .06)], 16, attr=a)
            for j in range(7):
                g = j*2*pi/7; leaf = [A3([*c, 0]) + [sin(g)*r*q_, -cos(g)*r*q_, SPRING + z] for q_, z in ((1.1, -.26), (1.35, -.17), (1.75, -.10), (1.9, -.14))]; tube('trim', leaf, [.03, .035, .03, .012], 5, a)
    # 아치 어깨의 둥근 창 무늬와 띠
    for s in (-1, 1):
        u, v = s*3.02, 1.62
        ring('trim', u, v, [(.66, -.02), (.66, .10), (.62, .16), (.55, .17), (.50, .11), (.47, .02), (.47, -.16)])
        ring('trim', u, v, [(.50, .115), (.001, .115)], 40)
        bar(WALL, circ(u, v, .45, 22, 4), .075, .10, .22, closed=True); bar(WALL, circ(u, v, .25, 18, 4), .05, .10, .18, closed=True); dome('trim', u, v, .11, .09, .10)
        for a in range(4): dome('trim', u + .36*cos(a*pi/2 + pi/4), v + .36*sin(a*pi/2 + pi/4), .10, .05, .08, 9)
        buttress(WALL, s*6.12, .62, [(FOOT, 3.4, .30)], foot=-4.2)
    band([WALL], 2.52, STR)
    for s in (-1, 1): mbox(WALL, *sorted((s*3.46, s*6.4)), -2.12, -1.96, 0, .17, 'trim', slope=.05)
    frieze(WALL, 2.80, .42, .02); band([WALL], 3.10, STR)
    for s in (-1, 1): torch(WALL, s*3.80, -.12, 1., .42)

# ------------------------------------------------------------------ 문짝
def leaf(s):
    n, w = 7, W/2/7
    for i in range(n):
        a, b = i*w, (i + 1)*w; us = A3([a + .004, a + .022, *np.linspace(a + .06, b - .06, 5), b - .022, b - .004]); r = U()
        ds = DEEP + A3([-.045, -.008, *(U(-.004, .004, 5)), -.008, -.045]); k = len(us); rows = np.linspace(0, 1, 14); V = []
        for t in rows: V.append(WALL.P(s*us, [FOOT + (roof(u) + .10 - FOOT)*t for u in us], ds + .006*np.sin(t*9 + i)))
        F = [[j*k+q, j*k+q+1, j*k+k+q+1, j*k+k+q][::s] for j in range(len(rows)-1) for q in range(k-1)]
        add('oak', np.concatenate(V), F, (r, 5, 9))
    add('oak', WALL.P([0, s*W/2, s*W/2, 0], [FOOT, FOOT, TOP + .1, TOP + .1], DEEP - .05), [[0, 1, 2, 3][::s]], (0, 5, 9))
    # 둘레의 테. 맞닿는 쪽은 곧고 바깥은 아치를 따른다.
    e = np.linspace(0, 1, 40); edge = [(s*(W/2 - .13), v) for v in np.linspace(FOOT, SPRING, 10)] + [(s*u, roof(u, .13)) for u in (W/2 - .13)*(1 - e[1:]**1.0) if u > .10]
    bar(WALL, edge, .24, DEEP, DEEP + .085, 'carved'); bar(WALL, edge, .10, DEEP + .05, DEEP + .125, 'carved')
    bar(WALL, [(s*.085, v) for v in np.linspace(FOOT, roof(.085) - .05, 26)], .15, DEEP, DEEP + .10, 'carved')
    # 위쪽 돋을새김: 뾰족한 아치 셋과 그 사이의 꽃무늬
    for u, wide, top in ((.52, .62, 1.10), (1.18, .60, .84), (1.80, .52, .32)):
        h = 1.62 if u < 1 else 1.42; v = top - h
        for g, dd in ((0, .10), (-.075, .062)): bar(WALL, arch(wide + 2*g, h + g, (wide + 2*g)*.95, 0, 12, 8) + [s*u, v], .062, DEEP, DEEP + dd, 'carved')
        m = top - wide*.62
        bar(WALL, circ(s*u, m, wide*.24, 20), .04, DEEP, DEEP + .07, 'carved', closed=True); bar(WALL, circ(s*u, m, wide*.2, 14, 4), .032, DEEP, DEEP + .055, 'carved', closed=True); dome('bronze', s*u, m, DEEP, .032, .06)
        for q in (-1, 1): bar(WALL, arch(wide*.40, h*.62, wide*.40, 0, 7, 5) + [s*u + q*wide*.215, v], .03, DEEP, DEEP + .05, 'carved')
    bar(WALL, [(s*u, -.62) for u in np.linspace(.12, W/2 - .2, 12)], .16, DEEP, DEEP + .10, 'carved'); bar(WALL, [(s*u, -.62) for u in np.linspace(.12, W/2 - .2, 12)], .06, DEEP + .05, DEEP + .135, 'carved')
    # 소용돌이로 끝나는 쇠 경첩
    d = DEEP + .10
    for v, tip, wide in ((-1.72, .62, .20), (-.62, .98, .17)):
        us = np.linspace(W/2 + .02, tip, 24); forged(np.c_[s*us, np.full(24, v)], np.linspace(wide, wide*.52, 24), d - .035, .075)
        for y in (-1, 1):
            r = wide*.95; forged(spiral(s*(tip + .02), v + y*r, r, .92, -y*pi/2, -y*s), np.linspace(wide*.42, .035, 34), d - .04, .06)
            for x, k in ((W/2 - .55, 1.0), (W/2 - 1.10, .82)):
                if x < tip + .4: continue
                forged(spiral(s*x, v + y*(wide*.35 + r*k*.95), r*k*.95, .85, -y*pi/2, -y*s), np.linspace(wide*.40, .03, 34), d - .045, .055)
        forged([(s*(tip + .02), v), (s*(tip - .10), v + .055), (s*(tip - .24), v)], [.07, .10, .01], d - .035, .07); forged([(s*(tip + .02), v), (s*(tip - .10), v - .055), (s*(tip - .24), v)], [.07, .10, .01], d - .035, .07)
        for u in np.arange(tip + .16, W/2 - .1, .26): dome('wrought', s*u, v, d + .035, .042, .05)
        lathe('wrought', *WALL.P(s*(W/2 - .03), 0, d - .02)[:2], [(.0, v - .19), (.07, v - .19), (.075, v - .06), (.06, v - .05), (.06, v + .05), (.075, v + .06), (.07, v + .19), (0, v + .19)], 12)
    # 널빤지마다 박은 못
    for v in (-2.95, -2.32, -1.28, -1.06):
        for i in range(1, n): dome('wrought', s*(i + .5)*w, v, DEEP, .040, .055, 8)
    for v in np.arange(-3.21, 1.5, .27): dome('wrought', s*.085, v, DEEP + .09, .024, .03, 8) if abs(v) > .70 else None
    # 짐승 얼굴 대신 여덟 잎 받침에 매단 고리 손잡이
    u, v = s*.56, -1.16
    for a in range(8): dome('wrought', u + .115*cos(a*pi/4), v + .115*sin(a*pi/4), DEEP + .01, .062, .05, 10)
    ring('wrought', u, v, [(.13, DEEP + .02), (.12, DEEP + .08), (.07, DEEP + .11), (.0, DEEP + .13)], 24); dome('bronze', u, v, DEEP + .10, .055, .08)
    a = np.linspace(0, 2*pi, 45); tube('bronze', WALL.P(u + .20*np.sin(a), v - .20 + .20*np.cos(a), DEEP + .13 + .03*np.cos(a)), .030, 10)
def medal():
    """두 문짝에 걸쳐 반씩 붙은 둥근 문장. 안쪽 무늬는 셰이더가 가는 곳에 맞춰 새긴다."""
    d = DEEP + .10
    for a0, a1 in ((-pi/2 + .008, pi/2 - .008), (pi/2 + .008, 3*pi/2 - .008)):
        ring('wrought', 0, 0, [(.70, DEEP), (.70, d + .05), (.67, d + .09), (.60, d + .10), (.575, d + .06)], 60, a0, a1)
        ring('bronze', 0, 0, [(.575, d + .06), (.560, d + .11), (.530, d + .125), (.500, d + .10), (.490, d + .03)], 60, a0, a1)
        ring('wrought', 0, 0, [(.495, d + .03), (.455, d + .015), (.45, d + .035), (.435, d + .035), (.43, d + .005), (.0, d + .005)], 60, a0, a1)
    for i in range(24):
        a = (i + .5)*2*pi/24; dome('bronze' if i % 3 == 1 else 'wrought', .635*cos(a), .635*sin(a), d + .09, .026, .035, 9)
    # 바깥으로 뻗은 잎 끝
    for i in range(8):
        a = i*pi/4 + pi/8; c, t = A3([cos(a), sin(a)]), A3([-sin(a), cos(a)])
        forged([c*.68, c*.76 + t*.0, c*.90], [.13, .10, .008], d - .03, .06)

FRAME, LEAF = [], []
frame()
for m in list(M): FRAME.append(finish(m, m in ('flame', 'bark')))
for s in (-1, 1): leaf(s)
medal()
for m in list(M): LEAF.append(finish(m, m in ('bronze', 'wrought')))

# ------------------------------------------------------------------ 카메라와 빛
sc = bpy.context.scene
for o in list(sc.objects):
    if o.name in ('Cube', 'Light', 'Camera'): bpy.data.objects.remove(o)
cd = bpy.data.cameras.new('cam'); cam = bpy.data.objects.new('cam', cd); sc.collection.objects.link(cam); sc.camera = cam
cd.type = 'ORTHO'; cam.location = (0, -12, 0); cam.rotation_euler = (pi/2, 0, 0); cd.clip_end = 40
def light(kind, name, e, col, **more):
    l = bpy.data.lights.new(name, kind); l.energy = e; l.color = col
    for k, v in more.items(): setattr(l, k, v)
    o = bpy.data.objects.new(name, l); sc.collection.objects.link(o); return o
def sun(d, e, col, ang):
    o = light('SUN', 'sun', e, col, angle=ang); o.rotation_euler = Vector(d).to_track_quat('Z', 'Y').to_euler(); return o
MOONS = [sun((.66, -.42, .72), 5.4, (.62, .78, 1.), .012), sun((-.80, -.30, .42), .9, (.50, .70, 1.), .05)]
TORCHES = []
for p, e in TORCH:
    o = light('POINT', 'torch', 95, (1., .47, .15), shadow_soft_size=.10); o.location = p - A3([0, .16, -.10]); TORCHES.append(o)
# 문 앞 바닥의 화로에서 올라오는 빛
for s in (-1, 1):
    o = light('POINT', 'brazier', 210, (1., .44, .13), shadow_soft_size=.25); o.location = (s*2.0, -2.6, -3.0); TORCHES.append(o)
o = light('POINT', 'crest', 60, (1, 1, 1), shadow_soft_size=.16); o.location = (0, -(DEEP + .52), 0); CREST = [o]
wd = bpy.data.worlds.new('w'); sc.world = wd; wd.use_nodes = True; bg = next(n for n in wd.node_tree.nodes if n.type == 'BACKGROUND'); bg.inputs[0].default_value = (.20, .36, .72, 1)
sc.render.engine = 'CYCLES'; cy = sc.cycles; pr = bpy.context.preferences.addons['cycles'].preferences
for dt in ('OPTIX', 'CUDA'):
    try: pr.compute_device_type = dt; pr.get_devices(); break
    except Exception: pass
for x in pr.devices: x.use = x.type == pr.compute_device_type
cy.device = 'GPU'; cy.samples = SPP; cy.use_adaptive_sampling = True; cy.adaptive_threshold = .015; cy.use_denoising = True; cy.denoiser = 'OPENIMAGEDENOISE'; cy.denoising_prefilter = 'ACCURATE'
cy.max_bounces = 4; cy.diffuse_bounces = 3; cy.caustics_reflective = cy.caustics_refractive = False; cy.sample_clamp_indirect = 4; cy.seed = 7; cy.filter_width = 1.3
sc.render.use_persistent_data = True; sc.render.film_transparent = True
sc.view_settings.view_transform = 'Standard'; sc.view_settings.look = 'None'
sc.render.image_settings.file_format = 'PNG'; sc.render.image_settings.color_mode = 'RGBA'

# 깊이: -1.0m가 0, 1.0m가 1이다. 보정 없이 적는다.
dm = bpy.data.materials.new('depth'); dm.use_nodes = True; t = dm.node_tree; t.nodes.clear()
g = t.nodes.new('ShaderNodeNewGeometry'); x = t.nodes.new('ShaderNodeSeparateXYZ'); k = t.nodes.new('ShaderNodeMapRange'); e = t.nodes.new('ShaderNodeEmission'); o = t.nodes.new('ShaderNodeOutputMaterial')
k.inputs[1].default_value, k.inputs[2].default_value = 1., -1.
t.links.new(g.outputs['Position'], x.inputs[0]); t.links.new(x.outputs[1], k.inputs[0]); t.links.new(k.outputs[0], e.inputs[0]); t.links.new(e.outputs[0], o.inputs[0])

HIGH = 6.2
for part, wide in (('frame', 12.5), ('leaf', 5.0)):
    if part not in ONLY: continue
    sc.render.resolution_y = RES; sc.render.resolution_x = round(RES*wide/HIGH); cd.ortho_scale = max(wide, HIGH)
    for o in FRAME: o.visible_camera = part == 'frame'
    for o in LEAF: o.visible_camera = part == 'leaf'
    for ps, spp in (('moon', SPP), ('torch', SPP), ('crest', SPP), ('depth', 16)):
        for o in MOONS: o.hide_render = ps != 'moon'
        for o in TORCHES: o.hide_render = ps != 'torch'
        for o in CREST: o.hide_render = ps != 'crest'
        bg.inputs[1].default_value = .36 if ps == 'moon' else 0.
        for n in FLAME: n.outputs[0].default_value = 1.15 if ps == 'torch' else 0.
        for n in GLOW: n.outputs[0].default_value = 1.0 if ps == 'torch' else 0.
        sc.view_layers[0].material_override = dm if ps == 'depth' else None
        sc.view_settings.view_transform = 'Raw' if ps == 'depth' else 'Standard'
        # 벽에서 떨어져 나온 횃불은 깊이에서 빼야 옆으로 늘어나 보이지 않는다.
        for o in FRAME: o.hide_render = ps == 'depth' and o.name in ('iron', 'flame')
        cy.samples = spp; cy.use_denoising = ps != 'depth'
        sc.render.filepath = os.path.join(OUT, f'{part}_{ps}.png'); t0 = time.time(); bpy.ops.render.render(write_still=True); print('RENDER %s %s %.0fs' % (part, ps, time.time() - t0))
