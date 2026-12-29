#!/usr/bin/env python3
"""
EG AFET – Türkiye veri paketi hazırlayıcı (yalnızca Python standart kütüphanesi).

Türkiye verilerini açık kaynaklardan toplayıp tek bir SQLite "veri paketi"
(turkiye_pack.sqlite) üretir. Paket, uygulamada
  İndirme ve Paket Yöneticisi → "Veri paketi (SQLite) içe aktar"
ile çevrimdışı yüklenir. Böylece internete erişimi olmayan bilgisayarlara
USB bellekle hazır veri taşınabilir.

Kaynaklar ve lisanslar:
  - AFAD toplanma alanları (deprem bölgesi, kısmi): github.com/RKursatV/afad-toplanma-alani-acik-veri
  - OpenStreetMap (Overpass API): toplanma noktaları, sağlık, geçici barınma, yerleşimler — ODbL 1.0
  - GEM Global Active Faults Database — CC BY-SA 4.0 (Türkiye kutusuna kırpılır)

Kullanım:
  python scripts/build_turkiye_pack.py --out turkiye_pack.sqlite
  python scripts/build_turkiye_pack.py --only afad,faults
  python scripts/build_turkiye_pack.py --only health,osm-assembly --provinces 06,34,35

Overpass sunucularına saygı için iller arasında bekleme yapılır (--delay).
"""
import argparse
import datetime as dt
import json
import sqlite3
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PROVINCES = json.loads((ROOT / "catalog" / "provinces.json").read_text(encoding="utf-8"))
BBOX = PROVINCES["bbox"]  # [batı, güney, doğu, kuzey]

AFAD_API = "https://api.github.com/repos/RKursatV/afad-toplanma-alani-acik-veri"
AFAD_RAW = "https://raw.githubusercontent.com/RKursatV/afad-toplanma-alani-acik-veri/main/iller/"
GEM = "https://raw.githubusercontent.com/GEMScienceTools/gem-global-active-faults/master/geojson/gem_active_faults_harmonized.geojson"
OVERPASS = ["https://overpass-api.de/api/interpreter", "https://overpass.kumi.systems/api/interpreter"]
UA = "EG-AFET-data-prep/1.0"

SCHEMA = """
CREATE TABLE IF NOT EXISTS meta(k TEXT PRIMARY KEY, v TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS assembly(id TEXT PRIMARY KEY, il TEXT NOT NULL, ilce TEXT NOT NULL, mahalle TEXT NOT NULL,
  name TEXT NOT NULL, address TEXT, lat REAL NOT NULL, lon REAL NOT NULL, source TEXT NOT NULL, data_date TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS pois(id TEXT PRIMARY KEY, category TEXT NOT NULL, name TEXT NOT NULL, il TEXT, address TEXT, phone TEXT,
  lat REAL NOT NULL, lon REAL NOT NULL, source TEXT NOT NULL, data_date TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS faults(name TEXT, slip TEXT, geometry TEXT NOT NULL, source TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS places(name TEXT NOT NULL, kind TEXT NOT NULL, admin TEXT, country TEXT, lat REAL NOT NULL, lon REAL NOT NULL,
  population INTEGER, source TEXT);
"""

TR_UPPER = str.maketrans({"i": "İ", "ı": "I"})
TR_LOWER = str.maketrans({"I": "ı", "İ": "i"})


def title_tr(s: str) -> str:
    """'KADIKÖY' → 'Kadıköy' (Türkçe büyük/küçük harf kuralı)."""
    words = []
    for w in s.strip().split():
        low = w.translate(TR_LOWER).lower()
        words.append(low[:1].translate(TR_UPPER).upper() + low[1:])
    return " ".join(words)


def get(url: str, data: bytes | None = None, tries: int = 3, timeout: int = 240) -> bytes:
    for i in range(tries):
        try:
            req = urllib.request.Request(url, data=data, headers={"User-Agent": UA, "Accept": "*/*"})
            with urllib.request.urlopen(req, timeout=timeout) as r:
                return r.read()
        except (urllib.error.URLError, TimeoutError) as e:
            if i == tries - 1:
                raise
            wait = 10 * (i + 1)
            print(f"  ! {e} — {wait} sn sonra yeniden denenecek", file=sys.stderr)
            time.sleep(wait)
    raise RuntimeError("ulaşılamadı")


def overpass(query: str, rounds: int = 4) -> dict:
    """Overpass yoğunken JSON yerine HTML hata sayfası döndürebilir: aynalar arasında
    dolaşılır ve artan aralıklarla yeniden denenir."""
    last = None
    for r in range(rounds):
        for base in OVERPASS:
            try:
                return json.loads(get(base, urllib.parse.urlencode({"data": query}).encode()))
            except Exception as e:  # sonraki ayna
                last = e
        wait = 20 * (r + 1)
        print(f"  ! Overpass meşgul ({last}); {wait} sn bekleniyor", file=sys.stderr)
        time.sleep(wait)
    raise RuntimeError(f"Overpass'a ulaşılamadı: {last}")


