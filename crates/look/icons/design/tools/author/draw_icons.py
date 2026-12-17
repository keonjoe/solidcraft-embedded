#!/usr/bin/env python3
"""Draws the SVG masters of `svg/` from analytic geometry. usage: draw_icons.py [<design dir>] [name ...]

One entry per icon id. The drawings show the usual textbook picture of an operation (an arrow for a
direction, a dashed line for a reference, blue for what the operation makes), in the projection,
weights and colours of STYLE_GUIDE.md.
"""

import sys
from pathlib import Path

from glyph_kit import *  # noqa: F403
from glyph_kit import A1, A2, A3, BLUE, BOLD, GAP, GREY, GUIDE, INK, LINE, P1, P2, P3, THIN

M = {}  # model
F = {}  # flat


# ==== sketch ====================================================================================

def corner_dots(*q):
    return "".join(dot(*a) for a in q)


R = ((10, 16), (54, 16), (54, 48), (10, 48))
M["rect"] = poly(*R, fill=A1, stroke=A3, w=BOLD) + corner_dots(R[3], R[1])
M["rect3"] = poly((8, 40), (40, 10), (56, 27), (24, 57), fill=A1, stroke=A3, w=BOLD) + corner_dots((8, 40), (40, 10), (56, 27))
M["rect_center"] = poly(*R, fill=A1, stroke=A3, w=BOLD) + guide((14, 45), (50, 19)) + guide((14, 19), (50, 45)) + corner_dots((32, 32), R[1])
M["rect_edge_center"] = poly(*R, fill=A1, stroke=A3, w=BOLD) + guide((16, 32), (50, 32)) + corner_dots((10, 32), R[1])
M["rect_rounded"] = rrect(9, 15, 46, 34, 12, A1, A3, BOLD)

RING = c(32, 32, 24, A1, A3, BOLD)
M["circle"] = RING + guide((32, 32), (54, 32)) + corner_dots((32, 32), (56, 32))
M["circle2"] = RING + guide((10, 32), (54, 32)) + corner_dots((8, 32), (56, 32))
M["circle3"] = RING + corner_dots(*(polar(32, 32, 24, a) for a in (90, 210, 330)))
M["circle_tt"] = thin((6, 56), (58, 56)) + thin((6, 56), (36, 4)) + c(31.5, 38, 17, A1, A3, BOLD) + corner_dots((31.5, 55), (16.8, 29.5))
M["circle_ttt"] = poly((32, 5), (60, 54), (4, 54), fill=None) + c(32, 37.5, 15.2, A1, A3, BOLD)

M["arc3"] = arc(32, 44, 24, 0, 180) + corner_dots((8, 44), (32, 20), (56, 44))
M["arc_center"] = guide((14, 50), (14, 14)) + guide((14, 50), (50, 50)) + arc(14, 50, 36, 0, 90) + corner_dots((14, 50), (14, 14), (50, 50))
M["arc_tangent"] = thin((6, 50), (30, 50), w=BOLD) + arc(30, 30, 20, -90, 90) + corner_dots((30, 50), (30, 10))


def band(cx, cy, ro, ri, a0, a1, fill=A1, stroke=A3, w=BOLD):
    e = (ro - ri) / 2
    o0, o1, i1, i0 = polar(cx, cy, ro, a0), polar(cx, cy, ro, a1), polar(cx, cy, ri, a1), polar(cx, cy, ri, a0)
    f = lambda q: f"{num(q[0])} {num(q[1])}"
    return p(f"M {f(o0)} A {num(ro)} {num(ro)} 0 0 0 {f(o1)} A {num(e)} {num(e)} 0 0 0 {f(i1)} "
             f"A {num(ri)} {num(ri)} 0 0 1 {f(i0)} A {num(e)} {num(e)} 0 0 0 {f(o0)} Z", fill, stroke, w)


M["arc_slot"] = band(32, 52, 36, 18, 25, 155) + corner_dots(polar(32, 52, 27, 25), (32, 25), polar(32, 52, 27, 155))
M["arc_slot_center"] = band(32, 50, 38, 22, 35, 145) + guide((32, 50), polar(32, 50, 30, 35)) + guide((32, 50), polar(32, 50, 30, 145)) + dot(32, 50)
SLOT = rrect(6, 19, 52, 26, 13, A1, A3, BOLD)
M["slot"] = SLOT + corner_dots((19, 32), (45, 32))
M["slot_center"] = SLOT + guide((34, 32), (46, 32)) + corner_dots((32, 32), (46, 32))
M["slot_overall"] = SLOT + guide((12, 32), (52, 32)) + corner_dots((6, 32), (58, 32))
HEX = [polar(32, 32, 24, 60 * i) for i in range(6)]
M["polygon"] = c(32, 32, 26, None, GUIDE, 2.4, "4 5") + poly(*HEX, fill=A1, stroke=A3, w=BOLD) + dot(32, 32)
M["polygon_circumscribed"] = poly(*(polar(32, 32, 27, 60 * i) for i in range(6)), fill=A1, stroke=A3, w=BOLD) + c(32, 32, 19, None, GUIDE, 2.4, "4 5") + dot(32, 32)
M["polygon_edge"] = poly(*HEX, fill=A1, stroke=A3, w=BOLD) + corner_dots(HEX[4], HEX[5])
M["ellipse"] = ellipse(32, 32, 26, 16, A1, A3, BOLD) + guide((32, 32), (32, 20)) + corner_dots((32, 32), (58, 32), (32, 16))
M["conic"] = guide((8, 52), (32, 6)) + guide((32, 6), (56, 52)) + p("M 8 52 Q 32 8 56 52", None, A3, BOLD) + corner_dots((8, 52), (32, 6), (56, 52))
CURVE = "M 7 44 C 16 10 28 14 33 32 C 38 50 48 52 57 18"
M["spline"] = p(CURVE, None, A3, BOLD) + corner_dots((7, 44), (33, 32), (57, 18))
M["spline_cv"] = guide((7, 48), (20, 10)) + guide((20, 10), (44, 54)) + guide((44, 54), (57, 16)) + p("M 7 48 C 20 10 44 54 57 16", None, A3, BOLD) + corner_dots((7, 48), (20, 10), (44, 54), (57, 16))
M["airfoil"] = p("M 58 40 C 40 18 12 14 6 30 C 4 42 34 40 58 40 Z", A1, A3, BOLD) + guide((10, 32), (50, 37))
M["equation_curve"] = thin((10, 6), (10, 56), (58, 56)) + p("M 10 34 C 18 6 26 6 33 32 C 40 58 48 50 56 22", None, A3, BOLD)
M["text"] = line((14, 12), (50, 12)) + line((32, 12), (32, 52)) + line((24, 52), (40, 52)) + line((14, 12), (14, 18)) + line((50, 12), (50, 18))
M["point"] = line((32, 8), (32, 56), stroke=A3) + line((8, 32), (56, 32), stroke=A3) + dot(32, 32, 7)
M["line"] = line((12, 52), (52, 12)) + corner_dots((12, 52), (52, 12))
M["line_mid"] = line((10, 54), (54, 10)) + corner_dots((32, 32)) + guide((10, 34), (24, 34)) + dot(54, 10)


# infinite lines: they run through the canvas and end in arrows
def xline(a, b):
    return arrow(*a, *b, size=7, w=3.6, both=True)


M["construction_line"] = xline((6, 46), (58, 18)) + corner_dots((22, 37.4), (42, 26.6))
M["construction_line_horizontal"] = xline((4, 32), (60, 32)) + dot(32, 32)
M["construction_line_vertical"] = xline((32, 60), (32, 4)) + dot(32, 32)
M["construction_line_angle"] = thin((8, 52), (58, 52)) + xline((8, 52), (46, 8)) + arc(8, 52, 26, 4, 46, stroke=GUIDE, w=THIN) + dot(8, 52)
M["construction_line_bisector"] = thin((8, 54), (58, 50)) + thin((8, 54), (18, 6)) + xline((8, 54), (50, 14))
M["construction_line_parallel"] = thin((6, 56), (44, 18)) + xline((18, 58), (58, 18))
M["construction_line_perpendicular"] = thin((6, 46), (58, 46)) + xline((32, 60), (32, 4)) + thin((32, 36), (42, 36), (42, 46))
M["construction_line_tangent_at"] = c(30, 40, 18, P1) + xline((6, 22), (56, 22)) + dot(30, 22)
M["construction_line_tangent_external"] = c(36, 42, 15, P1) + xline((4, 46), (44, 4)) + dot(11, 38.6)
M["construction_line_tangent_two"] = c(18, 38, 13, P1) + c(46, 44, 10, P1) + xline((5, 22), (60, 36))
M["construction"] = line((10, 54), (54, 10), dash="7 8")
M["centerline"] = line((8, 56), (56, 8), dash="14 7 0.1 7")
M["infinite"] = arrow(14, 32, 50, 32, 9, A3, BOLD, True) + thin((6, 18), (6, 46)) + thin((58, 18), (58, 46))

M["sketch_fillet"] = thin((10, 54), (10, 34), w=BOLD) + thin((34, 10), (54, 10), w=BOLD) + guide((10, 30), (10, 10)) + guide((10, 10), (30, 10)) + arc(34, 34, 24, 90, 180)
M["sketch_chamfer"] = thin((10, 54), (10, 34), w=BOLD) + thin((34, 10), (54, 10), w=BOLD) + guide((10, 30), (10, 10)) + guide((10, 10), (30, 10)) + line((10, 34), (34, 10))
M["sketch_chamfer_angle"] = thin((10, 56), (10, 40), w=BOLD) + thin((40, 10), (56, 10), w=BOLD) + line((10, 40), (40, 10)) + arc(40, 10, 17, 180, 225, GUIDE, 3.2) + guide((14, 10), (34, 10))
M["sketch_chamfer_two_distances"] = thin((20, 58), (20, 42), w=BOLD) + thin((46, 18), (58, 18), w=BOLD) + line((20, 42), (46, 18)) + arrow(20, 7, 46, 7, 5, GUIDE, 3, True) + arrow(8, 18, 8, 42, 5, GUIDE, 3, True)
M["sketch_mirror"] = guide((32, 6), (32, 58)) + thin((24, 14), (8, 50), (24, 50), w=BOLD) + line((40, 14), (56, 50), (40, 50))
M["trim"] = thin((6, 40), (58, 40), w=BOLD) + line((32, 58), (32, 40)) + guide((32, 34), (32, 6)) + line((24, 12), (40, 26), w=3.6) + line((40, 12), (24, 26), w=3.6)
M["untrim"] = thin((6, 40), (58, 40), w=BOLD) + line((32, 58), (32, 40)) + arrow(32, 38, 32, 8, 8)
M["break"] = thin((6, 50), (25, 35), w=BOLD) + line((39, 24), (58, 9)) + corner_dots((25, 35), (39, 24))
M["extend"] = thin((54, 8), (54, 56), w=BOLD) + thin((8, 32), (24, 32), w=BOLD) + arrow(30, 32, 48, 32, 8)
M["extend_law"] = thin((8, 52), (56, 52), w=BOLD) + p("M 8 40 C 22 40 30 14 56 14", None, A3, BOLD) + guide((20, 50), (20, 40)) + guide((34, 50), (34, 30)) + guide((48, 50), (48, 18))
M["offset"] = p("M 10 54 L 10 30 A 20 20 0 0 1 30 10 L 54 10", None, INK, BOLD) + p("M 26 54 L 26 36 A 10 10 0 0 1 36 26 L 54 26", None, A3, BOLD)
M["offset_symmetric"] = thin((6, 32), (58, 32), w=BOLD) + line((6, 14), (58, 14)) + line((6, 50), (58, 50)) + arrow(32, 24, 32, 20, 0, GUIDE, 2.4) + guide((32, 18), (32, 46))
M["offset_two_sides"] = thin((6, 38), (58, 38), w=BOLD) + line((6, 10), (58, 10)) + line((6, 52), (58, 52)) + guide((32, 14), (32, 48))
M["jog"] = line((6, 46), (28, 46), (28, 18), (58, 18)) + corner_dots((28, 46), (28, 18))
M["corner_join"] = thin((10, 56), (10, 28), w=BOLD) + thin((28, 10), (56, 10), w=BOLD) + line((10, 22), (10, 10), (22, 10))
M["merge_lines"] = thin((6, 18), (26, 18), w=BOLD) + thin((38, 18), (58, 18), w=BOLD) + arrow(32, 26, 32, 40, 7, GUIDE, 3) + line((6, 50), (58, 50))
M["auto_constrain"] = thin((10, 50), (36, 12), (54, 50), w=BOLD) + line((16, 50), (48, 50)) + badge("star", 47, 17)
M["constrain"] = line((14, 50), (34, 10)) + line((30, 54), (50, 14))
M["constrainer"] = line((14, 30), (14, 12), (32, 12)) + line((32, 52), (50, 52), (50, 34)) + c(32, 32, 8, A1, INK)
M["dimension"] = thin((10, 10), (10, 54)) + thin((54, 10), (54, 54)) + arrow(14, 32, 50, 32, 8, A3, BOLD, True)
M["snap"] = p("M 14 10 L 14 34 A 18 18 0 0 0 50 34 L 50 10 L 38 10 L 38 34 A 6 6 0 0 1 26 34 L 26 10 Z", A1) + thin((14, 20), (26, 20)) + thin((38, 20), (50, 20))
# Also drawn in a single colour, for the state of a sketch: it must not depend on its fills.
M["sketch"] = rect(6, 8, 52, 48, None, A3, 3.6) + line((19, 45), (19, 19), (33, 19), w=3.6) + arc(33, 32, 13, -90, 90, w=3.6) + line((19, 45), (33, 45), w=3.6) + corner_dots((19, 45), (19, 19))
M["sketch3d"] = seg((-12, 12, 2), (-12, -12, 2), stroke=GUIDE, w=2.4) + seg((-12, -12, 2), (12, -12, 2), stroke=GUIDE, w=2.4) + seg((-12, -12, 2), (-12, -12, 26), stroke=GUIDE, w=2.4) + seg((-12, 12, 2), (12, 12, 2), (12, -2, 22), (-6, -12, 22)) + corner_dots(iso(-12, 12, 2), iso(12, -2, 22), iso(-6, -12, 22))
M["finish"] = rect(6, 10, 38, 38, P1) + line((14, 38), (24, 20), (36, 30), stroke=GUIDE, w=3) + badge("check", 46, 46)
M["finish_edit"] = line((10, 34), (25, 49), (54, 16), w=6.4)
M["project"] = plane(P1, INK, THIN, 0, 13, (0, 4)) + guide(iso(-8, 8, 21), iso(-8, 8, 2, (0, 4))) + guide(iso(8, -8, 21), iso(8, -8, 2, (0, 4))) + seg((-8, 8, 22), (8, -8, 22), stroke=INK, w=BOLD) + seg((-8, 8, 0), (8, -8, 0), o=(0, 4))
M["include"] = seg((-12, 12, 4), (12, 12, 4), (12, -12, 4), stroke=INK) + seg((-12, 12, 24), (12, 12, 24)) + guide(iso(0, 12, 6), iso(0, 12, 22)) + dot(*iso(-12, 12, 24)) + dot(*iso(12, 12, 24))
M["intersect"] = poly((8, 14), (40, 14), (40, 46), (8, 46), fill=P1) + poly((24, 22), (56, 22), (56, 54), (24, 54), fill=P2) + rect(24, 22, 16, 24, A2)


# ==== constraints ===============================================================================

def hatch(x0, x1, y, n=4, stroke=A3):
    step = (x1 - x0) / n
    return line((x0, y), (x1, y), stroke=stroke) + "".join(line((x0 + step * (i + .7), y), (x0 + step * i, y + 10), stroke=stroke, w=3.2) for i in range(n))


