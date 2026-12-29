//! Hafif çevrimdışı yer adı arama (SQLite FTS5). Photon gibi ağır sunucu yok.

use crate::textnorm::{fold, fts_query, tokens};
use anyhow::Result;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

pub const PROVINCES_JSON: &str = include_str!("../../catalog/provinces.json");
pub const WORLD_PLACES_JSON: &str = include_str!("../../catalog/world_places.json");
/// 81 ilin sadeleştirilmiş sınırları (scripts/build_province_shapes.py ile üretilir).
pub const PROVINCE_SHAPES_JSON: &str = include_str!("../../catalog/province_shapes.json");

type Rings = Vec<Vec<[f64; 2]>>;
struct Shape {
    code: String,
    bbox: [f64; 4],
    polys: Vec<Rings>,
}

fn shapes() -> &'static Vec<Shape> {
    static S: std::sync::OnceLock<Vec<Shape>> = std::sync::OnceLock::new();
    S.get_or_init(|| {
        let v: serde_json::Value = serde_json::from_str(PROVINCE_SHAPES_JSON).unwrap_or_default();
        let mut out = Vec::new();
        if let Some(m) = v.get("provinces").and_then(|p| p.as_object()) {
            for (code, polys) in m {
                let polys: Vec<Rings> = serde_json::from_value(polys.clone()).unwrap_or_default();
                let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
                for r in polys.iter().flatten().flatten() {
                    b = [b[0].min(r[0]), b[1].min(r[1]), b[2].max(r[0]), b[3].max(r[1])];
                }
                out.push(Shape { code: code.clone(), bbox: b, polys });
            }
        }
        out
    })
}

fn in_rings(rings: &Rings, x: f64, y: f64) -> bool {
    // çift-tek kuralı: dış halka ve delikler birlikte değerlendirilir
    let mut inside = false;
    for r in rings {
        let n = r.len();
        let mut j = n.wrapping_sub(1);
        for i in 0..n {
            let (xi, yi, xj, yj) = (r[i][0], r[i][1], r[j][0], r[j][1]);
            if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
                inside = !inside;
            }
            j = i;
        }
    }
    inside
}

/// Noktanın bulunduğu ilin kodu. Sınıra çok yakın (sadeleştirme payı) noktalar için en yakın
/// il merkezine düşülür; Türkiye dışındaki noktalar için None.
pub fn province_code_at(lat: f64, lon: f64) -> Option<String> {
    let s = shapes();
    if let Some(sh) = s.iter().find(|sh| lon >= sh.bbox[0] && lon <= sh.bbox[2] && lat >= sh.bbox[1] && lat <= sh.bbox[3] && sh.polys.iter().any(|p| in_rings(p, lon, lat))) {
        return Some(sh.code.clone());
    }
    // sınır payı: ~3 km genişletilmiş kutuya giren illerden merkezi en yakın olan
    let pad = 0.03;
    let cand: Vec<&Shape> = s.iter().filter(|sh| lon >= sh.bbox[0] - pad && lon <= sh.bbox[2] + pad && lat >= sh.bbox[1] - pad && lat <= sh.bbox[3] + pad).collect();
    if cand.is_empty() {
        return None;
    }
    let provs = provinces();
    cand.into_iter()
        .filter_map(|sh| provs.iter().find(|p| p.code == sh.code).map(|p| ((p.lat - lat).powi(2) + (p.lon - lon).powi(2), sh.code.clone())))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|x| x.1)
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Province {
    pub code: String,
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    pub region: String,
    /// İl sınır kutusu [batı, güney, doğu, kuzey] (geoBoundaries, gömülü)
    #[serde(default)]
    pub bbox: Option<[f64; 4]>,
    #[serde(default)]
    pub area_km2: Option<f64>,
}

#[derive(Deserialize)]
struct ProvinceFile {
    provinces: Vec<Province>,
}

