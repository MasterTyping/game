"""Kenney UI Pack - Pixel Adventure(CC0)를 양피지에 어울리게 고쳐 skin.png를 만든다.

python3 skin.py <Kenney files 폴더> <out.png>
32픽셀 칸이 8x8개다. 첫 줄은 틀(양피지 둘은 `ui.wgsl`이 그리므로 비어 있다), 둘째 줄은 리본, 셋째 줄부터 칸마다 왼쪽 위에 16픽셀 아이콘이 있다.
맨 아래 두 줄은 무기 고리의 받침과 커서(48픽셀)다. 자리는 `ui.rs`의 `Ui::medal`, `Ui::cursor`와 같아야 한다.
순서는 `ui.rs`의 `Skin`, `Icon`과 같아야 한다.
"""

import sys
from math import hypot
from pathlib import Path

from PIL import Image, ImageFilter

CELL = 32
# 이 안쪽만 늘어난다. `ui.rs`의 CORNER와 같아야 한다.
CORNER = 12

# 원본의 색.
STEEL = ["#515f6b", "#778d9f", "#94afc6"]
WOOD = ["#6d4b27", "#a3703a", "#c58747"]
PAPER = "#fff1d2"

GOLD = dict(zip(STEEL, ["#8a5a1c", "#e0a63c", "#ffe08a"]))

INKS = {
    "k": "#4a2f1d", "w": "#fff8e4", "s": "#e8d0ac",
    "r": "#e2665b", "R": "#b2473f", "p": "#ffaa9c",
    "y": "#ffc93c", "Y": "#d18f1f", "l": "#fff0a0",
    "g": "#72b84e", "G": "#47802f", "h": "#aee070",
    "b": "#6ab7ee", "B": "#3f7fc0", "c": "#c4ecff",
    "o": "#c58747", "O": "#93602f",
    "v": "#a774d8", "V": "#7349a5", "u": "#dcbcf5",
    "m": "#b3a69a", "n": "#85766b", "N": "#5c4e47",
    # 원소의 색. `forms.rs`의 `color`와 같은 계열이다.
    "t": "#7ff0c8", "T": "#2fa88c", "f": "#ff6a2a", "F": "#c4361c", "a": "#3fa9ff", "A": "#2468c8",
}

# 네 귀퉁이에 박는 금 징.
STUD = """
.kkk...
kylyk..
klwyk..
kyyYk..
.kkk...
"""

HEART = """
..rrr...rrr..
.rpprr.rrrrr.
rppwrrrrrrrrR
rpprrrrrrrrrR
rprrrrrrrrrrR
rrrrrrrrrrrRR
.rrrrrrrrrRR.
..rrrrrrrRR..
...rrrrrRR...
....rrrRR....
.....rRR.....
......R......
"""