M["c_horizontal"] = line((8, 32), (56, 32), w=5) + line((8, 24), (8, 40), w=3.4) + line((56, 24), (56, 40), w=3.4)
M["c_vertical"] = line((32, 8), (32, 56), w=5) + line((24, 8), (40, 8), w=3.4) + line((24, 56), (40, 56), w=3.4)
M["c_hv"] = line((12, 8), (12, 52), w=5) + line((12, 52), (56, 52), w=5)
M["c_coincident"] = thin((8, 54), (28, 36), w=BOLD) + thin((36, 28), (56, 10), w=BOLD) + c(32, 32, 9, A1, A3, BOLD)
M["c_collinear"] = line((6, 54), (24, 38)) + line((40, 24), (58, 8)) + guide((28, 34.4), (36, 27.6))
M["c_concentric"] = c(32, 32, 24, None, A3, BOLD) + c(32, 32, 12, None, A3, BOLD) + c(32, 32, 3, A3, None)
M["c_equal"] = line((10, 23), (54, 23), w=6) + line((10, 41), (54, 41), w=6)
M["c_fix"] = c(32, 18, 9, A1, A3, BOLD) + line((32, 28), (32, 42)) + hatch(10, 54, 43)
M["c_group"] = line((20, 10), (10, 10), (10, 20)) + line((44, 10), (54, 10), (54, 20)) + line((20, 54), (10, 54), (10, 44)) + line((44, 54), (54, 54), (54, 44)) + c(24, 36, 6, A3, None) + c(40, 28, 6, A3, None)
M["c_midpoint"] = line((6, 46), (58, 46)) + poly((32, 12), (46, 38), (18, 38), fill=A1, stroke=A3, w=BOLD)
M["c_parallel"] = line((12, 52), (30, 12), w=5) + line((34, 52), (52, 12), w=5)
M["c_perpendicular"] = line((8, 52), (56, 52), w=5) + line((32, 10), (32, 52), w=5)
M["c_pierce"] = ellipse(32, 40, 25, 11, A1, A3, 3.4) + line((32, 6), (32, 38)) + dot(32, 40) + line((32, 54), (32, 60), w=3.4)
M["c_polygon"] = poly(*(polar(32, 33, 25, 90 + 72 * i) for i in range(5)), fill=None, stroke=A3, w=BOLD)
M["c_smooth"] = p("M 6 46 C 20 46 24 18 32 18 C 40 18 44 46 58 46", None, A3, BOLD) + c(32, 18, 5.4, A1, A3, 3.4)
M["c_symmetry"] = line((32, 6), (32, 58), dash="7 7", w=3.4) + poly((22, 18), (22, 46), (6, 32), fill=A1, stroke=A3, w=3.4) + poly((42, 18), (42, 46), (58, 32), fill=A1, stroke=A3, w=3.4)
M["c_tangent"] = c(32, 38, 18, None, A3, BOLD) + line((8, 16), (56, 16))


# ==== solid features ============================================================================

SLABG = slab(0, 5, o=(0, 2))
M["box"] = box(cols=BLUE)
M["cylinder"] = cyl(10, 1, 23, cols=BLUE)
M["sphere"] = c(32, 32, 25, A1) + arc(32, 32, 25, 180, 360, A3, THIN, ry=10) + arc(32, 32, 10, 90, -90, A3, THIN, ry=25)
M["cone"] = p(f"M 32 6 L 54 46 A 22 10 0 0 1 10 46 Z", A2) + arc(32, 46, 22, 0, 180, INK, 2.2, ry=10, dash="4 5")
M["torus"] = ellipse(32, 33, 27, 18, A1) + ellipse(32, 30, 10, 5, GAP) + arc(32, 33, 18, 200, 340, A3, THIN, ry=11)
M["coil"] = "".join(p(f"M 12 {y} C 12 {y + 11} 52 {y + 9} 52 {y - 3} C 52 {y - 9} 34 {y - 8} 24 {y - 4}", None, A3, 5) for y in (48, 34, 20))
M["pipe"] = p("M 6 44 L 26 44 A 12 12 0 0 0 38 32 L 38 10", None, INK, 19) + p("M 6 44 L 26 44 A 12 12 0 0 0 38 32 L 38 10", None, A2, 14) + ellipse(38, 11, 9.5, 5, A1) + ellipse(38, 11, 4.2, 2, GAP)
M["thread"] = p("M 20 8 L 44 8 L 44 56 L 20 56 Z", P1, None) + "".join(line((19, y + 8), (45, y), w=BOLD) for y in (12, 22, 32, 42)) + thin((20, 8), (20, 56)) + thin((44, 8), (44, 56)) + thin((20, 8), (44, 8)) + thin((20, 56), (44, 56))
M["wedge"] = face((-12, 12, 0), (12, 12, 0), (12, 12, 5), (-12, 12, 24), fill=A2) + face((-12, 12, 24), (12, 12, 5), (12, -12, 5), (-12, -12, 24), fill=A1) + face((12, 12, 0), (12, -12, 0), (12, -12, 5), (12, 12, 5), fill=A3)
M["body"] = box(cols=GREY)
M["bounding_solid"] = box(-13, 13, -13, 13, -1, 25, (None,) * 3, stroke=GUIDE).replace("stroke-width", 'stroke-dasharray="4 5" stroke-width') + cyl(7, 3, 20, cols=BLUE)
M["extrude"] = SLABG + box(-7, 7, -7, 7, 5, 14, BLUE, (0, 2)) + up(16, 30, o=(0, 2))
M["extrude_cut"] = box(z0=0, z1=13, o=(0, 4)) + face((-6, -6, 13), (6, -6, 13), (6, 6, 13), (-6, 6, 13), fill=A3, o=(0, 4)) + arrow(*iso(0, 0, 31), *iso(0, 0, 15, (0, 4)))
M["presspull"] = slab(0, 9, o=(0, 3)) + face((-12, -12, 9), (12, -12, 9), (12, 12, 9), (-12, 12, 9), fill=A2, o=(0, 3)) + arrow(*iso(0, 0, 10), *iso(0, 0, 30), both=True)
M["revolve"] = cyl(11, 0, 11, cols=BLUE, o=(0, 2)) + guide((32, 4), (32, 34)) + arc(32, 20, 19, 200, 335, A3, BOLD, ry=8) + head(*polar(32, 20, 19, 335, 8), 62, 8)
M["spun"] = ellipse(32, 32, 25, 12, P1) + p("M 32 8 L 32 32 L 57 32 A 25 12 0 0 1 32 44 Z", None, None) + arc(32, 32, 25, 180, 360, A3, BOLD, ry=12) + head(57, 32, 80, 8) + guide((32, 4), (32, 60))
M["sweep"] = p("M 12 54 C 12 24 46 40 46 12", None, INK, 17) + p("M 12 54 C 12 24 46 40 46 12", None, A2, 12) + ellipse(46, 12, 8.5, 4.6, A1) + guide((46, 12), (46, 4), dash="1 5")
M["loft"] = face((-12, -12, 0), (12, -12, 0), (12, 12, 0), (-12, 12, 0), fill=P1) + p(pts([iso(-12, 12, 0), iso(12, 12, 0), iso(12, -12, 0)]) + " L 45 12 A 13 6 0 0 1 19 12 Z", A2) + thin(iso(12, 12, 0), (32, 18)) + ellipse(32, 12, 13, 6, A1)
M["hole"] = box(z0=0, z1=15, o=(0, 4)) + disc(6, 15, fill=A3, o=(0, 4)) + arrow(*iso(0, 0, 32), *iso(0, 0, 17, (0, 4)))
M["rib"] = box(-13, 13, -13, 13, 0, 4) + box(-13, -8, -13, 13, 4, 26) + face((-8, 3, 24), (11, 3, 4), (-8, 3, 4), fill=A2) + face((-8, -3, 24), (11, -3, 4), (11, 3, 4), (-8, 3, 24), fill=A1)
M["web"] = box(z0=0, z1=10, o=(0, 5)) + face((-9, -9, 10), (9, -9, 10), (9, 9, 10), (-9, 9, 10), fill=P3, o=(0, 5)) + seg((-9, 0, 10), (9, 0, 10), o=(0, 5), w=5) + seg((0, -9, 10), (0, 9, 10), o=(0, 5), w=5) + up(12, 26)
M["emboss"] = box(z0=0, z1=13, o=(0, 5)) + box(-6, 6, -6, 6, 13, 18, BLUE, (0, 5))
M["dome"] = cyl(10, 0, 9, o=(0, 3)) + p("M 18.2 29 C 18.2 6 45.8 6 45.8 29 A 13.8 8 0 0 1 18.2 29 Z", A2)
M["boss"] = SLABG + cyl(6, 5, 22, cols=BLUE, o=(0, 2)) + disc(2.6, 22, fill=P1, o=(0, 2))
M["rest"] = box(z0=0, z1=12, o=(0, 5)) + box(-8, 8, -12, 4, 12, 15, BLUE, (0, 5))
M["fillet"] = p(f"M {pts([iso(-12, 12, 0), iso(-12, 12, 24)])[2:]} L {pts([iso(0, 12, 24)])[2:]} C {' '.join(num(v) for q in (iso(8, 12, 24), iso(12, 12, 20), iso(12, 12, 12)) for v in q)} L {pts([iso(12, 12, 0)])[2:]} Z", P2) + face((-12, -12, 24), (0, -12, 24), (0, 12, 24), (-12, 12, 24)) + p(f"M {pts([iso(0, -12, 24)])[2:]} C {' '.join(num(v) for q in (iso(8, -12, 24), iso(12, -12, 20), iso(12, -12, 12)) for v in q)} L {pts([iso(12, 12, 12)])[2:]} C {' '.join(num(v) for q in (iso(12, 12, 20), iso(8, 12, 24), iso(0, 12, 24)) for v in q)} Z", A2) + face((12, 12, 0), (12, -12, 0), (12, -12, 12), (12, 12, 12), fill=P3)
M["chamfer"] = face((-12, 12, 0), (-12, 12, 24), (1, 12, 24), (12, 12, 13), (12, 12, 0), fill=P2) + face((-12, -12, 24), (1, -12, 24), (1, 12, 24), (-12, 12, 24)) + face((1, -12, 24), (12, -12, 13), (12, 12, 13), (1, 12, 24), fill=A2) + face((12, 12, 0), (12, -12, 0), (12, -12, 13), (12, 12, 13), fill=P3)
M["shell"] = box() + face((-8.5, -8.5, 24), (8.5, -8.5, 24), (8.5, 8.5, 24), (-8.5, 8.5, 24), fill=A1) + face((-8.5, -8.5, 24), (-8.5, 8.5, 24), (-8.5, 8.5, 14), (-8.5, -8.5, 14), fill=None, stroke=None) + poly(iso(-8.5, 8.5, 24), iso(-8.5, -8.5, 24), (32, 32), fill=A2, w=2) + poly(iso(8.5, -8.5, 24), iso(-8.5, -8.5, 24), (32, 32), fill=A3, w=2)
M["thicken"] = face((-12, -12, 8), (12, -12, 8), (12, 12, 8), (-12, 12, 8), fill=P1, o=(0, 8)) + box(-12, 12, -12, 12, 13, 19, BLUE, (0, 4)) + arrow(*iso(0, 0, 18), *iso(0, 0, 30))
M["draft"] = face((-12, 12, 0), (12, 12, 0), (7, 7, 24), (-7, 7, 24), fill=A2) + face((12, 12, 0), (12, -12, 0), (7, -7, 24), (7, 7, 24), fill=A3) + face((-7, -7, 24), (7, -7, 24), (7, 7, 24), (-7, 7, 24)) + guide(iso(12, 12, 0), iso(12, 12, 24))
M["scale"] = box(-12, 2, -2, 12, 0, 14, GREY) + box(-13, 13, -13, 13, 0, 25, (None,) * 3, stroke=A3).replace("stroke-width", 'stroke-dasharray="5 6" stroke-width') + arrow(31, 34, 43, 22, 7)
M["combine"] = box(-13, 5, -5, 13, 0, 18) + box(-3, 13, -13, 3, 6, 22, BLUE)
M["intersection_curve"] = face((-13, 0, 0), (13, 0, 0), (13, 0, 24), (-13, 0, 24), fill=P1) + face((0, -13, 0), (0, 13, 0), (0, 13, 24), (0, -13, 24), fill=P2) + seg((0, 0, 0), (0, 0, 24), w=5)
M["cut"] = thin((18, 10), (40, 44), w=BOLD) + thin((46, 10), (24, 44), w=BOLD) + c(19, 50, 7, A1, A3, BOLD) + c(45, 50, 7, A1, A3, BOLD)
M["split_body"] = box(-12, -2, -12, 12, 0, 22, GREY, (-3, 0)) + box(2, 12, -12, 12, 0, 22, BLUE, (3, 1))
M["split_face"] = box() + face((0, -12, 24), (12, -12, 24), (12, 12, 24), (0, 12, 24), fill=A1) + face((0, 12, 24), (12, 12, 24), (12, 12, 0), (0, 12, 0), fill=A2) + seg((0, -12, 24), (0, 12, 24), (0, 12, 0))
M["mirror"] = poly((6, 24), (22, 14), (22, 50), (6, 42)) + poly((58, 24), (42, 14), (42, 50), (58, 42), fill=A2) + line((32, 5), (32, 59), w=3.4, dash="7 6")
M["move"] = arrow(32, 32, 32, 6, 8) + arrow(32, 32, 58, 32, 8) + arrow(32, 32, 32, 58, 8) + arrow(32, 32, 6, 32, 8) + c(32, 32, 5.5, A1, INK)
M["align"] = thin((8, 6), (8, 58), w=BOLD) + rect(14, 12, 24, 15) + rect(14, 37, 40, 15, A2)
M["cam"] = p("M 24 56 A 18 18 0 0 1 14 26 C 22 18 38 4 48 10 C 58 18 46 34 42 40 A 18 18 0 0 1 24 56 Z", A1) + c(28, 40, 5.5, GAP)
M["gear"] = gear(32, 32, 27, 20, 8, 8)
M["chain"] = "".join(rrect(x, 22, 26, 20, 10, None, INK if x != 19 else A3, 5) for x in (4, 34, 19))
M["rack_pinion"] = gear(32, 23, 19, 13.5, 5, 8) + poly((5, 58), (5, 47), (12, 47), (15, 40), (20, 40), (23, 47), (29, 47), (32, 40), (37, 40), (40, 47), (46, 47), (49, 40), (54, 40), (57, 47), (59, 47), (59, 58), fill=P2)
M["shaft_spline"] = gear(32, 32, 26, 20, 9, 12, P1) + arc(32, 32, 26, 60, 120, A3, 5)
M["dogbone"] = p("M 18 24 A 8 8 0 1 1 26 12 L 38 12 A 8 8 0 1 1 46 24 L 46 40 A 8 8 0 1 1 38 52 L 26 52 A 8 8 0 1 1 18 40 Z", A1, A3, 3.4)
M["finger_joint"] = poly((6, 12), (28, 12), (28, 20), (40, 20), (40, 28), (28, 28), (28, 36), (40, 36), (40, 44), (28, 44), (28, 52), (6, 52)) + poly((58, 12), (31, 12), (31, 17), (43, 17), (43, 31), (31, 31), (31, 33), (43, 33), (43, 47), (31, 47), (31, 52), (58, 52), fill=A2)
M["tab_slot"] = poly((6, 22), (26, 22), (26, 27), (40, 27), (40, 37), (26, 37), (26, 42), (6, 42), fill=A2) + poly((58, 8), (58, 56), (36, 56), (36, 41), (44, 41), (44, 23), (36, 23), (36, 8))
M["living_hinge"] = rect(6, 14, 52, 36, P1) + "".join(line((x, 20 if i % 2 else 26), (x, 38 if i % 2 else 44), w=3.4) for i, x in enumerate((20, 26, 32, 38, 44)))
M["lip"] = poly((8, 58), (8, 36), (26, 36), (26, 44), (34, 44), (34, 58)) + poly((8, 6), (34, 6), (34, 38), (30, 38), (30, 30), (8, 30), fill=A2)
M["snap_fit"] = poly((8, 8), (20, 8), (20, 34), (28, 42), (20, 46), (20, 56), (8, 56), fill=A2) + poly((56, 8), (34, 8), (34, 34), (30, 34), (30, 50), (44, 50), (44, 56), (56, 56))
M["press_in_hardware"] = poly((6, 40), (22, 40), (22, 50), (6, 50)) + poly((42, 40), (58, 40), (58, 50), (42, 50)) + poly((18, 30), (46, 30), (46, 38), (39, 38), (39, 56), (25, 56), (25, 38), (18, 38), fill=A2) + arrow(32, 6, 32, 24, 8)
M["fastener"] = poly((18, 8), (46, 8), (50, 14), (46, 22), (18, 22), (14, 14), fill=A1) + rect(25, 22, 14, 34, P1) + line((25, 32), (39, 28), w=3) + line((25, 41), (39, 37), w=3) + line((25, 50), (39, 46), w=3)
M["screw"] = p("M 14 20 A 18 12 0 0 1 50 20 Z", A1) + thin((32, 9), (32, 16)) + poly((26, 20), (38, 20), (38, 48), (32, 58), (26, 48), fill=P1) + line((25, 31), (39, 26), w=3) + line((25, 41), (39, 36), w=3)
M["perforate"] = box(-13, 13, -13, 13, 8, 13) + "".join(disc(2.5, 13, x, y, A3, None) for x in (-7, 0, 7) for y in (-7, 0, 7))
M["normal"] = plane(P1, INK, THIN, 4, 13) + arrow(*iso(0, 0, 4), *iso(0, 0, 30)) + dot(*iso(0, 0, 4))
M["print_face"] = guide(iso(-14, 14, 0), iso(14, 14, 0)) + guide(iso(14, 14, 0), iso(14, -14, 0)) + box(-9, 9, -9, 9, 8, 24) + face((-9, -9, 2), (9, -9, 2), (9, 9, 2), (-9, 9, 2), fill=A2) + arrow(*iso(0, 0, 14), *iso(0, 0, 3), 7)
M["delete_face"] = box() + face((-12, -12, 24), (12, -12, 24), (12, 12, 24), (-12, 12, 24), fill=A2) + badge("x")
M["replace_face"] = box(z0=0, z1=16, o=(0, 2)) + p("M 10 22 C 20 2 44 2 54 22 C 44 14 20 34 10 22 Z", A2) + badge("swap")
M["offset_face"] = box(z0=0, z1=12, o=(0, 5)) + plane(A2, INK, THIN, 22, 12, (0, 3))
M["pattern"] = "".join(rect(x, y, 14, 14, A2 if (x, y) == (6, 6) else A1) for y in (6, 25, 44) for x in (6, 25, 44))
M["pattern_rect"] = "".join(rect(x, y, 18, 18, A2 if (x, y) == (8, 8) else P1) for y in (8, 38) for x in (8, 38)) + arrow(17, 32, 47, 32, 0, GUIDE, 2.4)
M["pattern_circ"] = c(32, 32, 20, None, GUIDE, 2.4, "4 5") + "".join(c(*polar(32, 32, 20, 90 - 60 * i), 7, A2 if i == 0 else P1) for i in range(6)) + c(32, 32, 2.6, GUIDE, None)
M["pattern_path"] = p("M 10 50 C 12 14 34 48 54 14", None, GUIDE, 2.6, "4 5") + "".join(rect(x - 6.5, y - 6.5, 13, 13, f) for x, y, f in ((11, 48, A2), (25, 32, P1), (42, 29, P1), (53, 14, P1)))
M["pattern_flip"] = rect(8, 8, 14, 14, P1) + rect(25, 8, 14, 14, A2) + rect(42, 8, 14, 14, P1) + arrow(52, 42, 12, 42, 9, A3, BOLD, True)
M["pattern_center"] = rect(4, 20, 14, 14, P1) + rect(25, 20, 14, 14, A2) + rect(46, 20, 14, 14, P1) + line((32, 6), (32, 14)) + line((32, 40), (32, 58))
M["flat"] = poly((4, 42), (22, 20), (60, 20), (42, 42), fill=A1, stroke=A3, w=3.4) + arrow(32, 4, 32, 15, 6, GUIDE, 3) + arrow(32, 60, 32, 48, 6, GUIDE, 3)
M["section"] = (
    box(-12, 12, -12, 0, 0, 24) + face((-12, 0, 24), (12, 0, 24), (12, 0, 0), (-12, 0, 0), fill=A1) + seg((-12, 0, 8), (0, 0, 24), w=2.6) + seg((-12, 0, -0), (10, 0, 24), w=2.6, dash=None) + seg((2, 0, 0), (12, 0, 14), w=2.6) + box(-12, 12, 0, 12, 0, 24, (None,) * 3, stroke=GUIDE).replace("stroke-width", 'stroke-dasharray="3 5" stroke-width'))