#[derive(Deserialize)]
struct WorldPlace {
    name: String,
    country: String,
    lat: f64,
    lon: f64,
}

pub fn provinces() -> Vec<Province> {
    serde_json::from_str::<ProvinceFile>(PROVINCES_JSON).map(|f| f.provinces).unwrap_or_default()
}

pub fn province(code_or_name: &str) -> Option<Province> {
    let k = fold(code_or_name.trim());
    provinces().into_iter().find(|p| p.code == code_or_name.trim() || fold(&p.name) == k || p.code.trim_start_matches('0') == k)
}

#[derive(Debug, Clone, Serialize)]
pub struct Place {
    pub id: i64,
    pub name: String,
    pub kind: String,
    pub admin: Option<String>,
    pub country: Option<String>,
    pub lat: f64,
    pub lon: f64,
    pub source: Option<String>,
}

#[allow(clippy::too_many_arguments)]
pub fn insert(conn: &Connection, name: &str, kind: &str, admin: Option<&str>, country: &str, lat: f64, lon: f64, pop: Option<i64>, source: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO places(name, kind, admin, country, lat, lon, population, source) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
        params![name, kind, admin, country, lat, lon, pop, source],
    )?;
    let id = conn.last_insert_rowid();
    conn.execute("INSERT INTO places_fts(rowid, name, admin) VALUES(?1,?2,?3)", params![id, fold(name), fold(admin.unwrap_or(""))])?;
    Ok(())
}

pub fn clear_source(conn: &Connection, source: &str) -> Result<()> {
    conn.execute("DELETE FROM places_fts WHERE rowid IN (SELECT id FROM places WHERE source=?1)", params![source])?;
    conn.execute("DELETE FROM places WHERE source=?1", params![source])?;
    Ok(())
}

/// Uygulamaya gömülü 81 il merkezi ve dünya şehirlerini ekler.
pub fn seed_builtin(conn: &Connection) -> Result<()> {
    const VERSION: &str = "2";
    if crate::db::kv_get(conn, "places_seed")?.as_deref() == Some(VERSION) {
        return Ok(());
    }
    let tx = conn.unchecked_transaction()?;
    clear_source(&tx, "builtin")?;
    for p in provinces() {
        insert(&tx, &p.name, "province", Some(&format!("{} ({})", p.name, p.code)), "TR", p.lat, p.lon, None, "builtin")?;
    }
    if let Ok(w) = serde_json::from_str::<Vec<WorldPlace>>(WORLD_PLACES_JSON) {
        for c in w {
            insert(&tx, &c.name, "city", None, &c.country, c.lat, c.lon, None, "builtin")?;
        }
    }
    crate::db::kv_set(&tx, "places_seed", VERSION)?;
    tx.commit()?;
    Ok(())
}

pub fn search(conn: &Connection, q: &str, country: Option<&str>, limit: usize) -> Result<Vec<Place>> {
    // koordinat girişi: "39.92, 32.85"
    if let Some((lat, lon)) = parse_coords(q) {
        return Ok(vec![Place { id: 0, name: format!("{lat:.5}, {lon:.5}"), kind: "coord".into(), admin: None, country: None, lat, lon, source: None }]);
    }
    let t = tokens(q);
    let Some(mut fq) = fts_query(&t, true) else { return Ok(vec![]) };
    // halk arasındaki kısa il adları: "Maraş", "Antep", "Urfa"
    let full: Vec<String> = t.iter().map(|x| province_alias(x).unwrap_or(x).to_string()).collect();
    if full != t {
        if let Some(alt) = fts_query(&full, true) {
            fq = format!("({fq}) OR ({alt})");
        }
    }
    let mut stmt = conn.prepare(
        "SELECT p.id, p.name, p.kind, p.admin, p.country, p.lat, p.lon, p.source FROM places_fts f JOIN places p ON p.id=f.rowid
         WHERE places_fts MATCH ?1 AND (?2 IS NULL OR p.country = ?2)
         ORDER BY CASE p.kind WHEN 'province' THEN 0 WHEN 'city' THEN 1 WHEN 'town' THEN 2 WHEN 'district' THEN 2 ELSE 3 END, bm25(places_fts), COALESCE(p.population,0) DESC LIMIT ?3",
    )?;
    let rows = stmt.query_map(params![fq, country, limit as i64], |r| {
        Ok(Place { id: r.get(0)?, name: r.get(1)?, kind: r.get(2)?, admin: r.get(3)?, country: r.get(4)?, lat: r.get(5)?, lon: r.get(6)?, source: r.get(7)? })
    })?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

fn province_alias(token: &str) -> Option<&'static str> {
    Some(match token {
        "maras" => "kahramanmaras",
        "antep" => "gaziantep",
        "urfa" => "sanliurfa",
        _ => return None,
    })
}

