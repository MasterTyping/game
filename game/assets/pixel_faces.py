"""대화창 얼굴 그림(256x256 PNG)을 64x64 도트 그림으로 만든다.

python3 game/assets/pixel_faces.py 밑그림_폴더 나올_폴더 [이름 ...]

밑그림은 portraits.py가 만든다. 옷과 털은 밑그림에서 옮기고, 표정은 여기서 한 점씩 찍는다.
보스 셋과 두건을 벗은 바람 도둑은 밑그림 없이 여기서 모두 그린다.
"""

import os
import sys

import numpy as np
from PIL import Image, ImageDraw

src, out, *only = sys.argv[1:]
N = 64

# 모든 그림이 나눠 쓰는 색 32개. 나무, 양피지, 잎 색은 Kenney UI와 맞춘다.
INK = {
    "k": 0x3B2418, "n": 0x302A3C, "m": 0x4F4A62, "s": 0x7F849C, "b": 0xBFDDF2, "c": 0xFFF1D6, "w": 0xFFFFFF, "o": 0x6E4A23,
    "a": 0xA36E36, "t": 0xC6874A, "y": 0xE9B64E, "l": 0xF9E08A, "f": 0xFFD5A8, "h": 0xF0A878, "e": 0xE8705F, "r": 0xB8403C,
    "p": 0xF59AA0, "g": 0xEE8030, "u": 0xB5521F, "D": 0x3F7A3A, "G": 0x73B74A, "L": 0xB9DE62, "T": 0x1F6578, "Q": 0x2F9DAC,
    "A": 0x8CE4DC, "V": 0x3C2460, "P": 0x64459A, "I": 0xA488D6, "B": 0x4A74CC, "S": 0x86B4F0, "d": 0xE3C9A0, "M": 0x7A2B33,
}


def rgb(colors):
    return np.array([[c >> 16 & 255, c >> 8 & 255, c & 255] for c in colors], np.uint8)


def lab(color):
    """눈에 보이는 색 차이를 재기 좋은 Oklab."""
    c = color / 255
    c = np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    c = np.cbrt(c @ np.array([[0.4122, 0.2119, 0.0883], [0.5363, 0.6807, 0.2817], [0.0514, 0.1074, 0.6300]]))
    return c @ np.array([[0.2105, 1.9780, 0.0259], [0.7936, -2.4286, 0.7828], [-0.0041, 0.4506, -0.8087]])


def trace(name, use, rows, read):
    """밑그림을 64x64칸의 색 글자로 옮긴다. rows는 (밑그림 높이, 도트 높이) 짝으로, 모자를 눌러 얼굴 자리를 넓힌다.
    read는 그늘져서 다른 색으로 읽히는 곳의 {밑그림 색: 글자}."""
    image = Image.open(os.path.join(src, name + ".png")).convert("RGBA")
    source, dot = zip(*rows)
    a = np.asarray(image)[np.interp((np.arange(256) + 0.5) / 4, dot, source).__mul__(4).astype(int)]
    keys = np.array([*use, *read.values()])
    best = ((lab(a[..., :3])[..., None, :] - lab(rgb([*(INK[k] for k in use), *read]))) ** 2 * (1, 2, 2)).sum(-1).argmin(-1)
    # 칸마다 가장 많은 색 하나를 고르면 평균보다 또렷하고, 이웃까지 세면 잔점이 사라진다.
    votes = np.stack([(best == i) & (a[..., 3] > 127) for i in range(len(keys))], -1).reshape(N, 4, N, 4, -1).sum((1, 3))
    wide = np.pad(votes, ((1, 1), (1, 1), (0, 0)))
    beside = wide[:-2, 1:-1] + wide[2:, 1:-1] + wide[1:-1, :-2] + wide[1:-1, 2:]
    grid = keys[(votes * 3 + beside).argmax(-1)]
    grid[votes.sum(-1) < 8] = " "
    return grid


# ---- 붓