# ==== reference geometry ========================================================================

def axis(a, b):
    return line(a, b, w=BOLD, dash="13 7 0.1 7")


M["plane"] = plane(A1, A3, 3.4, 12, 14)
M["plane_auto"] = plane(A1, A3, 3.4, 12, 14) + badge("star")
M["plane_angle"] = plane(P1, INK, THIN, 2, 13) + face((-13, -13, 2), (-13, 13, 2), (8, 13, 18), (8, -13, 18), fill=A1, stroke=A3, w=3.4)
M["plane_midplane"] = plane(P1, INK, THIN, 0, 12) + plane(A1, A3, 3.4, 12, 12) + plane(None, INK, THIN, 24, 12)
M["plane_perpendicular"] = (
    thin((4, 56), (30, 36), w=BOLD) + poly((20, 22), (44, 8), (44, 42), (20, 56), fill=A1, stroke=A3, w=3.4) + thin((32, 32), (60, 12), w=BOLD) + dot(32, 32))
M["plane_along_path"] = p("M 4 52 C 14 22 26 36 32 32", None, INK, BOLD) + poly((20, 22), (44, 8), (44, 42), (20, 56), fill=A1, stroke=A3, w=3.4) + p("M 32 32 C 42 26 46 44 60 14", None, INK, BOLD) + dot(32, 32)
M["plane_square_to_line"] = thin((32, 60), (32, 40), w=BOLD) + plane(A1, A3, 3.4, 10, 13) + thin((32, 34), (32, 4), w=BOLD) + dot(32, 34.2)
M["plane_tangent"] = cyl(7, 0, 22) + poly((6, 34), (30, 48), (30, 22), (6, 8), fill=A1, stroke=A3, w=3.4)
M["plane_three_points"] = plane(A1, A3, 3.4, 12, 14) + corner_dots((18, 34), (34, 23), (40, 40))
M["plane_two_edges"] = plane(A1, None, 0, 12, 14) + seg((-14, 14, 12), (14, 14, 12), stroke=LINE, w=5) + seg((-14, -14, 12), (14, -14, 12), stroke=LINE, w=5) + guide(iso(-14, 14, 12), iso(-14, -14, 12)) + guide(iso(14, 14, 12), iso(14, -14, 12))
M["plane_axis_point"] = plane(A1, A3, 3.4, 12, 14) + thin((4, 48), (60, 16), w=BOLD) + dot(22, 24)
M["axis"] = axis((10, 54), (54, 10))
M["axis_edge"] = box(-11, 11, -11, 11, 0, 20, o=(0, 4)) + axis(iso(11, 11, -6, (0, 4)), iso(11, 11, 40, (0, 4)))
M["axis_normal_to_face"] = plane(P1, INK, THIN, 2, 13) + axis((32, 43), (32, 4)) + dot(32, 43.2)
M["axis_through_cylinder"] = cyl(9, 2, 18) + axis((32, 60), (32, 3))
M["axis_two_planes"] = M["intersection_curve"].replace(p(pts([iso(0, 0, 0), iso(0, 0, 24)]), None, A3, 5), "") + axis((32, 58), (32, 5))
M["axis_two_points"] = axis((6, 58), (58, 6)) + dot(20, 44, 5) + dot(44, 20, 5)
CROSS = lambda x, y: dot(x, y, 6)
M["point_vertex"] = box(-11, 11, -11, 11, 0, 22) + CROSS(*iso(11, 11, 22))
M["point_center"] = rect(8, 8, 48, 48, P1) + c(32, 32, 17, A1) + CROSS(32, 32)
M["point_along_path"] = p("M 6 52 C 18 8 40 60 58 12", None, INK, BOLD) + CROSS(33, 33)
M["point_two_edges"] = thin((6, 50), (58, 18), w=BOLD) + thin((10, 10), (54, 54), w=BOLD) + CROSS(33.2, 33.2)
M["point_three_planes"] = face((-12, -12, 0), (12, -12, 0), (12, 12, 0), (-12, 12, 0)) + face((-12, -12, 0), (-12, 12, 0), (-12, 12, 24), (-12, -12, 24), fill=P2) + face((-12, -12, 0), (12, -12, 0), (12, -12, 24), (-12, -12, 24), fill=P3) + CROSS(*iso(-12, -12, 0))
M["point_edge_plane"] = plane(P1, INK, THIN, 8, 14) + thin((44, 4), (32, 36), w=BOLD) + thin((26, 52), (22, 60), w=BOLD) + CROSS(32, 36.5)
M["origin"] = seg((-12, -12, 2), (14, -12, 2), stroke=INK) + seg((-12, -12, 2), (-12, 14, 2), stroke=INK) + seg((-12, -12, 2), (-12, -12, 30), stroke=INK) + CROSS(*iso(-12, -12, 2))
M["center_of_mass"] = c(32, 32, 23, P1, INK, 3) + p("M 32 32 L 32 9 A 23 23 0 0 1 55 32 Z", A3, None) + p("M 32 32 L 32 55 A 23 23 0 0 1 9 32 Z", A3, None) + c(32, 32, 23, None, INK, 3)


# ==== surfaces ==================================================================================

WAVE = p("M 6 44 C 18 26 28 50 40 34 L 58 14 C 46 28 34 8 24 24 Z", A1)
M["surface"] = WAVE + p("M 15 34 C 27 17 37 39 49 24", None, A3, 2.6)
M["patch"] = p("M 8 34 C 8 16 30 8 46 14 C 62 20 58 44 40 50 C 22 56 8 50 8 34 Z", A1, A3, BOLD) + p("M 9 32 C 24 26 42 28 57 32", None, INK, 2.2) + p("M 32 11 C 28 24 28 40 32 52", None, INK, 2.2)
M["boundary"] = p("M 8 46 C 12 34 10 22 12 14 C 26 20 40 6 54 12 C 50 26 58 36 54 48 C 38 42 24 56 8 46 Z", A1, A3, BOLD) + corner_dots((8, 46), (12, 14), (54, 12), (54, 48))
M["boundary_fill"] = rect(20, 20, 24, 24, A2, None) + thin((20, 6), (20, 58)) + thin((44, 6), (44, 58)) + thin((6, 20), (58, 20)) + thin((6, 44), (58, 44))
M["blend_surface"] = poly((4, 44), (16, 30), (28, 34), (16, 50)) + poly((36, 12), (48, 6), (60, 14), (48, 22)) + p("M 16 50 L 28 34 C 36 32 30 12 36 12 L 48 22 C 38 24 44 50 16 50 Z", A2)
M["blend"] = p("M 6 14 C 26 14 22 50 58 50", None, A3, 5) + thin((4, 14), (14, 14), w=5.6) + thin((50, 50), (60, 50), w=5.6)
M["ruled"] = p("M 6 46 C 18 30 30 58 44 42 L 58 18 C 44 32 32 8 20 24 Z", A1) + "".join(line(a, b, w=2.4) for a, b in (((15, 43), (28, 21)), ((25, 46), (39, 22)), ((36, 47), (50, 24))))
M["stitch"] = poly((6, 16), (32, 10), (32, 48), (6, 54)) + poly((32, 10), (58, 16), (58, 54), (32, 48), fill=A1) + "".join(line((27, y), (37, y), w=3.4) for y in (17, 25, 33, 41))
M["unstitch"] = poly((4, 18), (25, 10), (25, 48), (4, 56)) + poly((39, 10), (60, 18), (60, 56), (39, 48), fill=A1) + line((32, 8), (32, 54), w=3.4, dash="1 8")
M["midsurface"] = box(-13, 13, -13, 13, 4, 20, (None,) * 3, stroke=GUIDE).replace("stroke-width", 'stroke-dasharray="4 5" stroke-width') + plane(A1, A3, 3.4, 12, 13)
M["offset_surface"] = p("M 6 56 C 18 38 28 62 40 46 L 58 32 C 46 46 34 24 24 38 Z", P1) + p("M 6 34 C 18 16 28 40 40 24 L 58 8 C 46 22 34 2 24 16 Z", A1, A3, 3)
M["project_surface"] = p("M 6 50 C 18 32 28 56 40 40 L 58 26 C 46 40 34 20 24 34 Z", P1) + guide((20, 10), (20, 38)) + guide((46, 8), (46, 30)) + thin((20, 10), (46, 8), w=BOLD) + p("M 18 42 C 28 36 34 44 47 32", None, A3, BOLD)
M["face_offset_curve"] = p("M 6 44 C 18 26 28 50 40 34 L 58 14 C 46 28 34 8 24 24 Z", P1) + p("M 17 38 C 28 28 34 38 48 22", None, A3, BOLD)
M["iso_curve"] = p("M 6 48 C 18 30 28 54 42 38 L 58 12 C 46 28 34 4 22 22 Z", P1) + "".join(p(d, None, A3, 2.6) for d in ("M 11 39 C 23 21 33 46 47 29", "M 17 30 C 29 13 39 37 53 21")) + p("M 24 41 C 30 30 34 24 40 18", None, A3, 2.6)
M["reverse_normal"] = plane(A1, INK, THIN, 12, 12) + arrow(24, 30, 24, 6, 7) + arrow(40, 34, 40, 58, 7)
M["edge_continuity"] = p("M 4 44 C 18 44 24 20 32 20", None, INK, BOLD) + p("M 32 20 C 40 20 46 44 60 44", None, A3, BOLD) + line((32, 8), (32, 14), w=3) + c(32, 20, 5, A1, A3, 3.4)
M["morph"] = rect(6, 8, 22, 22, P1) + c(45, 45, 13, A2) + arrow(30, 30, 33, 33, 0) + p("M 18 36 C 18 46 22 48 28 48", None, A3, 3.4) + head(29, 48, 0, 7, A3, 3.4)


# ==== inspection ================================================================================