# 테두리는 `icon`이 두른다.
ICONS = {
    "Heart": HEART,
    "Coin": """
...yyyyyy...
..yllllllY..
.yllyyyyyyY.
yllyyYYyyyyY
ylyyYllyyyyY
ylyyYllyyyyY
ylyyYllyyyyY
ylyyYllyyyyY
ylyyyllyyyyY
.ylyyyyyyyY.
..yyyyyyYY..
...YYYYYY...
""",
    "Key": """
..yyy.........
.yllyy........
yll.yyy.......
yl...yyyyyyyyy
yy...yllllllly
yyy.yyYYYYYYYY
.yyyyY..yY.yY.
..YYY...yY.yY.
""",
    "Star": """
......y......
.....yly.....
.....yly.....
....yllyY....
yyyyyllyyyyyY
.yllllyyyyyY.
..yllyyyyyY..
...yyyyyyY...
...yyyyyyY...
..yyyyYyyyY..
..yyYY.YYyY..
.yYY.....YYY.
""",
    "Clock": """
....ooooo....
..oowwwwwoo..
.owwwwkwwwwo.
.owwwwkwwwwO.
owwwwwkwwwwwO
owwwwwkwwwwwO
owwwwwkkkkwwO
owwwwwwwwwwwO
owwwwwwwwwwsO
.owwwwwwwwsO.
.owwwwwwwssO.
..OOwwsssOO..
....OOOOO....
""",
    "Flag": """
oo..........
oorrrr......
oorrrrrrrr..
oorpprrrrrrr
oorprrrrrrrR
oorrrrrrrRR.
oorrrrrRR...
oorRRRR.....
oO..........
oO..........
oO..........
oO..........
oO..........
""",
    "Foe": """
v...........v
vv.........vV
.vvvvvvvvvvV.
.vuuvvvvvvvV.
vuuvvvvvvvvvV
vukkvvvvvkkvV
vvwkkvvvkkwvV
vvwwkvvvkwwvV
vvvvvvvvvvvvV
vvkkwkwkwkkvV
.vvkkkkkkkvV.
..vvvvvvvVV..
""",
    "Berry": """
....g.G.g....
..gghGGhgg...
.gGghggghgGg.
..rrgGgGrrr..
.rrrrgGrrrrR.
.rprrrrrrrrR.
.rpprlrrlrrR.
.rprrrrrrrrR.
..rrlrrlrrR..
..rrrrrrrrR..
...rrlrrrR...
....rrrRR....
.....RRR.....
""",
    "Power": """
...........ccc
..........cwwc
.........cwwcB
........cwwcB.
.......cwwcB..
......cwwcB...
.y...cwwcB....
.yy.cwwcB.....
..yycwcB......
...yycB.......
..oOyyy.......
.oOO.yyy......
yyO...........
yY............
""",
    # 하트에 십자를 그어 최대 체력을 뜻한다.
    "Vigor": """
..ggg...ggg..
.ghhgg.ggggg.
ghhgggwwggggG
ghggggwwggggG
ghggwwwwwwggG
ggggwwwwwwgGG
.gggggwwggGG.
..ggggwwgGG..
...gggggGG...
....gggGG....
.....gGG.....
......G......
""",
    "Breath": """
.......cccc...
......cc..cc..
..........cb..
ccccccccccbb..
bbbbbbbbbbb...
..............
cccccccccccc..
bbbbbbbbbbbcc.
...........cb.
.......cc.ccb.
.......bcccb..
""",
    "Arrow": """
.....yy.....
.....yyy....
.....ylyy...
yyyyyyllyy..
yllllllllyy.
yyyyyyyyyyyY
yyyyyyyyyyY.
YYYYYyyyyY..
.....yyyY...
.....yyY....
.....YY.....
""",
    "Home": """
......rr......
.....rrrR.....
....rrrrrR....
...rrprrrrR...
..rrprrrrrrR..
.rrprrrrrrrrR.
rrrrrrrrrrrrRR
.wwwwwwwwwwws.
.wwbbwwwooows.
.wwbbwwwoOows.
.wwwwwwwoOows.
.wwwwwwwoOows.
.sssssssoOoss.
""",
    "Door": """
...wwwwww...
..woooooos..
.wooOooOoos.
.wooOooOoos.
.wooOooOoos.
.wooOooOoos.
.wooOoolyos.
.wooOooyYos.
.wooOooOoos.
.wooOooOoos.
.wooOooOoos.
.wooOooOoos.
ssssssssssss
""",
    "WandPlain": """
.......oooo...
......obbbbo..
.....obwcbbbo.
.....obcbbbbo.
.....obbbbbbo.
.....obbbbcbo.
......obbbbo..
.....oOoooo...
....oOO.......
...oOO........
..oOO.........
.oOO..........
oOO...........
OO............
""",
    "WandFan": """
.....gggg.....
....gwcbbg....
....gcbbbg....
gggggbbbbggggg
gwcbg.gg.gwcbg
gcbbg.oO.gcbbg
gbbbg.oO.gbbbg
.ggg..oO..ggg.
..oO..oO..oO..
...oO.oO.oO...
....oOoOoO....
.....ooOO.....
......oO......
......oO......
""",
    "WandEarth": """
.hhh....hhh...
.hhGh..hGhh...
..hGGGGGGh....
.....GG.......
...mmmGmmmm...
..mmmmmmnnnn..
.mmmnyynnnnNN.
.mmnylyYnnnNN.
mmnnylyYnnNnNN
mnnnylyYnNnnNN
nnnnyyyYnnnNNN
nnNnnyYnnnnNNN
.NNnnnnnnNNNN.
..NNNNNNNNNN..
""",
    "WandHopper": """
...rr....rr...
..rppr..rppr..
..rppr..rppr..
..rppr..rppr..
...rprrrrpr...
...rbbbbbbr...
..rbwcbbbbbr..
..rbcbbbbbbr..
..rbbbbbbbbr..
...rbbbbbbr...
....rrrrrr....
......rR......
......rR......
......rR......
""",
    "WandStar": """
......yy......
.....ybby.....
.....ybby.....
yyyyybbbbyyyyy
ybbbbbbbbbbbby
.ybbwcbbbbbby.
..ybcbbbbbby..
..ybbbbbbbby..
..ybbbyybbby..
.ybbyy..yybby.
.yyy..yY..yyy.
......yY......
......yY......
......yY......
""",
    "WandWind": """
....tttttt....
..ttwwwttttT..
.ttw......ttT.
.tw..tttt..tT.
tt..ttwwtt..tT
tt.tt....tT.tT
tt.tt.tt.tT.tT
tt.tT.ttttT.tT
.tt.tTTTTT.tT.
.ttT......tT..
..ttTTTTTTT...
.oO.TTTT......
oOO...........
OO............
""",
    "WandFire": """
......f.......
......ff......
...f..fff.....
...ff.ffff..f.
...ffffyff.ff.
..fffffyyffff.
..fffyyyyyffF.
.fffyylllyffF.
.ffyylwwlyyfF.
.ffyylwwlyyfF.
..ffyylllyfF..
...FFfyyfFF...
......oO......
......oO......
""",
    "WandWater": """
......aa......
......aa......
.....acaa.....
....accaaa....
....acaaaa....
...accaaaaA...
..awwcaaaaaA..
..awwaaaaaaA..
..awaaaaaaaA..
..aaaaaaaccA..
...aaaaaccA...
....AAAAAA....
......oO......
......oO......
""",
    "Gear": """
.....ccc.....
.cc..cbc..cc.
.cbccbbbccbB.
..cbbbbbbbB..
..cbbBBBbbB..
ccbbB...cbbBB
cbbbB...cbbbB
cBbbB...cbbBB
..cbbcccbbB..
..cbbbbbbbB..
.cbBBbbbBBbB.
.BB..cbB..BB.
.....BBB.....
""",
    "Sound": """
......oo......
.....owo...cc.
....owwo....cc
oooowwwo.cc..c
owwwwwwo..cc.c
owwwwwso...c.c
owwwwwso...c.c
osssswso..cc.c
oooosswo.cc..c
....osso....cc
.....oso...cc.
......oo......
""",
    "Screen": """
oooooooooooooo
oBBBBBBBBBBBBO
oBbbbbbbbbbbBO
oBbwcbbbbbbbBO
oBbcbbbbbybbBO
oBbbbbbbbbbbBO
oBbbbbgbbbbbBO
oBbbgggggbbgBO
oBgggggggggggO
OOOOOOOOOOOOOO
.....ooOO.....
....ooooOO....
""",
    "Exit": """
ooooooooo.....
okkkkkkko.....
okkkkkkko.....
okkkkkkko.y...
okkkkkkko.yy..
okkkyyyyyyyly.
okkkylllllllly
okkkyyyyyyyyY.
okkkkkkko.yY..
okkkkkkko.Y...
okkkkkkko.....
okkkkkkko.....
OOOOOOOOO.....
""",
}


