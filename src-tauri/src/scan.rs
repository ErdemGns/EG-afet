//! Veri klasörü taraması: `zim/`, `maps/`, `turkiye/` ve `library_tr/` klasörlerine
//! elle konmuş (ya da başka bir bilgisayardan kopyalanmış) dosyaları bulur, katalogla
//! eşleştirip anlamlı adlarla uygulamaya kaydeder.

use crate::state::st;
use anyhow::{anyhow, Result};
use serde::Serialize;
use serde_json::json;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use tauri::AppHandle;

/// Türkiye sınır kutusu [batı, güney, doğu, kuzey]
const TR_BBOX: [f64; 4] = [25.5, 35.8, 44.9, 42.2];

#[derive(Debug, Clone, Serialize)]
pub struct Found {
    /// zim | map | pack | library
    pub kind: String,
    pub file: String,
    pub path: String,
    pub id: String,
    pub title: String,
    pub section: String,
    pub version: Option<String>,
    pub size: u64,
    /// Zaten uygulamaya kayıtlı mı?
    pub registered: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Summary {
    pub zim: usize,
    pub map: usize,
    pub pack: usize,
    pub library: usize,
    pub errors: Vec<String>,
}

impl Summary {
    pub fn total(&self) -> usize {
        self.zim + self.map + self.pack + self.library
    }
}

/// Klasör türü → alt klasör adı
pub fn subdir_of(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "zim" => "zim",
        "map" => "maps",
        "pack" => "turkiye",
        "library" => "library_tr",
        _ => return None,
    })
}

fn ext_of(p: &Path) -> String {
    p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase()
}

fn accepts(kind: &str, p: &Path) -> bool {
    let e = ext_of(p);
    match kind {
        "zim" => e == "zim",
        "map" => e == "pmtiles",
        "pack" => e == "sqlite" || e == "db",
        "library" => matches!(e.as_str(), "pdf" | "md" | "markdown" | "txt" | "text"),
        _ => false,
    }
}

// ------------------------------------------------------------------ Adlandırma

/// "2026-09" ya da "2026-09-14" biçimli tarih mi?
fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    (b.len() == 7 || b.len() == 10) && b[..4].iter().all(u8::is_ascii_digit) && b[4] == b'-' && b[5..7].iter().all(u8::is_ascii_digit)
}

/// Dosya adından okunaklı başlık: "wikipedia_de_all_maxi_2026-01" → "Wikipedia DE (resimli) – 2026-01"
pub fn pretty_title(stem: &str) -> String {
    let (base, date) = match stem.rsplit_once('_') {
        Some((b, d)) if is_date(d) => (b, Some(d)),
        _ => (stem, None),
    };
    let mut words = Vec::new();
    let mut flavour = None;
    for (i, tok) in base.split(['_', '-', ' ', '.']).filter(|t| !t.is_empty()).enumerate() {
        let low = tok.to_lowercase();
        match low.as_str() {
            "all" | "pmtiles" | "zim" => {}
            "maxi" => flavour = Some("resimli"),
            "nopic" => flavour = Some("resimsiz"),
            "mini" => flavour = Some("mini"),
            _ if i > 0 && low.len() == 2 && low.chars().all(|c| c.is_ascii_alphabetic()) => words.push(low.to_uppercase()),
            _ => {
                let mut c = tok.chars();
                let first = c.next().map(|f| f.to_uppercase().collect::<String>()).unwrap_or_default();
                words.push(first + c.as_str());
            }
        }
    }
    let mut t = if words.is_empty() { base.to_string() } else { words.join(" ") };
    if let Some(f) = flavour {
        t.push_str(&format!(" ({f})"));
    }
    if let Some(d) = date {
        t.push_str(&format!(" – {d}"));
    }
    t
}