def area(code: str) -> str:
    return f'[out:json][timeout:180];area["ISO3166-2"="TR-{code}"]["admin_level"="4"]->.a;'


def point(e: dict):
    if "lat" in e:
        return e["lat"], e["lon"]
    c = e.get("center")
    return (c["lat"], c["lon"]) if c else None


# --------------------------------------------------------------------- AFAD
def build_afad(db: sqlite3.Connection):
    files = json.loads(get(f"{AFAD_API}/contents/iller?ref=main"))
    seen = set()
    for f in files:
        # "Toplu" dosyası il dosyalarının birleşimidir
        if not f["name"].endswith(".json") or "Toplu" in f["name"]:
            continue
        print(f"AFAD: {f['name']}")
        commits = json.loads(get(f"{AFAD_API}/commits?path=iller/{urllib.parse.quote(f['name'])}&per_page=1"))
        date = commits[0]["commit"]["committer"]["date"][:10] if commits else dt.date.today().isoformat()
        data = json.loads(get(AFAD_RAW + urllib.parse.quote(f["name"])))
        # Başlıklar alanın yerini değil, sorgulanan mahalleyi gösterir: il/ilçe/mahalle alanın kendi
        # kaydından okunur, birçok mahallenin altında yinelenen alan bir kez yazılır.
        for il in data.values():
            for ilce in (il.get("ilceler") or {}).values():
                for mah in (ilce.get("mahalleler") or {}).values():
                    for aid, a in (mah.get("toplanmaAlanlari") or {}).items():
                        if a.get("x") is None or a.get("y") is None or aid in seen:
                            continue
                        seen.add(aid)
                        db.execute(
                            "INSERT OR REPLACE INTO assembly VALUES(?,?,?,?,?,?,?,?,?,?)",
                            (f"afad-{aid}", title_tr(a.get("il_adi") or ""), title_tr(a.get("ilce_adi") or ""), title_tr(a.get("mahalle_adi") or ""),
                             title_tr(a.get("tesis_adi") or "Toplanma Alanı"), (a.get("acik_adres") or "").strip() or None,
                             float(a["y"]), float(a["x"]), "AFAD (e-Devlet) – RKursatV açık veri aynası", date),
                        )
        db.commit()
    print(f"AFAD: {len(seen)} toplanma alanı")


# --------------------------------------------------------------------- OSM
OSM_CATS = {
    "assembly": 'nwr["emergency"="assembly_point"](area.a);',
    "hospital": 'nwr["amenity"="hospital"](area.a);',
    "clinic": 'nwr["amenity"~"^(clinic|doctors)$"](area.a);nwr["healthcare"="centre"](area.a);',
    "pharmacy": 'nwr["amenity"="pharmacy"](area.a);',
    "blood": 'nwr["healthcare"="blood_donation"](area.a);nwr["amenity"="blood_bank"](area.a);nwr["name"~"Kan Merkezi|Kan Bağış",i](area.a);',
    "shelter_school": 'nwr["amenity"="school"](area.a);',
    "shelter_mosque": 'nwr["amenity"="place_of_worship"]["religion"="muslim"](area.a);',
    "shelter_sports": 'nwr["leisure"~"^(sports_centre|sports_hall|stadium)$"](area.a);',
}


def classify(tags: dict) -> str | None:
    name = (tags.get("name") or "").lower()
    if tags.get("emergency") == "assembly_point":
        return "assembly"
    if tags.get("healthcare") == "blood_donation" or tags.get("amenity") == "blood_bank" or "kan merkezi" in name or "kan bağış" in name:
        return "blood"
    a = tags.get("amenity")
    if a == "hospital":
        return "hospital"
    if a == "pharmacy":
        return "pharmacy"
    if a in ("clinic", "doctors") or tags.get("healthcare") == "centre":
        return "clinic"
    if a == "school":
        return "shelter_school"
    if a == "place_of_worship":
        return "shelter_mosque"
    if tags.get("leisure") in ("sports_centre", "sports_hall", "stadium"):
        return "shelter_sports"
    return None