M["measure"] = poly((4, 46), (46, 4), (60, 18), (18, 60), fill=A1) + "".join(thin((4 + 8.4 * i + 1, 46 - 8.4 * i - 1), (4 + 8.4 * i + (9 if i % 2 else 6), 46 - 8.4 * i + (7 if i % 2 else 4))) for i in range(1, 5))
M["interference"] = box(-13, 4, -4, 13, 0, 17) + box(-4, 13, -13, 4, 7, 24) + box(-4, 4, -4, 4, 7, 17, BLUE)
M["inspect"] = box(-13, 6, -6, 13, 3, 22, o=(0, -2)) + badge("search", 45, 45)
M["curvature_comb"] = p("M 6 48 C 18 48 22 34 32 34 C 42 34 46 48 58 48", None, INK, BOLD) + "".join(line(a, b, w=2.6) for a, b in (((12, 47), (12, 40)), ((20, 41), (15, 29)), ((27, 35), (23, 16)), ((32, 34), (32, 10)), ((37, 35), (41, 16)), ((44, 41), (49, 29)), ((52, 47), (52, 40)))) + p("M 12 40 L 15 29 L 23 16 L 32 10 L 41 16 L 49 29 L 52 40", None, A3, 2.6)
M["curvature_map"] = c(32, 32, 25, P1) + c(27, 27, 16, A1, None) + c(23, 23, 9, A2, None) + c(20.5, 20.5, 4, A3, None) + c(32, 32, 25, None)
M["zebra"] = c(32, 32, 25, P1) + p("M 9 24 C 20 14 44 14 55 24", None, INK, 5.4) + p("M 7 36 C 18 26 46 26 57 36", None, INK, 5.4) + p("M 13 47 C 22 39 42 39 51 47", None, INK, 5.4) + c(32, 32, 25, None, A3, 3)
M["iso_analysis"] = c(32, 32, 25, A1) + "".join(ellipse(32, 32, r, 25, None, A3, 2.4) for r in (9, 18)) + "".join(line((32 - w, y), (32 + w, y), w=2.4) for y, w in ((20, 22), (32, 25), (44, 22)))
M["draft_analysis"] = face((-12, 12, 0), (12, 12, 0), (8, 8, 24), (-8, 8, 24), fill=A2) + face((12, 12, 0), (12, -12, 0), (8, -8, 24), (8, 8, 24), fill=P3) + face((-8, -8, 24), (8, -8, 24), (8, 8, 24), (-8, 8, 24)) + arrow(56, 34, 56, 8, 7)
M["overhang_analysis"] = poly((8, 58), (8, 8), (56, 8), (56, 22), (30, 22), (22, 32), (22, 58)) + line((54, 22), (30, 22), (22, 32), w=5) + "".join(arrow(x, 34, x, 46, 5, GUIDE, 2.6) for x in (36, 49))
M["min_radius"] = p("M 8 8 L 8 32 A 24 24 0 0 0 32 56 L 56 56", None, INK, BOLD) + arrow(40, 24, 16, 48, 8) + dot(40, 24)
M["contact_sets"] = box(-13, 0, -13, 13, 0, 20, GREY) + box(0, 13, -13, 13, 0, 20, (P1, P2, P3), (0, 0)) + face((0, 13, 0), (0, 13, 20), (0, -13, 20), fill=None, stroke=None) + seg((0, -13, 20), (0, 13, 20), (0, 13, 0), w=5)
M["contact_new"] = M["contact_sets"] + badge("plus")
M["contact_all"] = M["contact_sets"] + badge("check")
M["contact_off"] = M["contact_sets"] + badge("x")
M["collision_auto"] = c(22, 32, 17, P1) + c(43, 32, 15, A1) + line((31, 8), (32, 15), w=3.4) + line((40, 6), (37, 13), w=3.4) + line((31, 56), (32, 49), w=3.4) + line((40, 58), (37, 51), w=3.4)
M["silhouette"] = p("M 10 56 L 10 46 C 10 36 22 38 24 32 C 14 26 16 8 32 8 C 48 8 50 26 40 32 C 42 38 54 36 54 46 L 54 56 Z", P2, A3, BOLD)
M["accessibility"] = c(32, 10, 5.5, A3, None) + line((12, 22), (32, 26), (52, 22)) + line((32, 26), (32, 38), (20, 58)) + line((32, 38), (44, 58))
M["reach"] = line((8, 56), (8, 30), (30, 14), (46, 26)) + c(8, 30, 5, A1) + c(30, 14, 5, A1) + arc(8, 56, 48, 2, 38, GUIDE, 2.4, dash="4 5") + c(50, 29, 4, A3, None)
M["drive"] = c(26, 34, 18, P1) + line((26, 34), (40, 20), w=5) + c(26, 34, 4.6, A3, None) + arc(26, 34, 29, 10, 75) + head(*polar(26, 34, 29, 10), -78, 8)
M["compute"] = rrect(16, 16, 32, 32, 4, P1) + rect(25, 25, 14, 14, A2) + "".join(thin(*q) for k in (24, 32, 40) for q in (((k, 6), (k, 15)), ((k, 49), (k, 58)), ((6, k), (15, k)), ((49, k), (58, k))))
M["compare"] = rect(6, 14, 22, 36, P1) + rect(36, 14, 22, 36, A1) + line((32, 6), (32, 58), w=3.4) + thin((12, 24), (22, 24)) + thin((42, 24), (52, 24)) + thin((12, 34), (22, 34))
M["checkpoint"] = thin((14, 6), (14, 60), w=BOLD) + p("M 14 10 L 52 10 L 42 22 L 52 34 L 14 34 Z", A2)
M["capture"] = line((8, 20), (8, 8), (20, 8)) + line((44, 8), (56, 8), (56, 20)) + line((8, 44), (8, 56), (20, 56)) + line((44, 56), (56, 56), (56, 44)) + box(-6, 6, -6, 6, 6, 18)


# ==== assembly ==================================================================================

M["component"] = box(-12, 12, -12, 12, 0, 12, GREY, (0, 4)) + box(-7, 5, -5, 7, 12, 22, BLUE, (0, 4))
M["new"] = p("M 12 6 L 38 6 L 52 20 L 52 58 L 12 58 Z", P1) + p("M 38 6 L 38 20 L 52 20", None) + badge("plus", 46, 46)
M["activate"] = M["component"] + badge("dot")
M["explode"] = (
    box(-10, 10, -10, 10, -6, 1) + box(-10, 10, -10, 10, 8, 14) + box(-10, 10, -10, 10, 21, 27, BLUE))
M["rigid_group"] = box(-13, -1, 1, 13, 0, 12) + box(1, 13, -13, -1, 0, 12) + p("M 6 14 L 6 6 L 14 6 M 50 6 L 58 6 L 58 14 M 6 50 L 6 58 L 14 58 M 50 58 L 58 58 L 58 50", None, A3, BOLD)
M["joint"] = c(20, 44, 14, P1) + c(44, 20, 14, A1) + line((20, 44), (44, 20), w=5) + c(20, 44, 5, A3, None) + c(44, 20, 5, A3, None)
M["as_built"] = M["joint"] + badge("check", 48, 48)
M["joint_origin"] = plane(P1, INK, THIN, 4, 13) + arrow(*iso(0, 0, 4), *iso(0, 0, 28), 7) + arrow(*iso(0, 0, 4), *iso(13, 0, 4), 7) + arrow(*iso(0, 0, 4), *iso(0, 13, 4), 7) + c(*iso(0, 0, 4), 5, A1)
M["motion_link"] = gear(20, 38, 17, 12, 4.4, 8, P1) + gear(45, 19, 14, 9.6, 3.6, 8, A1) + arc(45, 45, 10, -60, 60) + head(*polar(45, 45, 10, 60), 150, 7)
M["constraint_mate"] = rect(8, 10, 20, 44, P1) + rect(36, 10, 20, 44, A1) + line((28, 14), (28, 50), w=5) + line((36, 14), (36, 50), w=5)
M["constraint_flush"] = rect(8, 24, 22, 32, P1) + rect(34, 24, 22, 32, A1) + line((4, 18), (60, 18), w=BOLD)
M["constraint_angle"] = line((8, 54), (58, 54)) + line((8, 54), (44, 12)) + arc(8, 54, 30, 0, 49, INK, THIN)
M["constraint_tangent"] = c(32, 24, 18, A1) + rect(6, 43, 52, 12, P1) + line((8, 43), (56, 43), w=5)
M["constraint_insert"] = poly((24, 4), (40, 4), (40, 30), (24, 30), fill=A2) + poly((6, 36), (22, 36), (22, 58), (6, 58)) + poly((42, 36), (58, 36), (58, 58), (42, 58)) + guide((32, 34), (32, 60))
M["constraint_concentric"] = ellipse(32, 44, 24, 12, P1) + ellipse(32, 44, 11, 5.4, GAP) + ellipse(32, 18, 15, 7, A1) + axis((32, 4), (32, 60))
M["constraint_distance"] = rect(4, 10, 14, 44, P1) + rect(46, 10, 14, 44, A1) + arrow(22, 32, 42, 32, 6, A3, BOLD, True)
M["constraint_point_on_axis"] = axis((8, 56), (56, 8)) + dot(32, 32, 7)
TREE = rect(22, 6, 20, 14, P1) + thin((32, 20), (32, 30)) + thin((14, 40), (14, 30), (50, 30), (50, 40))
M["drag_scope_assembly"] = rect(22, 6, 20, 14, A2) + thin((32, 20), (32, 30)) + thin((14, 40), (14, 30), (50, 30), (50, 40)) + rect(4, 40, 20, 14, A2) + rect(40, 40, 20, 14, A2)
M["drag_scope_subassembly"] = TREE + rect(4, 40, 20, 14, A2) + rect(40, 40, 20, 14, P1)
M["drag_scope_joint"] = rect(4, 22, 18, 20, P1) + rect(42, 22, 18, 20, A2) + line((22, 32), (42, 32)) + c(32, 32, 7, A1, A3, 3.4)
M["drag_scope_none"] = M["drag_scope_assembly"].replace(A2, P1) + line((8, 58), (56, 6), stroke=GAP, w=10) + line((8, 58), (56, 6))
M["library"] = rect(8, 8, 12, 48, P1) + rect(20, 8, 12, 48, A2) + poly((36, 12), (47, 8), (60, 52), (48, 56), fill=P2) + thin((12, 18), (16, 18)) + thin((24, 18), (28, 18))

MESH = (
    poly((32, 5), (57, 24), (47, 54), (17, 54), (7, 24), fill=A1) + line((32, 5), (28, 32), (57, 24), w=2.6) + line((7, 24), (28, 32), (17, 54), w=2.6) + line((28, 32), (47, 54), w=2.6))
M["mesh_body"] = MESH
M["insert_mesh"] = MESH + badge("plus")
M["mesh_reduce"] = poly((4, 46), (18, 12), (32, 46), fill=A1) + line((11, 29), (25, 29), (18, 46), (11, 29), w=2.4) + arrow(33, 24, 42, 24, 6, GUIDE, 3) + poly((36, 46), (48, 16), (60, 46), fill=A1)


# ==== sheet metal, frames, plastic ==============================================================

def ribbon(*q, fill=A1):
    """A bent sheet, seen along the bend."""
    return line(*q, stroke=INK, w=12) + line(*q, stroke=fill, w=7)


M["sheet"] = box(-14, 14, -14, 14, 10, 13, BLUE)
M["flange"] = box(-13, 9, -13, 13, 0, 3) + box(9, 12, -13, 13, 0, 22, BLUE)
M["path_flange"] = line((6, 52), (22, 52), (22, 20), (40, 20), (40, 40), (58, 40), stroke=INK, w=12) + line((6, 52), (22, 52), (22, 20), (40, 20), (40, 40), (58, 40), stroke=A1, w=7)
M["hem"] = p("M 58 46 L 20 46 A 11 11 0 0 1 20 24 L 46 24", None, INK, 12) + p("M 58 46 L 20 46 A 11 11 0 0 1 20 24 L 46 24", None, A1, 7)
M["fold"] = poly((4, 46), (30, 58), (44, 44), (18, 32)) + poly((18, 32), (44, 44), (58, 16), (32, 4), fill=A1) + line((18, 32), (44, 44), dash="6 6", w=3.4)
M["unfold"] = poly((4, 40), (22, 30), (40, 40), (22, 50)) + poly((22, 30), (40, 20), (58, 30), (40, 40), fill=A1) + line((22, 30), (40, 40), dash="5 5", w=3) + arc(30, 24, 16, 35, 150) + head(*polar(30, 24, 16, 35), -50, 7)
M["refold"] = poly((4, 48), (24, 36), (44, 48), (24, 60)) + poly((24, 36), (44, 48), (44, 20), (24, 8), fill=A1) + arc(44, 34, 16, -50, 60, A3, 3.6) + head(*polar(44, 34, 16, 60), 150, 7, A3, 3.6)
M["bendtable"] = rect(5, 24, 36, 34, P1) + thin((5, 35), (41, 35)) + thin((18, 24), (18, 58)) + thin((5, 46), (41, 46)) + ribbon((30, 10), (46, 10), (54, 30))
M["convert_sheet"] = box(-13, 3, -3, 13, 4, 20, GREY, (-4, 4)) + badge("right", 34, 14) + box(0, 16, -16, 0, -4, -1, BLUE, (0, 2))
M["sheet_tab"] = poly((6, 26), (22, 26), (22, 8), (42, 8), (42, 26), (58, 26), (58, 54), (6, 54)) + rect(22, 8, 20, 18, A2)
M["sheet_rules"] = ribbon((8, 12), (8, 12), (30, 12)) + thin((6, 32), (40, 32)) + thin((6, 44), (30, 44)) + thin((6, 56), (30, 56)) + badge("gear", 47, 46)
M["sheet_corner_butt"] = rect(6, 10, 44, 10, P1) + rect(40, 22, 10, 34, A2) + thin((6, 10), (6, 20))
M["sheet_corner_overlap"] = rect(6, 10, 50, 10, A2) + rect(46, 23, 10, 33, P1)
M["sheet_corner_overlap_flipped"] = rect(6, 10, 36, 10, P1) + rect(46, 10, 10, 46, A2)
BEAM = poly((14, 8), (50, 8), (50, 17), (37, 17), (37, 47), (50, 47), (50, 56), (14, 56), (14, 47), (27, 47), (27, 17), (14, 17), fill=A1)
M["frame_member"] = BEAM
M["frame_trim"] = rect(4, 12, 38, 14, P1) + rect(28, 29, 14, 29, A2) + line((46, 27.5), (60, 27.5), w=3.4, dash="5 5") + line((4, 27.5), (24, 27.5), w=3.4, dash="5 5")
M["frame_cope"] = p("M 4 22 L 30 22 A 14 14 0 0 0 30 46 L 4 46 Z", A1) + c(46, 34, 14, P1) + c(46, 34, 8, GAP)
M["frame_plate"] = rect(26, 4, 12, 56, P1) + rect(10, 20, 44, 24, A2) + "".join(c(x, y, 2.6, GAP) for x in (17, 47) for y in (26, 38))
M["end_plate"] = rect(4, 22, 40, 20, P1) + rect(44, 8, 10, 48, A2)
M["end_cap"] = rect(4, 18, 38, 28, P1) + guide((6, 32), (38, 32)) + rect(42, 14, 12, 36, A2)
M["end_cap_inward"] = rect(4, 14, 48, 9, P1) + rect(4, 41, 48, 9, P1) + rect(36, 23, 12, 18, A2) + arrow(60, 32, 51, 32, 5, GUIDE, 2.8)
M["end_cap_outward"] = rect(4, 14, 36, 9, P1) + rect(4, 41, 36, 9, P1) + rect(40, 14, 12, 36, A2) + guide((8, 32), (34, 32))
M["gusset"] = rect(8, 6, 11, 50, P1) + rect(19, 45, 38, 11, P1) + poly((19, 14), (50, 45), (19, 45), fill=A2)


def gusset_side(pos):
    x = {"negative": 6, "center": 26, "positive": 46}[pos]
    return rect(6, 40, 52, 16, P1) + rect(x, 10, 12, 30, A2) + guide((32, 4), (32, 60))


for k in ("negative", "center", "positive"):
    M[f"gusset_side_{k}"] = gusset_side(k)
M["rotate_member"] = poly((22, 14), (42, 14), (42, 20), (35, 20), (35, 44), (42, 44), (42, 50), (22, 50), (22, 44), (29, 44), (29, 20), (22, 20), fill=P1) + arc(32, 32, 26, -40, 40) + head(*polar(32, 32, 26, 40), 130, 8) + arc(32, 32, 26, 140, 220) + head(*polar(32, 32, 26, 220), 310, 8)
M["plastic_assign"] = p("M 10 22 L 54 22 L 48 56 L 16 56 Z", A1) + thin((6, 22), (58, 22), stroke=LINE, w=5) + thin((24, 30), (26, 48)) + thin((40, 30), (38, 48)) + arrow(32, 2, 32, 15, 6)
M["plastic_rule"] = p("M 6 16 L 44 16 L 40 46 L 10 46 Z", A1) + thin((4, 16), (46, 16), stroke=LINE, w=5) + badge("gear", 46, 46)


# ==== welds =====================================================================================

def prep(left, right, weld, extra=""):
    """Two plates in cross-section (`left`, `right`: edge points from top to bottom) and the weld between them."""
    return (poly((4, 18), *left, (4, 46)) + poly((60, 18), *right, (60, 46)) + (poly(*weld, fill=A2, stroke=A3, w=THIN) if weld else "") + extra)