/// ZIM dosya adını katalogla eşleştirir → (kimlik, başlık, bölüm, sürüm, kiwix adı, çeşit)
pub fn zim_info(stem: &str) -> (String, String, String, Option<String>, String, String) {
    let (base, version) = match stem.rsplit_once('_') {
        Some((b, d)) if is_date(d) => (b.to_string(), Some(d.to_string())),
        _ => (stem.to_string(), None),
    };
    // Türkçe içerik Türkiye kataloğunda aranır; diğerleri önce Dünya kataloğunda
    let order: [&str; 2] = if base.contains("_tr_") || base.ends_with("_tr") { ["turkiye", "dunya"] } else { ["dunya", "turkiye"] };
    for sec in order {
        let Ok(c) = crate::packages::catalog(sec) else { continue };
        for p in c.packages.iter().filter(|p| p.kind == "zim") {
            let Some(k) = &p.kiwix else { continue };
            let full = if k.flavour.is_empty() { k.name.clone() } else { format!("{}_{}", k.name, k.flavour) };
            if full == base {
                let title = p.title.get("tr").and_then(|v| v.as_str()).unwrap_or(&p.id).to_string();
                return (p.id.clone(), title, sec.to_string(), version, k.name.clone(), k.flavour.clone());
            }
        }
    }
    let flav = ["maxi", "nopic", "mini"].iter().find(|f| base.ends_with(&format!("_{f}"))).map(|s| s.to_string()).unwrap_or_default();
    let name = if flav.is_empty() { base.clone() } else { base.trim_end_matches(&format!("_{flav}")).to_string() };
    let section = if base.contains("_tr_") || base.ends_with("_tr") { "turkiye" } else { "dunya" };
    (format!("zim-{stem}"), pretty_title(stem), section.into(), version, name, flav)
}

/// Harita dosya adını katalogla eşleştirir → (kimlik, başlık, bölüm)
pub fn map_info(stem: &str, header: Option<&crate::maps::Header>) -> (String, String, String) {
    if let Some(code) = stem.strip_prefix("map-tr-il-") {
        if let Some(p) = crate::places::province(code) {
            return (stem.to_string(), format!("{} il haritası", p.name), "turkiye".into());
        }
    }
    for sec in ["turkiye", "dunya"] {
        if let Ok(c) = crate::packages::catalog(sec) {
            if let Some(p) = c.packages.iter().find(|p| p.kind == "map" && p.id == stem) {
                let title = p.title.get("tr").and_then(|v| v.as_str()).unwrap_or(&p.id).to_string();
                // Dünya haritası her iki katalogda da var: Dünya bölümüne aittir
                let s = if p.id.starts_with("map-world") { "dunya" } else { sec };
                return (p.id.clone(), title, s.into());
            }
        }
    }
    let section = header
        .map(|h| {
            let (cx, cy) = ((h.bounds[0] + h.bounds[2]) / 2.0, (h.bounds[1] + h.bounds[3]) / 2.0);
            let wide = (h.bounds[2] - h.bounds[0]) > 40.0;
            !wide && (TR_BBOX[0]..=TR_BBOX[2]).contains(&cx) && (TR_BBOX[1]..=TR_BBOX[3]).contains(&cy)
        })
        .map(|tr| if tr { "turkiye" } else { "dunya" })
        .unwrap_or("dunya");
    let id = if stem.starts_with("map-") { stem.to_string() } else { format!("map-local-{stem}") };
    (id, pretty_title(stem), section.into())
}

// ------------------------------------------------------------------ Tarama

struct Known {
    files: HashSet<String>,
    ids: HashSet<String>,
    docs: HashSet<String>,
}

fn known(app: &AppHandle) -> Known {
    let (files, ids) = st(app)
        .try_db(|c| {
            let mut s = c.prepare("SELECT id, path FROM installed")?;
            let rows = s.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?)))?.filter_map(|x| x.ok()).collect::<Vec<_>>();
            let files = rows.iter().filter_map(|(_, p)| p.as_ref()).filter_map(|p| Path::new(p).file_name().map(|f| f.to_string_lossy().to_lowercase())).collect();
            let ids = rows.into_iter().map(|(i, _)| i).collect();
            Ok((files, ids))
        })
        .unwrap_or_default();
    let docs = st(app)
        .try_db(|c| {
            let mut s = c.prepare("SELECT path FROM lib_docs WHERE source='library_tr'")?;
            let r = s.query_map([], |r| r.get::<_, String>(0))?.filter_map(|x| x.ok()).map(|p| p.to_lowercase()).collect();
            Ok(r)
        })
        .unwrap_or_default();
    Known { files, ids, docs }
}

fn fail_key(f: &Found) -> String {
    format!("scan_failed:{}:{}", f.kind, f.file)
}

fn failed_before(app: &AppHandle, f: &Found) -> bool {
    let stamp = pack_stamp(Path::new(&f.path));
    st(app).try_db(|c| crate::db::kv_get(c, &fail_key(f))).flatten().map(|v| v == stamp).unwrap_or(false)
}

fn pack_key(name: &str) -> String {
    format!("pack_file:{name}")
}

fn pack_stamp(p: &Path) -> String {
    let m = std::fs::metadata(p).ok();
    let len = m.as_ref().map(|m| m.len()).unwrap_or(0);
    let mt = m.and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
    format!("{len}-{mt}")
}