Y, X = np.mgrid[:N, :N]


def oval(g, x, y, wide, tall, ink, power=2.0):
    g[np.abs((X - x) / wide) ** power + np.abs((Y - y) / tall) ** power <= 1] = ink


def redo(g, where, old, new):
    """where 안에서 old 글자들만 new로 바꾼다."""
    g[where & np.isin(g, list(old))] = new


def near(mask):
    m = np.pad(mask, 1, "edge")
    return ~mask & (m[:-2, 1:-1] | m[2:, 1:-1] | m[1:-1, :-2] | m[1:-1, 2:])


def beside(mask):
    """위아래와 양옆 가운데 mask인 칸 수."""
    m = np.pad(mask, 1).astype(int)
    return m[:-2, 1:-1] + m[2:, 1:-1] + m[1:-1, :-2] + m[1:-1, 2:]


def stamp(g, x, y, rows, **swap):
    """(x, y)를 왼쪽 위로 글자 그림을 찍는다. 점은 비워 두고, swap은 글자를 바꿔 찍는다."""
    for j, row in enumerate(rows.split()):
        for i, ink in enumerate(row):
            if ink != "." and 0 <= y + j < N and 0 <= x + i < N:
                g[y + j, x + i] = swap.get(ink, ink)


OPEN = ".kkkk. kkwwkk kkwwkk kkkkkk kiiiik kijjik .kiik."
SHUT = "..kkk.. .kkkkk. kk...kk k.....k"
SAD = ".kkkk. kwwkkk kwwkkk kkkkkk kiiwwk kijwwk .kiik."
SMILE = "k......k kk....kk .kkkkkk."
LAUGH = "kkkkkkkkkk kwwwwwwwwk kMMMMMMMMk .kMppppMk. .kkppppkk. ...kkkk..."
WAIL = "..kkkk.. .kMMMMk. kMppppMk kk....kk"
SWEAT = "...k... ..kbk.. ..kbk.. .kbbbk. kbwbbSk kbwbbSk kbbbSSk .kSSSk. ..kkk.."


def kid(g, x, y, wide, mood, hair, eyes, tilt=0.0):
    """(x, y)는 두 눈 사이. 얼굴을 통째로 새로 칠하고 앞머리와 표정을 얹는다."""
    u, v = X - x, Y - y - tilt * (X - x)

    def put(dx, dy, rows, **swap):
        stamp(g, round(x + dx), round(y + dy + tilt * (dx + 3)), rows, **swap)

    def face(shrink):
        return (np.abs(u / (wide - shrink)) ** 2.5 + np.abs((v - 1) / (13.8 - shrink)) ** 2.5 <= 1) & (v > -11)

    # 새 얼굴 밖으로 비어져 나온 밑그림의 살색은 머리카락 그늘로 덮는다.
    for side, ink in ((u < 0, hair[0][3][1]), (u >= 0, hair[-1][3][1])):
        redo(g, side & (np.abs(u) < wide + 3) & (v > -15) & (v < 9), "erMhu", ink)
    g[face(0) | np.roll(face(0), 1, 0)] = "o"
    g[face(1)] = "h"
    g[face(1) & np.roll(face(1), (-2, -2), (0, 1))] = "f"
    # 앞머리는 가르마에서 양옆으로 내려오는 뾰족한 가닥들이다.
    for left, right, low, ink in hair:
        middle = left if left < 0 else right
        lock = (u >= left) & (u <= right) & (v > -12) & (v <= low - np.abs(u - middle) * (low + 11) / (right - left + 1))
        g[np.roll(lock, 1, 0) & face(0)] = "h"
        g[lock] = ink[0]
        g[lock & (np.roll(~lock, -1, 0) | np.roll(~lock, -2, 0))] = ink[1]
    if mood == "happy":
        put(-10, -2, SHUT), put(4, -2, SHUT), put(-4, 5, LAUGH)
    else:
        look = SAD if mood == "hurt" else OPEN
        put(-9, -4, look, **eyes), put(4, -4, look, **eyes), put(-3, 7, WAIL if mood == "hurt" else SMILE)
    if mood == "hurt":
        put(-9, -7, "....oo ..ooo. oo...."), put(4, -7, "oo.... .ooo.. ....oo")
    for dx in (-wide + 2, wide - 5):
        put(dx, 4, ".pp. pppp .pp.")