def rgba(code):
    return (*bytes.fromhex(code[1:]), 255)


def drawing(art):
    rows = art.split()
    picture = Image.new("RGBA", (len(rows[0]), len(rows)))
    # 줄 길이가 다르면 여기서 멈춘다.
    picture.putdata([(0, 0, 0, 0) if c == "." else rgba(INKS[c]) for row in rows for c in row.ljust(len(rows[0]), "?")])
    return picture


def icon(art):
    fill = drawing(art)
    assert max(fill.size) <= 14, "테두리를 두를 자리가 없습니다"
    outline = Image.new("RGBA", fill.size, rgba(INKS["k"]))
    out = Image.new("RGBA", (16, 16))
    x, y = (16 - fill.width) // 2, (16 - fill.height) // 2
    for dx, dy in [(-1, 0), (1, 0), (0, -1), (0, 1)]:
        out.paste(outline, (x + dx, y + dy), fill)
    out.paste(fill, (x, y), fill)
    return out


def recolor(tile, colors):
    colors = {rgba(a): rgba(b) for a, b in colors.items()}
    out = tile.copy()
    out.putdata([colors.get(p, p) for p in tile.getdata()])
    return out


def stretch(tile, corner=CORNER):
    """귀퉁이만 남기고 가운데 한 줄로 채워 한 칸 크기로 만든다. 흠집이 늘어나 줄무늬가 되지 않는다."""
    def source(i, side):
        return i if i < corner else side - (CELL - i) if i >= CELL - corner else side // 2 - 1

    out = Image.new("RGBA", (CELL, CELL))
    for y in range(CELL):
        for x in range(CELL):
            out.putpixel((x, y), tile.getpixel((source(x, tile.width), source(y, tile.height))))
    return out