G = {
    "square": ([(28, 18), (28, 46)], [(36, 18), (36, 46)]),
    "v": ([(20, 18), (31, 46)], [(44, 18), (33, 46)]),
    "y": ([(19, 18), (31, 36), (31, 46)], [(45, 18), (33, 36), (33, 46)]),
    "x": ([(21, 18), (31, 32), (21, 46)], [(43, 18), (33, 32), (43, 46)]),
    "bevel": ([(31, 18), (31, 46)], [(47, 18), (33, 46)]),
    "hy": ([(31, 18), (31, 46)], [(47, 18), (33, 36), (33, 46)]),
    "k": ([(31, 18), (31, 46)], [(46, 18), (33, 32), (46, 46)]),
}
for k, (l, r) in G.items():
    M[f"weld_groove_{k}"] = prep(l, r, l + r[::-1])


def curved(left, right):
    lp = "L 18 18 C 18 34 24 40 31 40 L 31 46" if left else "L 31 18 L 31 46"
    rp = "L 46 18 C 46 34 40 40 33 40 L 33 46" if right else "L 33 18 L 33 46"
    back = "L 33 40 C 40 40 46 34 46 18" if right else "L 33 18"
    fl = "M 18 18 C 18 34 24 40 31 40 L 33 40" if left else "M 31 18 L 31 40 L 33 40"
    return p(f"M 4 18 {lp} L 4 46 Z", P1) + p(f"M 60 18 {rp} L 60 46 Z", P1) + p(f"{fl} {back} Z", A2, A3)


M["weld_groove_u"] = curved(True, True)
M["weld_groove_j"] = curved(False, True)
BUTT = rect(4, 22, 28, 20, P1) + rect(32, 22, 28, 20, P2)
LAP = rect(4, 20, 38, 12, P1) + rect(22, 32, 38, 12, P2)
TEE = rect(4, 42, 56, 12, P1) + rect(26, 8, 12, 34, P2)
BEAD = p("M 22 22 A 10 8 0 0 1 42 22 Z", A2, A3)
FIL = poly((38, 26), (54, 42), (38, 42), fill=A2, stroke=A3)
M["weld"] = TEE + FIL + poly((26, 26), (10, 42), (26, 42), fill=A2, stroke=A3)
M["weld_type_fillet"] = TEE + FIL
M["weld_type_groove"] = prep(*G["v"], G["v"][0] + G["v"][1][::-1], p("M 20 18 A 14 7 0 0 1 44 18 Z", A2, A3))
M["weld_type_groove_fillet"] = rect(4, 42, 56, 12, P1) + poly((24, 8), (38, 8), (38, 26), (24, 42), fill=P2) + poly((38, 22), (56, 42), (24, 42), (38, 26), fill=A2, stroke=A3)
M["weld_type_plug_slot"] = poly((4, 18), (22, 18), (22, 32), (4, 32)) + poly((60, 18), (42, 18), (42, 32), (60, 32)) + rect(4, 32, 56, 13, P2) + rect(22, 18, 20, 14, A2, A3)
M["weld_type_spot"] = LAP.replace(rect(4, 20, 38, 12, P1), rect(4, 20, 42, 12, P1)).replace(rect(22, 32, 38, 12, P2), rect(18, 32, 42, 12, P2)) + ellipse(32, 32, 9, 5.4, A2, A3, 3)
M["weld_type_fusion_spot"] = rect(4, 20, 42, 12, P1) + rect(18, 32, 42, 12, P2) + p("M 22 20 A 10 6 0 0 1 42 20 L 36 38 L 28 38 Z", A2, A3)
M["weld_type_resistance_seam"] = rect(4, 24, 56, 8, P1) + rect(4, 32, 56, 8, P2) + c(32, 12, 10, None, INK) + c(32, 52, 10, None, INK) + line((6, 32), (40, 32), w=5, dash="0.1 8")
M["weld_type_fusion_seam"] = rect(4, 22, 56, 10, P1) + rect(4, 32, 56, 10, P2) + line((8, 22), (44, 22), w=7) + arrow(40, 8, 56, 8, 6, GUIDE, 3)
M["weld_type_edge"] = rect(18, 18, 12, 42, P1) + rect(34, 18, 12, 42, P2) + p("M 16 18 A 16 12 0 0 1 48 18 Z", A2, A3)
M["weld_type_flanged_butt"] = p("M 4 54 L 24 54 L 24 22", None, INK, 10) + p("M 60 54 L 40 54 L 40 22", None, INK, 10) + p("M 4 54 L 24 54 L 24 22", None, P1, 5) + p("M 60 54 L 40 54 L 40 22", None, P2, 5) + p("M 18 18 A 14 10 0 0 1 46 18 Z", A2, A3)
M["weld_type_flanged_corner"] = rect(16, 20, 12, 40, P1) + p("M 60 54 L 37 54 L 37 22", None, INK, 10) + p("M 60 54 L 37 54 L 37 22", None, P2, 5) + p("M 14 18 A 15 11 0 0 1 44 18 Z", A2, A3)
M["weld_type_stud"] = rect(4, 44, 56, 12, P1) + rect(25, 8, 14, 32, P2) + thin((25, 16), (39, 13)) + thin((25, 23), (39, 20)) + poly((20, 44), (25, 37), (39, 37), (44, 44), fill=A2, stroke=A3)
M["weld_type_overlay"] = rect(4, 34, 56, 18, P1) + "".join(p(f"M {x} 34 A 9 9 0 0 1 {x + 18} 34 Z", A2, A3) for x in (5, 23, 41))
M["weld_type_projection"] = rect(4, 36, 56, 10, P2) + p("M 4 18 L 60 18 L 60 28 L 42 28 A 10 8 0 0 1 22 28 L 4 28 Z", P1) + ellipse(32, 36, 7, 3.6, A2, A3)
M["weld_type_bead_line"] = poly((4, 44), (24, 16), (60, 16), (40, 44)) + "".join(ellipse(18 + 7.4 * i, 37 - 3.6 * i, 5.6, 4.6, A2, A3, 2.2) for i in range(5))
M["weld_type_stake"] = rect(4, 34, 56, 12, P1) + rect(26, 16, 12, 30, P2) + p("M 18 34 C 18 22 26 18 32 18 C 38 18 46 22 46 34 Z", A2, A3) + arrow(32, 2, 32, 11, 5, GUIDE, 3)
M["weld_type_root_gap"] = rect(4, 18, 20, 28, P1) + rect(40, 18, 20, 28, P2) + arrow(26, 32, 38, 32, 5, A3, 3.6, True)
M["weld_type_seam_only"] = rect(4, 18, 28, 28, P1) + rect(32, 18, 28, 28, P2) + line((32, 12), (32, 52), w=5)
M["weld_type_sheet_rip"] = poly((4, 18), (30, 18), (26, 27), (32, 34), (27, 46), (4, 46)) + poly((60, 18), (38, 18), (34, 27), (40, 34), (35, 46), (60, 46), fill=A1)
BOLT = poly((36, 2), (24, 18), (31, 18), (27, 30), (41, 13), (33, 13), fill=A2, stroke=A3, w=2.2)
PAIR = rect(4, 36, 56, 10, P1) + rect(4, 46, 56, 10, P2)
M["weld_type_diffusion"] = rect(4, 22, 56, 10, P1) + rect(4, 32, 56, 10, P2) + line((8, 32), (56, 32), w=3.4, dash="0.1 6") + arrow(32, 4, 32, 18, 6) + arrow(32, 60, 32, 46, 6)
M["weld_type_cold_pressure"] = p("M 4 22 L 18 22 L 24 28 L 40 28 L 46 22 L 60 22 L 60 32 L 4 32 Z", P1) + p("M 4 42 L 18 42 L 24 36 L 40 36 L 46 42 L 60 42 L 60 32 L 4 32 Z", P2) + arrow(32, 4, 32, 23, 7) + arrow(32, 60, 32, 41, 7)
M["weld_type_explosion"] = poly((4, 30), (60, 12), (60, 22), (4, 40), fill=P1) + rect(4, 46, 56, 10, P2) + star(20, 18, 14, A2, A3, 2.2)
M["weld_type_friction"] = rect(4, 22, 26, 20, P1) + rect(34, 22, 26, 20, P2) + line((32, 16), (32, 48), w=BOLD) + arc(17, 32, 18, 120, 240, A3, 3.4, ry=24) + head(*polar(17, 32, 18, 240, 24), 310, 7, A3, 3.4)
M["weld_type_friction_stir"] = rect(4, 36, 28, 18, P1) + rect(32, 36, 28, 18, P2) + poly((20, 8), (44, 8), (44, 34), (36, 34), (36, 46), (28, 46), (28, 34), (20, 34), fill=A2) + arc(32, 18, 20, 200, 340, A3, 3.2, ry=6) + head(*polar(32, 18, 20, 340, 6), 60, 6, A3, 3.2)
M["weld_type_magnetic_pulse"] = PAIR + c(16, 18, 9, A1) + c(48, 18, 9, A1) + line((11, 13), (21, 23), w=2.6) + line((21, 13), (11, 23), w=2.6) + c(48, 18, 3, A3, None) + arrow(32, 10, 32, 31, 7)
M["weld_type_ultrasonic"] = PAIR + poly((24, 4), (40, 4), (36, 34), (28, 34), fill=A2) + arc(18, 20, 8, 120, 240, A3, 3) + arc(46, 20, 8, -60, 60, A3, 3) + arc(12, 20, 12, 130, 230, A3, 3) + arc(52, 20, 12, -50, 50, A3, 3)
M["weld_backing_run"] = prep(*G["v"], G["v"][0] + G["v"][1][::-1], p("M 22 46 A 10 8 0 0 0 42 46 Z", A3, A3))
M["weld_new_bead"] = TEE + FIL + badge("plus", 14, 16)
M["weld_define"] = TEE + FIL + badge("pen", 14, 18)
M["weld_convert"] = TEE + FIL + badge("swap", 14, 16)
M["weld_symbol"] = line((6, 56), (22, 34), (58, 34), stroke=INK, w=3.4) + head(6, 56, 234, 8, INK, 3.4) + poly((34, 34), (34, 12), (54, 34), fill=A2, stroke=A3)
M["drawing_weld"] = sheet() + line((16, 46), (25, 35), (47, 35), stroke=INK, w=2.8) + poly((31, 35), (31, 19), (46, 35), fill=A2, stroke=A3)
M["weld_state_tight"] = TEE + FIL + badge("check", 14, 18)
M["weld_state_clash"] = TEE + FIL + badge("x", 14, 18)
M["weld_state_lost_reference"] = TEE + FIL + badge("warn", 15, 17)
M["weld_state_no_mass"] = TEE.replace(P1, GAP).replace(P2, GAP) + poly((38, 26), (54, 42), (38, 42), fill=None, stroke=A3, w=3.2, dash="4 5")


# ==== files, editing, history ===================================================================

PAGE = p("M 12 6 L 38 6 L 52 20 L 52 58 L 12 58 Z", P1) + p("M 38 6 L 38 20 L 52 20", None)
FOLD = p("M 6 14 L 24 14 L 30 21 L 58 21 L 58 52 L 6 52 Z", P2) + rrect(6, 26, 52, 26, 2, P1)
M["folder"] = FOLD
M["joint_folder"] = FOLD + line((26, 45), (38, 33), w=3.4) + c(25, 46, 5, A2) + c(39, 33, 5, A2)
M["weld_folder"] = FOLD + poly((24, 30), (24, 47), (42, 47), fill=A2, stroke=A3)
M["weld_folder_tack"] = FOLD + "".join(poly((x, 34), (x, 46), (x + 11, 46), fill=A2, stroke=A3, w=2.2) for x in (12, 27, 42))
M["feature_group"] = FOLD + rect(16, 32, 12, 12, A2) + rect(36, 32, 12, 12, A1)
M["open"] = p("M 6 12 L 22 12 L 28 19 L 50 19 L 50 28 L 6 28 Z", P2) + poly((6, 52), (16, 28), (60, 28), (50, 52), fill=A1)
M["copy"] = rrect(8, 8, 32, 38, 3, P2) + rrect(22, 18, 34, 40, 3, A1)
M["paste"] = rrect(8, 10, 40, 48, 3, P2) + rrect(19, 5, 18, 10, 3, P1) + rect(24, 26, 32, 32, A1) + thin((31, 36), (49, 36)) + thin((31, 46), (49, 46))
M["delete"] = p("M 14 18 L 50 18 L 46 58 L 18 58 Z", P1) + thin((8, 18), (56, 18), stroke=LINE, w=BOLD) + p("M 24 18 L 24 8 L 40 8 L 40 18", None, INK, 3) + "".join(line((x, 27), (x, 48), w=3) for x in (26, 38))
M["edit"] = pencil(50, 14, 52)
M["rename"] = rrect(5, 20, 54, 24, 4, P1) + line((14, 36), (20, 28), (26, 36), stroke=INK, w=3) + line((40, 10), (40, 54), w=3.4) + line((34, 8), (40, 12), (46, 8), w=3.4) + line((34, 56), (40, 52), (46, 56), w=3.4)
M["eraser"] = poly((22, 54), (6, 38), (36, 8), (58, 28), (32, 54), fill=P1) + poly((20, 24), (36, 8), (58, 28), (42, 44), fill=A2) + thin((20, 56), (58, 56), w=3)
M["import"] = line((10, 38), (10, 56), (54, 56), (54, 38), stroke=INK, w=BOLD) + arrow(32, 6, 32, 42, 11, A3, 5)
M["export"] = line((10, 38), (10, 56), (54, 56), (54, 38), stroke=INK, w=BOLD) + arrow(32, 42, 32, 6, 11, A3, 5)
M["dxf"] = PAGE + p("M 20 48 L 20 34 L 30 34 A 7 7 0 0 1 30 48 Z", None, A3, 3.2) + line((20, 27), (43, 27), w=3.2)
M["svg"] = PAGE + p("M 19 48 C 19 30 44 48 44 30", None, A3, 3.6) + rect(16, 45, 7, 7, A2, INK, 2) + rect(41, 26, 7, 7, A2, INK, 2)
M["params"] = p("M 30 10 C 20 6 20 18 18 32 C 16 50 14 58 6 54", None, A3, 5) + line((10, 26), (28, 26), w=4.4) + thin((36, 30), (56, 52), w=BOLD) + thin((56, 30), (36, 52), w=BOLD)
M["configuration_table"] = rect(6, 10, 52, 44, P1) + rect(6, 10, 52, 12, A2) + rect(6, 33, 52, 10, A1) + thin((24, 10), (24, 54)) + thin((41, 10), (41, 54))
M["filter"] = poly((6, 10), (58, 10), (38, 34), (38, 56), (26, 48), (26, 34), fill=A1)
M["graph"] = thin((8, 6), (8, 56), (58, 56), w=3.4) + line((14, 46), (26, 28), (38, 36), (54, 12)) + corner_dots((26, 28), (38, 36))
M["list"] = "".join(c(12, y, 4, A3, None) + thin((24, y), (56, y), w=BOLD) for y in (14, 32, 50))
M["dots"] = "".join(c(x, 32, 5.4, A3, None) for x in (12, 32, 52))
M["reorder"] = rect(6, 8, 32, 13, P1) + rect(6, 26, 32, 13, A2) + rect(6, 44, 32, 13, P1) + arrow(50, 12, 50, 52, 7, A3, BOLD, True)
M["select"] = poly((14, 6), (14, 50), (25, 40), (33, 57), (41, 53), (33, 37), (48, 36), fill=A1)
M["star"] = star(32, 35, 27, A1)
M["update"] = arc(32, 32, 22, 20, 160) + head(*polar(32, 32, 22, 20), -80, 10) + arc(32, 32, 22, 200, 340) + head(*polar(32, 32, 22, 200), 100, 10)
M["restore"] = arc(34, 32, 22, 200, -100) + head(*polar(34, 32, 22, 200), 280, 10) + line((34, 20), (34, 33), (43, 38), stroke=INK, w=3.6)
M["revert"] = p("M 22 12 L 8 26 L 22 40", None, A3, 5) + p("M 8 26 L 38 26 A 14 14 0 0 1 38 54 L 22 54", None, A3, 5)
M["rollback"] = thin((6, 32), (58, 32), w=3) + c(12, 32, 6, P1) + c(28, 32, 6, P1) + line((42, 8), (42, 56), w=5) + c(55, 32, 4.4, GAP, GUIDE)
M["trace"] = rect(6, 10, 52, 44, P1) + p("M 12 46 L 24 28 L 33 38 L 40 30 L 52 46 Z", P3, None) + p("M 12 46 L 24 28 L 33 38 L 40 30 L 52 46", None, A3, BOLD)
M["canvas"] = rect(6, 10, 52, 44, A1) + c(20, 23, 5, P1) + poly((10, 50), (25, 32), (34, 41), (42, 33), (54, 50), fill=A2)
M["decal"] = box() + face((-8, 12, 5), (8, 12, 5), (8, 12, 19), (-8, 12, 19), fill=A1, stroke=A3) + star(*iso(0, 12, 12), 6.6, A3, A3, 1)
M["camera"] = p("M 6 18 L 20 18 L 25 10 L 39 10 L 44 18 L 58 18 L 58 52 L 6 52 Z", P1) + c(32, 34, 11, A1, A3, BOLD)
M["play"] = poly((16, 8), (54, 32), (16, 56), fill=A2)
M["placeholder"] = rrect(8, 8, 48, 48, 6, P1, GUIDE, THIN, "5 6")
M["agent_chat"] = p("M 6 10 L 58 10 L 58 44 L 30 44 L 18 56 L 18 44 L 6 44 Z", P1) + star(32, 27, 11, A2, A3, 2)
M["fit_section"] = M["section"] + badge("check")
TL = thin((4, 32), (60, 32), w=3)
M["timeline_1d"] = TL + "".join(rect(x, 25, 12, 14, f) for x, f in ((8, P1), (26, A2), (44, P1)))
M["timeline_2d"] = thin((4, 18), (60, 18), w=3) + thin((4, 46), (60, 46), w=3) + rect(8, 11, 22, 14, A2) + rect(36, 11, 16, 14, P1) + rect(20, 39, 26, 14, P1)
M["timeline_play"] = poly((20, 6), (46, 22), (20, 38), fill=A2) + thin((4, 52), (60, 52), w=3) + c(26, 52, 5.4, A3, None)
M["timeline_stop"] = rect(19, 8, 26, 26, A2) + thin((4, 52), (60, 52), w=3) + c(10, 52, 5.4, A3, None)
M["status_error"] = c(32, 32, 25, A1, A3, 3.6) + line((23, 23), (41, 41), w=5) + line((41, 23), (23, 41), w=5)
M["status_warning"] = poly((32, 7), (59, 55), (5, 55), fill=A1, stroke=A3, w=3.6) + line((32, 23), (32, 38), stroke=INK, w=5) + c(32, 46.5, 3, INK, None)
M["status_recovery"] = c(32, 32, 26, A1, A3, 3.2) + p("M 25 14 L 39 14 L 39 25 L 50 25 L 50 39 L 39 39 L 39 50 L 25 50 L 25 39 L 14 39 L 14 25 L 25 25 Z", GAP, A3, THIN)


