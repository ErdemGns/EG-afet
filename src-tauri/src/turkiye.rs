//! Türkiye'ye özel veriler: AFAD toplanma alanları, sağlık noktaları, geçici
//! barınma noktaları, fay hatları, son depremler, risk bilgisi ve yer adları.
//!
//! Veri kaynakları ve yedek yollar:
//! - Toplanma alanları: e-Devlet "Acil Toplanma Alanı Sorgulama" verisinin açık
//!   aynası (RKursatV/afad-toplanma-alani-acik-veri; deprem bölgesindeki 10 il
//!   için sorgulanmış, kapsamı kısmi). Diğer yerler için OpenStreetMap `emergency=assembly_point` verisi,
//!   dosyadan içe aktarma (JSON/GeoJSON/CSV) ve elle ekleme yedek yol olarak sunulur.
//! - Sağlık noktaları ve barınma: OpenStreetMap (Overpass API, Geofabrik ile aynı
//!   OSM verisi) + Sağlık Bakanlığı açık veri CSV dosyalarının içe aktarımı.
//! - Fay hatları: GEM Global Active Faults (CC BY-SA 4.0). MTA Diri Fay Haritası
//!   verisi yeniden dağıtıma açık lisanslı olmadığı için uygulamaya alınmaz.
//! - Depremler: Kandilli (KOERI), AFAD, EMSC ve USGS.

use crate::download::Outcome;
use crate::places::{self, provinces, Province};
use crate::state::{st, Guard};
use crate::tasks::Progress;
use crate::textnorm::fold;
use anyhow::{anyhow, Context, Result};
use rusqlite::{params, Connection};
use serde::Serialize;
use serde_json::Value;
use std::sync::atomic::{AtomicU8, Ordering};
use tauri::AppHandle;

pub const AFAD_REPO_API: &str = "https://api.github.com/repos/RKursatV/afad-toplanma-alani-acik-veri";
pub const AFAD_RAW: &str = "https://raw.githubusercontent.com/RKursatV/afad-toplanma-alani-acik-veri/main/iller/";
pub const GEM_FAULTS: &str = "https://raw.githubusercontent.com/GEMScienceTools/gem-global-active-faults/master/geojson/gem_active_faults_harmonized.geojson";
/// Overpass aynaları, denenme sırasıyla. 12/2026 ölçümü: maps.mail.ru il başına 5–25 sn'de yanıt veriyor
/// (≈38 sn ağ geçidi sınırı var); overpass-api.de yoğun kullanılan IP'leri kalıcı engelliyor,
/// kumi/private.coffee zaman zaman veritabanı hatası veriyor. Bozuk ayna iş boyunca atlanır.
pub const OVERPASS: &[&str] = &[
    "https://maps.mail.ru/osm/tools/overpass/api/interpreter",
    "https://overpass-api.de/api/interpreter",
    "https://overpass.kumi.systems/api/interpreter",
    "https://overpass.private.coffee/api/interpreter",
];
/// Aynı anda en çok kaç il sorgulanır (aynaların adil kullanım sınırı ~2–3).
const OVERPASS_PARALLEL: usize = 3;
pub const TR_BBOX: [f64; 4] = [25.5, 35.8, 44.9, 42.2];

fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

fn stopped(stop: &AtomicU8) -> bool {
    stop.load(Ordering::Relaxed) != 0
}

/// Görev yöneticisinden çağrılan veri içe aktarma işleri.
///
/// OpenStreetMap verileri için önce HOT/HDX'in haftalık hazır ülke dışa aktarımları kullanılır
/// (Amazon S3, saniyeler içinde iner). Ulaşılamazsa Overpass ile il il sorguya düşülür.
pub async fn run_import(app: &AppHandle, what: &str, arg: Option<&str>, stop: &AtomicU8, p: &Progress) -> Result<Outcome> {
    match what {
        "assembly_afad" => import_assembly_afad(app, stop, p).await,
        "assembly_osm" => match import_assembly_osm_country(app, arg, stop, p).await {
            Ok(o) => Ok(o),
            Err(_) if stopped(stop) => Ok(Outcome::Interrupted),
            Err(e) => {
                p.message(format!("Ülke geneli sorgu başarısız ({e}); il il deneniyor…"));
                import_osm_category(app, arg, &["assembly"], stop, p).await
            }
        },
        "health" | "shelters" | "places" => match import_hdx(app, what, arg, stop, p).await {
            Ok(o) => Ok(o),
            Err(_) if stopped(stop) => Ok(Outcome::Interrupted),
            Err(e) => {
                p.message(format!("Hazır veri dosyası alınamadı ({e}); OpenStreetMap sunucuları deneniyor…"));
                match what {
                    "health" => import_osm_category(app, arg, &["hospital", "clinic", "pharmacy", "blood"], stop, p).await,
                    "shelters" => import_osm_category(app, arg, &["shelter_school", "shelter_mosque", "shelter_sports"], stop, p).await,
                    _ => import_places(app, arg, stop, p).await,
                }
            }
        },
        "faults" => import_faults(app, p).await,
        "quakes" => {
            refresh_quakes(app).await?;
            Ok(Outcome::Completed)
        }
        other => Err(anyhow!("Bilinmeyen içe aktarma: {other}")),
    }
}

// ---------------------------------------------------------------- HOT/HDX dışa aktarımları

/// HOT (Humanitarian OpenStreetMap Team) ülke dışa aktarımları: HDX'te haftalık yayımlanır,
/// ODbL lisanslıdır; her kayıtta il (adm1_pcode, ör. TUR035) ve ilçe bilgisi hazırdır.
pub const HDX_BASE: &str = "https://production-raw-data-api.s3.amazonaws.com/ISO3/TUR/";

pub fn hdx_url(layer: &str) -> String {
    format!("{HDX_BASE}{layer}/hotosm_tur_{layer}_osm_geojson.zip")
}

/// "TUR035" → "35"
pub fn hdx_province_code(pcode: &str) -> Option<String> {
    let d = pcode.strip_prefix("TUR")?;
    let n: u32 = d.parse().ok()?;
    (1..=81).contains(&n).then(|| format!("{n:02}"))
}

/// GeoJSON geometrisinin temsil noktası (enlem, boylam): nokta, çokgen dış halkasının
/// ortalaması ya da çizginin orta noktası.
pub fn geometry_point(g: &Value) -> Option<(f64, f64)> {
    let c = g.get("coordinates")?;
    let avg = |ring: &Vec<Value>| -> Option<(f64, f64)> {
        let pts: Vec<(f64, f64)> = ring.iter().filter_map(|p| Some((p.get(1)?.as_f64()?, p.get(0)?.as_f64()?))).collect();
        if pts.is_empty() {
            return None;
        }
        let n = pts.len() as f64;
        Some((pts.iter().map(|p| p.0).sum::<f64>() / n, pts.iter().map(|p| p.1).sum::<f64>() / n))
    };
    match g.get("type")?.as_str()? {
        "Point" => Some((c.get(1)?.as_f64()?, c.get(0)?.as_f64()?)),
        "Polygon" => avg(c.get(0)?.as_array()?),
        "MultiPolygon" => avg(c.get(0)?.get(0)?.as_array()?),
        "LineString" => {
            let a = c.as_array()?;
            let m = a.get(a.len() / 2)?;
            Some((m.get(1)?.as_f64()?, m.get(0)?.as_f64()?))
        }
        "GeometryCollection" => g.get("geometries")?.as_array()?.iter().find_map(geometry_point),
        _ => None,
    }
}

/// Zip içindeki GeoJSON'u satır satır okur (her kayıt ayrı satırda); 300 MB'lık dosyalar
/// belleğe alınmadan işlenir. `f` her kayıt için (özellikler, enlem, boylam) ile çağrılır.
pub fn hdx_each(zip_path: &std::path::Path, stop: &AtomicU8, mut f: impl FnMut(&serde_json::Map<String, Value>, f64, f64)) -> Result<usize> {
    use std::io::BufRead;
    let mut z = zip::ZipArchive::new(std::fs::File::open(zip_path)?).context("zip açılamadı")?;
    let name = z.file_names().find(|n| n.ends_with(".geojson")).map(|s| s.to_string()).ok_or_else(|| anyhow!("zip içinde GeoJSON yok"))?;
    let entry = z.by_name(&name)?;
    let rd = std::io::BufReader::with_capacity(1 << 20, entry);
    let mut n = 0usize;
    for line in rd.lines() {
        let line = line?;
        let t = line.trim().trim_end_matches(',');
        if !t.starts_with('{') || !t.contains("\"Feature\"") {
            continue;
        }
        let Ok(v) = serde_json::from_str::<Value>(t) else { continue };
        let (Some(props), Some((lat, lon))) = (v.get("properties").and_then(|p| p.as_object()), v.get("geometry").and_then(geometry_point)) else { continue };
        f(props, lat, lon);
        n += 1;
        if n % 5000 == 0 && stopped(stop) {
            return Err(anyhow!(STOPPED));
        }
    }
    Ok(n)
}

/// HDX katmanını önbelleğe indirir (kaldığı yerden sürer) ve yolunu döndürür.
async fn hdx_download(app: &AppHandle, layer: &str, label: &str, stop: &AtomicU8, p: &Progress) -> Result<std::path::PathBuf> {
    let dir = st(app).cfg().sub("cache")?.join("hdx");
    std::fs::create_dir_all(&dir)?;
    let dest = dir.join(format!("{layer}.zip"));
    let part = dir.join(format!("{layer}.zip.part"));
    let url = hdx_url(layer);
    p.message(format!("{label} indiriliyor (HOT/HDX)…"));
    // Dosya haftalık yenilenir: günler önce yarım kalmış parça yeni sürümle birleştirilmez
    let stale = std::fs::metadata(&part).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|d| d.as_secs() > 24 * 3600);
    if stale {
        let _ = std::fs::remove_file(&part);
    }
    let client = st(app).http.clone();
    let mut last = None;
    for attempt in 0..4u64 {
        if attempt > 0 {
            tokio::time::sleep(std::time::Duration::from_secs(2 * attempt)).await;
        }
        match crate::download::download_resumable(&client, &url, &part, None, stop, |d, t| p.bytes(d, t)).await {
            Ok(Outcome::Completed) => {
                let _ = std::fs::remove_file(&dest);
                std::fs::rename(&part, &dest)?;
                return Ok(dest);
            }
            Ok(Outcome::Interrupted) => return Err(anyhow!(STOPPED)),
            Err(e) => last = Some(e),
        }
    }
    Err(last.unwrap_or_else(|| anyhow!("indirilemedi")))
}

struct PoiRow {
    id: String,
    cat: &'static str,
    name: String,
    il: String,
    address: Option<String>,
    phone: Option<String>,
    lat: f64,
    lon: f64,
}

fn prop<'a>(m: &'a serde_json::Map<String, Value>, k: &str) -> Option<&'a str> {
    m.get(k).and_then(|v| v.as_str()).map(|s| s.trim()).filter(|s| !s.is_empty())
}

fn hdx_name(m: &serde_json::Map<String, Value>) -> Option<String> {
    prop(m, "name_tr").or_else(|| prop(m, "name")).map(|s| s.to_string())
}

fn hdx_address(m: &serde_json::Map<String, Value>) -> Option<String> {
    if let Some(f) = prop(m, "addr_full") {
        return Some(f.to_string());
    }
    let parts: Vec<&str> = ["addr_street", "addr_housenumber", "addr_city"].iter().filter_map(|k| prop(m, k)).collect();
    (!parts.is_empty()).then(|| parts.join(", "))
}

fn hdx_osm_id(m: &serde_json::Map<String, Value>) -> Option<String> {
    // "node/123" → "osm-node-123" (Overpass içe aktarımıyla aynı kimlik: kayıtlar çiftlenmez)
    prop(m, "id").map(|s| format!("osm-{}", s.replace('/', "-")))
}

/// Kaydın ilini bulur: önce HDX il kodu, yoksa gömülü il sınırları.
fn hdx_il(m: &serde_json::Map<String, Value>, lat: f64, lon: f64, wanted: &std::collections::HashMap<String, String>) -> Option<String> {
    let code = prop(m, "adm1_pcode").and_then(hdx_province_code).or_else(|| places::province_code_at(lat, lon))?;
    wanted.get(&code).cloned()
}

/// Sığınma için uygun olmayan ibadethaneler (kilise, sinagog…) ayıklanır; Türkiye'de
/// ibadethanelerin çok büyük kısmı camidir ve adı olmayanlar alınmaz.
fn is_mosque_like(name: &str) -> bool {
    let n = fold(name);
    !["kilise", "church", "sinagog", "synagogue", "havra", "sapel", "chapel", "manastir"].iter().any(|k| n.contains(k))
}