def build_osm(db: sqlite3.Connection, cats: list[str], provs: list[dict], delay: float):
    today = dt.date.today().isoformat()
    body = "".join(OSM_CATS[c] for c in cats)
    for p in provs:
        print(f"OSM {','.join(cats)}: {p['code']} {p['name']}")
        els = overpass(area(p["code"]) + "(" + body + ");out center tags;").get("elements", [])
        n = 0
        for e in els:
            pt = point(e)
            tags = e.get("tags") or {}
            cat = classify(tags)
            if not pt or cat not in cats:
                continue
            addr = " ".join(x for x in [tags.get("addr:street"), tags.get("addr:housenumber"), tags.get("addr:district") or tags.get("addr:suburb")] if x) or None
            if cat == "assembly":
                db.execute(
                    "INSERT OR REPLACE INTO assembly VALUES(?,?,?,?,?,?,?,?,?,?)",
                    (f"osm-{e['type'][0]}{e['id']}", p["name"], title_tr(tags.get("addr:district") or ""), title_tr(tags.get("addr:suburb") or ""),
                     tags.get("name") or "Toplanma Alanı", addr, pt[0], pt[1], "OpenStreetMap (ODbL)", today),
                )
            else:
                db.execute(
                    "INSERT OR REPLACE INTO pois VALUES(?,?,?,?,?,?,?,?,?,?)",
                    (f"osm-{e['type'][0]}{e['id']}", cat, tags.get("name") or "", p["name"], addr, tags.get("phone") or tags.get("contact:phone"),
                     pt[0], pt[1], "OpenStreetMap (ODbL)", today),
                )
            n += 1
        db.commit()
        print(f"  {n} kayıt")
        time.sleep(delay)


def build_places(db: sqlite3.Connection, provs: list[dict], delay: float):
    kinds = {"city": "city", "town": "town", "village": "village", "hamlet": "village"}
    for p in provs:
        print(f"Yerleşimler: {p['code']} {p['name']}")
        q = area(p["code"]) + '(node["place"~"^(city|town|village|suburb|neighbourhood|quarter|hamlet)$"](area.a););out tags;'
        els = overpass(q).get("elements", [])
        db.execute("DELETE FROM places WHERE source = ?", (f"osm-{p['code']}",))
        for e in els:
            tags = e.get("tags") or {}
            if "name" not in tags or "lat" not in e:
                continue
            pop = tags.get("population", "").replace(".", "")
            db.execute(
                "INSERT INTO places VALUES(?,?,?,?,?,?,?,?)",
                (tags["name"], kinds.get(tags.get("place"), "neighbourhood"), p["name"], "TR", e["lat"], e["lon"], int(pop) if pop.isdigit() else None, f"osm-{p['code']}"),
            )
        db.commit()
        time.sleep(delay)


# --------------------------------------------------------------------- Faylar
def build_faults(db: sqlite3.Connection):
    print("GEM aktif faylar indiriliyor (~11 MB)…")
    gj = json.loads(get(GEM, timeout=600))
    w, s, e, n = BBOX
    db.execute("DELETE FROM faults")
    kept = 0
    for f in gj.get("features", []):
        g = f.get("geometry") or {}
        lines = g.get("coordinates") or []
        if g.get("type") == "LineString":
            lines = [lines]
        if not any(w <= x <= e and s <= y <= n for ln in lines for x, y, *_ in ln):
            continue
        pr = f.get("properties") or {}
        db.execute("INSERT INTO faults VALUES(?,?,?,?)", (pr.get("name"), pr.get("slip_type"), json.dumps(g, separators=(",", ":")), "GEM Global Active Faults Database (CC BY-SA 4.0)"))
        kept += 1
    db.commit()
    print(f"Faylar: {kept} parça (Türkiye kutusu)")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out", default="turkiye_pack.sqlite")
    ap.add_argument("--only", default="afad,osm-assembly,health,shelters,places,faults", help="afad, osm-assembly, health, shelters, places, faults")
    ap.add_argument("--provinces", default="", help="plaka kodları, ör. 06,34 (boş = 81 il)")
    ap.add_argument("--delay", type=float, default=5.0, help="Overpass istekleri arası bekleme (sn)")
    a = ap.parse_args()
    only = {x.strip() for x in a.only.split(",") if x.strip()}
    want = {c.zfill(2) for c in a.provinces.split(",") if c.strip()}
    provs = [p for p in PROVINCES["provinces"] if not want or p["code"] in want]

    db = sqlite3.connect(a.out)
    db.executescript(SCHEMA)
    db.execute("INSERT OR REPLACE INTO meta VALUES('format','eg-acil-turkiye-pack/1')")
    db.execute("INSERT OR REPLACE INTO meta VALUES('created',?)", (dt.datetime.now(dt.timezone.utc).isoformat(timespec="seconds"),))
    if "afad" in only:
        build_afad(db)
    if "osm-assembly" in only:
        build_osm(db, ["assembly"], provs, a.delay)
    if "health" in only:
        build_osm(db, ["hospital", "clinic", "pharmacy", "blood"], provs, a.delay)
    if "shelters" in only:
        build_osm(db, ["shelter_school", "shelter_mosque", "shelter_sports"], provs, a.delay)
    if "places" in only:
        build_places(db, provs, a.delay)
    if "faults" in only:
        build_faults(db)
    for t in ("assembly", "pois", "faults", "places"):
        print(f"{t}: {db.execute(f'SELECT COUNT(*) FROM {t}').fetchone()[0]}")
    db.execute("VACUUM")
    db.close()
    print(f"Hazır: {a.out}")


if __name__ == "__main__":
    main()