# ==== drawings ==================================================================================

def on_sheet(body):
    return sheet() + body


VIEW = box(-6, 6, -6, 6, 6, 18)
D = {
    "base_view": rect(20, 20, 24, 24, A1, A3, 3),
    "projected_view": rect(14, 18, 14, 14, A1, A3) + guide((30, 25), (36, 25), dash="1 5") + rect(36, 18, 12, 14, P2) + rect(14, 37, 14, 11, P2),
    "view_pictorial": box(-8, 8, -8, 8, 4, 20, BLUE),
    "view_auxiliary": rect(14, 32, 14, 16, P2) + poly((34, 16), (48, 25), (41, 36), (27, 27), fill=A1, stroke=A3),
    "section_view": rect(16, 28, 32, 19, A1) + "".join(line((x, 46), (x + 12, 29), w=2) for x in (20, 28, 36)) + line((14, 20), (50, 20), w=2.6, dash="7 4 0.1 4"),
    "detail_view": rect(13, 30, 17, 17, P2) + c(28, 32, 5.5, None, A3) + line((32, 28), (35, 26), w=2.2) + c(41, 23, 9, A1, A3, 3) + thin((41, 18), (41, 28)) ,
    "view_break": rect(13, 23, 14, 18, A1) + rect(37, 23, 14, 18, A1) + p("M 30 18 L 33 26 L 30 34 L 33 46", None, A3, 2.6),
    "view_draft": rect(17, 19, 30, 26, None, A3, 3, "5 5") + line((24, 38), (32, 26), (40, 34), stroke=INK, w=2.6),
    "view_flat_pattern": poly((14, 25), (23, 25), (23, 17), (41, 17), (41, 25), (50, 25), (50, 39), (41, 39), (41, 47), (23, 47), (23, 39), (14, 39), fill=A1) + line((23, 25), (41, 25), w=2, dash="3 4") + line((23, 39), (41, 39), w=2, dash="3 4"),
    "align_views": rect(15, 24, 13, 16, P2) + rect(36, 24, 13, 16, A1) + line((12, 32), (52, 32), w=2.6, dash="5 5"),
    "centre_line": rect(17, 22, 30, 20, P2) + line((12, 32), (52, 32), w=3, dash="9 5 0.1 5"),
    "centre_mark": c(32, 32, 12, P2) + line((32, 15), (32, 49), w=3, dash="9 5 6 5") + line((15, 32), (49, 32), w=3, dash="9 5 6 5"),
    "hatch": rect(16, 18, 32, 28, A1) + "".join(line(a, b, w=2.6) for a, b in (((17, 30), (29, 18)), ((17, 42), (41, 18)), ((24, 46), (47, 23)), ((35, 46), (47, 34)))),
    "dimension": thin((16, 20), (16, 46)) + thin((48, 20), (48, 46)) + arrow(18, 32, 46, 32, 6, A3, 3.4, True),
    "dimension_chain": "".join(thin((x, 20), (x, 46)) for x in (15, 32, 49)) + arrow(17, 33, 30, 33, 4.6, A3, 2.8, True) + arrow(34, 33, 47, 33, 4.6, A3, 2.8, True),
    "dimension_suggest": thin((15, 26), (15, 48)) + thin((40, 26), (40, 48)) + arrow(17, 38, 38, 38, 5, A3, 3, True) + star(46, 20, 8, A2, A3, 2),
    "dimension_tidy": arrow(14, 20, 50, 20, 5, A3, 3, True) + arrow(19, 32, 45, 32, 5, A3, 3, True) + arrow(24, 44, 40, 44, 5, A3, 3, True),
    "model_dimensions": box(-7, 4, -4, 7, 4, 15, GREY, (-3, 2)) + arrow(48, 18, 48, 45, 5.4, A3, 3, True),
    "note": "".join(thin((17, y), (x, y), stroke=A3 if i == 0 else INK, w=3) for i, (y, x) in enumerate(((21, 46), (32, 46), (43, 36)))),
    "leader": line((16, 45), (30, 26), (48, 26), w=3) + head(16, 45, 234, 7, A3, 3) + thin((33, 19), (48, 19)),
    "balloon": line((14, 48), (29, 34), w=3) + c(36, 27, 11, A1, A3, 3) + thin((36, 22), (36, 32), w=3),
    "auto_balloon": c(24, 23, 7, A1, A3) + c(42, 23, 7, A1, A3) + line((24, 31), (24, 46), w=2.6) + line((42, 31), (42, 46), w=2.6) + thin((15, 47), (49, 47), w=3),
    "chamfer_note": poly((15, 47), (15, 29), (26, 18), (34, 18), (34, 47), fill=P2) + line((20.5, 23.5), (38, 36), (50, 36), w=2.8),
    "hole_callout": c(23, 38, 8, P2) + line((29, 32), (38, 22), (50, 22), w=2.8) + thin((40, 16), (48, 16)),
    "datum": rect(24, 16, 16, 15, A1, A3) + line((32, 31), (32, 40), w=2.8) + poly((32, 38), (39, 48), (25, 48), fill=A3, stroke=A3, w=1.6),
    "gdt": rect(13, 24, 38, 16, A1, A3, 3) + line((26, 24), (26, 40), w=2.6) + line((39, 24), (39, 40), w=2.6) + c(19.5, 32, 3.2, None, INK, 2.2) + thin((30, 35), (35, 29), w=2.2),
    "surface_texture": line((17, 31), (25, 45), (44, 17), w=3.4) + line((19.5, 35), (31, 35), w=2.6),
    "parts_list": rect(15, 18, 34, 28, A1) + rect(15, 18, 34, 7, A2) + thin((15, 32), (49, 32), w=2) + thin((15, 39), (49, 39), w=2) + thin((25, 18), (25, 46), w=2),
    "parts_renumber": "".join(c(19, y, 4.6, A1, A3, 2.2) + thin((27, y), (36, y)) for y in (20, 32, 44)) + arrow(45, 18, 45, 46, 5.4, A3, 3),
    "edit_table": rect(14, 18, 28, 26, A1) + thin((14, 27), (42, 27), w=2) + thin((24, 18), (24, 44), w=2) + pencil(51, 24, 26),
    "revision": poly((32, 16), (49, 46), (15, 46), fill=A1, stroke=A3, w=3) + thin((32, 27), (32, 38), w=3),
    "revision_table": poly((21, 16), (29, 30), (13, 30), fill=A1, stroke=A3, w=2.4) + rect(15, 34, 34, 13, A1) + thin((15, 40.5), (49, 40.5), w=2) + thin((27, 34), (27, 47), w=2) + thin((35, 22), (49, 22)),
    "revision_tag": p("M 18 36 A 7 7 0 0 1 19 23 A 8 8 0 0 1 33 19 A 7 7 0 0 1 46 25 A 7 7 0 0 1 45 38 A 8 8 0 0 1 32 43 A 8 8 0 0 1 18 36 Z", A1, A3, 3),
    "image": rect(15, 18, 34, 28, A1) + c(24, 26, 3.4, P1, INK, 2) + poly((17, 44), (27, 33), (33, 39), (39, 33), (47, 44), fill=A2, w=2),
    "check": line((19, 33), (28, 42), (46, 21), w=5),
    "issue_revision": poly((24, 17), (35, 37), (13, 37), fill=A1, stroke=A3) + arrow(32, 44, 50, 26, 8, A3, 3.4),
    "update": arc(32, 32, 12, 30, 170, A3, 3.4) + head(*polar(32, 32, 12, 30), -70, 7, A3, 3.4) + arc(32, 32, 12, 210, 350, A3, 3.4) + head(*polar(32, 32, 12, 210), 110, 7, A3, 3.4),
    "replace_model": box(-6, 5, -5, 6, 6, 17, GREY, (-8, -3)) + box(-5, 5, -5, 5, 0, 10, BLUE, (9, 4)),
    "resources": rect(16, 17, 13, 13, A1) + rect(35, 17, 13, 13, P2) + rect(16, 35, 13, 12, P2) + thin((35, 38), (48, 38)) + thin((35, 44), (45, 44)),
    "sheet_sketch": p("M 16 44 C 20 18 36 50 46 22", None, A3, 3.4) + corner_dots((16, 44), (46, 22)),
    "align_annotations": line((20, 15), (20, 49), w=3) + thin((26, 22), (48, 22), w=3.4) + thin((26, 32), (40, 32), w=3.4) + thin((26, 42), (45, 42), w=3.4),
    "space_annotations": thin((16, 18), (40, 18), w=3.4) + thin((16, 32), (40, 32), w=3.4) + thin((16, 46), (40, 46), w=3.4) + arrow(48, 20, 48, 30, 3.6, A3, 2.6, True) + arrow(48, 34, 48, 44, 3.6, A3, 2.6, True),
}
for k, body in D.items():
    M[f"drawing_{k}"] = on_sheet(body)
M["drawing_print"] = rect(16, 6, 32, 18, P1) + rrect(6, 22, 52, 24, 4, P2) + rect(16, 38, 32, 20, A1) + thin((23, 46), (41, 46)) + c(49, 30, 2.4, A3, None)
M["drawing_view_move_to_sheet"] = rect(5, 8, 30, 34, P1) + rect(12, 17, 14, 14, None, INK, 2.2, "3 4") + rect(29, 22, 30, 34, P1) + rect(38, 32, 13, 13, A2)
M["drawing_view_copy_to_sheet"] = rect(5, 8, 30, 34, P1) + rect(12, 16, 13, 13, A2) + rect(29, 22, 30, 34, P1) + rect(38, 32, 13, 13, A2)


# ==== appearance and rendering ==================================================================

BALL = c(32, 32, 24, A1) + p("M 32 8 A 24 24 0 0 1 32 56 C 44 46 44 18 32 8 Z", A2, None) + c(32, 32, 24, None) + ellipse(23, 22, 5, 4, GAP, None)
M["material"] = BALL
M["appearance"] = p("M 32 6 C 16 6 6 18 6 32 C 6 48 18 58 30 58 C 38 58 36 50 34 46 C 32 40 36 38 42 38 L 50 38 C 56 38 58 32 58 28 C 56 14 46 6 32 6 Z", P1) + c(18, 30, 4.6, A1) + c(26, 18, 4.6, A2) + c(41, 17, 4.6, A3) + c(19, 43, 4.6, P3)
M["colored_components"] = box(-13, -1, 1, 13, 0, 14, GREY) + box(1, 13, -13, -1, 0, 14, BLUE) + box(1, 11, 1, 11, -2, 8, (A1, P2, A3), (0, 4))
M["environment_map"] = c(32, 32, 25, A1) + p("M 7 34 C 18 26 24 40 34 34 C 44 28 50 36 57 33 A 25 25 0 0 1 7 34 Z", P2) + c(42, 20, 5, GAP, A3)
FRAME = rrect(6, 12, 52, 40, 4, P1)


def sun(x, y, r, reach, n=8, fill=A1, w=3):
    return c(x, y, r, fill, A3, w) + "".join(line(polar(x, y, r + 4, 360 / n * i), polar(x, y, reach, 360 / n * i), w=w) for i in range(n))


def bulb(x=32, y=26, r=15, fill=A1):
    return p(f"M {num(x - r * .55)} {num(y + r * 1.35)} C {num(x - r * .6)} {num(y + r * .9)} {num(x - r)} {num(y + r * .6)} {num(x - r)} {num(y)} "
             f"A {num(r)} {num(r)} 0 0 1 {num(x + r)} {num(y)} C {num(x + r)} {num(y + r * .6)} {num(x + r * .6)} {num(y + r * .9)} {num(x + r * .55)} {num(y + r * 1.35)} Z", fill) + \
        thin((x - r * .5, y + r * 1.75), (x + r * .5, y + r * 1.75), w=3.4)