/// Tek bir dosyayı tanımlar (klasör dışından seçilmiş dosyalar için de kullanılır).
pub fn describe(app: &AppHandle, kind: &str, path: &Path) -> Option<Found> {
    if !accepts(kind, path) {
        return None;
    }
    let file = path.file_name()?.to_string_lossy().to_string();
    let stem = path.file_stem()?.to_string_lossy().to_string();
    let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let k = known(app);
    let reg_file = k.files.contains(&file.to_lowercase());
    let (id, title, section, version, registered) = match kind {
        "zim" => {
            let (id, title, section, version, ..) = zim_info(&stem);
            let r = reg_file || k.ids.contains(&id) && in_data(app, "zim", path);
            (id, title, section, version, r)
        }
        "map" => {
            let h = crate::maps::read_header(path).ok()?;
            let (id, title, section) = map_info(&stem, Some(&h));
            (id, title, section, None, reg_file)
        }
        "pack" => {
            let ok = is_pack(path);
            if !ok {
                return None;
            }
            let done = st(app).try_db(|c| crate::db::kv_get(c, &pack_key(&file))).flatten().map(|v| v == pack_stamp(path)).unwrap_or(false);
            (format!("pack-{stem}"), pretty_title(&stem), "turkiye".into(), None, done)
        }
        "library" => {
            let rel = format!("library_tr/{file}").to_lowercase();
            (format!("doc-{stem}"), stem.replace(['_', '-'], " "), "turkiye".into(), None, k.docs.contains(&rel))
        }
        _ => return None,
    };
    Some(Found { kind: kind.into(), file, path: path.to_string_lossy().into(), id, title, section, version, size, registered })
}

fn in_data(app: &AppHandle, kind: &str, path: &Path) -> bool {
    subdir_of(kind).and_then(|s| st(app).cfg().sub(s).ok()).map(|d| path.parent() == Some(d.as_path())).unwrap_or(false)
}

fn is_pack(path: &Path) -> bool {
    use rusqlite::OptionalExtension;
    let Ok(c) = rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY) else { return false };
    let v: Option<String> = c.query_row("SELECT v FROM meta WHERE k='format'", [], |r| r.get(0)).optional().unwrap_or(None);
    v.as_deref() == Some("eg-acil-turkiye-pack/1")
}

/// Veri klasöründeki dosyaları listeler (kind verilmezse tüm türler).
pub fn scan(app: &AppHandle, kind: Option<&str>) -> Result<Vec<Found>> {
    let kinds: Vec<&str> = match kind {
        Some(k) => vec![k],
        None => vec!["zim", "map", "pack", "library"],
    };
    let mut out = Vec::new();
    for k in kinds {
        let dir = st(app).cfg().sub(subdir_of(k).ok_or_else(|| anyhow!("bilinmeyen tür: {k}"))?)?;
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        let mut paths: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.is_file()).collect();
        paths.sort();
        for p in paths {
            // yarım kalmış indirmeler (.part) ve gizli dosyalar atlanır
            let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            if name.starts_with('.') || name.ends_with(".part") {
                continue;
            }
            if let Some(f) = describe(app, k, &p) {
                out.push(f);
            }
        }
    }
    Ok(out)
}

/// Bulunan dosyayı uygulamaya kaydeder. Klasör dışındaki dosya önce veri klasörüne kopyalanır.
pub fn register(app: &AppHandle, f: &Found) -> Result<()> {
    let src = PathBuf::from(&f.path);
    let dir = st(app).cfg().sub(subdir_of(&f.kind).ok_or_else(|| anyhow!("bilinmeyen tür"))?)?;
    std::fs::create_dir_all(&dir)?;
    let dest = dir.join(&f.file);
    if f.kind != "library" && dest != src {
        if !dest.exists() {
            // önce geçici ada: yarıda kalan kopya sonraki taramada geçerli dosya sanılmasın
            let part = crate::tasks::part_path(&dest);
            if let Err(e) = std::fs::copy(&src, &part).and_then(|_| std::fs::rename(&part, &dest)) {
                let _ = std::fs::remove_file(&part);
                return Err(e.into());
            }
        } else if std::fs::metadata(&dest)?.len() != std::fs::metadata(&src)?.len() {
            return Err(anyhow!("Veri klasöründe aynı adlı başka bir dosya var; dosyanın adını değiştirip yeniden deneyin"));
        }
    }
    match f.kind.as_str() {
        "zim" => {
            let stem = dest.file_stem().unwrap().to_string_lossy().to_string();
            let (_, _, _, _, name, flavour) = zim_info(&stem);
            crate::packages::register(app, &f.id, &f.section, "zim", &f.title, f.version.as_deref(), Some(&dest), Some(&json!({"name": name, "flavour": flavour, "source": "Veri klasörü"})))?;
        }
        "map" => {
            let h = crate::maps::read_header(&dest)?;
            crate::packages::register(app, &f.id, &f.section, "map", &f.title, None, Some(&dest), Some(&json!({"bbox": h.bounds, "maxzoom": h.max_zoom, "source": "Veri klasörü"})))?;
        }
        "pack" => {
            st(app).with_db(|c| crate::turkiye::import_pack(c, &dest)).map_err(|e| anyhow!(e))?;
            st(app).with_db(|c| crate::db::kv_set(c, &pack_key(&f.file), &pack_stamp(&dest))).map_err(|e| anyhow!(e))?;
        }
        "library" => {
            crate::packages::import_library_file(app, &src, "tr", None, None)?;
        }
        _ => return Err(anyhow!("bilinmeyen tür")),
    }
    Ok(())
}

