"""Drawing helpers of `draw_icons.py`: strokes, isometric solids, cross-sections, sheets and badges.

Every helper returns SVG text. Coordinates are those of the 64 x 64 canvas; the isometric ones are
the physical coordinates of the cube x, y = -12..12, z = 0..24 of STYLE_GUIDE.md.
"""

from math import cos, radians, sin, sqrt

LINE = "currentColor"
INK = "#34465b"
P1, P2, P3 = "#e2e8ef", "#b8c3cf", "#8e9faf"
A1, A2, A3 = "#b9ddf8", "#328bd3", "#236ead"
GUIDE = "#6f879c"
GAP = "#ffffff"
GREY, BLUE = (P1, P2, P3), (A1, A2, A3)
THIN, BOLD = 2.55, 4.25


def num(v):
    s = f"{v:.2f}".rstrip("0").rstrip(".")
    return "0" if s in ("-0", "") else s


def _paint(fill, stroke, w, dash):
    out = f' fill="{fill or "none"}"'
    if stroke:
        out += f' stroke="{stroke}" stroke-width="{num(w)}" stroke-linecap="round" stroke-linejoin="round"'
        if dash:
            out += f' stroke-dasharray="{dash}"'
    return out


def p(d, fill=None, stroke=INK, w=THIN, dash=None):
    return f'  <path d="{d}"{_paint(fill, stroke, w, dash)}/>\n'


def c(x, y, r, fill=None, stroke=INK, w=THIN, dash=None):
    return f'  <circle cx="{num(x)}" cy="{num(y)}" r="{num(r)}"{_paint(fill, stroke, w, dash)}/>\n'


def pts(points, close=False):
    d = "M " + " L ".join(f"{num(x)} {num(y)}" for x, y in points)
    return d + (" Z" if close else "")


def poly(*points, fill=P1, stroke=INK, w=THIN, dash=None):
    return p(pts(points, True), fill, stroke, w, dash)


def line(*points, stroke=A3, w=BOLD, dash=None):
    return p(pts(points), None, stroke, w, dash)


def thin(*points, stroke=INK, w=THIN):
    return line(*points, stroke=stroke, w=w)


def guide(*points, w=2.4, dash="4 5"):
    return line(*points, stroke=GUIDE, w=w, dash=dash)


def rect(x, y, w, h, fill=P1, stroke=INK, sw=THIN, dash=None):
    return poly((x, y), (x + w, y), (x + w, y + h), (x, y + h), fill=fill, stroke=stroke, w=sw, dash=dash)


def rrect(x, y, w, h, r, fill=P1, stroke=INK, sw=THIN, dash=None):
    n = num
    d = (f"M {n(x + r)} {n(y)} L {n(x + w - r)} {n(y)} A {n(r)} {n(r)} 0 0 1 {n(x + w)} {n(y + r)} "
         f"L {n(x + w)} {n(y + h - r)} A {n(r)} {n(r)} 0 0 1 {n(x + w - r)} {n(y + h)} "
         f"L {n(x + r)} {n(y + h)} A {n(r)} {n(r)} 0 0 1 {n(x)} {n(y + h - r)} "
         f"L {n(x)} {n(y + r)} A {n(r)} {n(r)} 0 0 1 {n(x + r)} {n(y)} Z")
    return p(d, fill, stroke, sw, dash)


def dot(x, y, r=4.2, fill=A3):
    """A point of the sketch, with a gap around it so that it stands clear of the lines."""
    return c(x, y, r + 2, GAP, None) + c(x, y, r, fill, None)


def polar(cx, cy, r, deg, ry=None):
    a = radians(deg)
    return cx + r * cos(a), cy - (ry or r) * sin(a)