def one(g, x, mood, lenses, tilt=0.0):
    redo(g, Y < 28, "cb", "m")
    if mood == "happy":
        # 치켜든 앞발은 이 크기에서 줄무늬와 흰 점으로만 보여 뺀다.
        slope = np.clip(Y - 50, 0, 8)
        g[(Y > 31) & ((X < 18 - slope) | (X > 50 + slope)) & ~np.isin(g, list("QT")) | (Y > 40) & (X < 9)] = " "
        redo(g, (Y > 50) & ((X < 18) | (X > 50)), "bs", "m")
    redo(g, (Y > 50) & (X > 25) & (X < 46), "pe", "b"), redo(g, Y > 40, "pec", "m")
    for (cx, cy), wide in zip(lenses, (9.5, 8.5)):
        oval(g, cx, cy, wide, 6.8, "o"), oval(g, cx, cy, wide - 1, 5.8, "t"), oval(g, cx, cy - 0.6, wide - 1.5, 5, "y")
        oval(g, cx, cy, wide - 2.5, 4.4, "D"), oval(g, cx, cy + 0.5, wide - 3, 4, "L")
        stamp(g, cx - 1, cy - 4, ".n. nnn nnn nnn nnn nnn nnn nnn .n."), stamp(g, cx + 2, cy - 3, "ww ww")
    kid(g, x, 41, 14, mood, ((-14, -9, 5, "QT"), (-9, -3, -4, "QT"), (9, 14, 2, "QT")), {"i": "Q", "j": "A"}, tilt)
    if mood == "hurt":
        stamp(g, 51, 22, SWEAT)


def spike(g, x, y, wide, tip, inks):
    """밑변 가운데 (x, y)에서 tip까지 뻗은 뿔. inks는 테두리, 밝은 쪽, 어두운 쪽."""
    dx, dy = tip[0] - x, tip[1] - y
    long = np.hypot(dx, dy)
    along, off = ((X - x) * dx + (Y - y) * dy) / long, ((Y - y) * dx - (X - x) * dy) / long
    for grow, side, ink in ((1, True, inks[0]), (0, True, inks[1]), (0, off > wide * 0.15, inks[2])):
        g[side & (along >= 0) & (np.abs(off) <= (wide + grow) * (1 - along / (long + grow)))] = ink


def two(g, x, mood, lenses, tilt=0.0):
    # 투구는 옮기면 잔점투성이가 되고 앞발은 덩어리로 보여서, 머리카락과 목도리만 남기고 새로 그린다.
    hair = np.isin(g, list("LGlQTA")) & (Y > 25)
    hair &= beside(hair) > 1
    redo(g, hair, "l", "L"), redo(g, (X > 44) & (Y > 44), "Mn", "u")
    scarf = np.isin(g, list("geudnM")) & (Y > 44) & (X > 18) & (X < 53)
    g[~(hair | scarf)] = " "
    kept = g.copy()
    for dx, wide, tip in ((-19, 4, (-29, 17)), (19, 4, (29, 25)), (-13, 5, (-19, 4)), (12, 4.5, (15, 5)), (-1, 6.5, (-3, 0))):
        spike(g, x + dx, 27 - np.sqrt(1 - (dx / 23) ** 2) * 16 + tilt * dx, wide, (x + tip[0], tip[1] + tilt * tip[0]), "VIP")
    spike(g, x + 17, 17 + tilt * 17, 4.5, (x + 26, 5 + tilt * 26), "kcd")
    v = Y - tilt * (X - x)
    shell = (np.abs((X - x) / 22) ** 2.3 + np.abs((v - 28) / 19) ** 2.3 <= 1) & (v < 38)
    g[shell] = "s"
    g[shell & ((X > x + 15) | (v > 25))] = "m"
    g[shell & (np.abs(v - 19) < 3)] = "n"
    g[hair & (v > 25)] = kept[hair & (v > 25)]
    redo(g, beside(hair) > 1, "smn", "G"), redo(g, beside(np.isin(g, list("LG"))) > 2, "smnQTA", "G")
    for cx, cy in lenses:
        for grow, ink in ((0, "k"), (1, "e"), (3, "n")):
            oval(g, cx, cy, 8.6 - grow, 6.6 - grow, ink, 4)
        stamp(g, cx - 6, cy - 6, ".ppppppp p....... p....... p......."), stamp(g, cx - 4, cy - 2, ".ww ww. w..")
    kid(g, x, 39, 13, mood, ((-13, -8, 5, "LG"), (-8, -2, -4, "LG"), (-1, 5, -6, "LG"), (8, 13, 2, "QT")), {"i": "B", "j": "S"}, tilt)
    redo(g, v < 29, "fho", "L")
    if mood == "hurt":
        stamp(g, 47, 27, SWEAT)