RE = {
    "scene": FRAME + box(-8, 8, -8, 8, 4, 18, BLUE),
    "shot": M["camera"],
    "shots_strip": rect(4, 18, 56, 28, P1) + "".join(rect(x, 24, 13, 16, A1 if x != 25.5 else A2) for x in (8, 25.5, 43)),
    "all_shots": rrect(16, 6, 42, 30, 3, P2) + rrect(11, 13, 42, 30, 3, P2) + rrect(6, 20, 42, 32, 3, P1) + poly((20, 27), (36, 36), (20, 45), fill=A2),
    "update_shot": rrect(6, 10, 44, 34, 4, P1) + c(28, 27, 9, A1, A3, 3.4) + badge("turn"),
    "execute": FRAME + poly((24, 20), (44, 32), (24, 44), fill=A2),
    "cancel": FRAME + line((24, 24), (40, 40), w=5) + line((40, 24), (24, 40), w=5),
    "check": FRAME + line((20, 32), (28, 41), (45, 23), w=5),
    "compare": FRAME + p("M 32 12 L 54 12 A 4 4 0 0 1 58 16 L 58 48 A 4 4 0 0 1 54 52 L 32 52 Z", A2) + line((32, 6), (32, 58), w=3.4),
    "results": rect(6, 8, 24, 20, A1) + rect(34, 8, 24, 20, P1) + rect(6, 34, 24, 20, P1) + rect(34, 34, 24, 20, P1) + line((11, 24), (17, 16), (25, 24), w=2.4),
    "image": M["canvas"],
    "export_image": rrect(6, 8, 42, 34, 3, A1) + poly((10, 38), (22, 23), (30, 32), (36, 26), (44, 38), fill=A2) + badge("right", 47, 46),
    "library": "".join(c(x, y, 10, f) for x, y, f in ((18, 18, A1), (46, 18, P2), (18, 46, P2), (46, 46, A2))),
    "appearance": BALL + badge("pen", 48, 46),
    "from_material": rrect(5, 8, 26, 26, 4, P1) + c(18, 21, 8, A1) + c(43, 42, 15, A2) + p("M 12 40 L 12 50 L 22 50", None, A3, 3.6) + head(23, 50, 0, 7, A3, 3.6),
    "paint": p("M 10 10 L 42 10 L 42 26 L 10 26 Z", A2) + p("M 42 18 L 54 18 L 54 34 L 30 34 L 30 40", None, INK, 3.4) + rect(25, 40, 10, 18, P1),
    "pick_up": poly((38, 18), (46, 26), (20, 52), (10, 54), (12, 44), fill=A1) + p("M 34 14 L 50 30", None, INK, 6) + p("M 42 22 L 52 12", None, A3, 9),
    "copy_look": c(22, 22, 15, A1) + p("M 22 7 A 15 15 0 0 1 22 37 C 30 30 30 14 22 7 Z", A2, None) + c(22, 22, 15, None) + c(44, 44, 13, GAP, A3, 3, "5 5"),
    "same_look": c(20, 32, 14, A2) + c(44, 32, 14, A2) + line((27, 28), (37, 28), stroke=GAP, w=3.4) + line((27, 36), (37, 36), stroke=GAP, w=3.4),
    "replace_all": c(18, 18, 12, P2) + c(46, 46, 12, A2) + arc(32, 32, 20, 10, 60, A3, 3.6) + head(*polar(32, 32, 20, 10), -85, 7, A3, 3.6) + arc(32, 32, 20, 190, 240, A3, 3.6) + head(*polar(32, 32, 20, 190), 95, 7, A3, 3.6),
    "environment": p("M 6 40 A 26 26 0 0 1 58 40 Z", A1) + ellipse(32, 40, 26, 9, P2) + sun(32, 25, 5, 5, 0),
    "backdrop": p("M 10 6 L 54 6 L 54 34 C 54 44 58 50 60 56 L 4 56 C 6 50 10 44 10 34 Z", P1) + box(-6, 6, -6, 6, 0, 12, BLUE, (0, 2)),
    "ground": face((-14, -14, 0), (14, -14, 0), (14, 14, 0), (-14, 14, 0), fill=P1) + disc(9, 0, 4, -2, P3, None) + cyl(6, 1, 17, cols=BLUE),
    "sun": sun(32, 32, 11, 25),
    "light_point": bulb(32, 24, 16) + line((6, 24), (9, 24), w=3) + line((55, 24), (58, 24), w=3),
    "light_spot": poly((24, 6), (40, 6), (46, 20), (18, 20), fill=P2) + poly((18, 24), (46, 24), (58, 56), (6, 56), fill=A1, stroke=A3, w=2.4),
    "light_area": rect(10, 6, 44, 12, A2) + "".join(arrow(x, 24, x, 46, 6, A3, 3) for x in (18, 32, 46)) + thin((8, 56), (56, 56), w=3),
    "light_by_highlight": c(26, 38, 20, P2) + ellipse(20, 30, 6, 4.6, GAP, A3) + line((24, 26), (40, 12), w=3, dash="4 5") + sun(48, 12, 5, 11, 8, A1, 2.2),
    "solo_light": bulb(32, 26, 15, A2) + c(32, 28, 27, None, GUIDE, 2.4, "4 5"),
    "lighting_presets": bulb(18, 20, 10) + bulb(46, 20, 10, P1) + thin((8, 56), (56, 56), w=3) + c(18, 56, 4, A3, None),
    "exposure": c(32, 32, 25, P1) + p("M 32 7 A 25 25 0 0 1 32 57 Z", A3) + line((14, 32), (26, 32), stroke=INK, w=3.4) + line((20, 26), (20, 38), stroke=INK, w=3.4) + line((39, 32), (50, 32), stroke=GAP, w=3.4),
    "lens": ellipse(32, 32, 10, 25, A1) + line((4, 20), (30, 20), (60, 32), w=2.6) + line((4, 44), (30, 44), (60, 32), w=2.6),
    "aspect_frame": rect(6, 14, 52, 36, None, GUIDE, THIN, "4 5") + rect(17, 14, 30, 36, A1, A3, 3.4),
    "frame_guides": rect(6, 12, 52, 40, P1) + "".join(line(a, b, w=2.6) for a, b in (((23, 12), (23, 52)), ((41, 12), (41, 52)), ((6, 25), (58, 25)), ((6, 39), (58, 39)))),
    "fit_product": p("M 8 18 L 8 8 L 18 8 M 46 8 L 56 8 L 56 18 M 8 46 L 8 56 L 18 56 M 46 56 L 56 56 L 56 46", None, A3, BOLD) + box(-9, 9, -9, 9, 3, 21, BLUE),
    "output_size": rect(6, 6, 38, 34, A1) + arrow(8, 52, 42, 52, 6, A3, 3.4, True) + arrow(56, 8, 56, 38, 6, A3, 3.4, True),
    "quality": star(16, 44, 11, A2) + star(44, 44, 11, P1) + star(30, 18, 11, A2),
    "transparent_background": rrect(6, 10, 52, 44, 3, GAP) + "".join(rect(x, y, 10, 10, P2, None) for x, y in ((8, 12), (28, 12), (46, 12), (18, 22), (38, 22), (8, 32), (28, 32), (46, 32), (18, 42), (38, 42))) + rrect(6, 10, 52, 44, 3, None) + c(32, 32, 12, A2),
}
for k, body in RE.items():
    M[f"render_{k}"] = body


# ==== flat: one colour ==========================================================================

NAV = 4.8


def fl(*q, w=NAV, dash=None):
    return line(*q, stroke=LINE, w=w, dash=dash)


def fp(d, w=NAV, fill=None, dash=None):
    return p(d, fill, LINE, w, dash)


def fc(x, y, r, w=NAV, fill=None, dash=None):
    return c(x, y, r, fill, LINE, w, dash)


def fdot(x, y, r=4):
    return c(x, y, r, LINE, None)


def fr(x, y, w, h, sw=NAV, fill=None, dash=None, r=3):
    return rrect(x, y, w, h, r, fill, LINE, sw, dash)


def fa(x0, y0, x1, y1, size=10, w=NAV, both=False):
    return arrow(x0, y0, x1, y1, size, LINE, w, both)


def farc(cx, cy, r, a0, a1, w=NAV, ry=None):
    return arc(cx, cy, r, a0, a1, LINE, w, ry)


def fbox(o=(0, 0), k=1.0, w=NAV, hidden=False):
    r, h = 12 * k, 24 * k
    z0 = 12 - h / 2
    e = [((-r, r, z0 + h), (-r, -r, z0 + h), (r, -r, z0 + h), (r, r, z0 + h), (-r, r, z0 + h), (-r, r, z0), (r, r, z0), (r, -r, z0), (r, -r, z0 + h)), ((r, r, z0 + h), (r, r, z0))]
    out = "".join(fl(*(iso(*q, o=o) for q in s), w=w) for s in e)
    if hidden:
        a = iso(-r, -r, z0, o)
        out += "".join(fl(a, iso(*q, o=o), w=w * .7, dash="2 6") for q in ((-r, -r, z0 + h), (r, -r, z0), (-r, r, z0)))
    return out


def slash():
    return line((10, 56), (54, 8), stroke=GAP, w=12) + fl((10, 56), (54, 8))