/// Taranan ve henüz kayıtlı olmayan dosyaları kaydeder. `paths` verilirse yalnızca onlar.
pub fn import(app: &AppHandle, kind: Option<&str>, paths: Option<&[String]>) -> Result<Summary> {
    let mut list: Vec<Found> = match paths {
        Some(ps) => ps
            .iter()
            .filter_map(|p| {
                let path = PathBuf::from(p);
                match kind {
                    Some(k) => describe(app, k, &path),
                    None => ["zim", "map", "pack", "library"].iter().find_map(|k| describe(app, k, &path)),
                }
            })
            .collect(),
        None => scan(app, kind)?.into_iter().filter(|f| !f.registered).collect(),
    };
    // Kendiliğinden taramada daha önce açılamamış (değişmemiş) dosyalar her seferinde yeniden denenmez
    if paths.is_none() {
        list.retain(|f| !f.registered && !failed_before(app, f));
    }
    let mut s = Summary::default();
    for f in &list {
        match register(app, f) {
            Ok(()) => match f.kind.as_str() {
                "zim" => s.zim += 1,
                "map" => s.map += 1,
                "pack" => s.pack += 1,
                _ => s.library += 1,
            },
            Err(e) => {
                let stamp = pack_stamp(Path::new(&f.path));
                let _ = st(app).try_db(|c| crate::db::kv_set(c, &fail_key(f), &stamp));
                s.errors.push(format!("{}: {e}", f.file))
            }
        }
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_catalog_zims() {
        let (id, title, sec, ver, name, flav) = zim_info("wikipedia_tr_all_nopic_2026-09");
        assert_eq!(id, "zim-wikipedia-tr-nopic");
        assert_eq!(title, "Türkçe Vikipedi (resimsiz)");
        assert_eq!(sec, "turkiye");
        assert_eq!(ver.as_deref(), Some("2026-09"));
        assert_eq!((name.as_str(), flav.as_str()), ("wikipedia_tr_all", "nopic"));
        let (id, ..) = zim_info("phet_tr_all_2026-11");
        assert_eq!(id, "zim-phet-tr");
        let (id, _, sec, ..) = zim_info("zimgit-water_en_2025-01");
        assert_eq!((id.as_str(), sec.as_str()), ("zim-water-en", "dunya"));
    }

    #[test]
    fn unknown_zim_gets_readable_title() {
        let (id, title, sec, ver, ..) = zim_info("wikipedia_de_all_maxi_2026-01");
        assert_eq!(id, "zim-wikipedia_de_all_maxi_2026-01");
        assert_eq!(title, "Wikipedia DE (resimli) – 2026-01");
        assert_eq!(sec, "dunya");
        assert_eq!(ver.as_deref(), Some("2026-01"));
    }

    #[test]
    fn matches_catalog_maps() {
        assert_eq!(map_info("map-tr-z15", None), ("map-tr-z15".into(), "Türkiye haritası (sokak ayrıntısı)".into(), "turkiye".into()));
        assert_eq!(map_info("map-world-z6", None).2, "dunya");
        let (id, title, sec) = map_info("map-tr-il-46", None);
        assert_eq!((id.as_str(), sec.as_str()), ("map-tr-il-46", "turkiye"));
        assert_eq!(title, "Kahramanmaraş il haritası");
        let (id, title, _) = map_info("istanbul_detay", None);
        assert_eq!(id, "map-local-istanbul_detay");
        assert_eq!(title, "Istanbul Detay");
    }
}