def keeper(g, happy):
    # 챙 밑면과 털이 같은 갈색이라, 챙 끝에 선을 그어 나눈다.
    brim = 11 + 7.5 * np.sqrt(np.clip(1 - ((X - 30) / 27) ** 2, 0, 1))
    redo(g, Y < 30, "o", "a"), redo(g, (Y > 18) & (Y < 32) & (X > 17), "ylt", "a"), redo(g, Y < brim, "a", "t"), redo(g, (Y > 9) & (Y < 14) & (X > 30) & (X < 41), "y", "t")
    redo(g, np.abs(Y - brim - 0.5) <= 0.5, "aty", "o")
    oval(g, 41, 34, 9, 6, "d"), oval(g, 40, 33.5, 7.5, 5, "c")
    g[24, 14:27] = "y"
    for x, wide in ((32, 5.6), (47, 5)):
        oval(g, x, 25, wide, 5.6, "o"), oval(g, x, 25, wide - 0.8, 4.7, "y"), oval(g, x, 25, wide - 1.8, 3.7, "c")
        stamp(g, x - 2, 24, ".kkk. kk.kk k...k") if happy else stamp(g, x - 1, 23, "kkw kkk kkk kkk kkk")
    stamp(g, 38, 24, "yyyy")
    stamp(g, 40, 28, ".kkkkk. kpwpppk kppppek kpppeek .kkkkk.")
    stamp(g, 36, 34, "kkkkkkkkk kMMMMMMMk .kMpppMk. ..kkkkk..") if happy else stamp(g, 36, 34, "k......k kk....kk .kkkkkk.")


def shadow(g):
    oval(g, 39, 27, 10, 9, "n")
    g[near(g == "n")] = "I"
    left = "T....... TTT..... TAATTT.. TAAAAATT TAwwwAAT .TAwwAAT ..TAAAT. ...TTT.."
    stamp(g, 30, 22, left), stamp(g, 41, 22, " ".join(row[::-1] for row in left.split()))


def cat(g):
    # 귀 뒤로 겹쳐 보이는 꼬리는 작은 그림에서 얼굴을 흐린다.
    g[(X < np.interp(Y, (0, 22, 25, 34), (14, 13, 9, 8))) & (Y < 36)] = " "
    redo(g, (Y > 21) & (Y < 45) & (X > 15) & (X < 57), "cdtaopM", "n")
    for x, wide in ((28, 6.4), (50, 5.6)):
        oval(g, x, 31, wide, 6.4, "k"), oval(g, x, 31, wide - 1, 5.4, "G"), oval(g, x, 31.7, wide - 1.2, 4.6, "L")
        stamp(g, x - 1, 27, "nnn nnn nnn nnn nnn nnn nnn nnn .n."), stamp(g, x + 1, 27, "ww ww")
    stamp(g, 37, 20, "..y.. .yly. y.y.y ..y..")
    stamp(g, 38, 37, "ppp .p."), stamp(g, 34, 39, "d....d....d dd..ddd..dd .dddd.dddd.")