F["plus"] = fl((32, 10), (32, 54)) + fl((10, 32), (54, 32))
F["close"] = fl((14, 14), (50, 50)) + fl((50, 14), (14, 50))
F["chevron"] = F["disclosure_open"] = fl((14, 24), (32, 42), (50, 24), w=5.6)
F["chevron_right"] = F["disclosure_closed"] = fl((24, 14), (42, 32), (24, 50), w=5.6)
F["eye"] = fp("M 5 32 C 16 12 48 12 59 32 C 48 52 16 52 5 32 Z") + fdot(32, 32, 8)
F["find_kinds"] = fc(27, 27, 18) + fl((41, 41), (56, 56), w=6) + fdot(20, 27, 3) + fdot(28, 27, 3) + fdot(36, 27, 3)
F["zoom"] = fc(27, 27, 18) + fl((41, 41), (56, 56), w=6) + fl((19, 27), (35, 27), w=4) + fl((27, 19), (27, 35), w=4)
F["fit"] = fl((8, 20), (8, 8), (20, 8)) + fl((44, 8), (56, 8), (56, 20)) + fl((56, 44), (56, 56), (44, 56)) + fl((20, 56), (8, 56), (8, 44)) + fr(22, 22, 20, 20)
F["folder"] = fp("M 6 14 L 24 14 L 30 21 L 58 21 L 58 52 L 6 52 Z")
F["grid"] = "".join(fl((x, 8), (x, 56), w=4) + fl((8, x), (56, x), w=4) for x in (16, 32, 48))
F["home"] = fl((6, 32), (32, 8), (58, 32)) + fl((14, 27), (14, 55), (50, 55), (50, 27)) + fl((32, 55), (32, 42))
F["orbit"] = fc(32, 32, 13) + fp("M 10 26 C -4 40 14 50 32 50 C 50 50 68 40 54 26") + head(53, 25, 135, 11, LINE, NAV)
F["pan"] = "".join(fa(32, 32, x, y, 9) for x, y in ((32, 5), (59, 32), (32, 59), (5, 32)))
F["perspective"] = fl((6, 54), (20, 14), (44, 14), (58, 54), (6, 54)) + fl((13, 34), (51, 34), w=3.6) + fl((32, 14), (32, 54), w=3.6)
F["lookat"] = poly((32, 34), (58, 44), (32, 56), (6, 44), fill=None, stroke=LINE, w=NAV) + fa(32, 5, 32, 30, 9)
F["display"] = fr(6, 10, 52, 34) + fl((32, 44), (32, 55)) + fl((20, 55), (44, 55))
F["isolate"] = fbox(k=.62) + "".join(fl(*q, w=4) for q in (((6, 16), (6, 6), (16, 6)), ((48, 6), (58, 6), (58, 16)), ((58, 48), (58, 58), (48, 58)), ((16, 58), (6, 58), (6, 48))))
F["unisolate"] = fbox((0, 0), .55) + fa(16, 16, 5, 5, 8, 4) + fa(48, 16, 59, 5, 8, 4) + fa(16, 48, 5, 59, 8, 4) + fa(48, 48, 59, 59, 8, 4)
F["undo"] = fl((22, 8), (8, 22), (22, 36), w=5.2) + fp("M 8 22 L 38 22 A 16 16 0 0 1 38 54 L 20 54", 5.2)
F["redo"] = fl((42, 8), (56, 22), (42, 36), w=5.2) + fp("M 56 22 L 26 22 A 16 16 0 0 0 26 54 L 44 54", 5.2)
F["refresh"] = farc(32, 32, 23, 20, 160) + head(*polar(32, 32, 23, 20), -80, 11, LINE, NAV) + farc(32, 32, 23, 200, 340) + head(*polar(32, 32, 23, 200), 100, 11, LINE, NAV)
F["reload"] = farc(32, 32, 23, 40, 350) + head(*polar(32, 32, 23, 40), -55, 12, LINE, NAV)
F["reset"] = farc(32, 32, 23, 140, -170) + head(*polar(32, 32, 23, 140), 235, 12, LINE, NAV) + fdot(32, 32, 5)
F["turn_around"] = fp("M 14 54 L 14 26 A 18 18 0 0 1 50 26 L 50 48") + head(50, 52, 270, 12, LINE, NAV)
F["swap"] = fa(8, 22, 56, 22, 11) + fa(56, 42, 8, 42, 11)
F["spin"] = fl((32, 4), (32, 60), dash="6 8", w=4) + farc(32, 32, 26, 130, 410, ry=12) + head(*polar(32, 32, 26, 410, 12), 170, 10, LINE, NAV)
F["save"] = fp("M 8 8 L 44 8 L 56 20 L 56 56 L 8 56 Z") + fl((19, 8), (19, 23), (41, 23), (41, 8), w=4) + fl((18, 56), (18, 38), (46, 38), (46, 56), w=4)
F["stop"] = rrect(13, 13, 38, 38, 4, LINE, None)
F["import_tray"] = fl((8, 38), (8, 56), (56, 56), (56, 38)) + fa(32, 6, 32, 42, 12)
F["export_tray"] = fl((8, 38), (8, 56), (56, 56), (56, 38)) + fa(32, 42, 32, 6, 12)
F["link"] = fp("M 28 18 L 36 10 A 12.7 12.7 0 0 1 54 28 L 46 36") + fp("M 36 46 L 28 54 A 12.7 12.7 0 0 1 10 36 L 18 28") + fl((24, 40), (40, 24))
F["link_broken"] = fp("M 30 16 L 36 10 A 12.7 12.7 0 0 1 54 28 L 48 34") + fp("M 34 48 L 28 54 A 12.7 12.7 0 0 1 10 36 L 16 30") + fl((16, 8), (20, 18), w=4) + fl((8, 18), (17, 21), w=4) + fl((48, 56), (44, 46), w=4) + fl((56, 46), (47, 43), w=4)
F["agent_link"] = fr(10, 22, 44, 30, r=8) + fdot(23, 37, 4) + fdot(41, 37, 4) + fl((32, 22), (32, 10)) + fdot(32, 9, 5)
F["assistant"] = fp("M 30 8 C 32 26 38 32 56 34 C 38 36 32 42 30 60 C 28 42 22 36 4 34 C 22 32 28 26 30 8 Z", 4.2) + fl((52, 5), (52, 19), w=4) + fl((45, 12), (59, 12), w=4)
F["help"] = fc(32, 32, 26) + fp("M 24 25 A 8 8 0 1 1 35 32 C 32 34 32 35 32 38") + fdot(32, 47, 3.4)
F["bug_report"] = ellipse(32, 38, 14, 18, None, LINE, NAV) + fl((32, 22), (32, 55), w=3.6) + "".join(fl(a, b, w=4) for a, b in (((18, 32), (6, 24)), ((46, 32), (58, 24)), ((18, 42), (5, 42)), ((46, 42), (59, 42)), ((20, 50), (9, 58)), ((44, 50), (55, 58)), ((25, 20), (20, 7)), ((39, 20), (44, 7))))
F["briefcase"] = fr(6, 20, 52, 34) + fl((22, 20), (22, 10), (42, 10), (42, 20)) + fl((6, 35), (58, 35), w=3.8)
F["document_browser"] = fr(6, 8, 52, 48) + fl((24, 8), (24, 56), w=4) + fl((11, 20), (18, 20), w=4) + fl((11, 30), (18, 30), w=4) + fl((11, 40), (18, 40), w=4)
F["discord"] = fp("M 8 10 L 56 10 L 56 42 L 34 42 L 20 56 L 20 42 L 8 42 Z") + fdot(22, 26) + fdot(32, 26) + fdot(42, 26)
F["kofi"] = fp("M 8 18 L 44 18 L 44 38 A 14 14 0 0 1 30 52 L 22 52 A 14 14 0 0 1 8 38 Z") + fp("M 44 24 A 9 9 0 0 1 44 41") + fl((20, 5), (20, 11), w=4) + fl((32, 5), (32, 11), w=4)
F["send"] = fp("M 6 10 L 58 32 L 6 54 L 14 32 Z") + fl((14, 32), (34, 32))
F["shield"] = fp("M 32 6 L 55 14 L 55 30 C 55 46 44 54 32 59 C 20 54 9 46 9 30 L 9 14 Z")
F["moon"] = fp("M 54 38 A 25 25 0 1 1 26 9 A 20 20 0 0 0 54 38 Z")
F["sort_by"] = fa(16, 8, 16, 54, 9) + fl((32, 14), (58, 14)) + fl((32, 32), (51, 32)) + fl((32, 50), (44, 50))
F["status_pin"] = fp("M 20 8 L 44 8 L 41 26 L 50 37 L 14 37 L 23 26 Z") + fl((32, 37), (32, 59))
F["suppress"] = fc(32, 32, 25) + fl((15, 15), (49, 49))
F["review_mark"] = fp("M 8 8 L 56 8 L 56 44 L 34 44 L 22 56 L 22 44 L 8 44 Z") + fl((21, 26), (29, 34), (44, 18))
F["ambient_occlusion"] = fl((8, 8), (8, 56), (56, 56)) + fdot(17, 47, 5) + fdot(29, 47, 3.6) + fdot(17, 35, 3.6) + fdot(40, 47, 2.4) + fdot(17, 24, 2.4) + fdot(28, 36, 2.4)
F["ground_shadow"] = fc(32, 24, 17) + p("M 8 52 A 24 6 0 1 0 56 52 A 24 6 0 1 0 8 52 Z", LINE, None)
F["window_here"] = fr(6, 10, 52, 44) + fl((6, 22), (58, 22), w=4) + fdot(32, 38, 6)
F["window_other"] = fr(6, 8, 36, 32) + p("M 24 22 L 58 22 L 58 56 L 24 56 Z", GAP, GAP, 11) + fr(24, 24, 34, 32) + fl((24, 34), (58, 34), w=4)
PW = fr(6, 10, 52, 44)
F["panel_dock_left"] = PW + rect(9, 13, 15, 38, LINE, None)
F["panel_dock_right"] = PW + rect(40, 13, 15, 38, LINE, None)
F["panel_dock_bottom"] = PW + rect(9, 36, 46, 15, LINE, None)
F["panel_float"] = PW + rect(26, 25, 22, 18, LINE, None)
F["panel_popout"] = fl((28, 12), (8, 12), (8, 56), (52, 56), (52, 36)) + fa(28, 36, 56, 8, 12)
F["panel_reset_height"] = fl((8, 8), (56, 8)) + fl((8, 56), (56, 56)) + fa(32, 16, 32, 48, 9, NAV, True)
F["settings"] = gear(32, 32, 27, 20, 8, 8, None, LINE, NAV)
F["nav_settings"] = "".join(fl((8, y), (56, y)) + c(x, y, 10, GAP, None) + fc(x, y, 6) for y, x in ((14, 42), (32, 20), (50, 36)))
F["drag_assembly"] = rrect(22, 5, 20, 15, 2, LINE, LINE, 3) + fl((32, 20), (32, 30), w=4) + fl((14, 40), (14, 30), (50, 30), (50, 40), w=4) + rrect(4, 42, 20, 15, 2, LINE, LINE, 3) + rrect(40, 42, 20, 15, 2, LINE, LINE, 3)
F["drag_subassembly"] = fr(22, 5, 20, 15, 4, r=2) + fl((32, 20), (32, 30), w=4) + fl((14, 40), (14, 30), (50, 30), (50, 40), w=4) + rrect(4, 42, 20, 15, 2, LINE, LINE, 3) + fr(40, 42, 20, 15, 4, r=2)
F["drag_joint"] = fc(14, 50, 8) + fc(50, 14, 8) + fl((20, 44), (44, 20), w=5.4)
F["drag_none"] = fr(22, 5, 20, 15, 4, r=2) + fl((32, 20), (32, 30), w=4) + fl((14, 40), (14, 30), (50, 30), (50, 40), w=4) + fr(4, 42, 20, 15, 4, r=2) + fr(40, 42, 20, 15, 4, r=2) + slash()
F["style"] = fbox()
F["style_shaded"] = face((-12, 12, 24), (12, 12, 24), (12, 12, 0), (-12, 12, 0), fill=LINE, stroke=None) + fbox()
F["style_wireframe"] = fbox(w=3.6) + "".join(fl(iso(-12, -12, 0), iso(*q), w=3.6) for q in ((-12, -12, 24), (12, -12, 0), (-12, 12, 0)))
F["style_hidden_edges"] = fbox(hidden=True)
F["style_translucent"] = fr(6, 6, 36, 36) + fr(22, 22, 36, 36) + "".join(fl(a, b, w=3) for a, b in (((24, 32), (32, 24)), ((24, 40), (40, 24)), ((32, 40), (40, 32))))
ARR = p("M 36 34 L 36 59 L 42.5 53.5 L 47 62 L 52 59.5 L 47.5 51 L 56 50 Z", GAP, GAP, 8) + p("M 36 34 L 36 59 L 42.5 53.5 L 47 62 L 52 59.5 L 47.5 51 L 56 50 Z", LINE, None)
F["select_bodies"] = fbox((-4, -6), .85, 4.2) + ARR
F["select_components"] = fbox((-14, 4), .48, 4) + fbox((10, -16), .48, 4) + ARR
F["select_parts"] = fp("M 7 24 L 22 24 A 7 7 0 1 1 34 24 L 48 24 L 48 34 M 7 24 L 7 54 L 30 54", 4.2) + ARR
F["select_faces_edges"] = poly((6, 22), (30, 8), (54, 22), (30, 36), fill=LINE, stroke=LINE, w=4) + fl((6, 22), (6, 44), (28, 57), w=4) + ARR
F["select_features"] = fr(6, 24, 34, 28, 4.2) + fr(14, 8, 18, 16, 4.2) + ARR
F["select_sketch"] = fp("M 6 46 C 12 4 30 46 52 10", 4.4) + fdot(6, 46, 5) + fdot(52, 10, 5) + ARR
F["settings_keyboard"] = fr(4, 14, 56, 36) + "".join(fdot(x, y, 2.8) for y in (24, 33) for x in (15, 26, 38, 49)) + fl((20, 42), (44, 42), w=4)
F["settings_monitor"] = F["display"]
F["settings_mouse"] = rrect(15, 5, 34, 54, 17, None, LINE, NAV) + fl((32, 15), (32, 25))
F["settings_palette"] = fp("M 32 6 C 16 6 6 18 6 32 C 6 48 18 58 30 58 C 38 58 36 50 34 46 C 32 40 36 38 42 38 L 50 38 C 56 38 58 32 58 28 C 56 14 46 6 32 6 Z", 4.4) + fdot(18, 31) + fdot(26, 19) + fdot(42, 19)
F["settings_plug"] = fl((22, 5), (22, 18)) + fl((42, 5), (42, 18)) + fp("M 12 18 L 52 18 L 52 28 A 20 17 0 0 1 12 28 Z") + fl((32, 46), (32, 59))
F["settings_profile"] = fc(32, 20, 12) + fp("M 8 57 C 8 34 56 34 56 57")
F["prefs_general"] = F["nav_settings"]
F["prefs_appearance"] = F["settings_palette"]
F["prefs_shortcuts"] = F["settings_keyboard"]
F["prefs_graphics"] = F["display"]
F["prefs_plugins"] = F["settings_plug"]
F["prefs_assistant"] = F["assistant"]
F["prefs_design"] = F["style"]
F["prefs_layout"] = fr(6, 8, 52, 48) + fl((24, 8), (24, 56), w=4) + fl((24, 32), (58, 32), w=4)
F["prefs_navigation"] = F["orbit"]
F["prefs_mouse3d"] = ellipse(32, 48, 25, 9, None, LINE, NAV) + fp("M 18 40 L 18 20 A 14 7 0 0 1 46 20 L 46 40") + farc(32, 20, 14, 180, 360, 4, ry=7)
F["prefs_pen"] = p(pts([(48, 6), (58, 16), (22, 52), (8, 56), (12, 42)], True), None, LINE, NAV) + fl((40, 14), (50, 24), w=4)
F["prefs_sketch"] = fl((10, 54), (10, 12), (34, 12)) + fp("M 34 12 A 21 21 0 0 1 34 54 L 10 54") + fdot(10, 12, 5) + fdot(10, 54, 5)
F["prefs_tools"] = fp("M 40 8 A 14 14 0 0 0 28 26 L 8 46 A 7 7 0 0 0 18 56 L 38 36 A 14 14 0 0 0 56 24 L 47 28 L 37 27 L 36 17 Z", 4.4)

# welds in one colour
FT = fl((4, 52), (60, 52)) + fl((30, 6), (30, 52))


def face_shape(d):
    return fl((10, 10), (10, 54), (54, 54)) + fp(d, 4)


F["weld_face_flat"] = face_shape("M 10 18 L 46 54")
F["weld_face_convex"] = face_shape("M 10 18 C 34 18 46 30 46 54")
F["weld_face_concave"] = face_shape("M 10 18 C 12 40 24 52 46 54")
F["weld_face_blended"] = face_shape("M 10 14 C 10 32 14 36 24 42 C 32 47 38 54 50 54") + fdot(24, 42, 4.4)
F["weld_tint_concave"] = fl((10, 10), (10, 54), (54, 54)) + p("M 10 18 C 12 40 24 52 46 54 L 10 54 Z", LINE, LINE, 3)
F["weld_both_sides"] = fl((32, 6), (32, 44)) + fl((4, 48), (60, 48)) + p("M 35 26 L 35 45 L 54 45 Z", LINE, LINE, 2) + p("M 29 26 L 29 45 L 10 45 Z", LINE, LINE, 2)
F["weld_flip_side"] = fl((32, 14), (32, 50)) + fl((6, 52), (58, 52)) + p("M 36 30 L 36 48 L 54 48 Z", LINE, LINE, 2) + p("M 28 30 L 28 48 L 10 48 Z", None, LINE, 3.4) + fp("M 46 18 C 40 4 24 4 18 18", 4) + head(17, 20, 250, 8, LINE, 4)
F["weld_corner_mitre"] = fl((8, 56), (8, 8), (56, 8)) + fl((26, 56), (26, 26), (56, 26)) + fl((8, 8), (26, 26), w=4)
F["weld_corner_wrap"] = fl((26, 56), (26, 26), (56, 26)) + fp("M 8 56 L 8 26 A 18 18 0 0 1 26 8 L 56 8")
F["weld_end_square"] = fl((4, 18), (50, 18), (50, 46), (4, 46))
F["weld_end_rounded"] = fp("M 4 18 L 40 18 A 14 14 0 0 1 40 46 L 4 46")
F["weld_end_tapered"] = fl((4, 18), (30, 18), (58, 32), (30, 46), (4, 46))
F["weld_extent_chain"] = fl((4, 32), (60, 32), w=3.6) + "".join(rect(x, y, 13, 10, LINE, None) for x in (6, 26, 46) for y in (18, 36))
F["weld_extent_staggered"] = fl((4, 32), (60, 32), w=3.6) + "".join(rect(x, y, 13, 10, LINE, None) for x, y in ((6, 18), (20, 36), (34, 18), (47, 36)))
F["weld_tangent_chain"] = fp("M 6 54 L 6 32 A 22 22 0 0 1 28 10 L 58 10", 8) + p("M 6 54 L 6 32 A 22 22 0 0 1 28 10 L 58 10", None, GAP, 2)
FLAG = fl((6, 56), (24, 38), (60, 38))
F["weld_flag_all_around"] = FLAG + c(24, 38, 12, GAP, None) + fc(24, 38, 9)
F["weld_flag_field"] = FLAG + fl((24, 38), (24, 6)) + p("M 24 6 L 48 14 L 24 23 Z", LINE, LINE, 3)
F["weld_flag_tack"] = FLAG + fl((36, 12), (54, 12)) + fl((45, 12), (45, 29))
F["weld_show_section"] = fl((4, 48), (60, 48)) + fl((20, 6), (20, 48)) + p("M 23 16 L 23 45 L 52 45 Z", None, LINE, 4) + fl((24, 34), (33, 43), w=3) + fl((26, 24), (43, 43), w=3)
F["weld_show_passes"] = fl((8, 8), (8, 56), (56, 56)) + fc(17, 47, 6, 3.6) + fc(17, 33, 6, 3.6) + fc(31, 47, 6, 3.6) + fc(17, 20, 5, 3.6) + fc(30, 33, 5, 3.6) + fc(44, 47, 5, 3.6)
F["weld_show_penetration"] = fl((4, 24), (20, 24)) + fl((44, 24), (60, 24)) + fp("M 20 24 C 22 50 28 56 32 56 C 36 56 42 50 44 24") + fa(32, 8, 32, 42, 9)


# ==== workspaces and small variants =============================================================

W = {
    "ws_design": box(cols=BLUE),
    "ws_drawing": sheet(6, 8, 52, 48) + rect(14, 18, 18, 18, A2) + thin((39, 18), (50, 18)) + thin((39, 27), (50, 27)) + rect(34, 42, 24, 14, P2),
    "ws_render": BALL,
    "ws_animate": c(32, 32, 26, A1) + poly((25, 19), (46, 32), (25, 45), fill=A3),
}
SM_ICONS = {
    "window_here": rrect(6, 10, 52, 44, 3, P1, INK, 4.6) + c(32, 34, 9, A2, None),
    "window_other": rrect(5, 8, 36, 32, 3, P1, INK, 4.6) + rrect(24, 24, 35, 32, 3, A1, INK, 4.6),
    "joint": c(19, 45, 13, P1, INK, 4) + c(45, 19, 13, A1, INK, 4) + line((19, 45), (45, 19), w=6),
    "component": box(z0=0, z1=24, cols=BLUE),
    "interference": rect(6, 6, 34, 34, P1, INK, 4) + rect(24, 24, 34, 34, P2, INK, 4) + rect(24, 24, 16, 16, A2, INK, 4),
    "pattern": "".join(rect(x, y, 20, 20, A2 if (x, y) == (7, 7) else A1, INK, 4) for x in (7, 37) for y in (7, 37)),
    "section": rect(8, 8, 48, 48, A1, INK, 4) + line((10, 36), (36, 10), w=5) + line((26, 54), (54, 26), w=5),
    "curvature_comb": p("M 6 54 C 20 54 22 40 32 40 C 42 40 44 54 58 54", None, INK, 5) + "".join(line(a, b, w=4) for a, b in (((16, 50), (10, 32)), ((32, 40), (32, 8)), ((48, 50), (54, 32)))) + p("M 10 32 L 32 8 L 54 32", None, A3, 4),
    "iso_analysis": c(32, 32, 25, A1, INK, 4) + ellipse(32, 32, 10, 25, None, A3, 4) + line((7, 32), (57, 32), w=4),
}
SM_ICONS["as_built"] = SM_ICONS["joint"] + badge("check", 48, 48)


def main():
    args = sys.argv[1:]
    here = Path(args.pop(0)) if args and Path(args[0]).is_dir() else Path(__file__).resolve().parents[2]
    missing = []
    for family, drawings in (("model", M), ("flat", F), ("workspace", W), ("small", SM_ICONS)):
        folder = here / "svg" / family
        wanted = {f.stem for f in folder.glob("*.svg")}
        missing += [f"{family}/{n}" for n in sorted(wanted - set(drawings))]
        for name, body in drawings.items():
            if args and name not in args:
                continue
            if name in wanted or name in args:
                (folder / f"{name}.svg").write_text(svg(body), encoding="utf-8")
            else:
                print(f"{family}/{name}: there is no such icon id")
    if missing:
        sys.exit("no drawing for: " + ", ".join(missing))


if __name__ == "__main__":
    main()