pub fn parse_coords(q: &str) -> Option<(f64, f64)> {
    let parts: Vec<&str> = q.split([',', ';', ' ']).filter(|s| !s.is_empty()).collect();
    if parts.len() != 2 {
        return None;
    }
    let lat: f64 = parts[0].parse().ok()?;
    let lon: f64 = parts[1].parse().ok()?;
    ((-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon)).then_some((lat, lon))
}

/// Kuş uçuşu mesafe (km).
pub fn haversine_km(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let r = 6371.0088;
    let (p1, p2) = (lat1.to_radians(), lat2.to_radians());
    let dp = (lat2 - lat1).to_radians();
    let dl = (lon2 - lon1).to_radians();
    let a = (dp / 2.0).sin().powi(2) + p1.cos() * p2.cos() * (dl / 2.0).sin().powi(2);
    2.0 * r * a.sqrt().asin()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_province_of_point() {
        assert_eq!(province_code_at(41.0082, 28.9784).as_deref(), Some("34")); // İstanbul
        assert_eq!(province_code_at(39.9334, 32.8597).as_deref(), Some("06")); // Ankara
        assert_eq!(province_code_at(38.4237, 27.1428).as_deref(), Some("35")); // İzmir
        assert_eq!(province_code_at(36.7184, 37.1212).as_deref(), Some("79")); // Kilis
        assert_eq!(province_code_at(37.5753, 36.9228).as_deref(), Some("46")); // Kahramanmaraş
        assert_eq!(province_code_at(48.85, 2.35), None); // Paris
    }

    #[test]
    fn seeds_and_searches_turkish_names() {
        let conn = crate::db::open_memory().unwrap();
        seed_builtin(&conn).unwrap();
        assert_eq!(provinces().len(), 81);
        let r = search(&conn, "igdir", None, 5).unwrap();
        assert_eq!(r[0].name, "Iğdır");
        let r = search(&conn, "İSTANBUL", Some("TR"), 5).unwrap();
        assert_eq!(r[0].name, "İstanbul");
        let r = search(&conn, "sanli", None, 5).unwrap();
        assert_eq!(r[0].name, "Şanlıurfa");
        for (q, want) in [("Maraş", "Kahramanmaraş"), ("antep", "Gaziantep"), ("Urfa", "Şanlıurfa")] {
            assert_eq!(search(&conn, q, Some("TR"), 5).unwrap()[0].name, want);
        }
        let r = search(&conn, "39.92, 32.85", None, 5).unwrap();
        assert_eq!(r[0].kind, "coord");
    }

    #[test]
    fn distance() {
        // Ankara - İstanbul ≈ 350 km
        let d = haversine_km(39.93, 32.86, 41.01, 28.98);
        assert!((340.0..360.0).contains(&d), "{d}");
        assert_eq!(province("34").unwrap().name, "İstanbul");
        assert_eq!(province("izmir").unwrap().code, "35");
        assert_eq!(province("6").unwrap().name, "Ankara");
    }
}