def arc(cx, cy, r, a0, a1, stroke=A3, w=BOLD, ry=None, dash=None, fill=None):
    """Arc from angle `a0` to `a1` in degrees, counterclockwise when `a1 > a0`."""
    (x0, y0), (x1, y1) = polar(cx, cy, r, a0, ry), polar(cx, cy, r, a1, ry)
    large, sweep = int(abs(a1 - a0) > 180), int(a1 < a0)
    d = f"M {num(x0)} {num(y0)} A {num(r)} {num(ry or r)} 0 {large} {sweep} {num(x1)} {num(y1)}"
    return p(d, fill, stroke, w, dash)


def head(x, y, deg, size=8, stroke=A3, w=BOLD):
    """Arrowhead with its tip at `x, y` that points in direction `deg`."""
    a, b = polar(x, y, size, deg + 142), polar(x, y, size, deg - 142)
    return line(a, (x, y), b, stroke=stroke, w=w)


def arrow(x0, y0, x1, y1, size=8, stroke=A3, w=BOLD, both=False):
    from math import atan2, degrees
    deg = degrees(atan2(y0 - y1, x1 - x0))
    out = line((x0, y0), (x1, y1), stroke=stroke, w=w) + head(x1, y1, deg, size, stroke, w)
    return out + (head(x0, y0, deg + 180, size, stroke, w) if both else "")


def ellipse(cx, cy, rx, ry, fill=P1, stroke=INK, w=THIN, dash=None):
    n = num
    d = (f"M {n(cx - rx)} {n(cy)} A {n(rx)} {n(ry)} 0 1 1 {n(cx + rx)} {n(cy)} "
         f"A {n(rx)} {n(ry)} 0 1 1 {n(cx - rx)} {n(cy)} Z")
    return p(d, fill, stroke, w, dash)


# ---- isometric solids ----

S = 1.125


def iso(x, y, z, o=(0, 0)):
    return 32 + (x - y) * sqrt(3) / 2 * S + o[0], 32 + (x + y) / 2 * S - (z - 12) * S + o[1]


def face(*corners, fill=P1, stroke=INK, w=THIN, o=(0, 0), dash=None):
    return poly(*(iso(*q, o=o) for q in corners), fill=fill, stroke=stroke, w=w, dash=dash)


def seg(*corners, stroke=A3, w=BOLD, o=(0, 0), dash=None):
    return line(*(iso(*q, o=o) for q in corners), stroke=stroke, w=w, dash=dash)


def box(x0=-12, x1=12, y0=-12, y1=12, z0=0, z1=24, cols=GREY, o=(0, 0), stroke=INK):
    top, left, right = cols
    return (face((x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1), fill=top, o=o, stroke=stroke)
            + face((x0, y1, z1), (x1, y1, z1), (x1, y1, z0), (x0, y1, z0), fill=left, o=o, stroke=stroke)
            + face((x1, y1, z1), (x1, y0, z1), (x1, y0, z0), (x1, y1, z0), fill=right, o=o, stroke=stroke))


def slab(z0=0, z1=6, cols=GREY, o=(0, 0), r=12):
    return box(-r, r, -r, r, z0, z1, cols, o)


def disc(r, z, x=0, y=0, fill=P1, stroke=INK, w=THIN, o=(0, 0), dash=None):
    """Circle in a plane parallel to the ground."""
    cx, cy = iso(x, y, z, o)
    return ellipse(cx, cy, r * sqrt(1.5) * S, r * sqrt(0.5) * S, fill, stroke, w, dash)


def cyl(r, z0, z1, x=0, y=0, cols=GREY, o=(0, 0)):
    (cx, b), (_, t) = iso(x, y, z0, o), iso(x, y, z1, o)
    rx, ry, n = r * sqrt(1.5) * S, r * sqrt(0.5) * S, num
    side = (f"M {n(cx - rx)} {n(t)} L {n(cx - rx)} {n(b)} A {n(rx)} {n(ry)} 0 0 0 {n(cx + rx)} {n(b)} "
            f"L {n(cx + rx)} {n(t)} Z")
    return p(side, cols[1]) + disc(r, z1, x, y, cols[0], o=o)


