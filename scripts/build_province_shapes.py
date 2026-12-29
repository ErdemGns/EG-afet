#!/usr/bin/env python3
"""81 ilin sadeleştirilmiş sınır çokgenlerini üretir: catalog/province_shapes.json

Kaynak: geoBoundaries gbOpen TUR ADM1 (sadeleştirilmiş, CC BY-SA). Uygulama bu dosyayı
bir noktanın hangi ilde olduğunu bulmak için kullanır (ör. ülke geneli toplanma alanı
sorgusundan gelen kayıtların il bilgisi). Douglas–Peucker ile ~300 m toleransla
sadeleştirilir ve koordinatlar 3 ondalığa yuvarlanır (~110 m).

Kullanım:
    python scripts/build_province_shapes.py geoBoundaries-TUR-ADM1_simplified.geojson
Kaynak dosya: https://www.geoboundaries.org/api/current/gbOpen/TUR/ADM1/ → simplifiedGeometryGeoJSON
"""
import json
import sys
from pathlib import Path

TOL = 0.003  # derece (~300 m)


def perp(p, a, b):
    (x, y), (x1, y1), (x2, y2) = p, a, b
    dx, dy = x2 - x1, y2 - y1
    if dx == 0 and dy == 0:
        return ((x - x1) ** 2 + (y - y1) ** 2) ** 0.5
    t = max(0.0, min(1.0, ((x - x1) * dx + (y - y1) * dy) / (dx * dx + dy * dy)))
    return ((x - (x1 + t * dx)) ** 2 + (y - (y1 + t * dy)) ** 2) ** 0.5


def simplify(pts, tol):
    if len(pts) < 3:
        return pts
    keep = [False] * len(pts)
    keep[0] = keep[-1] = True
    stack = [(0, len(pts) - 1)]
    while stack:
        i, j = stack.pop()
        best, idx = 0.0, -1
        for k in range(i + 1, j):
            d = perp(pts[k], pts[i], pts[j])
            if d > best:
                best, idx = d, k
        if best > tol and idx > 0:
            keep[idx] = True
            stack += [(i, idx), (idx, j)]
    return [p for p, k in zip(pts, keep) if k]


def ring(r):
    s = simplify(r, TOL)
    out = []
    for x, y in s:
        q = [round(x, 3), round(y, 3)]
        if not out or out[-1] != q:
            out.append(q)
    return out if len(out) >= 4 else None


def main(src: str):
    d = json.loads(Path(src).read_text(encoding="utf-8"))
    provs = {}
    total = 0
    for f in d["features"]:
        code = f["properties"]["shapeISO"].split("-")[1]
        g = f["geometry"]
        polys = [g["coordinates"]] if g["type"] == "Polygon" else g["coordinates"]
        out = []
        for poly in polys:
            rings = [x for x in (ring(r) for r in poly) if x]
            if rings:
                out.append(rings)
                total += sum(len(r) for r in rings)
        provs[code] = out
    res = {
        "source": "geoBoundaries gbOpen TUR ADM1 (CC BY-SA 4.0), Douglas–Peucker ~300 m ile sadeleştirildi",
        "format": "il kodu → çokgenler → halkalar → [boylam, enlem]",
        "provinces": dict(sorted(provs.items())),
    }
    dest = Path(__file__).resolve().parent.parent / "catalog" / "province_shapes.json"
    dest.write_text(json.dumps(res, ensure_ascii=False, separators=(",", ":")), encoding="utf-8")
    print(f"{len(provs)} il, {total} nokta, {dest.stat().st_size // 1024} KB → {dest}")


if __name__ == "__main__":
    main(sys.argv[1])