def bird(g):
    # 속눈썹이 길면 새침해 보여서, 눈가를 비우고 둥근 눈을 새로 그린다.
    g[(X > 52) & (Y > 15) & (Y < 25)] = " "
    redo(g, (Y > 12) & (Y < 32) & (X > 14) & (X < 57), "PVInwcB", "S")
    big = ".kkkkkk. kkwwwkkk kkwwwkkk kkwwwkkk kkkkkkkk kkPPPwkk kPPIIPPk .kPIIPk. ..kkkk.."
    stamp(g, 18, 20, big), stamp(g, 43, 20, big)
    redo(g, (Y > 24) & (Y < 47), "glu", "S")
    # 닫힌 부리는 뚱해 보여서 벌려 웃게 한다.
    oval(g, 40, 38, 9, 7.3, "k"), oval(g, 40, 38, 8, 6.5, "g"), oval(g, 40, 37, 6.5, 6, "M"), oval(g, 40, 41, 4, 2.2, "p")
    oval(g, 40, 32.5, 11.8, 5.4, "k"), oval(g, 40, 32.5, 11, 4.5, "u"), oval(g, 40, 32, 10.5, 3.9, "g"), stamp(g, 35, 29, ".llll lll..")
    stamp(g, 14, 31, ".ppp. ppppp .ppp."), stamp(g, 52, 31, ".pp. pppp .pp.")


# ---- 밑그림 없이 그리는 얼굴

def disc(x, y, wide, tall, power=2.0):
    return np.abs((X - x) / wide) ** power + np.abs((Y - y) / tall) ** power < 1


def poly(*points):
    image = Image.new("1", (N, N))
    ImageDraw.Draw(image).polygon(points, fill=1)
    return np.asarray(image)


def solid(g, mask, inks, by=2):
    """테두리를 두른 덩어리. inks는 밝은 쪽, 바탕, 그늘. 빛은 왼쪽 위에서 온다."""
    m = np.pad(mask, by, "edge")
    g[near(mask)] = "k"
    g[mask] = inks[1]
    g[mask & ~m[:-2 * by, :-2 * by]] = inks[0]
    g[mask & ~m[2 * by:, 2 * by:]] = inks[2]


def line(g, points, ink, wide=1):
    image = Image.new("1", (N, N))
    ImageDraw.Draw(image).line(points, fill=1, width=wide)
    g[np.asarray(image)] = ink


def around(x, y, far, degrees):
    a = np.radians(degrees)
    return x + far * np.cos(a), y - far * np.sin(a)


def mirror(rows):
    return " ".join(row[::-1] for row in rows.split())


BIG_SHUT = "..kkkkk.. .kkkkkkk. kkk...kkk kk.....kk"
BIG_LAUGH = "kkkkkkkkkkkkkk kwwwwwwwwwwwwk kMMMMMMMMMMMMk .kMMMMMMMMMMk. .kMMppppppMMk. ..kMppppppMk.. ...kkppppkk... .....kkkk....."