async fn import_hdx(app: &AppHandle, what: &str, arg: Option<&str>, stop: &AtomicU8, p: &Progress) -> Result<Outcome> {
    let wanted: std::collections::HashMap<String, String> = targets(arg)?.into_iter().map(|x| (x.code, x.name)).collect();
    let date = today();
    let layers: &[(&str, &str)] = match what {
        "health" => &[("health_facilities", "Sağlık tesisleri")],
        "shelters" => &[("education_facilities", "Okullar"), ("points_of_interest", "İbadethaneler ve ilgi noktaları")],
        _ => &[("populated_places", "Yerleşim yerleri")],
    };
    let mut files = Vec::new();
    for (layer, label) in layers {
        files.push((*layer, hdx_download(app, layer, label, stop, p).await?));
    }
    p.message("Veriler işleniyor…");
    let app2 = app.clone();
    let what2 = what.to_string();
    let wanted2 = wanted.clone();
    // Ağır işlem ayrı iş parçacığında; durdurma bayrağı paylaşılamadığı için atomik bir kopya izlenir.
    // Görev iptal edilince bu gelecek (future) düşürülür; bekçi, iş parçacığını da durdurur.
    struct StopOnDrop(std::sync::Arc<AtomicU8>);
    impl Drop for StopOnDrop {
        fn drop(&mut self) {
            self.0.store(1, Ordering::Relaxed);
        }
    }
    let flag = StopOnDrop(std::sync::Arc::new(AtomicU8::new(0)));
    let flag2 = flag.0.clone();
    let job = tokio::task::spawn_blocking(move || -> Result<usize> {
        let mut pois: Vec<PoiRow> = Vec::new();
        type PlaceRow = (String, &'static str, String, String, f64, f64, Option<i64>);
        let mut places_rows: Vec<PlaceRow> = Vec::new();
        for (layer, path) in &files {
            hdx_each(path, &flag2, |m, lat, lon| {
                let Some(il) = hdx_il(m, lat, lon, &wanted2) else { return };
                let Some(id) = hdx_osm_id(m) else { return };
                let amenity = prop(m, "amenity").unwrap_or("");
                match *layer {
                    "health_facilities" => {
                        let tags = serde_json::json!({"amenity": amenity, "healthcare": prop(m, "healthcare").unwrap_or(""), "name": prop(m, "name").unwrap_or("")});
                        let Some(cat) = classify(&["hospital", "clinic", "pharmacy", "blood"], &tags) else { return };
                        let name = hdx_name(m).unwrap_or_else(|| cat.to_string());
                        pois.push(PoiRow { id, cat, name, il, address: hdx_address(m), phone: None, lat, lon });
                    }
                    "education_facilities" => {
                        if !matches!(amenity, "school" | "college" | "university") {
                            return;
                        }
                        let Some(name) = hdx_name(m) else { return };
                        pois.push(PoiRow { id, cat: "shelter_school", name, il, address: hdx_address(m), phone: None, lat, lon });
                    }
                    "points_of_interest" => {
                        if amenity != "place_of_worship" {
                            return;
                        }
                        let Some(name) = hdx_name(m) else { return };
                        if !is_mosque_like(&name) {
                            return;
                        }
                        pois.push(PoiRow { id, cat: "shelter_mosque", name, il, address: hdx_address(m), phone: None, lat, lon });
                    }
                    _ => {
                        let kind = match prop(m, "place").unwrap_or("") {
                            "city" => "city",
                            "town" => "town",
                            "village" | "hamlet" => "village",
                            "suburb" | "neighbourhood" | "quarter" => "neighbourhood",
                            _ => return,
                        };
                        let Some(name) = hdx_name(m) else { return };
                        let pop = prop(m, "population").and_then(|s| s.replace(['.', ','], "").parse().ok());
                        let code = wanted2.iter().find(|(_, v)| **v == il).map(|(k, _)| k.clone()).unwrap_or_default();
                        places_rows.push((name, kind, il, code, lat, lon, pop));
                    }
                }
            })?;
        }
        let n = pois.len() + places_rows.len();
        if n == 0 {
            return Err(anyhow!("dosyada uygun kayıt bulunamadı"));
        }
        if stopped(&flag2) {
            return Err(anyhow!(STOPPED));
        }
        let ils: Vec<String> = wanted2.values().cloned().collect();
        st(&app2)
            .with_db(|c| {
                let tx = c.unchecked_transaction()?;
                // Yeni anlık görüntü eskisinin yerini alır (OSM'den silinen yerler de kalkar)
                let cats: &[&str] = match what2.as_str() {
                    "health" => &["hospital", "clinic", "pharmacy", "blood"],
                    "shelters" => &["shelter_school", "shelter_mosque"],
                    _ => &[],
                };
                for il in &ils {
                    for cat in cats {
                        tx.execute("DELETE FROM pois WHERE category=?1 AND il=?2 AND id LIKE 'osm-%'", params![cat, il])?;
                    }
                }
                {
                    let mut ins = tx.prepare("INSERT OR REPLACE INTO pois(id, category, name, il, address, phone, lat, lon, source, data_date) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)")?;
                    for r in &pois {
                        ins.execute(params![r.id, r.cat, r.name, r.il, r.address, r.phone, r.lat, r.lon, "OpenStreetMap (ODbL) · HOT/HDX", date])?;
                    }
                }
                if what2 == "places" {
                    for code in wanted2.keys() {
                        places::clear_source(&tx, &format!("osm-{code}"))?;
                    }
                    for (name, kind, il, code, lat, lon, pop) in &places_rows {
                        places::insert(&tx, name, kind, Some(il), "TR", *lat, *lon, *pop, &format!("osm-{code}"))?;
                    }
                }
                tx.commit()?;
                Ok(())
            })
            .map_err(|e| anyhow!(e))?;
        Ok(n)
    });
    tokio::pin!(job);
    let res = loop {
        tokio::select! {
            r = &mut job => break r,
            _ = tokio::time::sleep(std::time::Duration::from_millis(200)) => {
                if stopped(stop) {
                    flag.0.store(1, Ordering::Relaxed);
                }
            }
        }
    };
    for (layer, _) in layers {
        let _ = std::fs::remove_file(st(app).cfg().sub("cache")?.join("hdx").join(format!("{layer}.zip")));
    }
    let n = res??;
    p.message(format!("{n} kayıt kaydedildi (OpenStreetMap · HOT/HDX)"));
    Ok(Outcome::Completed)
}

/// OSM toplanma noktaları: Türkiye'de yalnızca birkaç yüz kayıt olduğundan tek sorguda alınır,
/// il bilgisi gömülü il sınırlarından bulunur.
async fn import_assembly_osm_country(app: &AppHandle, arg: Option<&str>, stop: &AtomicU8, p: &Progress) -> Result<Outcome> {
    let wanted: std::collections::HashMap<String, String> = targets(arg)?.into_iter().map(|x| (x.code, x.name)).collect();
    p.message("OpenStreetMap toplanma noktaları alınıyor (tüm Türkiye)…");
    let pool = OverpassPool::new();
    // Alan (area) araması sunucuda çok pahalı (504); Türkiye'yi kapsayan sınır kutusu ~15 sn sürer.
    // Komşu ülkelerden gelen noktalar il sınırı denetiminde elenir. Başarısız olursa iki yarıya bölünür.
    let q = |b: &str| format!(r#"[out:json][timeout:90];nwr["emergency"="assembly_point"]({b});out center tags;"#);
    let mut els: Vec<Value> = Vec::new();
    match overpass(app, &q("35.8,25.6,42.2,44.9"), stop, &pool).await {
        Ok(v) => els = v.get("elements").and_then(|e| e.as_array()).cloned().unwrap_or_default(),
        Err(_) if stopped(stop) => return Ok(Outcome::Interrupted),
        Err(_) => {
            for b in ["35.8,25.6,42.2,35.2", "35.8,35.2,42.2,44.9"] {
                let v = overpass(app, &q(b), stop, &pool).await?;
                els.extend(v.get("elements").and_then(|e| e.as_array()).cloned().unwrap_or_default());
            }
        }
    }
    let date = today();
    let n = st(app)
        .with_db(|c| {
            let tx = c.unchecked_transaction()?;
            let mut n = 0;
            for e in &els {
                let Some((lat, lon)) = element_point(e) else { continue };
                let Some(il) = places::province_code_at(lat, lon).and_then(|code| wanted.get(&code).cloned()) else { continue };
                let tags = e.get("tags").cloned().unwrap_or(Value::Null);
                let id = format!("osm-{}-{}", e.get("type").and_then(|t| t.as_str()).unwrap_or("n"), e.get("id").and_then(|t| t.as_i64()).unwrap_or(0));
                let name = tags.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
                insert_assembly(&tx, &Assembly {
                    id,
                    il,
                    ilce: tags.get("addr:district").and_then(|v| v.as_str()).map(title_tr).unwrap_or_default(),
                    mahalle: tags.get("addr:neighbourhood").or_else(|| tags.get("addr:suburb")).and_then(|v| v.as_str()).map(title_tr).unwrap_or_default(),
                    name: if name.is_empty() { "Toplanma Alanı".into() } else { name },
                    address: address_of(&tags),
                    lat,
                    lon,
                    source: "OpenStreetMap (ODbL)".into(),
                    data_date: date.clone(),
                    user_added: false,
                })?;
                n += 1;
            }
            tx.commit()?;
            Ok(n)
        })
        .map_err(|e| anyhow!(e))?;
    p.bytes(1, 1);
    p.message(format!("{n} toplanma noktası kaydedildi"));
    Ok(Outcome::Completed)
}

// ---------------------------------------------------------------- Toplanma alanları

#[derive(Debug, Clone, Serialize)]
pub struct Assembly {
    pub id: String,
    pub il: String,
    pub ilce: String,
    pub mahalle: String,
    pub name: String,
    pub address: Option<String>,
    pub lat: f64,
    pub lon: f64,
    pub source: String,
    pub data_date: String,
    pub user_added: bool,
}

pub fn title_tr(s: &str) -> String {
    // "KAHRAMANMARAŞ" → "Kahramanmaraş" (Türkçe büyük/küçük harf kurallarıyla)
    s.split_whitespace()
        .map(|w| {
            let mut out = String::new();
            for (i, c) in w.chars().enumerate() {
                if i == 0 {
                    out.push(match c {
                        'i' => 'İ',
                        'ı' => 'I',
                        _ => c.to_uppercase().next().unwrap_or(c),
                    });
                } else {
                    out.push(match c {
                        'I' => 'ı',
                        'İ' => 'i',
                        _ => c.to_lowercase().next().unwrap_or(c),
                    });
                }
            }
            out
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn insert_assembly(conn: &Connection, a: &Assembly) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO assembly(id, il, ilce, mahalle, il_f, ilce_f, mahalle_f, name, address, lat, lon, source, data_date, user_added)
         VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
        params![a.id, a.il, a.ilce, a.mahalle, fold(&a.il), fold(&a.ilce), fold(&a.mahalle), a.name, a.address, a.lat, a.lon, a.source, a.data_date, a.user_added as i64],
    )?;
    Ok(())
}

/// Toplanma alanının ili. Resmî kayıttaki ad (`il_adi`) bilinen bir ilse o, değilse
/// koordinatın düştüğü il kullanılır; ikisi de yoksa boş kalır (yanlış il yazılmaz).
fn afad_province(il_adi: Option<&str>, lat: f64, lon: f64, provs: &[Province]) -> String {
    il_adi
        .and_then(|n| provs.iter().find(|p| fold(&p.name) == fold(n)))
        .or_else(|| places::province_code_at(lat, lon).and_then(|code| provs.iter().find(|p| p.code == code)))
        .map(|p| p.name.clone())
        .unwrap_or_default()
}

/// RKursatV deposundaki il JSON yapısını çözer.
///
/// Dosyadaki il → ilçe → mahalle başlıkları alanın yerini DEĞİL, e-Devlet'te sorgulanan mahalleyi
/// gösterir; altındaki alanlar başka ilde olabilir (ör. Adana dosyasında yalnızca başka illerin alanları var)
/// ve aynı alan yüzlerce mahallenin altında tekrarlanır. Bu yüzden konum bilgisi alanın kendi
/// kaydından okunur ve her kimlik bir kez döndürülür (tekrarlar yalnızca saklanmayan `sokak_adi`nda farklıdır).
pub fn parse_afad_province(v: &Value, data_date: &str) -> Vec<Assembly> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let provs = provinces();
    let Some(obj) = v.as_object() else { return out };
    for il in obj.values() {
        let Some(ilceler) = il.get("ilceler").and_then(|x| x.as_object()) else { continue };
        for ilce in ilceler.values() {
            let Some(mahalleler) = ilce.get("mahalleler").and_then(|x| x.as_object()) else { continue };
            for mah in mahalleler.values() {
                let Some(areas) = mah.get("toplanmaAlanlari").and_then(|x| x.as_object()) else { continue };
                for (id, a) in areas {
                    let (Some(lon), Some(lat)) = (a.get("x").and_then(|v| v.as_f64()), a.get("y").and_then(|v| v.as_f64())) else { continue };
                    if !valid_coord(lat, lon) || !seen.insert(id.as_str()) {
                        continue;
                    }
                    let s = |k: &str| a.get(k).and_then(|v| v.as_str()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
                    out.push(Assembly {
                        id: format!("afad-{id}"),
                        il: afad_province(s("il_adi").as_deref(), lat, lon, &provs),
                        ilce: s("ilce_adi").map(|n| title_tr(&n)).unwrap_or_default(),
                        mahalle: s("mahalle_adi").map(|n| title_tr(&n)).unwrap_or_default(),
                        name: s("tesis_adi").map(|n| title_tr(&n)).unwrap_or_else(|| "Toplanma Alanı".into()),
                        address: s("acik_adres"),
                        lat,
                        lon,
                        source: "AFAD (e-Devlet) – RKursatV açık veri aynası".into(),
                        data_date: data_date.into(),
                        user_added: false,
                    });
                }
            }
        }
    }
    out
}

/// AFAD kayıtlarının ilini koordinatlarından yeniden bulur; düzeltilen kayıt sayısını döndürür.
/// 1.4.1 ve öncesi (uygulama ve veri paketi betiği) il olarak sorgulanan mahallenin ilini yazıyordu.
fn fix_afad_provinces(conn: &Connection) -> Result<usize> {
    let names: std::collections::HashMap<String, String> = provinces().into_iter().map(|p| (p.code, p.name)).collect();
    let rows: Vec<(String, String, f64, f64)> = conn
        .prepare("SELECT id, il, lat, lon FROM assembly WHERE id LIKE 'afad-%'")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
        .collect::<std::result::Result<_, _>>()?;
    let mut n = 0;
    for (id, il, lat, lon) in rows {
        let Some(real) = places::province_code_at(lat, lon).and_then(|code| names.get(&code)) else { continue };
        if *real != il {
            n += conn.execute("UPDATE assembly SET il=?2, il_f=?3 WHERE id=?1", params![id, real, fold(real)])?;
        }
    }
    Ok(n)
}

/// Eski sürümle kurulmuş yanlış il bilgisini, veritabanı ilk açıldığında bir kez düzeltir (internet gerekmez).
pub fn repair_afad_provinces(conn: &Connection) -> Result<()> {
    const KEY: &str = "assembly_afad_il_fix";
    if crate::db::kv_get(conn, KEY)?.is_some() {
        return Ok(());
    }
    let tx = conn.unchecked_transaction()?;
    fix_afad_provinces(&tx)?;
    crate::db::kv_set(&tx, KEY, "1")?;
    tx.commit()?;
    Ok(())
}

async fn github_file_date(app: &AppHandle, path: &str) -> Option<String> {
    let url = format!("{AFAD_REPO_API}/commits?path={path}&per_page=1");
    let v: Value = st(app).http.get(url).header("Accept", "application/vnd.github+json").timeout(std::time::Duration::from_secs(20)).send().await.ok()?.json().await.ok()?;
    v.get(0)?.get("commit")?.get("committer")?.get("date")?.as_str()?.get(..10).map(|d| d.to_string())
}

/// JSON'u 3 denemeye kadar (artan bekleme ile) indirir; geçici ağ kesintilerinde işi düşürmez.
async fn get_json_retry(http: &reqwest::Client, url: &str, stop: &AtomicU8) -> Result<Value> {
    let mut last = anyhow!("ulaşılamadı");
    for attempt in 0..3u64 {
        if attempt > 0 {
            for _ in 0..(attempt * 5) {
                if stopped(stop) {
                    return Err(anyhow!(STOPPED));
                }
                tokio::time::sleep(std::time::Duration::from_secs(1)).await;
            }
        }
        match http.get(url).timeout(std::time::Duration::from_secs(120)).send().await {
            Ok(r) if r.status().is_success() => match r.text().await {
                Ok(t) => match serde_json::from_str::<Value>(&t) {
                    Ok(v) => return Ok(v),
                    Err(_) => last = anyhow!("yanıt eksik geldi"),
                },
                Err(_) => last = anyhow!("bağlantı yarıda kesildi"),
            },
            Ok(r) => last = anyhow!("HTTP {}", r.status().as_u16()),
            Err(e) => last = anyhow!("{e}"),
        }
    }
    Err(last)
}

async fn import_assembly_afad(app: &AppHandle, stop: &AtomicU8, p: &Progress) -> Result<Outcome> {
    let http = st(app).http.clone();
    p.message("İl listesi alınıyor…");
    let mut names: Vec<String> = match http.get(format!("{AFAD_REPO_API}/contents/iller")).header("Accept", "application/vnd.github+json").timeout(std::time::Duration::from_secs(20)).send().await {
        Ok(r) if r.status().is_success() => {
            let v: Value = r.json().await.unwrap_or(Value::Null);
            v.as_array()
                .map(|a| a.iter().filter_map(|x| x.get("name").and_then(|n| n.as_str()).map(|s| s.to_string())).filter(|n| n.ends_with(".json") && !n.contains("Toplu")).collect())
                .unwrap_or_default()
        }
        _ => vec![],
    };
    if names.is_empty() {
        // GitHub API'sine ulaşılamazsa (ör. saatlik istek sınırı) bilinen il dosyaları kullanılır
        names = ["Adana", "Adiyaman", "Diyarbakir", "Gaziantep", "Hatay", "Kahramanmaras", "Kilis", "Malatya", "Osmaniye", "Sanliurfa"].iter().map(|s| format!("{s}.json")).collect();
    }
    let total = names.len() as u64;
    // Aynı alan birden çok il dosyasında geçer; gerçekte saklanan alanlar sayılır
    let mut saved = std::collections::HashSet::new();
    for (i, name) in names.iter().enumerate() {
        if stopped(stop) {
            return Ok(Outcome::Interrupted);
        }
        p.message(format!("{} indiriliyor…", name.trim_end_matches(".json")));
        p.bytes(i as u64, total);
        let date = github_file_date(app, &format!("iller/{name}")).await.unwrap_or_else(today);
        let v = match get_json_retry(&http, &format!("{AFAD_RAW}{name}"), stop).await {
            Ok(v) => v,
            Err(_) if stopped(stop) => return Ok(Outcome::Interrupted),
            Err(e) => return Err(anyhow!("{} dosyası alınamadı: {e}", name.trim_end_matches(".json"))),
        };
        let list = parse_afad_province(&v, &date);
        st(app).with_db(|c| {
            let tx = c.unchecked_transaction()?;
            for a in &list {
                insert_assembly(&tx, a)?;
            }
            tx.commit()?;
            Ok(())
        }).map_err(|e| anyhow!(e))?;
        saved.extend(list.into_iter().map(|a| a.id));
    }
    if saved.is_empty() {
        return Err(anyhow!("Kaynakta toplanma alanı kaydı bulunamadı (dosya biçimi değişmiş olabilir)"));
    }
    p.bytes(total, total);
    p.message(format!("{} toplanma alanı kaydedildi", saved.len()));
    Ok(Outcome::Completed)
}

pub fn assembly_search(conn: &Connection, il: Option<&str>, ilce: Option<&str>, mahalle: Option<&str>, q: Option<&str>, limit: usize) -> Result<Vec<Assembly>> {
    let f = |s: Option<&str>| s.filter(|x| !x.trim().is_empty()).map(|x| fold(x.trim()));
    let qf = f(q).map(|s| format!("%{s}%"));
    let mut stmt = conn.prepare(
        "SELECT id, il, ilce, mahalle, name, address, lat, lon, source, data_date, user_added FROM assembly
         WHERE (?1 IS NULL OR il_f = ?1) AND (?2 IS NULL OR ilce_f = ?2) AND (?3 IS NULL OR mahalle_f = ?3)
           AND (?4 IS NULL OR mahalle_f LIKE ?4 OR ilce_f LIKE ?4 OR tr_fold(name) LIKE ?4)
         ORDER BY il, ilce, mahalle, name LIMIT ?5",
    )?;
    let rows = stmt.query_map(params![f(il), f(ilce), f(mahalle), qf, limit as i64], row_assembly)?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

/// Harita görünüm alanındaki toplanma alanları (bbox: batı, güney, doğu, kuzey).
pub fn assembly_bbox(conn: &Connection, b: [f64; 4], limit: usize) -> Result<Vec<Assembly>> {
    let mut stmt = conn.prepare(
        "SELECT id, il, ilce, mahalle, name, address, lat, lon, source, data_date, user_added FROM assembly WHERE lon BETWEEN ?1 AND ?3 AND lat BETWEEN ?2 AND ?4 LIMIT ?5",
    )?;
    let v = stmt.query_map(params![b[0], b[1], b[2], b[3], limit as i64], row_assembly)?.filter_map(|x| x.ok()).collect();
    Ok(v)
}

fn row_assembly(r: &rusqlite::Row) -> rusqlite::Result<Assembly> {
    Ok(Assembly {
        id: r.get(0)?,
        il: r.get(1)?,
        ilce: r.get(2)?,
        mahalle: r.get(3)?,
        name: r.get(4)?,
        address: r.get(5)?,
        lat: r.get(6)?,
        lon: r.get(7)?,
        source: r.get(8)?,
        data_date: r.get(9)?,
        user_added: r.get::<_, i64>(10)? != 0,
    })
}

/// En yakın toplanma alanları (kuş uçuşu).
pub fn assembly_nearest(conn: &Connection, lat: f64, lon: f64, limit: usize) -> Result<Vec<(Assembly, f64)>> {
    let d = 0.5;
    let mut stmt = conn.prepare(
        "SELECT id, il, ilce, mahalle, name, address, lat, lon, source, data_date, user_added FROM assembly WHERE lat BETWEEN ?1 AND ?2 AND lon BETWEEN ?3 AND ?4",
    )?;
    let mut v: Vec<(Assembly, f64)> = stmt
        .query_map(params![lat - d, lat + d, lon - d, lon + d], row_assembly)?
        .filter_map(|r| r.ok())
        .map(|a| {
            let km = places::haversine_km(lat, lon, a.lat, a.lon);
            (a, km)
        })
        .collect();
    v.sort_by(|a, b| a.1.total_cmp(&b.1));
    v.truncate(limit);
    Ok(v)
}

/// İl → ilçe → mahalle seçim listeleri.
pub fn assembly_admin(conn: &Connection, il: Option<&str>, ilce: Option<&str>) -> Result<Vec<String>> {
    let sql = match (il, ilce) {
        (None, _) => "SELECT DISTINCT il FROM assembly ORDER BY il",
        (Some(_), None) => "SELECT DISTINCT ilce FROM assembly WHERE il_f = ?1 ORDER BY ilce",
        (Some(_), Some(_)) => "SELECT DISTINCT mahalle FROM assembly WHERE il_f = ?1 AND ilce_f = ?2 ORDER BY mahalle",
    };
    let mut stmt = conn.prepare(sql)?;
    let a = il.map(fold).unwrap_or_default();
    let b = ilce.map(fold).unwrap_or_default();
    let rows: Vec<String> = match (il, ilce) {
        (None, _) => stmt.query_map([], |r| r.get(0))?.collect::<std::result::Result<_, _>>()?,
        (Some(_), None) => stmt.query_map(params![a], |r| r.get(0))?.collect::<std::result::Result<_, _>>()?,
        _ => stmt.query_map(params![a, b], |r| r.get(0))?.collect::<std::result::Result<_, _>>()?,
    };
    Ok(rows)
}

// ---------------------------------------------------------------- OSM (Overpass)

fn overpass_filter(cat: &str) -> &'static str {
    match cat {
        "assembly" => r#"nwr["emergency"="assembly_point"](area.a);"#,
        "hospital" => r#"nwr["amenity"="hospital"](area.a);"#,
        "clinic" => r#"nwr["amenity"~"^(clinic|doctors)$"](area.a);nwr["healthcare"="centre"](area.a);"#,
        "pharmacy" => r#"nwr["amenity"="pharmacy"](area.a);"#,
        "blood" => r#"nwr["healthcare"="blood_donation"](area.a);nwr["amenity"="blood_bank"](area.a);nwr["name"~"Kan Merkezi|Kan Bağış",i](area.a);"#,
        "shelter_school" => r#"nwr["amenity"="school"](area.a);"#,
        "shelter_mosque" => r#"nwr["amenity"="place_of_worship"]["religion"="muslim"](area.a);"#,
        "shelter_sports" => r#"nwr["leisure"~"^(sports_centre|sports_hall|stadium)$"](area.a);"#,
        _ => "",
    }
}

/// Overpass yanıt gövdesini doğrular. Sunucular yoğunken 200 koduyla HTML hata sayfası,
/// yarıda kesilmiş JSON ya da "runtime error" notlu eksik sonuç döndürebilir.
pub fn parse_overpass(body: &str) -> std::result::Result<Value, String> {
    let t = body.trim_start();
    if !t.starts_with('{') {
        let low = t.to_lowercase();
        return Err(if low.contains("rate_limited") || low.contains("too many") {
            "istek sınırına ulaşıldı".into()
        } else if low.contains("timeout") || low.contains("too busy") || low.contains("gateway") {
            "sunucu meşgul".into()
        } else {
            "sunucu veri yerine hata sayfası döndürdü".into()
        });
    }
    let v: Value = serde_json::from_str(t).map_err(|_| "yanıt eksik geldi (bağlantı yarıda kesildi)".to_string())?;
    if let Some(r) = v.get("remark").and_then(|r| r.as_str()) {
        if r.contains("runtime error") || r.contains("timed out") || r.contains("out of memory") {
            return Err(format!("sorgu tamamlanamadı: {r}"));
        }
    }
    if v.get("elements").map(|e| !e.is_array()).unwrap_or(true) {
        return Err("yanıtta veri listesi yok".into());
    }
    Ok(v)
}

/// Dosyalardan ve elle girilen koordinatların geçerliliği (NaN dahil).
pub fn valid_coord(lat: f64, lon: f64) -> bool {
    (-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon) && !(lat == 0.0 && lon == 0.0)
}

/// Durdurma isteği sırasında Overpass beklemesinden çıkıldığını belirten hata metni.
const STOPPED: &str = "durduruldu";

/// Durdurma bayrağı kalkana kadar bekler (200 ms aralıkla). `select!` ile uzun bir
/// isteği anında kesmek için kullanılır.
pub async fn until_stopped(stop: &AtomicU8) {
    while !stopped(stop) {
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
}

/// Bir yanıtın, aynanın bu iş boyunca kullanılamayacağını gösterip göstermediği
/// (kalıcı engel, kurulu olmayan veritabanı vb.).
pub fn overpass_mirror_broken(body: &str) -> bool {
    let low = body.to_lowercase();
    ["banned", "no such file or directory", "osm3s_osm_base", "dispatcher_client", "unix_socket"].iter().any(|k| low.contains(k))
}

/// Bir işin Overpass aynaları: bozuk bulunanlar işaretlenir ve tekrar denenmez.
pub struct OverpassPool {
    dead: std::sync::Mutex<Vec<bool>>,
    last: std::sync::Mutex<String>,
}

impl Default for OverpassPool {
    fn default() -> Self {
        Self::new()
    }
}

impl OverpassPool {
    pub fn new() -> Self {
        Self { dead: std::sync::Mutex::new(vec![false; OVERPASS.len()]), last: std::sync::Mutex::new("sunucuya ulaşılamadı".into()) }
    }
    fn alive(&self) -> Vec<usize> {
        let d = self.dead.guard();
        (0..OVERPASS.len()).filter(|i| !d[*i]).collect()
    }
    fn kill(&self, i: usize, why: &str) {
        self.dead.guard()[i] = true;
        self.note(i, why);
    }
    fn note(&self, i: usize, why: &str) {
        let host = OVERPASS[i].split('/').nth(2).unwrap_or(OVERPASS[i]);
        *self.last.guard() = format!("{host}: {why}");
    }
    pub fn last_error(&self) -> String {
        self.last.guard().clone()
    }
}

/// Overpass sorgusu: canlı aynalar sırayla denenir; tüm tur başarısızsa 5 ve 15 sn
/// beklenip yeniden denenir. Her istek ve bekleme durdurma isteğiyle anında kesilir.
async fn overpass(app: &AppHandle, query: &str, stop: &AtomicU8, pool: &OverpassPool) -> Result<Value> {
    let http = st(app).http.clone();
    for wait in [0u64, 5, 15] {
        tokio::select! {
            _ = tokio::time::sleep(std::time::Duration::from_secs(wait)) => {}
            _ = until_stopped(stop) => return Err(anyhow!(STOPPED)),
        }
        let alive = pool.alive();
        if alive.is_empty() {
            break;
        }
        for i in alive {
            let req = async {
                let r = http.post(OVERPASS[i]).form(&[("data", query)]).timeout(std::time::Duration::from_secs(75)).send().await?;
                let status = r.status();
                let body = r.text().await?;
                Ok::<_, reqwest::Error>((status, body))
            };
            let res = tokio::select! {
                r = req => r,
                _ = until_stopped(stop) => return Err(anyhow!(STOPPED)),
            };
            match res {
                Ok((status, body)) if overpass_mirror_broken(&body) => pool.kill(i, &format!("kullanılamıyor (HTTP {})", status.as_u16())),
                Ok((status, body)) if status.is_success() => match parse_overpass(&body) {
                    Ok(v) => return Ok(v),
                    Err(e) => pool.note(i, &e),
                },
                Ok((status, _)) if status.as_u16() == 429 => pool.note(i, "istek sınırına ulaşıldı"),
                Ok((status, _)) if status.as_u16() == 504 => pool.note(i, "sorgu çok büyük ya da sunucu meşgul (504)"),
                Ok((status, _)) => pool.note(i, &format!("HTTP {}", status.as_u16())),
                Err(e) if e.is_timeout() => pool.note(i, "zaman aşımı"),
                Err(e) if e.is_connect() => pool.kill(i, "bağlantı kurulamadı"),
                Err(_) => pool.note(i, "bağlantı yarıda kesildi"),
            }
        }
    }
    Err(anyhow!("OpenStreetMap sunucuları yanıt vermedi ({})", pool.last_error()))
}

/// Bir il için sorgu: önce tek sorgu, sunucu zaman aşımına düşerse parçalara bölünür.
async fn overpass_province(app: &AppHandle, area: &str, parts: &[String], out: &str, stop: &AtomicU8, pool: &OverpassPool) -> Result<Vec<Value>> {
    let q = |body: &str| format!("[out:json][timeout:120];{area}->.a;({body});{out};");
    let all: String = parts.concat();
    match overpass(app, &q(&all), stop, pool).await {
        Ok(v) => return Ok(v.get("elements").and_then(|e| e.as_array()).cloned().unwrap_or_default()),
        Err(e) if stopped(stop) || parts.len() < 2 || pool.alive().is_empty() => return Err(e),
        Err(_) => {}
    }
    let mut els = Vec::new();
    for part in parts {
        let v = overpass(app, &q(part), stop, pool).await?;
        els.extend(v.get("elements").and_then(|e| e.as_array()).cloned().unwrap_or_default());
    }
    Ok(els)
}

/// İl il Overpass işi: en çok OVERPASS_PARALLEL il aynı anda sorgulanır, sonuçlar geldikçe
/// `store` ile veritabanına yazılır. Tamamlanan iller saklanır; durdurulunca anında çıkılır.
#[allow(clippy::too_many_arguments)]
async fn per_province(
    app: &AppHandle,
    job: &str,
    arg: Option<&str>,
    stop: &AtomicU8,
    p: &Progress,
    parts_of: impl Fn(&Province) -> Vec<String>,
    out: &str,
    mut store: impl FnMut(&Province, &[Value]) -> Result<usize>,
) -> Result<Outcome> {
    use futures_util::StreamExt;
    let list = targets(arg)?;
    let total = list.len() as u64;
    let mut prog = ProvinceProgress::load(app, job, arg);
    let todo: Vec<Province> = list.iter().filter(|x| !prog.has(&x.code)).cloned().collect();
    let mut done = total - todo.len() as u64;
    p.bytes(done, total);
    p.message(format!("{} il sorgulanıyor…", todo.len()));
    let pool = OverpassPool::new();
    let pool = &pool;
    let parts_of = &parts_of;
    let mut stream = futures_util::stream::iter(todo.into_iter().map(|prov| async move {
        let area = format!("area[\"ISO3166-2\"=\"TR-{}\"][\"admin_level\"=\"4\"]", prov.code);
        let r = overpass_province(app, &area, &parts_of(&prov), out, stop, pool).await;
        (prov, r)
    }))
    .buffer_unordered(OVERPASS_PARALLEL);
    let (mut failed, mut count) = (Vec::new(), 0usize);
    loop {
        let next = tokio::select! {
            n = stream.next() => n,
            _ = until_stopped(stop) => return Ok(Outcome::Interrupted),
        };
        let Some((prov, r)) = next else { break };
        match r {
            Ok(els) => {
                count += store(&prov, &els)?;
                prog.mark(app, &prov.code);
                done += 1;
                p.bytes(done, total);
                p.message(format!("{} il tamam · {} ({count} kayıt)", done, prov.name));
            }
            Err(_) if stopped(stop) => return Ok(Outcome::Interrupted),
            Err(_) => failed.push(prov.name.clone()),
        }
        // Hiç ayna kalmadıysa kalan illeri beklemeden bitir
        if pool.alive().is_empty() {
            break;
        }
    }
    if pool.alive().is_empty() && (done < total) {
        return Err(anyhow!(
            "OpenStreetMap sunucularına şu an ulaşılamıyor ({}). Alınan {} il kaydedildi; ▶ ile daha sonra kalan iller indirilir.",
            pool.last_error(),
            done
        ));
    }
    p.message(format!("{count} kayıt kaydedildi"));
    finish_provinces(app, &prog, &failed, Some(pool.last_error()))
}

/// İl il çalışan işlerde tamamlanan illeri saklar; iş yeniden başlatıldığında yalnızca
/// kalan iller indirilir.
struct ProvinceProgress {
    key: String,
    done: std::collections::BTreeSet<String>,
}

impl ProvinceProgress {
    fn load(app: &AppHandle, job: &str, arg: Option<&str>) -> Self {
        let key = format!("progress:{job}:{}", arg.unwrap_or("all"));
        let done = st(app)
            .try_db(|c| crate::db::kv_get(c, &key))
            .flatten()
            .map(|v| v.split(',').filter(|x| !x.is_empty()).map(|x| x.to_string()).collect())
            .unwrap_or_default();
        Self { key, done }
    }
    fn has(&self, code: &str) -> bool {
        self.done.contains(code)
    }
    fn mark(&mut self, app: &AppHandle, code: &str) {
        self.done.insert(code.to_string());
        let v = self.done.iter().cloned().collect::<Vec<_>>().join(",");
        let _ = st(app).with_db(|c| crate::db::kv_set(c, &self.key, &v));
    }
    fn clear(&self, app: &AppHandle) {
        let _ = st(app).with_db(|c| crate::db::kv_set(c, &self.key, ""));
    }
}

/// Başarısız iller varsa anlaşılır bir hata, yoksa tamamlandı.
fn finish_provinces(app: &AppHandle, prog: &ProvinceProgress, failed: &[String], last: Option<String>) -> Result<Outcome> {
    if failed.is_empty() {
        prog.clear(app);
        return Ok(Outcome::Completed);
    }
    Err(anyhow!(
        "{} il alınamadı ({}). Diğer iller kaydedildi; ▶ ile sürdürdüğünüzde yalnızca bu iller yeniden denenir. Son hata: {}",
        failed.len(),
        failed.join(", "),
        last.unwrap_or_default()
    ))
}

fn targets(arg: Option<&str>) -> Result<Vec<Province>> {
    match arg.filter(|s| !s.is_empty() && *s != "all") {
        Some(code) => {
            let codes: Vec<&str> = code.split(',').collect();
            let v: Vec<Province> = codes.iter().filter_map(|c| places::province(c)).collect();
            if v.is_empty() {
                Err(anyhow!("İl bulunamadı: {code}"))
            } else {
                Ok(v)
            }
        }
        None => Ok(provinces()),
    }
}

fn element_point(e: &Value) -> Option<(f64, f64)> {
    if let (Some(la), Some(lo)) = (e.get("lat").and_then(|v| v.as_f64()), e.get("lon").and_then(|v| v.as_f64())) {
        return Some((la, lo));
    }
    let c = e.get("center")?;
    Some((c.get("lat")?.as_f64()?, c.get("lon")?.as_f64()?))
}

fn address_of(tags: &Value) -> Option<String> {
    let g = |k: &str| tags.get(k).and_then(|v| v.as_str()).map(|s| s.to_string());
    if let Some(full) = g("addr:full") {
        return Some(full);
    }
    let parts: Vec<String> = ["addr:street", "addr:housenumber", "addr:neighbourhood", "addr:district", "addr:city"].iter().filter_map(|k| g(k)).collect();
    (!parts.is_empty()).then(|| parts.join(", "))
}

fn classify(cat_list: &[&str], tags: &Value) -> Option<&'static str> {
    let g = |k: &str| tags.get(k).and_then(|v| v.as_str()).unwrap_or("");
    let name = g("name").to_lowercase();
    let pick: &[(&str, bool)] = &[
        ("assembly", g("emergency") == "assembly_point"),
        ("blood", g("healthcare") == "blood_donation" || g("amenity") == "blood_bank" || name.contains("kan merkezi") || name.contains("kan bağış")),
        ("hospital", g("amenity") == "hospital"),
        ("pharmacy", g("amenity") == "pharmacy"),
        ("clinic", matches!(g("amenity"), "clinic" | "doctors") || g("healthcare") == "centre"),
        ("shelter_school", g("amenity") == "school"),
        ("shelter_mosque", g("amenity") == "place_of_worship"),
        ("shelter_sports", matches!(g("leisure"), "sports_centre" | "sports_hall" | "stadium")),
    ];
    for (c, ok) in pick {
        if *ok && cat_list.contains(c) {
            return Some(match *c {
                "assembly" => "assembly",
                "blood" => "blood",
                "hospital" => "hospital",
                "pharmacy" => "pharmacy",
                "clinic" => "clinic",
                "shelter_school" => "shelter_school",
                "shelter_mosque" => "shelter_mosque",
                _ => "shelter_sports",
            });
        }
    }
    None
}

async fn import_osm_category(app: &AppHandle, arg: Option<&str>, cats: &[&str], stop: &AtomicU8, p: &Progress) -> Result<Outcome> {
    let date = today();
    let parts_of = |_: &Province| cats.iter().map(|c| overpass_filter(c).to_string()).filter(|x| !x.is_empty()).collect::<Vec<_>>();
    let store = |prov: &Province, els: &[Value]| -> Result<usize> {
        st(app).with_db(|c| {
            let tx = c.unchecked_transaction()?;
            let mut n = 0;
            for e in els {
                let Some((lat, lon)) = element_point(e) else { continue };
                let tags = e.get("tags").cloned().unwrap_or(Value::Null);
                let Some(cat) = classify(cats, &tags) else { continue };
                let id = format!("osm-{}-{}", e.get("type").and_then(|t| t.as_str()).unwrap_or("n"), e.get("id").and_then(|t| t.as_i64()).unwrap_or(0));
                let name = tags.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
                if cat == "assembly" {
                    insert_assembly(&tx, &Assembly {
                        id,
                        il: prov.name.clone(),
                        ilce: tags.get("addr:district").and_then(|v| v.as_str()).map(title_tr).unwrap_or_default(),
                        mahalle: tags.get("addr:neighbourhood").or_else(|| tags.get("addr:suburb")).and_then(|v| v.as_str()).map(title_tr).unwrap_or_default(),
                        name: if name.is_empty() { "Toplanma Alanı".into() } else { name },
                        address: address_of(&tags),
                        lat,
                        lon,
                        source: "OpenStreetMap (ODbL)".into(),
                        data_date: date.clone(),
                        user_added: false,
                    })?;
                } else {
                    if name.is_empty() && cat.starts_with("shelter") {
                        continue;
                    }
                    let phone = tags.get("phone").or_else(|| tags.get("contact:phone")).and_then(|v| v.as_str()).map(|s| s.to_string());
                    tx.execute(
                        "INSERT OR REPLACE INTO pois(id, category, name, il, address, phone, lat, lon, source, data_date) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
                        params![id, cat, if name.is_empty() { cat.to_string() } else { name }, prov.name, address_of(&tags), phone, lat, lon, "OpenStreetMap (ODbL)", date],
                    )?;
                }
                n += 1;
            }
            tx.commit()?;
            Ok(n)
        })
        .map_err(|e| anyhow!(e))
    };
    per_province(app, &format!("osm-{}", cats.join("+")), arg, stop, p, parts_of, "out center tags", store).await
}

#[derive(Debug, Clone, Serialize)]
pub struct Poi {
    pub id: String,
    pub category: String,
    pub name: String,
    pub il: Option<String>,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub lat: f64,
    pub lon: f64,
    pub source: String,
    pub data_date: String,
    pub distance_km: Option<f64>,
}

pub fn poi_search(conn: &Connection, cats: &[String], il: Option<&str>, q: Option<&str>, near: Option<(f64, f64)>, limit: usize) -> Result<Vec<Poi>> {
    let cats_json = serde_json::to_string(cats)?;
    let qf = q.filter(|s| !s.trim().is_empty()).map(|s| format!("%{}%", fold(s.trim())));
    let mut stmt = conn.prepare(
        "SELECT id, category, name, il, address, phone, lat, lon, source, data_date FROM pois
         WHERE category IN (SELECT value FROM json_each(?1)) AND (?2 IS NULL OR il = ?2) AND (?3 IS NULL OR tr_fold(name) LIKE ?3 OR tr_fold(address) LIKE ?3)
         AND (?4 IS NULL OR (lat BETWEEN ?4 - 0.6 AND ?4 + 0.6 AND lon BETWEEN ?5 - 0.8 AND ?5 + 0.8))
         ORDER BY CASE WHEN ?4 IS NULL THEN 0 ELSE (lat - ?4) * (lat - ?4) + 0.6 * (lon - ?5) * (lon - ?5) END
         LIMIT ?6",
    )?;
    let (nl, nn) = near.map(|(a, b)| (Some(a), Some(b))).unwrap_or((None, None));
    // SQL sıralaması yaklaşıktır (boylam 39° enleme göre ölçeklenir); kesin sıra aşağıda hesaplanır
    let fetch = if near.is_some() { limit + limit / 2 } else { limit } as i64;
    let mut v: Vec<Poi> = stmt
        .query_map(params![cats_json, il, qf, nl, nn, fetch], |r| {
            Ok(Poi {
                id: r.get(0)?,
                category: r.get(1)?,
                name: r.get(2)?,
                il: r.get(3)?,
                address: r.get(4)?,
                phone: r.get(5)?,
                lat: r.get(6)?,
                lon: r.get(7)?,
                source: r.get(8)?,
                data_date: r.get(9)?,
                distance_km: None,
            })
        })?
        .filter_map(|r| r.ok())
        .collect();
    if let Some((la, lo)) = near {
        for x in v.iter_mut() {
            x.distance_km = Some(places::haversine_km(la, lo, x.lat, x.lon));
        }
        v.sort_by(|a, b| a.distance_km.unwrap_or(f64::MAX).total_cmp(&b.distance_km.unwrap_or(f64::MAX)));
        v.truncate(limit);
    }
    Ok(v)
}

pub fn poi_counts(conn: &Connection) -> Result<Vec<(String, i64, Option<String>)>> {
    let mut s = conn.prepare("SELECT category, COUNT(*), MAX(data_date) FROM pois GROUP BY category")?;
    let r = s.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(r)
}

// ---------------------------------------------------------------- Yer adları (OSM)

async fn import_places(app: &AppHandle, arg: Option<&str>, stop: &AtomicU8, p: &Progress) -> Result<Outcome> {
    let parts_of = |_: &Province| vec![r#"node["place"~"^(city|town|village|suburb|neighbourhood|quarter|hamlet)$"](area.a);"#.to_string()];
    let store = |prov: &Province, els: &[Value]| -> Result<usize> {
        let source = format!("osm-{}", prov.code);
        st(app).with_db(|c| {
            let tx = c.unchecked_transaction()?;
            places::clear_source(&tx, &source)?;
            let mut n = 0;
            for e in els {
                let Some((lat, lon)) = element_point(e) else { continue };
                let tags = e.get("tags").cloned().unwrap_or(Value::Null);
                let Some(name) = tags.get("name").and_then(|v| v.as_str()) else { continue };
                let kind = match tags.get("place").and_then(|v| v.as_str()).unwrap_or("") {
                    "city" => "city",
                    "town" => "town",
                    "village" | "hamlet" => "village",
                    _ => "neighbourhood",
                };
                let pop = tags.get("population").and_then(|v| v.as_str()).and_then(|s| s.replace('.', "").parse().ok());
                places::insert(&tx, name, kind, Some(&prov.name), "TR", lat, lon, pop, &source)?;
                n += 1;
            }
            tx.commit()?;
            Ok(n)
        })
        .map_err(|e| anyhow!(e))
    };
    per_province(app, "places", arg, stop, p, parts_of, "out tags", store).await
}

/// İl sınır kutusu: uygulamaya gömülü geoBoundaries verisinden (çevrimdışı, anında).
/// Gömülü değer yoksa il merkezi çevresinde yaklaşık bir kutu kullanılır.
pub fn province_bbox(code: &str) -> Result<([f64; 4], bool)> {
    let prov = places::province(code).ok_or_else(|| anyhow!("il yok"))?;
    Ok(match prov.bbox {
        Some(b) => (b, true),
        None => ([prov.lon - 0.9, prov.lat - 0.7, prov.lon + 0.9, prov.lat + 0.7], false),
    })
}

// ---------------------------------------------------------------- Fay hatları

async fn import_faults(app: &AppHandle, p: &Progress) -> Result<Outcome> {
    p.message("GEM aktif fay veritabanı indiriliyor…");
    let v = get_json_retry(&st(app).http.clone(), GEM_FAULTS, &AtomicU8::new(0)).await.context("Fay verisi indirilemedi")?;
    let feats = v.get("features").and_then(|f| f.as_array()).cloned().unwrap_or_default();
    let kept = filter_faults(&feats, [24.0, 34.5, 46.0, 43.5]);
    st(app).with_db(|c| {
        let tx = c.unchecked_transaction()?;
        tx.execute("DELETE FROM faults", [])?;
        for (name, slip, geom) in &kept {
            tx.execute("INSERT INTO faults(name, slip, geometry, source) VALUES(?1,?2,?3,?4)", params![name, slip, geom, "GEM Global Active Faults Database (CC BY-SA 4.0)"])?;
        }
        crate::db::kv_set(&tx, "faults_date", &today())?;
        tx.commit()?;
        Ok(())
    }).map_err(|e| anyhow!(e))?;
    p.message(format!("{} fay parçası kaydedildi", kept.len()));
    Ok(Outcome::Completed)
}

pub fn filter_faults(feats: &[Value], bbox: [f64; 4]) -> Vec<(Option<String>, Option<String>, String)> {
    let inside = |c: &Value| -> bool {
        let (Some(x), Some(y)) = (c.get(0).and_then(|v| v.as_f64()), c.get(1).and_then(|v| v.as_f64())) else { return false };
        x >= bbox[0] && x <= bbox[2] && y >= bbox[1] && y <= bbox[3]
    };
    let mut out = Vec::new();
    for f in feats {
        let Some(g) = f.get("geometry") else { continue };
        let coords = g.get("coordinates");
        let any_inside = match g.get("type").and_then(|t| t.as_str()) {
            Some("LineString") => coords.and_then(|c| c.as_array()).map(|a| a.iter().any(inside)).unwrap_or(false),
            Some("MultiLineString") => coords.and_then(|c| c.as_array()).map(|a| a.iter().any(|l| l.as_array().map(|x| x.iter().any(inside)).unwrap_or(false))).unwrap_or(false),
            _ => false,
        };
        if any_inside {
            let pr = f.get("properties").cloned().unwrap_or(Value::Null);
            let name = pr.get("name").and_then(|v| v.as_str()).map(|s| s.to_string());
            let slip = pr.get("slip_type").and_then(|v| v.as_str()).map(|s| s.to_string());
            out.push((name, slip, g.to_string()));
        }
    }
    out
}

pub fn faults_geojson(conn: &Connection) -> Result<Value> {
    let mut s = conn.prepare("SELECT name, slip, geometry FROM faults")?;
    let feats: Vec<Value> = s
        .query_map([], |r| Ok((r.get::<_, Option<String>>(0)?, r.get::<_, Option<String>>(1)?, r.get::<_, String>(2)?)))?
        .filter_map(|r| r.ok())
        .filter_map(|(n, sl, g)| serde_json::from_str::<Value>(&g).ok().map(|g| serde_json::json!({"type":"Feature","geometry":g,"properties":{"name":n,"slip":sl}})))
        .collect();
    Ok(serde_json::json!({"type":"FeatureCollection","features":feats}))
}

// ---------------------------------------------------------------- Depremler

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Quake {
    pub id: String,
    pub source: String,
    pub time: String,
    pub lat: f64,
    pub lon: f64,
    pub depth: Option<f64>,
    pub mag: Option<f64>,
    pub place: Option<String>,
}

/// Kandilli lst0.asp metin listesini çözer (Türkiye yerel saati, UTC+3).
pub fn parse_kandilli(text: &str) -> Vec<Quake> {
    let mut out = Vec::new();
    for line in text.lines() {
        let l = line.trim_end();
        if l.len() < 60 || !l.as_bytes()[0].is_ascii_digit() || l.as_bytes().get(4) != Some(&b'.') {
            continue;
        }
        let parts: Vec<&str> = l.split_whitespace().collect();
        if parts.len() < 9 {
            continue;
        }
        let (date, time) = (parts[0], parts[1]);
        let (Ok(lat), Ok(lon)) = (parts[2].parse::<f64>(), parts[3].parse::<f64>()) else { continue };
        let depth = parts[4].parse::<f64>().ok();
        // MD ML Mw sütunlarından geçerli olan ilk büyüklük (ML öncelikli)
        let mags: Vec<Option<f64>> = parts[5..8].iter().map(|s| s.parse::<f64>().ok()).collect();
        let mag = mags[1].or(mags[2]).or(mags[0]);
        let place_parts: Vec<&str> = parts[8..].iter().copied().take_while(|w| !matches!(*w, "İlksel" | "Ilksel" | "REVIZE01" | "REVIZE02") && !w.starts_with("REVIZE") && !w.starts_with("(20")).collect();
        let iso = format!("{}T{}+03:00", date.replace('.', "-"), time);
        let time = chrono::DateTime::parse_from_rfc3339(&iso).map(|d| d.with_timezone(&chrono::Utc).to_rfc3339()).unwrap_or(iso);
        out.push(Quake { id: format!("kandilli-{date}-{}-{lat}-{lon}", parts[1]), source: "Kandilli".into(), time, lat, lon, depth, mag, place: Some(place_parts.join(" ")) });
    }
    out
}

pub fn parse_afad_quakes(v: &Value) -> Vec<Quake> {
    let arr = v.as_array().cloned().unwrap_or_default();
    arr.iter()
        .filter_map(|e| {
            let f = |k: &str| e.get(k).and_then(|x| x.as_f64().or_else(|| x.as_str().and_then(|s| s.parse().ok())));
            let s = |k: &str| e.get(k).and_then(|x| x.as_str()).map(|s| s.to_string());
            let date = s("date")?;
            let time = chrono::NaiveDateTime::parse_from_str(&date[..19.min(date.len())], "%Y-%m-%dT%H:%M:%S")
                .ok()
                .map(|n| n.and_utc().to_rfc3339())
                .unwrap_or(date);
            Some(Quake {
                id: format!("afad-{}", s("eventID").or_else(|| e.get("eventID").map(|x| x.to_string())).unwrap_or_default()),
                source: "AFAD".into(),
                time,
                lat: f("latitude")?,
                lon: f("longitude")?,
                depth: f("depth"),
                mag: f("magnitude"),
                place: s("location"),
            })
        })
        .collect()
}

pub fn parse_geojson_quakes(v: &Value, source: &str) -> Vec<Quake> {
    let feats = v.get("features").and_then(|f| f.as_array()).cloned().unwrap_or_default();
    feats
        .iter()
        .filter_map(|f| {
            let c = f.get("geometry")?.get("coordinates")?.as_array()?;
            let pr = f.get("properties")?;
            let time = match pr.get("time")? {
                Value::Number(n) => chrono::DateTime::<chrono::Utc>::from_timestamp_millis(n.as_i64()?)?.to_rfc3339(),
                Value::String(s) => s.clone(),
                _ => return None,
            };
            let place = pr.get("place").or_else(|| pr.get("flynn_region")).and_then(|p| p.as_str()).map(|s| s.to_string());
            Some(Quake {
                id: format!("{}-{}", source.to_lowercase(), f.get("id").map(|i| i.as_str().map(|s| s.to_string()).unwrap_or_else(|| i.to_string())).unwrap_or_default()),
                source: source.into(),
                time,
                lon: c.first()?.as_f64()?,
                lat: c.get(1)?.as_f64()?,
                depth: c.get(2).and_then(|d| d.as_f64()).map(|d| d.abs()),
                mag: pr.get("mag").and_then(|m| m.as_f64()),
                place,
            })
        })
        .collect()
}

#[derive(Debug, Clone, Serialize)]
pub struct QuakeRefresh {
    pub saved: usize,
    pub errors: Vec<String>,
    pub updated_at: String,
}

pub async fn refresh_quakes(app: &AppHandle) -> Result<QuakeRefresh> {
    let http = st(app).http.clone();
    let mut all = Vec::new();
    let mut errors = Vec::new();
    let now = chrono::Utc::now();
    let start = (now - chrono::Duration::days(7)).format("%Y-%m-%dT%H:%M:%S").to_string();
    let end = now.format("%Y-%m-%dT%H:%M:%S").to_string();

    // Kaynaklar aynı anda sorgulanır: biri yanıt vermezse diğerlerini geciktirmez
    let get = |url: String| {
        let req = http.get(url).timeout(std::time::Duration::from_secs(25)).send();
        async move { req.await?.error_for_status()?.bytes().await }
    };
    let afad = format!("https://deprem.afad.gov.tr/apiv2/event/filter?start={start}&end={end}&orderby=timedesc&limit=500");
    let emsc = format!("https://www.seismicportal.eu/fdsnws/event/1/query?format=json&limit=500&minlat=34&maxlat=44&minlon=24&maxlon=46&start={start}");
    let (r_kandilli, r_afad, r_emsc, r_usgs) = tokio::join!(
        get("http://www.koeri.boun.edu.tr/scripts/lst0.asp".into()),
        get(afad),
        get(emsc),
        get("https://earthquake.usgs.gov/earthquakes/feed/v1.0/summary/2.5_week.geojson".into()),
    );
    match r_kandilli {
        Ok(b) => match parse_kandilli(&encoding_rs::WINDOWS_1254.decode(&b).0) {
            l if l.is_empty() => errors.push("Kandilli: liste okunamadı".to_string()),
            l => all.extend(l),
        },
        Err(e) => errors.push(format!("Kandilli: {e}")),
    }
    type Parser = fn(&Value) -> Vec<Quake>;
    let parsers: [(&str, _, Parser); 3] =
        [("AFAD", r_afad, parse_afad_quakes), ("EMSC", r_emsc, |v| parse_geojson_quakes(v, "EMSC")), ("USGS", r_usgs, |v| parse_geojson_quakes(v, "USGS"))];
    for (name, res, parse) in parsers {
        match res.map_err(|e| e.to_string()).and_then(|b| serde_json::from_slice::<Value>(&b).map_err(|_| "yanıt okunamadı".to_string())) {
            Ok(v) => all.extend(parse(&v)),
            Err(e) => errors.push(format!("{name}: {e}")),
        }
    }
    if all.is_empty() && !errors.is_empty() {
        return Err(anyhow!("Deprem verisi alınamadı: {}", errors.join("; ")));
    }
    let updated = crate::db::now();
    let saved = all.len();
    st(app).with_db(|c| {
        let tx = c.unchecked_transaction()?;
        for q in &all {
            tx.execute(
                "INSERT OR REPLACE INTO quakes(id, source, time, lat, lon, depth, mag, place) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
                params![q.id, q.source, q.time, q.lat, q.lon, q.depth, q.mag, q.place],
            )?;
        }
        // 30 günden eski kayıtları temizle
        let cutoff = (chrono::Utc::now() - chrono::Duration::days(30)).to_rfc3339();
        tx.execute("DELETE FROM quakes WHERE time < ?1", params![cutoff])?;
        crate::db::kv_set(&tx, "quakes_updated", &updated)?;
        tx.commit()?;
        Ok(())
    }).map_err(|e| anyhow!(e))?;
    Ok(QuakeRefresh { saved, errors, updated_at: updated })
}

pub fn quakes_list(conn: &Connection, source: Option<&str>, min_mag: f64, region: Option<[f64; 4]>, limit: usize) -> Result<Vec<Quake>> {
    let [a, b, c, d] = region.unwrap_or([-180.0, -90.0, 180.0, 90.0]);
    let mut s = conn.prepare(
        "SELECT id, source, time, lat, lon, depth, mag, place FROM quakes WHERE (?1 IS NULL OR source = ?1) AND COALESCE(mag,0) >= ?2
         AND lon BETWEEN ?3 AND ?5 AND lat BETWEEN ?4 AND ?6 ORDER BY time DESC LIMIT ?7",
    )?;
    let r = s
        .query_map(params![source, min_mag, a, b, c, d, limit as i64], |r| {
            Ok(Quake { id: r.get(0)?, source: r.get(1)?, time: r.get(2)?, lat: r.get(3)?, lon: r.get(4)?, depth: r.get(5)?, mag: r.get(6)?, place: r.get(7)? })
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(r)
}

// ---------------------------------------------------------------- Dosyadan içe aktarma

fn csv_split(line: &str, sep: char) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut q = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if q && chars.peek() == Some(&'"') => {
                cur.push('"');
                chars.next();
            }
            '"' => q = !q,
            c if c == sep && !q => out.push(std::mem::take(&mut cur).trim().to_string()),
            c => cur.push(c),
        }
    }
    out.push(cur.trim().to_string());
    out
}

/// CSV'yi başlık satırına göre sözlük satırlarına çevirir (; veya , ayraçlı, UTF-8 / Windows-1254).
pub fn parse_csv(bytes: &[u8]) -> Vec<std::collections::HashMap<String, String>> {
    let text = crate::library::decode_text(bytes);
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let Some(head) = lines.next() else { return vec![] };
    let sep = if head.matches(';').count() > head.matches(',').count() { ';' } else { ',' };
    let cols: Vec<String> = csv_split(head, sep).into_iter().map(|c| fold(&c).replace(['_', '-'], " ")).collect();
    lines
        .map(|l| {
            let vals = csv_split(l, sep);
            cols.iter().cloned().zip(vals.into_iter().chain(std::iter::repeat(String::new()))).collect()
        })
        .collect()
}

fn pick<'a>(row: &'a std::collections::HashMap<String, String>, keys: &[&str]) -> Option<&'a str> {
    keys.iter()
        .find_map(|k| row.get(*k).filter(|v| !v.is_empty()).map(|v| v.as_str()))
        .or_else(|| keys.iter().filter(|k| k.len() >= 3).find_map(|k| row.iter().find(|(c, v)| c.contains(*k) && !v.is_empty()).map(|(_, v)| v.as_str())))
}

fn num(s: Option<&str>) -> Option<f64> {
    s.and_then(|x| x.replace(',', ".").trim().parse().ok())
}

/// Toplanma alanı dosyası içe aktarma: RKursatV JSON, GeoJSON veya CSV.
pub fn import_assembly_file(conn: &Connection, path: &std::path::Path) -> Result<usize> {
    let bytes = std::fs::read(path)?;
    let date = std::fs::metadata(path).ok().and_then(|m| m.modified().ok()).map(|t| chrono::DateTime::<chrono::Local>::from(t).format("%Y-%m-%d").to_string()).unwrap_or_else(today);
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let mut list = Vec::new();
    if ext == "csv" {
        for (i, r) in parse_csv(&bytes).iter().enumerate() {
            let (Some(lat), Some(lon)) = (num(pick(r, &["enlem", "lat", "y"])), num(pick(r, &["boylam", "lon", "lng", "x"]))) else { continue };
            if !valid_coord(lat, lon) {
                continue;
            }
            list.push(Assembly {
                id: format!("file-{}-{i}", path.file_stem().unwrap_or_default().to_string_lossy()),
                il: pick(r, &["il", "sehir", "city"]).map(title_tr).unwrap_or_default(),
                ilce: pick(r, &["ilce", "district"]).map(title_tr).unwrap_or_default(),
                mahalle: pick(r, &["mahalle", "neighbourhood"]).map(title_tr).unwrap_or_default(),
                name: pick(r, &["ad", "tesis", "name", "alan"]).map(|s| s.to_string()).unwrap_or_else(|| "Toplanma Alanı".into()),
                address: pick(r, &["adres", "address"]).map(|s| s.to_string()),
                lat,
                lon,
                source: format!("Dosya: {}", path.file_name().unwrap_or_default().to_string_lossy()),
                data_date: date.clone(),
                user_added: false,
            });
        }
    } else {
        let v: Value = serde_json::from_slice(&bytes).context("JSON çözümlenemedi")?;
        if v.get("type").and_then(|t| t.as_str()) == Some("FeatureCollection") {
            for (i, f) in v.get("features").and_then(|f| f.as_array()).cloned().unwrap_or_default().iter().enumerate() {
                let Some(c) = f.get("geometry").and_then(|g| g.get("coordinates")).and_then(|c| c.as_array()) else { continue };
                let (Some(lon), Some(lat)) = (c.first().and_then(|x| x.as_f64()), c.get(1).and_then(|x| x.as_f64())) else { continue };
                if !valid_coord(lat, lon) {
                    continue;
                }
                let pr = f.get("properties").cloned().unwrap_or(Value::Null);
                let s = |keys: &[&str]| keys.iter().find_map(|k| pr.get(*k).and_then(|v| v.as_str()).map(|s| s.to_string()));
                list.push(Assembly {
                    id: format!("file-{}-{i}", path.file_stem().unwrap_or_default().to_string_lossy()),
                    il: s(&["il_adi", "il", "city"]).map(|x| title_tr(&x)).unwrap_or_default(),
                    ilce: s(&["ilce_adi", "ilce", "district"]).map(|x| title_tr(&x)).unwrap_or_default(),
                    mahalle: s(&["mahalle_adi", "mahalle"]).map(|x| title_tr(&x)).unwrap_or_default(),
                    name: s(&["tesis_adi", "name", "ad"]).unwrap_or_else(|| "Toplanma Alanı".into()),
                    address: s(&["acik_adres", "adres", "address"]),
                    lat,
                    lon,
                    source: format!("Dosya: {}", path.file_name().unwrap_or_default().to_string_lossy()),
                    data_date: date.clone(),
                    user_added: false,
                });
            }
        } else {
            list = parse_afad_province(&v, &date);
        }
    }
    let tx = conn.unchecked_transaction()?;
    for a in &list {
        insert_assembly(&tx, a)?;
    }
    tx.commit()?;
    Ok(list.len())
}

/// Sağlık Bakanlığı (veya başka) CSV dosyasından sağlık noktası içe aktarma.
pub fn import_health_csv(conn: &Connection, path: &std::path::Path, category: &str) -> Result<usize> {
    let rows = parse_csv(&std::fs::read(path)?);
    let date = today();
    let tx = conn.unchecked_transaction()?;
    let mut n = 0;
    for (i, r) in rows.iter().enumerate() {
        let (Some(lat), Some(lon)) = (num(pick(r, &["enlem", "lat", "latitude"])), num(pick(r, &["boylam", "lon", "lng", "longitude"]))) else { continue };
        if !valid_coord(lat, lon) {
            continue;
        }
        let name = pick(r, &["kurum adi", "adi", "ad", "name", "tesis"]).unwrap_or(category);
        tx.execute(
            "INSERT OR REPLACE INTO pois(id, category, name, il, address, phone, lat, lon, source, data_date) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            params![
                format!("csv-{}-{i}", path.file_stem().unwrap_or_default().to_string_lossy()),
                category,
                name,
                pick(r, &["il", "sehir"]).map(title_tr),
                pick(r, &["adres", "address"]),
                pick(r, &["telefon", "tel", "phone"]),
                lat,
                lon,
                format!("Dosya: {}", path.file_name().unwrap_or_default().to_string_lossy()),
                date
            ],
        )?;
        n += 1;
    }
    tx.commit()?;
    Ok(n)
}

