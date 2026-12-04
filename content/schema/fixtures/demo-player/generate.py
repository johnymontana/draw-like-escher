#!/usr/bin/env python3
"""Writes the demonstration player's fixture demonstrations (I-demo-player).

Run from anywhere: python3 generate.py. Standard library only; the output is deterministic.

- marks/taper.demo.json: a small demonstration authored stroke by stroke: tapers, the common
  stop-and-flick hook beside them, a pressure ramp, side-of-lead tone and a few hatching strokes,
  with captions, a gaze track and five stills.
- marks/hatching.demo.json: a hatching patch of exactly 300 strokes in three crossing layers,
  the stroke budget of ADR-lesson-format-2, for measuring the player's frame times.
- looking/looking.demo.json: a cup drawn as a backdrop on the left and a sheet on the right,
  with a gaze ring that hops between them, goes off the plate at the end, and highlights that
  light the side being checked. Its lesson (written by hand, not by this script)
  opens the second step at the second still.

These are synthetic strokes for testing the player. They are not drawn by an illustrator and
are not part of the shipped curriculum.
"""
import json
import math
import random
from pathlib import Path

HERE = Path(__file__).resolve().parent / "marks"
LOOKING = Path(__file__).resolve().parent / "looking"


def r1(v):
    return round(v, 1)


def r2(v):
    return round(v, 2)


def line(a, b, n, pressure, bow=0.0):
    """n points from a to b, bowed sideways by `bow`, with pressure(t) for t in 0..1."""
    (x0, y0), (x1, y1) = a, b
    dx, dy = x1 - x0, y1 - y0
    length = math.hypot(dx, dy)
    nx, ny = -dy / length, dx / length
    out = []
    for i in range(n):
        t = i / (n - 1)
        off = bow * 4 * t * (1 - t)
        out.append([r1(x0 + dx * t + nx * off), r1(y0 + dy * t + ny * off), r2(pressure(t))])
    return out


def taper(t):
    # A quick press, a steady pull and a lift-off: pressure falls to nothing at the end.
    press = min(1.0, t / 0.12)
    lift = 1.0 if t < 0.45 else max(0.0, 1 - (t - 0.45) / 0.55) ** 0.8
    return 0.15 + 0.75 * press * lift if t < 0.999 else 0.0


def stroke(start, duration, tone, width, points, caption=None, lead=None):
    s = {"start_ms": start, "duration_ms": duration, "tone": tone, "width": width}
    if lead:
        s["lead"] = lead
    if caption:
        s["caption"] = caption
    s["points"] = points
    return s