def palang(g, happy):
    solid(g, disc(32, 66, 21, 14, 2.6), "SBB")
    # 목 밑으로 삐져나온 짚
    for x, low in ((21, 58), (26, 61), (32, 63), (38, 61), (43, 58)):
        solid(g, poly((x - 4, 50), (x + 4, 50), (x + (x - 32) // 6, low)), "lyt", 1)
    solid(g, disc(32, 51, 16, 5, 3), "ere")
    solid(g, disc(32, 35.5, 19, 16.5, 2.4), "cdt", 3)
    solid(g, disc(32, 20, 30, 5.7), "yta")
    crown = poly((15, 19), (20, 7), (27, 2), (36, 1), (43, 6), (49, 19))
    solid(g, crown, "lyt", 3)
    band = crown & (Y > 12) & (Y < 18)
    g[band] = "e"
    g[band & (X > 42)] = "r"
    for x in (22, 42):
        if happy:
            stamp(g, x - 4, 30, BIG_SHUT)
        else:
            stamp(g, x - 3, 28, ".kkkkk. kkwwkkk kkwwkkk kkkkkkk kkkkkkk kkkkkwk kkkkkkk .kkkkk.")
    for x in (15, 45):
        stamp(g, x, 39, ".ppp. ppppp .ppp.")
    # 다문 입은 꿰맨 실이다.
    if happy:
        stamp(g, 25, 42, BIG_LAUGH)
    else:
        stamp(g, 22, 41, "k..................k kk................kk .kk..k........k..kk. ..kkkkkkkkkkkkkkkk.. ....kk........kk.... .....k........k.....")
    solid(g, poly((29, 36), (31, 35), (42, 39), (42, 40), (31, 41), (29, 39)), "ygu", 1)
    # 바람개비는 웃을 때 돈다.
    for x, start in ((11, 60 if happy else 90), (53, 30 if happy else 0)):
        for k, inks in enumerate(("per", "lyt", "LGD", "wcd")):
            a = start + 90 * k
            solid(g, poly((x, 53), around(x, 53, 11, a), around(x, 53, 9, a + 58)), inks, 1)
        solid(g, disc(x, 53, 2.4, 2.4), "wyt", 1)


def toad(g, happy):
    # 등에 꽂힌 태엽 열쇠가 머리 위로 보인다.
    solid(g, poly((30, 6), (34, 6), (34, 24), (30, 24)), "bss", 1)
    for x in (23, 41):
        solid(g, disc(x, 7, 7.4, 5.8), "wbs")
        oval(g, x, 7, 4, 2.8, "k"), oval(g, x, 7, 3, 1.8, "h")
    solid(g, disc(32, 63, 25, 14, 3), "yta")
    solid(g, disc(32, 41, 29, 17, 2.4), "lyt", 3)
    for x in (17, 47):
        dial = disc(x, 24, 10, 10)
        solid(g, disc(x, 24, 13.3, 13.3), "yta")
        g[near(dial)] = "k"
        g[dial] = "c"
        g[dial & ~disc(x + 1, 25, 10, 10)] = "d"
        for a in range(0, 360, 90):
            tx, ty = around(x, 24, 8, a)
            g[round(ty), round(tx)] = "a"
        # 눈동자에서 시곗바늘이 나온다. 웃으면 두 바늘이 처져 눈웃음이 된다.
        if happy:
            line(g, [(x - 6, 27), (x, 21), (x + 6, 27)], "k", 3)
        else:
            line(g, [(x, 24), (x, 16)], "r", 2), line(g, [(x, 24), (x + 7, 24)], "r", 2)
            g[disc(x, 24.5, 4.8, 5.3)] = "k"
            stamp(g, x - 2, 21, "ww. ww. ... ... ..w")
    for x in (7, 52):
        stamp(g, x, 40, ".eee. eeeee .eee.")
    if happy:
        mouth = disc(32, 43, 17, 12) & (Y > 42)
        solid(g, mouth, "MMM")
        g[mouth & disc(32, 55, 10, 6)] = "p"
    else:
        line(g, [(13, 42), (17, 46), (25, 48), (39, 48), (47, 46), (51, 42)], "k", 2)
    for x in (28, 34):
        stamp(g, x, 38, "aa")
    # 배의 덧판을 문 나사못
    for x in (15, 45):
        stamp(g, x, 57, ".kk. klyk kyak .kk.")


def queen(g, happy):
    # 결정처럼 가운데가 꺾인 꽃잎 깃
    for far, inks, turns in ((31, "bIP", (12, 168, -24, 204, -60, 240)), (27, "wpe", (-6, 186, -42, 222, -90))):
        for a in turns:
            tip, middle = around(32, 38, far, a), around(32, 38, far - 14, a)
            half = [around(32, 38, far - back, a + wide) for back, wide in ((12, 21), (6, 17), (2, 8))]
            solid(g, poly((32, 38), *half, tip, *(around(32, 38, far - back, a - wide) for back, wide in ((2, 8), (6, 17), (12, 21)))), inks[1:2] + inks[1:], 1)
            g[poly(middle, *half, tip)] = inks[0]
    # 뒷머리와 얼굴
    solid(g, disc(32, 31, 19.5, 17, 2.3), "IPV")
    solid(g, disc(32, 36, 16, 14.8, 2.2), "wcf", 2)
    solid(g, poly((14, 35), (14, 22), (32, 17), (36, 21), (24, 26), (18, 37)), "IPP", 1)
    solid(g, poly((50, 35), (50, 22), (37, 18), (36, 21), (42, 26), (46, 37)), "PPV", 1)
    for points in (((18, 21), (11, 9), (24, 14)), ((46, 21), (53, 9), (40, 14)), ((22, 20), (22, 4), (31, 14)), ((42, 20), (42, 4), (33, 14)), ((26, 20), (32, 0), (38, 20))):
        solid(g, poly(*points), "wAQ", 1)
    solid(g, poly((16, 19), (32, 16), (48, 19), (48, 22), (32, 19), (16, 22)), "lyt", 1)
    solid(g, poly((32, 14), (35, 18), (32, 22), (29, 18)), "wpe", 1)
    # 속눈썹이 긴 눈을 반쯤 내리깔아 새침하다.
    if happy:
        lash = "....kkkk.. ..kkkkkkk. .kkk...kkk k.kk....kk .k........"
    else:
        lash = "k..kkkkkk. .kkIIIIIkk kkkIIIIIkk .kkkkkkkkk ..kwPwwPk. ..kwPPPPk. ...kPIIPk. ....kkkk.."
    stamp(g, 18, 30, lash), stamp(g, 36, 30, mirror(lash))
    stamp(g, 18, 40, ".ppp. ppppp .ppp."), stamp(g, 41, 40, ".ppp. ppppp .ppp.")
    if happy:
        stamp(g, 27, 41, LAUGH)
    else:
        # 한쪽 입꼬리만 올린다.
        stamp(g, 28, 42, "........k kk.....kk .kkkkkkk. ..rrrr...")


def cloud(g, happy):
    # 벗어 내린 두건은 shadow의 망토와 같은 색이다.
    solid(g, disc(32, 53, 27, 9, 2.4), "PVV")
    solid(g, disc(32, 68, 25, 17, 2.4), "IPV")
    puffs = [(14, 35, 9.5), (50, 35, 9.5), (18, 23, 10.5), (46, 23, 10.5), (32, 18, 12.5), (21, 43, 9.5), (43, 43, 9.5), (32, 37, 16)]
    solid(g, np.any([disc(x, y, r, r) for x, y, r in puffs], 0), "wwb", 3)
    # 정수리의 소용돌이도 망토에 스치던 바람과 같다.
    solid(g, disc(37, 8, 7.4, 7.4), "wwb", 1)
    stamp(g, 33, 4, "..QQQ.. .Q...Q. Q..Q..Q Q.Q...Q Q..QQQ. .Q..... ..QQ...")
    for x in (22, 42):
        if happy:
            stamp(g, x - 4, 31, BIG_SHUT)
        else:
            stamp(g, x - 4, 29, "..TTTTT.. .TTTTTTT. TTwwwTTTT TTwwwTTTT TTwwwTTTT TTTTTTTTT TQQQQQQQT TQAAAAwAT .TAAAAAT. ..TTTTT..")
    stamp(g, 12, 39, ".pppp. pppppp .pppp."), stamp(g, 46, 39, ".pppp. pppppp .pppp.")
    if happy:
        stamp(g, 27, 40, LAUGH)
    else:
        # 눈썹이 처지고 입이 작아 수줍다.
        stamp(g, 17, 24, "....SSS ..SSS.. SS....."), stamp(g, 40, 24, "SSS.... ..SSS.. .....SS")
        stamp(g, 30, 43, ".kk. k..k")
    # 수줍을 때는 두 손을 모으고, 웃을 때는 든다.
    for x, y in ((8, 52), (56, 52)) if happy else ((26, 57), (38, 57)):
        solid(g, disc(x, y, 6.5, 5.5), "wwb", 1)



PLAIN = ((0, 0), (N, N))
KID = ((0, 0), (40, 29), (56, 55), (64, 64))
ONE = "nmspeQTAcb"
TWO = "nmsbperMcPIVLGQTAlgudBS"
MOLE = "aotdcfpDG"
STRAW = {0xD8A548: "y", 0xB98534: "y", 0x9C6B28: "t", 0xF0C060: "l"}
GOGGLES = {0x9BE020: "m", 0x5F9A20: "m", 0xC89A5A: "m", 0x8A5A30: "m"}
FACES = {
    "one": ("Ll", ONE, KID, GOGGLES, lambda g: one(g, 35, "calm", ((24, 18), (48, 18)))),
    "one_happy": ("Ll", ONE, KID, GOGGLES, lambda g: one(g, 37, "happy", ((29, 18), (52, 19)), 0.05)),
    "one_hurt": ("Ll", ONE, KID, GOGGLES, lambda g: one(g, 34, "hurt", ((18, 21), (42, 17)), -0.17)),
    "two": ("Bb", TWO, KID, {}, lambda g: two(g, 36, "calm", ((25, 19), (45, 19)))),
    "two_happy": ("Bb", TWO, KID, {}, lambda g: two(g, 38, "happy", ((27, 18), (47, 19)), 0.05)),
    "two_hurt": ("Bb", TWO, KID, {}, lambda g: two(g, 34, "hurt", ((24, 19), (43, 15)), -0.17)),
    "keeper": ("hc", MOLE, PLAIN, STRAW, lambda g: keeper(g, False)),
    "keeper_happy": ("hc", MOLE, PLAIN, STRAW, lambda g: keeper(g, True)),
    "shadow": ("Ib", "VPInA", PLAIN, {}, shadow),
    "cat": ("Ll", "nmoMtacd", PLAIN, {}, cat),
    "bird": ("yl", "BSPIVgulwcn", PLAIN, {}, bird),
    "palang": ("yl", "", PLAIN, {}, lambda g: palang(g, False)),
    "palang_happy": ("yl", "", PLAIN, {}, lambda g: palang(g, True)),
    "toad": ("uh", "", PLAIN, {}, lambda g: toad(g, False)),
    "toad_happy": ("uh", "", PLAIN, {}, lambda g: toad(g, True)),
    "queen": ("pc", "", PLAIN, {}, lambda g: queen(g, False)),
    "queen_happy": ("pc", "", PLAIN, {}, lambda g: queen(g, True)),
    "cloud": ("Ib", "", PLAIN, {}, lambda g: cloud(g, False)),
    "cloud_happy": ("Ib", "", PLAIN, {}, lambda g: cloud(g, True)),
}
for name in only or FACES:
    back, use, rows, read, draw = FACES[name]
    g = trace(name, use, rows, read) if use else np.full((N, N), " ")
    draw(g)
    g[(g == " ") & near(g != " ")] = "k"
    g[(g == " ") & ((X - 31.5) ** 2 + (Y - 31.5) ** 2 < 28 ** 2)] = back[1]
    g[g == " "] = back[0]
    dots = rgb(INK.values())[np.vectorize(list(INK).index)(g)]
    Image.fromarray(dots.repeat(4, 0).repeat(4, 1)).save(os.path.join(out, name + ".png"), optimize=True)
