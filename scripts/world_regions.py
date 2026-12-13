"""Mark the Middle East and the Americas on the dot map used by the app and the PDF.

The map (src/world-dots.ts and the copy in report/report.typ) is land from
Natural Earth 1:110m on a 3-degree grid, rows from 78°N southwards and columns
from 180°W eastwards. Each land cell names the reference region it belongs
to: a Africa, e Europe, o East Asia, s South Asia, m Middle East and North
Africa, n the Americas, x elsewhere. This script sets m and n by latitude and
longitude and leaves every other cell as it is; it can run again safely.

m: unassigned land between 25°E and 63°E and 12°N to 42°N (Anatolia, the
   Levant, Arabia, Mesopotamia, Iran), and African land north of 20°N.
n: land west of 30°W, except Greenland.

Usage: python3 scripts/world_regions.py
"""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FILES = [ROOT / "src/world-dots.ts", ROOT / "report/report.typ"]


def region(cell, lat, lon):
    if cell == "x" and 25 <= lon <= 63 and 12 <= lat <= 42:
        return "m"
    if cell == "a" and lat >= 20:
        return "m"
    greenland = lat > 59 and -75 < lon < -10
    if cell in "xn" and lon < -30 and not greenland:
        return "n"
    return cell


def remark(rows):
    out = []
    for y, row in enumerate(rows):
        lat = 78 - 3 * y - 1.5
        out.append("".join(c if c == "." else region(c, lat, -180 + 3 * x + 1.5) for x, c in enumerate(row)))
    return out


def main():
    for path in FILES:
        text = path.read_text()
        rows = re.findall(r'"([.xaeosmn]{120})"', text)
        assert len(rows) == 44, (path, len(rows))
        for old, new in zip(rows, remark(rows)):
            text = text.replace(f'"{old}"', f'"{new}"', 1)
        path.write_text(text)
    print("marked m and n in", ", ".join(str(p.relative_to(ROOT)) for p in FILES))


if __name__ == "__main__":
    main()