def decorate(tile):
    stud = drawing(STUD)
    far = CELL - stud.width
    for x in (0, far):
        for y in (0, far):
            tile.paste(stud, (x, y), stud)


def shaded(light):
    """왼쪽 위에서 빛을 받는 금. `light`는 -1~1."""
    return rgba("#fff0a0" if light > 0.75 else "#ffd257" if light > 0.2 else "#d1922a" if light > -0.45 else "#8a5a1c")


def medal():
    """무기 고리의 둥근 받침. 어두운 쇠에 금테를 두르고 네 곳에 징을 박는다."""
    out = Image.new("RGBA", (CELL, CELL))
    for y in range(CELL):
        for x in range(CELL):
            dx, dy = x - 15.5, y - 15.5
            far = hypot(dx, dy)
            light = -(dx + dy) / max(far, 1) / 2 ** 0.5
            stud = min(hypot(abs(dx) - 13.5, dy), hypot(dx, abs(dy) - 13.5))
            if stud < 1.6:
                color = rgba("#fff0a0" if light > 0 else "#e0a63c")
            elif stud < 2.6 or 14 < far <= 15:
                color = rgba("#2a1a14")
            elif far > 15:
                continue
            elif far > 11.6:
                color = shaded(light)
            elif far > 10.4:
                color = rgba("#2a1a14")
            elif far > 9.2:
                # 파인 자리라 빛이 반대로 든다.
                color = rgba("#23212e" if light > 0 else "#5d5a70")
            else:
                color = rgba("#3a3748" if hypot(dx + 3, dy + 3) < 6 else "#2f2c3b")
            out.putpixel((x, y), color)
    return out


# 고른 것을 감싸는 커서의 왼쪽 위. 나머지는 뒤집어 쓴다.
CURSOR = """
kkkkkkkkkkk...
kllllllllyYk..
klwlyyyyyYYYk.
klyrrkkkkkkkk.
klyrpk........
klykkk........
klyk..........
klyk..........
klyk..........
kyYk..........
kYYk..........
.kYk..........
..kk..........
"""


def cursor():
    out = Image.new("RGBA", (48, 48))
    corner = drawing(CURSOR)
    for right in (0, 1):
        for bottom in (0, 1):
            picture = corner.transpose(Image.Transpose.FLIP_LEFT_RIGHT) if right else corner
            picture = picture.transpose(Image.Transpose.FLIP_TOP_BOTTOM) if bottom else picture
            out.paste(picture, (right * (48 - picture.width), bottom * (48 - picture.height)), picture)
    return out