/// Mahalle bazlı risk bilgisi CSV içe aktarma (ör. İBB deprem senaryosu açık verisi).
pub fn import_risk_csv(conn: &Connection, path: &std::path::Path) -> Result<usize> {
    let rows = parse_csv(&std::fs::read(path)?);
    let src = path.file_name().unwrap_or_default().to_string_lossy().to_string();
    let tx = conn.unchecked_transaction()?;
    tx.execute("DELETE FROM risk WHERE source = ?1", params![src])?;
    let mut n = 0;
    for r in &rows {
        let Some(mah) = pick(r, &["mahalle", "mahalle adi", "neighbourhood"]) else { continue };
        tx.execute(
            "INSERT INTO risk(il, ilce, mahalle, mahalle_f, data, source, data_date) VALUES(?1,?2,?3,?4,?5,?6,?7)",
            params![pick(r, &["il"]).map(title_tr), pick(r, &["ilce"]).map(title_tr), title_tr(mah), fold(mah), serde_json::to_string(r)?, src, today()],
        )?;
        n += 1;
    }
    tx.commit()?;
    Ok(n)
}

#[derive(Serialize)]
pub struct RiskRow {
    pub il: Option<String>,
    pub ilce: Option<String>,
    pub mahalle: String,
    pub data: Value,
    pub source: Option<String>,
    pub data_date: Option<String>,
}

