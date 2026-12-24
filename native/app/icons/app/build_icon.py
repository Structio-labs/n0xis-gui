#!/usr/bin/env python3
# Copyright (c) 2026 Tymofii Kosovskyi
# SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
"""Draw the application's icon: an N whose left stem is the bytes of a file, whose
right stem is lines of code, and whose diagonal turns the one into the other.

The diagonal lies on neither stem: both are cut along it, the same distance away,
and every square and every line keeps what the cut leaves of it.

Three drawings, because ten thin lines are a smear at 16 pixels: `n0xis.svg` for 48
pixels and up, and one each for 32 (24 too) and 16, which sit on the pixel grid.

    python3 native/app/icons/app/build_icon.py     # rewrites the files next to it

Needs rsvg-convert (librsvg) and magick (ImageMagick) for the pictures.
"""
import pathlib
import subprocess

HERE = pathlib.Path(__file__).resolve().parent
GROUND, EDGE, TOP, BOTTOM = "#0e121a", "#2d3648", "#3fdcc4", "#1d7f73"
SIZES = (16, 24, 32, 48, 64, 128, 256, 512)
# What a Windows shortcut, the taskbar and Explorer ask for.
ICO = (16, 24, 32, 48, 64, 256)


def cut(polygon, inside):
    """The part of a convex polygon where the linear function `inside` is not negative."""
    kept = []
    for a, b in zip(polygon, polygon[1:] + polygon[:1]):
        at_a, at_b = inside(*a), inside(*b)
        if at_a >= 0:
            kept.append(a)
        if (at_a >= 0) != (at_b >= 0):
            t = at_a / (at_a - at_b)
            kept.append((a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])))
    return kept


def box(x, y, width, height):
    return [(x, y), (x + width, y), (x + width, y + height), (x, y + height)]


def draw(*, size, x, y, stem, squares, gap, lines, line, line_gap, short, diagonal, lane, corner, edge):
    """`x` and `y` are the letter's sides; `lane` is the gap along the diagonal, measured across it;
    `short` names the lines that are shorter, and how much of the stem they keep."""
    (x0, x1), (y0, y1) = x, y
    slope = (x1 - x0 - diagonal) / (y1 - y0)
    across = lane * (1 + slope * slope) ** 0.5
    left = lambda at: x0 + slope * (at - y0)
    shapes = [[(x0, y0), (x0 + diagonal, y0), (x1, y1), (x1 - diagonal, y1)]]
    square = (y1 - y0 - (squares - 1) * gap) / squares
    for i in range(squares):
        shapes.append(cut(box(x0, y0 + i * (square + gap), stem, square), lambda px, py: left(py) - across - px))
    for i in range(lines):
        width = stem * (short[1] if i in short[0] else 1)
        shapes.append(cut(box(x1 - stem, y0 + i * (line + line_gap), width, line), lambda px, py: px - left(py) - diagonal - across))
    number = lambda v: f"{v:.2f}".rstrip("0").rstrip(".")
    path = "".join("M" + "L".join(f"{number(px)} {number(py)}" for px, py in shape) + "Z" for shape in shapes if len(shape) > 2)
    return f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {size} {size}">
<defs><linearGradient id="g" gradientUnits="userSpaceOnUse" x1="0" y1="{y0}" x2="0" y2="{y1}"><stop offset="0" stop-color="{TOP}"/><stop offset="1" stop-color="{BOTTOM}"/></linearGradient></defs>
<rect x="{edge / 2:g}" y="{edge / 2:g}" width="{size - edge:g}" height="{size - edge:g}" rx="{corner:g}" fill="{GROUND}" stroke="{EDGE}" stroke-width="{edge:g}"/>
<path fill="url(#g)" d="{path}"/>
</svg>
'''


DRAWINGS = {
    "n0xis": draw(size=1024, x=(246, 778), y=(207, 817), stem=100, squares=5, gap=27.5, lines=10, line=32, line_gap=25.8,
                  short=((1, 4), 0.6), diagonal=128, lane=27.5, corner=212, edge=22),
    "n0xis-32": draw(size=32, x=(5, 27), y=(4, 27), stem=5, squares=4, gap=1, lines=6, line=2, line_gap=2,
                     short=((1, 3), 0.6), diagonal=7, lane=1, corner=6.5, edge=1),
    "n0xis-16": draw(size=16, x=(2, 14), y=(3, 14), stem=3, squares=3, gap=1, lines=6, line=1, line_gap=1,
                     short=((1,), 2 / 3), diagonal=4, lane=0.8, corner=3.2, edge=0.6),
}


def main():
    for name, svg in DRAWINGS.items():
        (HERE / f"{name}.svg").write_text(svg)
    for size in SIZES:
        name = "n0xis-16" if size <= 16 else "n0xis-32" if size <= 32 else "n0xis"
        subprocess.run(["rsvg-convert", "-w", str(size), "-h", str(size), HERE / f"{name}.svg", "-o", HERE / f"n0xis-{size}.png"], check=True)
    subprocess.run(["magick", *(HERE / f"n0xis-{size}.png" for size in ICO), HERE / "n0xis.ico"], check=True)


if __name__ == "__main__":
    main()