def double(art):
    """Scale2x. 계단진 테두리를 빗금으로 이으며 두 배로 키운다."""
    w, h = art.size
    src, out = art.load(), Image.new("RGBA", (w * 2, h * 2))
    dst = out.load()
    at = lambda x, y: src[min(max(x, 0), w - 1), min(max(y, 0), h - 1)]
    for y in range(h):
        for x in range(w):
            c, up, down, left, right = at(x, y), at(x, y - 1), at(x, y + 1), at(x - 1, y), at(x + 1, y)
            quad = [c] * 4
            if up != down and left != right:
                quad = [left if left == up else c, right if right == up else c, left if left == down else c, right if right == down else c]
            for n, color in enumerate(quad):
                dst[x * 2 + n % 2, y * 2 + n // 2] = color
    return out


def smooth(art):
    """도트를 네 배로 키우며 매끈하게 다듬는다. 칸마다 따로 해야 옆 칸이 번지지 않는다."""
    out = Image.new("RGBA", (art.width * 4, art.height * 4))
    for y in range(0, art.height, CELL):
        for x in range(0, art.width, CELL):
            big = double(double(art.crop((x, y, x + CELL, y + CELL)).convert("RGBA")))
            # 투명한 곳의 색이 테두리에 번지지 않게 알파를 곱해 흐린다.
            soft = big.convert("RGBa").filter(ImageFilter.GaussianBlur(1.3)).convert("RGBA")
            # 투명한 자리에도 곁의 색을 채워야 줄여 그릴 때 테두리가 검게 물들지 않는다.
            wide = big.convert("RGBa").filter(ImageFilter.GaussianBlur(5)).convert("RGBA")
            rgb = Image.composite(soft.convert("RGB"), wide.convert("RGB"), soft.getchannel("A").point(lambda a: 255 * (a > 24)))
            rgb.putalpha(soft.getchannel("A"))
            out.paste(rgb, (x * 4, y * 4))
    return out


def main(folder, out):
    def sheet(size):
        picture = Image.open(Path(folder, "Tilesheets", f"{size} tiles", "Thick outline", "tilemap_packed.png"))
        return picture.convert("RGBA")

    def cut(picture, side, number):
        x, y = number % (picture.width // side) * side, number // (picture.width // side) * side
        return picture.crop((x, y, x + side, y + side))

    large, small = sheet("Large"), sheet("Small")

    slot = stretch(recolor(cut(large, 32, 19), GOLD))
    # 안쪽 테두리를 한 겹 깎아 다른 틀과 두께를 맞추고, 흠집도 함께 지운다.
    slot.paste((0, 0, 0, 0), (6, 6, 26, 26))
    decorate(slot)

    # 작은 판의 위아래 빈 줄을 뺀다.
    button = cut(small, 16, 49).crop((0, 2, 16, 14))
    plate = stretch(recolor(button, dict(zip(WOOD, ["#9a6b3a", "#d9b377", "#f3dcaa"])) | {PAPER: "#ecd19a"}), 6)
    chosen = stretch(recolor(button, dict(zip(WOOD, ["#7a2418", "#e0a63c", "#fff0a0"])) | {PAPER: "#ffe59a"}), 6)
    # 막대는 낮아서 테두리를 한 겹 벗긴다.
    gauge = button.crop((1, 1, 15, 11))
    for x in (0, 13):
        for y in (0, 9):
            gauge.putpixel((x, y), (0, 0, 0, 0))
    gauge = stretch(recolor(gauge, {WOOD[0]: "#4a2f1d", WOOD[1]: "#e0a63c", WOOD[2]: "#c58747", PAPER: "#38231a"}), 5)

    skin = Image.new("RGBA", (CELL * 8, CELL * 8))
    for i, tile in enumerate([slot, plate, chosen, gauge], 2):
        skin.paste(tile, (i * CELL, 0))
    ribbon = {PAPER: "#ffe08a", "#8e3f38": "#5e1a1c", "#e2665b": "#a83232", "#c6594f": "#8c2628"}
    for i in range(3):
        skin.paste(recolor(cut(large, 32, 56 + i), ribbon), (i * CELL, CELL))
    for i, art in enumerate(ICONS.values()):
        skin.paste(icon(art), (i % 8 * CELL, (2 + i // 8) * CELL))
    skin.paste(medal(), (0, CELL * 6))
    skin.paste(cursor(), (CELL, CELL * 6))
    smooth(skin).save(out)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