def up(z0, z1, x=0, y=0, o=(0, 0), both=False):
    a, b = iso(x, y, z0, o), iso(x, y, z1, o)
    return arrow(*a, *b, both=both)


# ---- badges, in the lower right corner ----


def badge(kind, x=48, y=48, col=A3):
    clear = c(x, y, 14, GAP, None)
    marks = {
        "plus": line((x - 8, y), (x + 8, y), stroke=col, w=5) + line((x, y - 8), (x, y + 8), stroke=col, w=5),
        "minus": line((x - 8, y), (x + 8, y), stroke=col, w=5),
        "x": line((x - 7, y - 7), (x + 7, y + 7), stroke=col, w=5) + line((x + 7, y - 7), (x - 7, y + 7), stroke=col, w=5),
        "check": line((x - 9, y), (x - 2, y + 7), (x + 9, y - 7), stroke=col, w=5),
        "right": arrow(x - 9, y, x + 9, y, 9, col, 4.6),
        "left": arrow(x + 9, y, x - 9, y, 9, col, 4.6),
        "down": arrow(x, y - 9, x, y + 9, 9, col, 4.6),
        "up": arrow(x, y + 9, x, y - 9, 9, col, 4.6),
        "swap": arrow(x - 9, y - 5, x + 9, y - 5, 6, col, 3.4) + arrow(x + 9, y + 5, x - 9, y + 5, 6, col, 3.4),
        "turn": arc(x, y, 8.5, 60, 330, col, 4.2) + head(*polar(x, y, 8.5, 60), 330, 7, col, 4.2),
        "search": c(x - 2, y - 2, 7, GAP, col, 4) + line((x + 3.5, y + 3.5), (x + 10, y + 10), stroke=col, w=4.6),
        "warn": poly((x, y - 10), (x + 11, y + 9), (x - 11, y + 9), fill=A1, stroke=col, w=3) + line((x, y - 3), (x, y + 2), stroke=INK, w=3) + c(x, y + 6, 1.6, INK, None),
        "gear": gear(x, y, 12, 8.4, 3.4, 8, A2, INK, 2),
        "pen": pencil(x + 10, y - 10, 24),
        "star": star(x, y, 11, A2),
        "link": rrect(x - 11, y - 4, 13, 8, 4, None, col, 3.4) + rrect(x - 2, y - 4, 13, 8, 4, None, col, 3.4),
        "dot": c(x, y, 7, A2, INK),
    }
    return clear + marks[kind]


def pencil(x, y, length, fill=A2):
    """Pencil that points down left, with the middle of its top end at `x, y`."""
    a, tip = 4.6, length * 0.28
    u = lambda along, across: (x - (along - across) / sqrt(2), y + (along + across) / sqrt(2))
    body = length - tip
    return (poly(u(body, -a), u(length, 0), u(body, a), fill=P1)
            + poly(u(0, -a), u(0, a), u(body, a), u(body, -a), fill=fill)
            + thin(u(length * 0.14, -a), u(length * 0.14, a)))


def star(x, y, r, fill=A1, stroke=INK, w=THIN):
    q = [polar(x, y, r if i % 2 == 0 else r * 0.45, 90 + 36 * i) for i in range(10)]
    return poly(*q, fill=fill, stroke=stroke, w=w)


def gear(x, y, r, ri, hole, teeth=8, fill=A1, stroke=INK, w=THIN):
    q, step = [], 360 / teeth
    for i in range(teeth):
        a = 90 + i * step
        q += [polar(x, y, ri, a - step * 0.34), polar(x, y, r, a - step * 0.2),
              polar(x, y, r, a + step * 0.2), polar(x, y, ri, a + step * 0.34)]
    return poly(*q, fill=fill, stroke=stroke, w=w) + c(x, y, hole, GAP if fill else None, stroke, w)


def sheet(x=9, y=10, w=46, h=44, fill=P1):
    return rrect(x, y, w, h, 3, fill)