pub fn risk_search(conn: &Connection, q: &str) -> Result<Vec<RiskRow>> {
    let mut s = conn.prepare("SELECT il, ilce, mahalle, data, source, data_date FROM risk WHERE mahalle_f LIKE ?1 LIMIT 50")?;
    let r = s
        .query_map(params![format!("%{}%", fold(q.trim()))], |r| {
            Ok(RiskRow { il: r.get(0)?, ilce: r.get(1)?, mahalle: r.get(2)?, data: serde_json::from_str(&r.get::<_, String>(3)?).unwrap_or(Value::Null), source: r.get(4)?, data_date: r.get(5)? })
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(r)
}


// ---------------------------------------------------------------- Hazır veri paketi

/// `scripts/build_turkiye_pack.py` ile üretilen SQLite veri paketini içe aktarır.
/// Paket salt okunur açılır; katlanmış (Türkçe arama) sütunlar burada yeniden hesaplanır.
pub fn import_pack(conn: &Connection, path: &std::path::Path) -> Result<Value> {
    use rusqlite::OptionalExtension;
    let pack = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let fmt: Option<String> = pack.query_row("SELECT v FROM meta WHERE k='format'", [], |r| r.get(0)).optional().unwrap_or(None);
    if fmt.as_deref() != Some("eg-acil-turkiye-pack/1") {
        return Err(anyhow!("Geçersiz veri paketi (eg-acil-turkiye-pack/1 bekleniyordu)"));
    }
    let has = |t: &str| pack.query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?1", [t], |r| r.get::<_, i64>(0)).unwrap_or(0) > 0;
    let tx = conn.unchecked_transaction()?;
    let (mut na, mut np, mut nf, mut nl) = (0usize, 0usize, 0usize, 0usize);
    if has("assembly") {
        let mut q = pack.prepare("SELECT id, il, ilce, mahalle, name, address, lat, lon, source, data_date FROM assembly")?;
        let rows = q.query_map([], |r| {
            Ok(Assembly {
                id: r.get(0)?,
                il: r.get(1)?,
                ilce: r.get(2)?,
                mahalle: r.get(3)?,
                name: r.get(4)?,
                address: r.get(5)?,
                lat: r.get(6)?,
                lon: r.get(7)?,
                source: r.get(8)?,
                data_date: r.get(9)?,
                user_added: false,
            })
        })?;
        for a in rows {
            insert_assembly(&tx, &a?)?;
            na += 1;
        }
        fix_afad_provinces(&tx)?; // 1.4.1 ve öncesi betikle hazırlanmış paketlerde il yanlış
    }
    if has("pois") {
        let mut q = pack.prepare("SELECT id, category, name, il, address, phone, lat, lon, source, data_date FROM pois")?;
        let mut rows = q.query([])?;
        while let Some(r) = rows.next()? {
            tx.execute(
                "INSERT OR REPLACE INTO pois(id, category, name, il, address, phone, lat, lon, source, data_date) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
                params![r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, Option<String>>(3)?, r.get::<_, Option<String>>(4)?, r.get::<_, Option<String>>(5)?, r.get::<_, f64>(6)?, r.get::<_, f64>(7)?, r.get::<_, String>(8)?, r.get::<_, String>(9)?],
            )?;
            np += 1;
        }
    }
    if has("faults") && pack.query_row("SELECT COUNT(*) FROM faults", [], |r| r.get::<_, i64>(0))? > 0 {
        tx.execute("DELETE FROM faults", [])?;
        let mut q = pack.prepare("SELECT name, slip, geometry, source FROM faults")?;
        let mut rows = q.query([])?;
        while let Some(r) = rows.next()? {
            tx.execute(
                "INSERT INTO faults(name, slip, geometry, source) VALUES(?1,?2,?3,?4)",
                params![r.get::<_, Option<String>>(0)?, r.get::<_, Option<String>>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?],
            )?;
            nf += 1;
        }
    }
    if has("places") {
        let mut sources = pack.prepare("SELECT DISTINCT source FROM places")?;
        let srcs: Vec<String> = sources.query_map([], |r| r.get::<_, Option<String>>(0))?.filter_map(|x| x.ok().flatten()).collect();
        for s in &srcs {
            places::clear_source(&tx, s)?;
        }
        let mut q = pack.prepare("SELECT name, kind, admin, country, lat, lon, population, source FROM places")?;
        let mut rows = q.query([])?;
        while let Some(r) = rows.next()? {
            places::insert(
                &tx,
                &r.get::<_, String>(0)?,
                &r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?.as_deref(),
                &r.get::<_, Option<String>>(3)?.unwrap_or_else(|| "TR".into()),
                r.get(4)?,
                r.get(5)?,
                r.get(6)?,
                &r.get::<_, Option<String>>(7)?.unwrap_or_else(|| "pack".into()),
            )?;
            nl += 1;
        }
    }
    tx.commit()?;
    Ok(serde_json::json!({"assembly": na, "pois": np, "faults": nf, "places": nl}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn searches_ignore_turkish_case() {
        let c = crate::db::open_memory().unwrap();
        for (id, name, lat) in [("a", "ŞİŞLİ ETFAL HASTANESİ", 41.05), ("b", "Işık Eczanesi", 41.01)] {
            c.execute("INSERT INTO pois(id, category, name, il, lat, lon, source, data_date) VALUES(?1,'hospital',?2,'İstanbul',?3,29.0,'t','2026-01-01')", params![id, name, lat]).unwrap();
        }
        let find = |q: &str| poi_search(&c, &["hospital".into()], None, Some(q), None, 10).unwrap().into_iter().map(|p| p.id).collect::<Vec<_>>();
        assert_eq!(find("şişli"), vec!["a"]);
        assert_eq!(find("ışık"), vec!["b"]);
        // yakınlık araması sınırlı sayıda kayıtla da en yakını verir
        let near = poi_search(&c, &["hospital".into()], None, None, Some((41.0, 29.0)), 1).unwrap();
        assert_eq!(near[0].id, "b");
    }

    #[test]
    fn invalid_coordinates_rejected() {
        assert!(valid_coord(39.9, 32.8));
        for (a, b) in [(f64::NAN, 32.0), (91.0, 32.0), (39.0, 181.0), (0.0, 0.0)] {
            assert!(!valid_coord(a, b));
        }
    }

    #[test]
    fn title_case_turkish() {
        assert_eq!(title_tr("KAHRAMANMARAŞ"), "Kahramanmaraş");
        assert_eq!(title_tr("İSKENDERUN"), "İskenderun");
        assert_eq!(title_tr("ISPARTA"), "Isparta");
        assert_eq!(title_tr("YEŞİLYÖRE SAĞLIK OCAĞI"), "Yeşilyöre Sağlık Ocağı");
    }

    #[test]
    fn parses_afad_json_and_searches() {
        let v: Value = serde_json::from_str(r#"{"Kilis":{"ilId":79,"ilceler":{"MERKEZ":{"ilceId":1,"mahalleler":{"ŞEYHOĞLU":{"mahalleId":5,"sokaklar":{},
            "toplanmaAlanlari":{"11":{"tesis_adi":"ŞEYHOĞLU PARKI","il_adi":"KİLİS","ilce_adi":"MERKEZ","mahalle_adi":"ŞEYHOĞLU","acik_adres":"Park","x":37.11,"y":36.71,"id":11}}}}}}}}"#).unwrap();
        let list = parse_afad_province(&v, "2026-07-19");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "Şeyhoğlu Parkı");
        assert_eq!(list[0].il, "Kilis");
        let conn = crate::db::open_memory().unwrap();
        insert_assembly(&conn, &list[0]).unwrap();
        let r = assembly_search(&conn, Some("kilis"), Some("MERKEZ"), Some("seyhoglu"), None, 10).unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].data_date, "2026-07-19");
        let near = assembly_nearest(&conn, 36.72, 37.12, 3).unwrap();
        assert!(near[0].1 < 2.0);
        assert_eq!(assembly_admin(&conn, None, None).unwrap(), vec!["Kilis".to_string()]);
        assert_eq!(assembly_admin(&conn, Some("Kilis"), Some("Merkez")).unwrap(), vec!["Şeyhoğlu".to_string()]);
    }

    /// Gerçek kayıtlardan kısaltıldı: Adana dosyasında Hatay, Şanlıurfa ve (kıyıda) Giresun alanları var;
    /// Cilvegözü alanı birden çok mahallenin altında yineleniyor.
    const AFAD_ADANA: &str = r#"{"Adana":{"ilceler":{
        "ALADAĞ":{"mahalleler":{
            "AKÖREN":{"toplanmaAlanlari":{"151429693":{"tesis_adi":"REYHANLI CİLVEGÖZÜ MAHALLESİ TOPLANMA ALANI","il_adi":"HATAY","sokak_adi":"ERTUĞRUL GAZİ","acik_adres":"CİLVEGÖZÜ MAHALLESİ ","ilce_adi":"REYHANLI","mahalle_adi":"CİLVEGÖZÜ","x":36.651081945337175,"y":36.24053988956001,"id":151429693}}},
            "AKPINAR":{"toplanmaAlanlari":{"151429693":{"tesis_adi":"REYHANLI CİLVEGÖZÜ MAHALLESİ TOPLANMA ALANI","il_adi":"HATAY","sokak_adi":"3019.","acik_adres":"CİLVEGÖZÜ MAHALLESİ ","ilce_adi":"REYHANLI","mahalle_adi":"CİLVEGÖZÜ","x":36.651081945337175,"y":36.24053988956001,"id":151429693}}}}},
        "TUFANBEYLİ":{"mahalleler":{"AYVAT":{"toplanmaAlanlari":{
            "59188293":{"tesis_adi":"AKÇAKALE KENT PARKI","il_adi":"ŞANLIURFA","acik_adres":"Şanlıurfa ,Akçakale","ilce_adi":"AKÇAKALE","mahalle_adi":"FATİH SULTAN MEHMET","x":38.93329918276844,"y":36.71839758514354,"id":59188293},
            "59168976":{"tesis_adi":"FINDIKLI","il_adi":"GİRESUN","acik_adres":"Giresun ,Keşap","ilce_adi":"KEŞAP","mahalle_adi":"FINDIKLI","x":38.52039737603915,"y":40.91737951916681,"id":59168976},
            "59169201":{"tesis_adi":"CİNTAŞI","il_adi":null,"acik_adres":"Giresun ,Tirebolu","ilce_adi":"TİREBOLU","mahalle_adi":"CİNTAŞI","x":38.820501680550464,"y":41.0062618580008,"id":59169201}}}}}}}}"#;

    fn assembly_provinces(conn: &Connection) -> Vec<(String, String, String)> {
        let mut s = conn.prepare("SELECT id, il, il_f FROM assembly ORDER BY id").unwrap();
        let v = s.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap().map(|x| x.unwrap()).collect();
        v
    }

    #[test]
    fn afad_province_comes_from_the_area_not_the_queried_neighbourhood() {
        let list = parse_afad_province(&serde_json::from_str(AFAD_ADANA).unwrap(), "2026-07-19");
        let mut il: Vec<(&str, &str)> = list.iter().map(|a| (a.id.as_str(), a.il.as_str())).collect();
        il.sort();
        // yinelenen kimlik bir kez; il_adi yoksa koordinattan (kıyıdaki nokta dahil)
        assert_eq!(il, [("afad-151429693", "Hatay"), ("afad-59168976", "Giresun"), ("afad-59169201", "Giresun"), ("afad-59188293", "Şanlıurfa")]);
        for a in &list {
            let code = places::province_code_at(a.lat, a.lon).unwrap();
            assert_eq!(places::province(&code).unwrap().name, a.il, "{}", a.id);
        }
        // dosyadan içe aktarma da gerçekte saklanan sayıyı bildirir
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("Adana.json");
        std::fs::write(&p, AFAD_ADANA).unwrap();
        let conn = crate::db::open_memory().unwrap();
        assert_eq!(import_assembly_file(&conn, &p).unwrap(), 4);
        assert_eq!(assembly_provinces(&conn).len(), 4);
        assert!(assembly_search(&conn, Some("Adana"), None, None, None, 10).unwrap().is_empty());
        assert_eq!(assembly_search(&conn, Some("hatay"), Some("reyhanlı"), None, None, 10).unwrap().len(), 1);
    }

    #[test]
    fn afad_provinces_from_old_versions_are_repaired_once() {
        let conn = crate::db::open_memory().unwrap();
        let old = |id: &str, lat: f64, lon: f64, user_added: bool| Assembly {
            id: id.into(),
            il: "Adana".into(),
            ilce: "Akçakale".into(),
            mahalle: String::new(),
            name: "Park".into(),
            address: None,
            lat,
            lon,
            source: "t".into(),
            data_date: "2023-02-07".into(),
            user_added,
        };
        for a in [old("afad-1", 36.7184, 38.9333, false), old("afad-2", 37.0, 35.32, false), old("user-1", 36.7184, 38.9333, true)] {
            insert_assembly(&conn, &a).unwrap();
        }
        repair_afad_provinces(&conn).unwrap();
        let il = |s: &str| s.to_string();
        // yanlış il düzelir; doğru olan ve kullanıcının eklediği kayıt değişmez
        assert_eq!(
            assembly_provinces(&conn),
            [(il("afad-1"), il("Şanlıurfa"), fold("Şanlıurfa")), (il("afad-2"), il("Adana"), il("adana")), (il("user-1"), il("Adana"), il("adana"))]
        );
        // düzeltme yalnızca bir kez çalışır
        insert_assembly(&conn, &old("afad-1", 36.7184, 38.9333, false)).unwrap();
        repair_afad_provinces(&conn).unwrap();
        assert_eq!(assembly_provinces(&conn)[0].1, "Adana");
    }

    #[test]
    fn parses_kandilli_line() {
        let t = "2026.12.12 21:23:28  37.6502   35.8522        5.0      -.-  1.9  -.-   CAMDERE-KOZAN (ADANA)                             İlksel\n";
        let q = parse_kandilli(t);
        assert_eq!(q.len(), 1);
        assert_eq!(q[0].mag, Some(1.9));
        assert_eq!(q[0].place.as_deref(), Some("CAMDERE-KOZAN (ADANA)"));
        assert!(q[0].time.starts_with("2026-12-12T18:23:28"));
    }

    #[test]
    fn parses_geojson_and_afad_quakes() {
        let v: Value = serde_json::from_str(r#"{"features":[{"id":"us1","geometry":{"coordinates":[29.1,40.2,-10.0]},"properties":{"mag":4.2,"place":"Marmara Sea","time":1765560000000}}]}"#).unwrap();
        let q = parse_geojson_quakes(&v, "USGS");
        assert_eq!(q[0].depth, Some(10.0));
        assert_eq!(q[0].id, "usgs-us1");
        let a: Value = serde_json::from_str(r#"[{"eventID":"123","date":"2026-12-12T10:00:00","latitude":"38.1","longitude":"27.2","depth":"7.1","magnitude":"3.4","location":"Bornova (İzmir)"}]"#).unwrap();
        let q = parse_afad_quakes(&a);
        assert_eq!(q[0].mag, Some(3.4));
        assert_eq!(q[0].lat, 38.1);
    }

    #[test]
    fn faults_filtered_by_bbox() {
        let f: Vec<Value> = serde_json::from_str(r#"[{"geometry":{"type":"LineString","coordinates":[[30,40],[31,40.5]]},"properties":{"name":"KAF","slip_type":"Dextral"}},
            {"geometry":{"type":"LineString","coordinates":[[-120,35],[-119,36]]},"properties":{"name":"SAF"}}]"#).unwrap();
        let k = filter_faults(&f, [24.0, 34.5, 46.0, 43.5]);
        assert_eq!(k.len(), 1);
        assert_eq!(k[0].0.as_deref(), Some("KAF"));
    }

    #[test]
    fn csv_import() {
        let rows = parse_csv("Mahalle;İlçe;Enlem;Boylam\n\"Moda\";Kadıköy;40,98;29,02\n".as_bytes());
        assert_eq!(rows.len(), 1);
        assert_eq!(pick(&rows[0], &["mahalle"]), Some("Moda"));
        assert_eq!(num(pick(&rows[0], &["enlem"])), Some(40.98));
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("alanlar.csv");
        std::fs::write(&p, "il,ilce,mahalle,ad,enlem,boylam\nİSTANBUL,KADIKÖY,MODA,Moda Parkı,40.98,29.02\n").unwrap();
        let conn = crate::db::open_memory().unwrap();
        assert_eq!(import_assembly_file(&conn, &p).unwrap(), 1);
        assert_eq!(assembly_search(&conn, Some("istanbul"), None, None, Some("moda"), 5).unwrap().len(), 1);
    }

    #[test]
    fn imports_prebuilt_pack() {
        let dir = tempfile::tempdir().unwrap();
        let pack = dir.path().join("p.sqlite");
        {
            let p = Connection::open(&pack).unwrap();
            p.execute_batch(
                "CREATE TABLE meta(k TEXT PRIMARY KEY, v TEXT NOT NULL);
                 INSERT INTO meta VALUES('format','eg-acil-turkiye-pack/1');
                 CREATE TABLE assembly(id TEXT PRIMARY KEY, il TEXT, ilce TEXT, mahalle TEXT, name TEXT, address TEXT, lat REAL, lon REAL, source TEXT, data_date TEXT);
                 INSERT INTO assembly VALUES('afad-1','Kahramanmaraş','Onikişubat','Şehit Abdullah Çavuş','Park Alanı',NULL,37.58,36.93,'AFAD','2026-01-01');
                 INSERT INTO assembly VALUES('afad-2','Adana','Akçakale','','Akçakale Kent Parkı',NULL,36.7184,38.9333,'AFAD','2023-02-07');
                 CREATE TABLE pois(id TEXT PRIMARY KEY, category TEXT, name TEXT, il TEXT, address TEXT, phone TEXT, lat REAL, lon REAL, source TEXT, data_date TEXT);
                 INSERT INTO pois VALUES('osm-n1','pharmacy','Merkez Eczanesi','Düzce',NULL,NULL,40.84,31.16,'OSM','2026-01-01');
                 CREATE TABLE faults(name TEXT, slip TEXT, geometry TEXT, source TEXT);
                 INSERT INTO faults VALUES('KAF','Dextral','{\"type\":\"LineString\",\"coordinates\":[[30,40],[31,41]]}','GEM');
                 CREATE TABLE places(name TEXT, kind TEXT, admin TEXT, country TEXT, lat REAL, lon REAL, population INTEGER, source TEXT);
                 INSERT INTO places VALUES('Gölyaka','town','Düzce','TR',40.77,30.99,NULL,'osm-81');",
            )
            .unwrap();
        }
        let c = crate::db::open_memory().unwrap();
        let r = import_pack(&c, &pack).unwrap();
        assert_eq!(r["assembly"], 2);
        // eski betikle hazırlanmış paketteki yanlış il düzeltilir
        assert_eq!(assembly_search(&c, Some("Şanlıurfa"), None, None, None, 10).unwrap().len(), 1);
        assert_eq!(r["pois"], 1);
        assert_eq!(r["faults"], 1);
        // Türkçe katlamalı arama paketle gelen kayıtları bulur
        let found = assembly_search(&c, Some("KAHRAMANMARAS"), None, None, Some("park"), 10).unwrap();
        assert_eq!(found.len(), 1);
        let pl = places::search(&c, "golyaka", Some("TR"), 5).unwrap();
        assert!(pl.iter().any(|p| p.name == "Gölyaka"));
        // yanlış biçim reddedilir
        let bad = dir.path().join("bad.sqlite");
        Connection::open(&bad).unwrap().execute_batch("CREATE TABLE meta(k TEXT, v TEXT);").unwrap();
        assert!(import_pack(&c, &bad).is_err());
    }

    #[test]
    fn hdx_helpers() {
        assert_eq!(hdx_province_code("TUR035").as_deref(), Some("35"));
        assert_eq!(hdx_province_code("TUR001").as_deref(), Some("01"));
        assert_eq!(hdx_province_code("TUR099"), None);
        let poly: Value = serde_json::from_str(r#"{"type":"Polygon","coordinates":[[[30,40],[32,40],[32,42],[30,42]]]}"#).unwrap();
        assert_eq!(geometry_point(&poly), Some((41.0, 31.0)));
        let pt: Value = serde_json::from_str(r#"{"type":"Point","coordinates":[27.1,38.4]}"#).unwrap();
        assert_eq!(geometry_point(&pt), Some((38.4, 27.1)));
        assert!(is_mosque_like("Merkez Camii"));
        assert!(!is_mosque_like("Aya Yorgi Kilisesi"));
    }

    #[test]
    fn overpass_broken_mirrors_detected() {
        assert!(overpass_mirror_broken(r#"{"error": "Your queries are permanently banned from overpass-api.de."}"#));
        assert!(overpass_mirror_broken("<p>Error: runtime error: open64: 2 No such file or directory /opt/osm/db//osm3s_osm_base Unix_Socket::7</p>"));
        assert!(!overpass_mirror_broken(r#"{"elements": []}"#));
        assert!(!overpass_mirror_broken("<p>The server is probably too busy to handle your request.</p>"));
        // engel yanıtı veri olarak kabul edilmez
        assert!(parse_overpass(r#"{"error": "banned"}"#).is_err());
    }

    #[test]
    fn overpass_responses_validated() {
        assert!(parse_overpass(r#"{"version":0.6,"elements":[{"type":"node","id":1,"lat":1.0,"lon":2.0}]}"#).is_ok());
        assert_eq!(parse_overpass("<?xml version=\"1.0\"?><html>rate_limited</html>").unwrap_err(), "istek sınırına ulaşıldı");
        assert_eq!(parse_overpass("<html>504 Gateway Time-out</html>").unwrap_err(), "sunucu meşgul");
        assert!(parse_overpass(r#"{"version":0.6,"elements":[{"type":"no"#).is_err());
        assert!(parse_overpass(r#"{"elements":[],"remark":"runtime error: Query timed out"}"#).is_err());
        // Bazı aynalar JSON'u text/html türüyle ve başta boşlukla gönderir
        assert!(parse_overpass("\n  {\"elements\":[]}").is_ok());
    }
}