def taper_demo():
    strokes = []
    t = 0
    # Two tapers, pulled left to right.
    for k, (caption, dur) in enumerate(
        [
            ("Press, then pull: the line starts firm.", 700),
            ("Let the pencil rise as it travels, so the line thins away to nothing.", 900),
        ]
    ):
        y = 40 + 26 * k
        strokes.append(stroke(t, dur, 0.55, [0.3, 2.2], line((30, y), (190, y - 6), 22, taper, 2.5), caption))
        t += dur + 400
    # The common error: a stop, then a flick back that leaves a hook.
    y = 104
    body = line((30, y), (170, y - 4), 18, lambda u: 0.75)
    strokes.append(stroke(t, 650, 0.55, [0.3, 2.2], body, "The common error: stopping hard at the end."))
    t += 650 + 120
    hook = line((170, y - 4), (182, y - 16), 6, lambda u: 0.75 * (1 - u) + 0.05, -1.5)
    strokes.append(stroke(t, 160, 0.55, [0.3, 2.2], hook, "Then flicking away leaves a hook. Let it rise instead."))
    t += 160 + 500
    # A pressure ramp: light to firm.
    ramp = line((30, 150), (190, 146), 24, lambda u: 0.08 + 0.92 * u if u < 0.999 else 0.0, 1.5)
    strokes.append(stroke(t, 1400, 0.75, [0.3, 2.6], ramp, "A pressure ramp: lean in gradually and the line darkens with it."))
    t += 1400 + 500
    # Side of the lead: three overlapping soft bands.
    for k in range(3):
        y = 186 + 9 * k
        band = line((30, y), (190, y - 3), 16, lambda u: 0.0 if u in (0.0, 1.0) else 0.55, 1.0)
        cap = "Lay the pencil nearly flat: the side of the lead makes a soft, wide band." if k == 0 else None
        strokes.append(stroke(t, 600, 0.3, [2.0, 9.0], band, cap, "side"))
        t += 600 + 150
    t += 350
    # A few parallel hatching strokes on the right, at an even rhythm.
    for k in range(8):
        x = 236 + 16 * k
        h = line((x, 200), (x + 34, 120), 12, taper, 1.2)
        cap = "Parallel hatching: the same pull, again and again, evenly spaced." if k == 0 else None
        strokes.append(stroke(t, 320, 0.5, [0.3, 1.8], h, cap))
        t += 320 + 140
    end = max(s["start_ms"] + s["duration_ms"] for s in strokes)
    gaze = []
    # Gaze hops between the subject (top right) and the stroke being drawn.
    for s in strokes:
        if s.get("caption"):
            x, y, _ = s["points"][0]
            gaze.append({"at_ms": s["start_ms"], "x": x, "y": y})
    gaze.insert(1, {"at_ms": gaze[0]["at_ms"] + 350, "x": 330.0, "y": 40.0})
    gaze = sorted({g["at_ms"]: g for g in gaze}.values(), key=lambda g: g["at_ms"])
    stills = [
        {"at_ms": strokes[1]["start_ms"] + strokes[1]["duration_ms"], "text": "Two tapers: each starts firm and thins away to nothing as the pencil rises."},
        {"at_ms": strokes[3]["start_ms"] + strokes[3]["duration_ms"], "text": "Beside them, the common error: a hard stop and a flick leave a hook at the end."},
        {"at_ms": strokes[4]["start_ms"] + strokes[4]["duration_ms"], "text": "A pressure ramp darkens steadily from light to firm."},
        {"at_ms": strokes[7]["start_ms"] + strokes[7]["duration_ms"], "text": "With the pencil nearly flat, the side of the lead lays soft, wide bands."},
        {"at_ms": end, "text": "Finished: even, parallel hatching strokes, each a taper pulled the same way."},
    ]
    return {
        "kind": "strokes",
        "title": "Tapers, pressure and the side of the lead",
        "plate": {"width": 400, "height": 240},
        "strokes": strokes,
        "stills": stills,
        "gaze": gaze,
    }


def chord(base, d, lo, hi):
    t0, t1 = -1e4, 1e4
    for p, dd, l, h in ((base[0], d[0], lo[0], hi[0]), (base[1], d[1], lo[1], hi[1])):
        if abs(dd) > 1e-6:
            a0, a1 = (l - p) / dd, (h - p) / dd
            t0, t1 = max(t0, min(a0, a1)), min(t1, max(a0, a1))
        elif p < l or p > h:
            return 0.0, 0.0
    return t0, t1