def plane(fill=A1, stroke=A3, w=3, z=12, r=12, o=(0, 0), dash=None):
    return face((-r, -r, z), (r, -r, z), (r, r, z), (-r, r, z), fill=fill, stroke=stroke, w=w, o=o, dash=dash)


def _arc_points(x0, y0, rx, ry, large, sweep, x1, y1):
    """Points on an SVG arc without rotation."""
    from math import atan2, pi
    ux, uy = (x0 - x1) / 2 / rx, (y0 - y1) / 2 / ry
    d = ux * ux + uy * uy
    if d == 0:
        return []
    k = sqrt(max(0, 1 / d - 1)) * (-1 if large == sweep else 1)
    cx, cy = k * uy, -k * ux
    a0, a1 = atan2(uy - cy, ux - cx), atan2(-uy - cy, -ux - cx)
    if sweep and a1 < a0:
        a1 += 2 * pi
    if not sweep and a1 > a0:
        a1 -= 2 * pi
    mx, my = (x0 + x1) / 2 + cx * rx, (y0 + y1) / 2 + cy * ry
    scale = max(1, sqrt(d))
    return [(mx + rx * scale * cos(a0 + (a1 - a0) * i / 24), my + ry * scale * sin(a0 + (a1 - a0) * i / 24)) for i in range(1, 25)]


def _outlines(d):
    """The subpaths of path data as polylines."""
    tokens, out, i, n = d.split(), [], 0, {"M": 2, "L": 2, "Q": 4, "C": 6, "A": 7, "Z": 0}
    while i < len(tokens):
        op = tokens[i]
        v = [float(t) for t in tokens[i + 1:i + 1 + n[op]]]
        i += 1 + n[op]
        if op == "M":
            out.append([tuple(v)])
        elif op == "Z":
            out[-1].append(out[-1][0])
        elif op == "A":
            out[-1] += _arc_points(*out[-1][-1], v[0], v[1], v[3], v[4], v[5], v[6])
        else:
            q = [out[-1][-1]] + list(zip(v[::2], v[1::2]))
            for k in range(1, 17):
                t, r = k / 16, q
                while len(r) > 1:
                    r = [(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t) for a, b in zip(r, r[1:])]
                out[-1].append(r[0])
    return out


def _inside(x, y, outline):
    hit = False
    for (xa, ya), (xb, yb) in zip(outline, outline[1:] + outline[:1]):
        if (ya > y) != (yb > y) and x < (xb - xa) * (y - ya) / (yb - ya) + xa:
            hit = not hit
    return hit


def settle_ink(body):
    """Ink is for lines over a face. Lines that lie mostly on the background take the colour of the text instead,
    or they would not show on a dark background."""
    import re
    faces, out = [], []
    for element in body.splitlines(True):
        a = dict(re.findall(r'([\w-]+)="([^"]*)"', element))
        if "d" in a:
            outlines = _outlines(a["d"])
        else:
            x, y, r = (float(a[k]) for k in ("cx", "cy", "r"))
            outlines = [[polar(x, y, r, 10 * i) for i in range(37)]]
        # A wide ink stroke is the outline of the narrower one drawn over it.
        if a["fill"] in ("none", GAP) and a.get("stroke") == INK and float(a["stroke-width"]) < 10:
            q = [(p0[0] + (p1[0] - p0[0]) * t / 8, p0[1] + (p1[1] - p0[1]) * t / 8)
                 for o in outlines for p0, p1 in zip(o, o[1:]) for t in range(9)]
            over = 0
            for x, y in q:
                over += any(next((f != GAP for f, o in reversed(faces) if _inside(x + dx, y + dy, o)), False)
                            for dx, dy in ((-.7, -.7), (.7, -.7), (-.7, .7), (.7, .7)))
            if over < 0.5 * len(q):
                element = element.replace(INK, LINE)
        if a["fill"] != "none":
            faces += [(a["fill"], o) for o in outlines]
        out.append(element)
    return "".join(out)


def svg(body):
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">\n{settle_ink(body)}</svg>\n'