def hatching_demo(count=300):
    rng = random.Random(7)
    x0, y0, w, h = 10.0, 10.0, 380.0, 220.0
    layers = [(-58.0, 1.0, 0.55), (-14.0, 0.66, 0.28), (32.0, 0.33, 0.17)]
    out = []
    assigned = 0
    for li, (angle, cover, share) in enumerate(layers):
        target = count - assigned if li == len(layers) - 1 else round(count * share)
        assigned += target
        a = math.radians(angle)
        d = (math.cos(a), math.sin(a))
        n = (-d[1], d[0])
        rx1 = x0 + w * cover

        def rows(spacing):
            corners = [(x0, y0), (rx1, y0), (x0, y0 + h), (rx1, y0 + h)]
            proj = [c[0] * n[0] + c[1] * n[1] for c in corners]
            row_rng = random.Random(7 + li)
            layer = []
            c = min(proj) + spacing * 0.5
            while c < max(proj):
                base = (n[0] * c, n[1] * c)
                t0, t1 = chord(base, d, (x0, y0), (rx1, y0 + h))
                t = t0 + row_rng.uniform(-30, 0)
                while t < t1 - 14:
                    length = row_rng.uniform(55, 85)
                    s, e = max(t, t0), min(t + length, t1)
                    if e - s > 16:
                        layer.append(((base[0] + d[0] * s, base[1] + d[1] * s), e - s))
                    t += length + row_rng.uniform(-6, 4)
                c += spacing
            return layer

        lo, hi = 0.2, 200.0
        for _ in range(40):
            mid = (lo + hi) / 2
            if len(rows(mid)) >= target:
                lo = mid
            else:
                hi = mid
        layer = rows(lo)
        surplus = len(layer) - target
        for k in reversed(range(surplus)):
            del layer[k * len(layer) // max(surplus, 1)]
        for (sx, sy), length in layer:
            end = (sx + d[0] * length, sy + d[1] * length)
            strength = rng.uniform(0.75, 1.0)
            pts = line((sx, sy), end, 8, lambda u: taper(u) * strength, rng.uniform(-2, 2))
            for p in pts:
                p[0] = r1(min(max(p[0], 0.0), 400.0))
                p[1] = r1(min(max(p[1], 0.0), 240.0))
            out.append(pts)
    strokes = []
    for i, pts in enumerate(out):
        caption = None
        if i == 0:
            caption = "The first layer: light, even strokes in one direction."
        elif i == round(count * 0.55):
            caption = "A second layer crosses the first over the left two thirds."
        elif i == round(count * 0.83):
            caption = "A third layer crosses both over the left third."
        strokes.append(stroke(i * 150, 120, 0.45, [0.3, 1.7], pts, caption))
    end = strokes[-1]["start_ms"] + strokes[-1]["duration_ms"]
    fractions = [
        (0.15, "The first layer begins: light, even strokes in one direction, each lifting off."),
        (0.35, "Keep the spacing even and let every stroke taper as the pencil rises."),
        (0.55, "The first layer is complete: one light, even grey."),
        (0.72, "A second layer crosses the first over the left two thirds."),
        (0.9, "A third layer crosses both over the left third."),
        (1.0, "Finished: three values from one pressure, made by layering alone."),
    ]
    stills = []
    for f, text in fractions:
        k = max(1, round(count * f))
        at = strokes[k - 1]["start_ms"] + strokes[k - 1]["duration_ms"]
        stills.append({"at_ms": at, "text": text})
    assert len(strokes) == count
    return {
        "kind": "strokes",
        "title": "Hatching in three layers",
        "plate": {"width": 400, "height": 240},
        "strokes": strokes,
        "stills": stills,
    }


def looking_demo():
    def even(t):
        return 0.0 if t in (0.0, 1.0) else 0.6

    def faint(a, b, n=8, tone=0.18, bow=0.0):
        return {"tone": tone, "width": [0.3, 1.2], "points": line(a, b, n, lambda t: 0.8, bow)}

    # The cup the illustrator looks at, on the left, and the edge of the sheet, on the right:
    # on the plate from the start, never drawn and never counted as strokes.
    backdrop = [
        faint((60, 60), (150, 60), 10, 0.3, -14),
        faint((60, 60), (150, 60), 10, 0.3, 14),
        faint((60, 60), (72, 172), 12, 0.3),
        faint((150, 60), (138, 172), 12, 0.3),
        faint((72, 172), (138, 172), 10, 0.3, 8),
        faint((150, 82), (148, 142), 12, 0.3, -26),
        faint((220, 20), (380, 20)),
        faint((380, 20), (380, 200)),
        faint((380, 200), (220, 200)),
        faint((220, 200), (220, 20)),
    ]

    def dot(x, y):
        return line((x - 1.5, y - 1.5), (x + 1.5, y + 1.5), 4, lambda t: 0.9)

    strokes = []
    gaze = []
    t = 600
    steps = [
        ((60, 60), (250, 60), "Look at the top left of the rim, then dot it on your page.", dot(250, 60), 300),
        ((72, 172), (262, 170), "Look at the bottom left corner, then dot it.", dot(262, 170), 300),
        ((150, 60), (340, 60), "Look at the top right of the rim, then dot it.", dot(340, 60), 300),
    ]
    for subject, page, caption, pts, dur in steps:
        gaze.append({"at_ms": t, "x": float(subject[0]), "y": float(subject[1])})
        t += 700
        gaze.append({"at_ms": t, "x": float(page[0]), "y": float(page[1])})
        strokes.append(stroke(t, dur, 0.85, [2.0, 3.0], pts, caption))
        t += dur + 300
    side_start = t
    gaze.append({"at_ms": t, "x": 150.0, "y": 60.0})
    t += 700
    gaze.append({"at_ms": t, "x": 340.0, "y": 60.0})
    strokes.append(stroke(t, 800, 0.35, [0.4, 1.6], line((340, 60), (328, 170), 14, even),
                          "Draw the right side lightly, from the top dot down."))
    t += 800 + 500
    check_start = t
    strokes.append(stroke(t, 700, 0.18, [0.3, 0.9], line((340, 60), (340, 170), 12, even),
                          "Check its lean against a light vertical line from the top dot."))
    t += 700 + 400
    check_end = t
    gaze.append({"at_ms": check_end, "x": 334.0, "y": 115.0})
    strokes.append(stroke(t, 800, 0.7, [0.6, 2.0], line((340, 60), (328, 170), 14, even),
                          "It leans in as the cup's side does, so go over it firmly."))
    t += 800
    end = t
    gaze.append({"at_ms": end, "x": None, "y": None})
    gaze = [g if g["x"] is not None else {"at_ms": g["at_ms"]} for g in gaze]
    highlights = [
        {"from_ms": side_start, "until_ms": check_end, "width": 12,
         "points": [[150, 60], [138, 172]]},
        {"from_ms": check_start, "until_ms": check_end, "width": 12,
         "points": [[340, 60], [328, 170]]},
    ]
    s = strokes
    stills = [
        {"at_ms": s[2]["start_ms"] + s[2]["duration_ms"], "text": "Three dots on the page: the top left of the rim, the bottom left corner and the top right of the rim, each placed after looking at the cup."},
        {"at_ms": s[3]["start_ms"] + s[3]["duration_ms"], "text": "The right side is drawn lightly from the top dot down, after looking at the cup's right side, which is lit."},
        {"at_ms": s[4]["start_ms"] + s[4]["duration_ms"], "text": "A light vertical line from the top dot shows the drawn side leaning in, as the lit side of the cup does."},
        {"at_ms": end - 1, "text": "The side is gone over firmly. The eye rests on the drawn line."},
        {"at_ms": end, "text": "Finished: three dots and one checked side. The illustrator looks away from both to see the whole page."},
    ]
    return {
        "kind": "strokes",
        "title": "Look, dot, check",
        "plate": {"width": 400, "height": 220},
        "strokes": strokes,
        "stills": stills,
        "gaze": gaze,
        "backdrop": backdrop,
        "highlights": highlights,
        "captions": [
            {"at_ms": 0, "text": "Left, a cup; right, your page. Look at the cup before each mark."},
        ],
    }


def write(name, demo, folder=HERE):
    (folder / name).write_text(json.dumps(demo, indent=1) + "\n")


if __name__ == "__main__":
    HERE.mkdir(exist_ok=True)
    write("taper.demo.json", taper_demo())
    write("hatching.demo.json", hatching_demo())
    LOOKING.mkdir(exist_ok=True)
    write("looking.demo.json", looking_demo(), LOOKING)
