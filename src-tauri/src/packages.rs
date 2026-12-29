//! İndirme ve Paket Yöneticisi (IIAB mantığı): JSON manifest katalogları,
//! profiller, kurulum/kaldırma, disk hesabı ve güncelleme kontrolü.

use crate::state::st;
use crate::tasks::{new_id, Job, PostAction, TaskSpec};
use anyhow::{anyhow, Result};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter};

pub const WORLD_JSON: &str = include_str!("../../catalog/world.json");
pub const TURKIYE_JSON: &str = include_str!("../../catalog/turkiye.json");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Catalog {
    pub section: String,
    pub version: String,
    pub profiles: Vec<Value>,
    pub packages: Vec<Package>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Package {
    pub id: String,
    pub kind: String,
    pub title: Value,
    pub description: Value,
    pub source: String,
    pub license: String,
    pub version: String,
    pub size: u64,
    #[serde(default)]
    pub size_estimated: bool,
    #[serde(default)]
    pub profiles: Vec<String>,
    #[serde(default)]
    pub lang: Option<String>,
    #[serde(default)]
    pub kiwix: Option<KiwixRef>,
    #[serde(default)]
    pub bbox: Option<[f64; 4]>,
    #[serde(default)]
    pub maxzoom: Option<u8>,
    #[serde(default)]
    pub region: Option<String>,
    #[serde(default)]
    pub import: Option<ImportRef>,
    #[serde(default)]
    pub tool: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KiwixRef {
    pub name: String,
    pub flavour: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportRef {
    pub what: String,
    pub arg: Option<String>,
}

pub fn catalog(section: &str) -> Result<Catalog> {
    let raw = if section == "turkiye" { TURKIYE_JSON } else { WORLD_JSON };
    Ok(serde_json::from_str(raw)?)
}

pub fn find(id: &str) -> Option<(Package, String)> {
    for s in ["dunya", "turkiye"] {
        if let Ok(c) = catalog(s) {
            if let Some(p) = c.packages.into_iter().find(|p| p.id == id) {
                return Some((p, s.to_string()));
            }
        }
    }
    None
}

fn title_of(p: &Package) -> String {
    p.title.get("tr").and_then(|v| v.as_str()).unwrap_or(&p.id).to_string()
}

#[derive(Debug, Clone, Serialize)]
pub struct Installed {
    pub id: String,
    pub section: String,
    pub kind: String,
    pub title: String,
    pub version: Option<String>,
    pub path: Option<String>,
    pub size: u64,
    pub installed_at: String,
    pub meta: Option<Value>,
}

pub fn installed(app: &AppHandle) -> Vec<Installed> {
    let root = st(app).cfg().data_dir;
    let mut v: Vec<Installed> = st(app)
        .try_db(|c| {
            let mut s = c.prepare("SELECT id, section, kind, title, version, path, size, installed_at, meta FROM installed ORDER BY installed_at DESC")?;
            let r = s
                .query_map([], |r| {
                    Ok(Installed {
                        id: r.get(0)?,
                        section: r.get(1)?,
                        kind: r.get(2)?,
                        title: r.get(3)?,
                        version: r.get(4)?,
                        path: r.get::<_, Option<String>>(5)?.map(|p| match &root {
                            Some(root) => crate::config::rebase(Path::new(&p), root).to_string_lossy().into(),
                            None => p,
                        }),
                        size: r.get::<_, i64>(6)? as u64,
                        installed_at: r.get(7)?,
                        meta: r.get::<_, Option<String>>(8)?.and_then(|m| serde_json::from_str(&m).ok()),
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(r)
        })
        .unwrap_or_default();
    // araçlar dosya sisteminden algılanır
    if crate::kiwix::serve_binary(app).is_some() && !v.iter().any(|i| i.id == "tool-kiwix") {
        v.push(Installed { id: "tool-kiwix".into(), section: "*".into(), kind: "tool".into(), title: "kiwix-serve".into(), version: None, path: None, size: 0, installed_at: String::new(), meta: None });
    }
    if crate::maps::pmtiles_binary(app).is_some() && !v.iter().any(|i| i.id == "tool-pmtiles") {
        v.push(Installed { id: "tool-pmtiles".into(), section: "*".into(), kind: "tool".into(), title: "go-pmtiles".into(), version: None, path: None, size: 0, installed_at: String::new(), meta: None });
    }
    v
}

#[allow(clippy::too_many_arguments)]
pub fn register(app: &AppHandle, id: &str, section: &str, kind: &str, title: &str, version: Option<&str>, path: Option<&Path>, meta: Option<&Value>) -> Result<()> {
    let size = path.and_then(|p| std::fs::metadata(p).ok()).map(|m| m.len()).unwrap_or(0);
    st(app)
        .with_db(|c| {
            c.execute(
                "INSERT OR REPLACE INTO installed(id, section, kind, title, version, path, size, installed_at, meta) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
                params![id, section, kind, title, version, path.map(|p| p.to_string_lossy().to_string()), size as i64, crate::db::now(), meta.map(|m| m.to_string())],
            )?;
            Ok(())
        })
        .map_err(|e| anyhow!(e))?;
    let _ = app.emit("installed-changed", id);
    Ok(())
}

fn downloads_dir(app: &AppHandle) -> Result<PathBuf> {
    let d = st(app).cfg().sub("cache")?.join("downloads");
    std::fs::create_dir_all(&d)?;
    Ok(d)
}

/// Başka bir kurulumun gerektirdiği yardımcı aracı (go-pmtiles, kiwix-serve) kuyruğa ekler;
/// duraklatılmış bir araç indirmesi varsa sürdürür (yoksa bağlı görev sonsuza kadar beklerdi).
async fn ensure_tool(app: &AppHandle, id: &str, present: bool) -> Result<Vec<String>> {
    if present {
        return Ok(vec![]);
    }
    if let Some(t) = st(app).tasks.resume_package(app, id) {
        return Ok(vec![t]);
    }
    if st(app).tasks.is_active(id) {
        return Ok(vec![]);
    }
    Box::pin(install(app, id, None, None)).await
}

/// İl haritası (sınır kutusuyla çıkarma) görevini oluşturur.
pub async fn install_province_map(app: &AppHandle, code: &str, maxzoom: Option<u8>) -> Result<Vec<String>> {
    let prov = crate::places::province(code).ok_or_else(|| anyhow!("İl bulunamadı"))?;
    let (bbox, exact) = crate::turkiye::province_bbox(&prov.code)?;
    let id = format!("map-tr-il-{}", prov.code);
    if let Some(t) = st(app).tasks.resume_package(app, &id) {
        return Ok(vec![t]);
    }
    if st(app).tasks.is_active(&id) {
        return Err(anyhow!("{} il haritası zaten indiriliyor", prov.name));
    }
    let mut ids = ensure_tool(app, "tool-pmtiles", crate::maps::pmtiles_binary(app).is_some()).await?;
    let dest = st(app).cfg().sub("maps")?.join(format!("{id}.pmtiles"));
    let title = format!("{} il haritası", prov.name);
    let z = maxzoom.unwrap_or(15).clamp(8, 16);
    ids.push(st(app).tasks.enqueue(app, TaskSpec {
        id: new_id(),
        label: title.clone(),
        section: "turkiye".into(),
        package_id: Some(id),
        job: Job::Extract { source: "auto".into(), dest: dest.to_string_lossy().into(), bbox, maxzoom: z },
        then: vec![PostAction::Register { kind: "map".into(), title, version: Some(chrono::Local::now().format("%Y-%m-%d").to_string()), meta: Some(json!({"bbox": bbox, "maxzoom": z, "province": prov.code, "exact_bbox": exact})) }],
    }));
    Ok(ids)
}

/// Bir paketi kurmak için görev(ler) oluşturur. Dönen değer görev kimlikleridir.
pub async fn install(app: &AppHandle, id: &str, override_bbox: Option<[f64; 4]>, label_override: Option<String>) -> Result<Vec<String>> {
    let (p, section) = find(id).ok_or_else(|| anyhow!("Paket bulunamadı: {id}"))?;
    let cfg = st(app).cfg();
    let mgr = &st(app).tasks;
    let title = label_override.unwrap_or_else(|| title_of(&p));
    let mut ids = Vec::new();
    match p.kind.as_str() {
        "tool" => match p.tool.as_deref() {
            Some("kiwix") => {
                let a = crate::kiwix::resolve_tools(app).await?;
                if a.md5.is_none() {
                    return Err(anyhow!("kiwix-tools için MD5 değeri bulunamadı; güvenlik nedeniyle indirme yapılmadı"));
                }
                let dest = downloads_dir(app)?.join(&a.file_name);
                ids.push(mgr.enqueue(app, TaskSpec {
                    id: new_id(),
                    label: title,
                    section,
                    package_id: Some(p.id.clone()),
                    job: Job::Http { url: a.url, dest: dest.to_string_lossy().into(), sha256: None, md5: a.md5, size: None },
                    then: vec![PostAction::InstallKiwixTools],
                }));
            }
            Some("pmtiles") => {
                let a = crate::maps::resolve_pmtiles_tool(app).await?;
                if a.sha256.is_none() {
                    return Err(anyhow!("go-pmtiles için SHA-256 değeri bulunamadı; güvenlik nedeniyle indirme yapılmadı"));
                }
                let dest = downloads_dir(app)?.join(&a.file_name);
                ids.push(mgr.enqueue(app, TaskSpec {
                    id: new_id(),
                    label: title,
                    section,
                    package_id: Some(p.id.clone()),
                    job: Job::Http { url: a.url, dest: dest.to_string_lossy().into(), sha256: a.sha256, md5: None, size: None },
                    then: vec![PostAction::InstallPmtilesTool],
                }));
            }
            _ => return Err(anyhow!("bilinmeyen araç")),
        },
        "zim" => {
            let k = p.kiwix.clone().ok_or_else(|| anyhow!("kiwix bilgisi yok"))?;
            let (_, entries) = crate::kiwix::opds_search(app, None, None, None, Some(&k.name), 20, 0).await?;
            let e = entries
                .into_iter()
                .filter(|e| e.name == k.name && (k.flavour.is_empty() || e.flavour == k.flavour))
                .max_by(|a, b| a.issued.cmp(&b.issued))
                .ok_or_else(|| anyhow!("Kiwix kataloğunda bulunamadı: {} {}", k.name, k.flavour))?;
            ids.push(enqueue_zim(app, &e, &section, Some(p.id.clone()), Some(title)).await?);
        }
        "map" => {
            ids.extend(ensure_tool(app, "tool-pmtiles", crate::maps::pmtiles_binary(app).is_some()).await?);
            let bbox = override_bbox.or(p.bbox).ok_or_else(|| anyhow!("bbox yok"))?;
            let dest = cfg.sub("maps")?.join(format!("{}.pmtiles", p.id));
            ids.push(mgr.enqueue(app, TaskSpec {
                id: new_id(),
                label: title.clone(),
                section: section.clone(),
                package_id: Some(p.id.clone()),
                job: Job::Extract { source: "auto".into(), dest: dest.to_string_lossy().into(), bbox, maxzoom: p.maxzoom.unwrap_or(14) },
                then: vec![PostAction::Register { kind: "map".into(), title, version: Some(chrono::Local::now().format("%Y-%m-%d").to_string()), meta: Some(json!({"bbox": bbox, "maxzoom": p.maxzoom})) }],
            }));
        }
        "dataset" => {
            let im = p.import.clone().ok_or_else(|| anyhow!("içe aktarma bilgisi yok"))?;
            ids.push(mgr.enqueue(app, TaskSpec {
                id: new_id(),
                label: title.clone(),
                section,
                package_id: Some(p.id.clone()),
                job: Job::Import { what: im.what, arg: im.arg },
                then: vec![PostAction::Register { kind: "dataset".into(), title, version: Some(chrono::Local::now().format("%Y-%m-%d").to_string()), meta: None }],
            }));
        }
        k => return Err(anyhow!("bilinmeyen paket türü {k}")),
    }
    Ok(ids)
}

/// Kiwix katalog girişinden ZIM indirme görevi oluşturur.
pub async fn enqueue_zim(app: &AppHandle, e: &crate::kiwix::ZimEntry, section: &str, package_id: Option<String>, title: Option<String>) -> Result<String> {
    let m = crate::kiwix::resolve_meta4(app, &e.url).await?;
    if m.sha256.is_none() && m.md5.is_none() {
        return Err(anyhow!("ZIM dosyasının doğrulama özeti bulunamadı; güvenlik nedeniyle indirme yapılmadı"));
    }
    let file = zim_file_name(&m.file_name, &e.url)?;
    // Araç kurulamasa da içerik indirilir; okuyucu Kütüphane sayfasından sonra da kurulabilir
    let _ = ensure_tool(app, "tool-kiwix", crate::kiwix::serve_binary(app).is_some()).await;
    let dest = st(app).cfg().sub("zim")?.join(&file);
    let label = title.unwrap_or_else(|| e.title.clone());
    let pid = package_id.unwrap_or_else(|| format!("zim-{}", file.trim_end_matches(".zim")));
    let version = e.issued.get(..10).map(|s| s.to_string());
    Ok(st(app).tasks.enqueue(app, TaskSpec {
        id: new_id(),
        label: label.clone(),
        section: section.into(),
        package_id: Some(pid),
        job: Job::Http { url: m.urls.first().cloned().unwrap_or_default(), dest: dest.to_string_lossy().into(), sha256: m.sha256.clone(), md5: if m.sha256.is_none() { m.md5.clone() } else { None }, size: Some(m.size) },
        then: vec![PostAction::Register {
            kind: "zim".into(),
            title: label,
            version,
            meta: Some(json!({"name": e.name, "flavour": e.flavour, "language": e.language, "issued": e.issued, "source": "Kiwix / openZIM", "url": e.url})),
        }],
    }))
}

/// Sunucudan gelen dosya adını denetler: klasör ayırıcı içeren adlar (`..\\..\\x.zim`) veri
/// klasörünün dışına yazabileceği için reddedilir.
pub fn zim_file_name(name: &str, url: &str) -> Result<String> {
    let n = if name.is_empty() { url.rsplit('/').next().unwrap_or("").trim_end_matches(".meta4") } else { name };
    let ok = n.len() > 4 && n.to_ascii_lowercase().ends_with(".zim") && !n.contains(['/', '\\', ':']) && !n.starts_with('.');
    if ok {
        Ok(n.to_string())
    } else {
        Err(anyhow!("Geçersiz ZIM dosya adı: {n}"))
    }
}

/// Görev tamamlanınca çalışan işlemler.
pub async fn post_action(app: &AppHandle, spec: &TaskSpec, a: &PostAction) -> Result<()> {
    let dest = match &spec.job {
        Job::Http { dest, .. } | Job::Extract { dest, .. } => Some(PathBuf::from(dest)),
        _ => None,
    };
    match a {
        PostAction::Register { kind, title, version, meta } => {
            let id = spec.package_id.clone().unwrap_or_else(|| spec.id.clone());
            register(app, &id, &spec.section, kind, title, version.as_deref(), dest.as_deref(), meta.as_ref())?;
            if kind == "zim" {
                // Güncellemede eski ZIM okuyucu tarafından açık tutulur: önce kapat, sonra sil.
                // Okuyucu başlatılamasa da içerik kuruludur; durum Kütüphane sayfasında gösterilir.
                crate::kiwix::stop(app).await;
                cleanup_pending(app);
                let _ = crate::kiwix::ensure_running(app, true).await;
            }
        }
        PostAction::InstallKiwixTools => {
            let src = dest.ok_or_else(|| anyhow!("arşiv yok"))?;
            let out = crate::kiwix::tools_dir(app)?;
            crate::kiwix::stop(app).await; // çalışan .exe üzerine yazılamaz
            let _ = std::fs::remove_dir_all(&out);
            let s2 = src.clone();
            tokio::task::spawn_blocking(move || crate::archive::extract(&s2, &out)).await??;
            let _ = std::fs::remove_file(src);
            if crate::kiwix::serve_binary(app).is_none() {
                return Err(anyhow!("Arşivde kiwix-serve bulunamadı"));
            }
            let _ = crate::kiwix::ensure_running(app, true).await;
        }
        PostAction::InstallPmtilesTool => {
            let src = dest.ok_or_else(|| anyhow!("arşiv yok"))?;
            let out = st(app).cfg().bin_dir()?.join("pmtiles");
            let _ = std::fs::remove_dir_all(&out);
            let s2 = src.clone();
            tokio::task::spawn_blocking(move || crate::archive::extract(&s2, &out)).await??;
            let _ = std::fs::remove_file(src);
            if crate::maps::pmtiles_binary(app).is_none() {
                return Err(anyhow!("Arşivde pmtiles bulunamadı"));
            }
        }
        PostAction::InstallLlamaEngine { version } => {
            let src = dest.ok_or_else(|| anyhow!("arşiv yok"))?;
            crate::llm::install_engine(app, &src, version).await?;
        }
        PostAction::IndexLibrary { lang, title, publisher } => {
            let src = dest.ok_or_else(|| anyhow!("dosya yok"))?;
            let (lang, title, publisher) = (lang.clone(), title.clone(), publisher.clone());
            let app2 = app.clone();
            let s2 = src.clone();
            let res = tokio::task::spawn_blocking(move || import_library_file(&app2, &s2, &lang, title.as_deref(), publisher.as_deref())).await?;
            let _ = std::fs::remove_file(src); // önbellekteki geçici kopya
            res?;
        }
    }
    Ok(())
}

/// Türkçe afet kütüphanesine dosya ekler (library_tr klasörüne kopyalar ve indeksler).
pub fn import_library_file(app: &AppHandle, src: &Path, lang: &str, title: Option<&str>, publisher: Option<&str>) -> Result<i64> {
    let dir = st(app).cfg().sub("library_tr")?;
    std::fs::create_dir_all(&dir)?;
    let name = src.file_name().ok_or_else(|| anyhow!("dosya adı yok"))?;
    // Metin kopyalamadan önce çıkarılır: okunamayan belge kütüphane klasöründe artık bırakmaz
    let (auto_title, pages) = crate::library::extract_pages(src)?;
    if pages.is_empty() {
        return Err(anyhow!("Belgeden metin çıkarılamadı (taranmış görüntü PDF olabilir)"));
    }
    let dest = if src.parent() == Some(dir.as_path()) { src.to_path_buf() } else { free_name(&dir.join(name), src) };
    if dest != src && !dest.exists() {
        std::fs::copy(src, &dest)?;
    }
    let name = dest.file_name().ok_or_else(|| anyhow!("dosya adı yok"))?;
    let kind = dest.extension().and_then(|e| e.to_str()).unwrap_or("txt").to_lowercase();
    let rel = format!("library_tr/{}", name.to_string_lossy());
    st(app).with_db(|c| crate::library::index_doc(c, "library_tr", lang, title.unwrap_or(&auto_title), &rel, &kind, publisher, &pages)).map_err(|e| anyhow!(e))
}

/// Aynı adda farklı içerikli bir dosya varsa "ad (2).pdf" biçiminde boş bir ad bulur;
/// içerik aynıysa var olan dosya kullanılır.
fn free_name(dest: &Path, src: &Path) -> PathBuf {
    let hash = |p: &Path| crate::download::file_sha256(p).ok();
    let stem = dest.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let ext = dest.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    let mut p = dest.to_path_buf();
    let mut n = 2;
    while p.exists() && hash(&p) != hash(src) {
        p = dest.with_file_name(format!("{stem} ({n}){ext}"));
        n += 1;
    }
    p
}

/// Dosyayı siler; zaten yoksa başarılı sayılır.
fn delete_file(p: &Path) -> Result<()> {
    match std::fs::remove_file(p) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(anyhow!("Dosya silinemedi ({}): {e}", p.display())),
        _ => Ok(()),
    }
}

pub async fn remove(app: &AppHandle, id: &str) -> Result<()> {
    let item = installed(app).into_iter().find(|i| i.id == id);
    match item.as_ref().map(|i| i.kind.as_str()) {
        Some("tool") => {
            let dir = st(app).cfg().bin_dir()?.join(if id == "tool-kiwix" { "kiwix" } else { "pmtiles" });
            if id == "tool-kiwix" {
                crate::kiwix::stop(app).await;
            }
            if dir.exists() {
                std::fs::remove_dir_all(&dir).map_err(|e| anyhow!("Araç silinemedi: {e}"))?;
            }
        }
        Some("dataset") => {
            let what = find(id).and_then(|(p, _)| p.import.map(|i| i.what)).unwrap_or_default();
            st(app)
                .with_db(|c| {
                    match what.as_str() {
                        "assembly_afad" => c.execute("DELETE FROM assembly WHERE id LIKE 'afad-%'", [])?,
                        "assembly_osm" => c.execute("DELETE FROM assembly WHERE id LIKE 'osm-%'", [])?,
                        "health" => c.execute("DELETE FROM pois WHERE category IN ('hospital','clinic','pharmacy','blood') AND id LIKE 'osm-%'", [])?,
                        "shelters" => c.execute("DELETE FROM pois WHERE category LIKE 'shelter_%' AND id LIKE 'osm-%'", [])?,
                        "faults" => c.execute("DELETE FROM faults", [])?,
                        "quakes" => c.execute("DELETE FROM quakes", [])?,
                        "places" => {
                            c.execute("DELETE FROM places_fts WHERE rowid IN (SELECT id FROM places WHERE source LIKE 'osm-%')", [])?;
                            c.execute("DELETE FROM places WHERE source LIKE 'osm-%'", [])?
                        }
                        _ => 0,
                    };
                    // Kaldırılan verinin "kaldığı yerden devam" kayıtları da silinir; yeniden
                    // kurulumda tüm iller baştan indirilir.
                    // Süren başka bir içe aktarmanın kayıtlarına dokunulmaz.
                    let keys: &[&str] = match what.as_str() {
                        "assembly_osm" => &["progress:osm-assembly:%"],
                        "health" => &["progress:osm-hospital%"],
                        "shelters" => &["progress:osm-shelter%"],
                        "places" => &["progress:places:%"],
                        "faults" => &["faults_date"],
                        "quakes" => &["quakes_updated"],
                        _ => &[],
                    };
                    for k in keys {
                        c.execute("DELETE FROM kv WHERE k LIKE ?1", [k])?;
                    }
                    Ok(())
                })
                .map_err(|e| anyhow!(e))?;
        }
        _ => {
            if item.as_ref().is_some_and(|i| i.kind == "zim") {
                crate::kiwix::stop(app).await; // açık ZIM dosyası Windows'ta silinemez
            }
            if let Some(p) = item.as_ref().and_then(|i| i.path.clone()) {
                delete_file(Path::new(&p))?;
            }
        }
    }
    st(app).with_db(|c| {
        c.execute("DELETE FROM installed WHERE id=?1", params![id])?;
        Ok(())
    }).map_err(|e| anyhow!(e))?;
    let _ = app.emit("installed-changed", id);
    Ok(())
}

#[derive(Debug, Clone, Serialize)]
pub struct DiskCheck {
    pub required: u64,
    pub free: u64,
    pub total: u64,
    pub fits: bool,
    pub already_installed: u64,
}

pub fn disk_check(app: &AppHandle, ids: &[String]) -> Result<DiskCheck> {
    let inst: Vec<String> = installed(app).into_iter().map(|i| i.id).collect();
    let mut required = 0;
    let mut already = 0;
    for id in ids {
        if let Some((p, _)) = find(id) {
            if inst.contains(id) {
                already += p.size;
            } else {
                required += p.size;
            }
        }
    }
    let data = st(app).cfg().data()?;
    let d = crate::config::disk_for(&data).ok_or_else(|| anyhow!("disk bilgisi alınamadı"))?;
    Ok(DiskCheck { required, free: d.free, total: d.total, fits: required < d.free.saturating_sub(512 * 1024 * 1024), already_installed: already })
}

#[derive(Debug, Clone, Serialize)]
pub struct Update {
    pub id: String,
    pub title: String,
    pub current: Option<String>,
    pub latest: String,
    pub size: u64,
}

/// Sürüm tarihi daha mı eski? "2026-09" ile "2026-09-14" ortak uzunlukta karşılaştırılır:
/// klasörden tanınan ZIM'lerin tarihi yalnızca ay içerir, aynı ay güncel sayılır.
pub fn is_older(current: &str, latest: &str) -> bool {
    let n = current.len().min(latest.len());
    current.as_bytes()[..n] < latest.as_bytes()[..n]
}

/// İnternet varken kurulu ZIM paketleri için yeni sürüm olup olmadığını denetler.
/// Veri setleri ve haritalar için 30 günden eski olanlar "güncellenebilir" sayılır.
pub async fn check_updates(app: &AppHandle) -> Result<Vec<Update>> {
    let mut out = Vec::new();
    for i in installed(app) {
        match i.kind.as_str() {
            "zim" => {
                let Some(meta) = &i.meta else { continue };
                let (Some(name), flavour) = (meta.get("name").and_then(|v| v.as_str()), meta.get("flavour").and_then(|v| v.as_str()).unwrap_or("")) else { continue };
                if let Ok((_, entries)) = crate::kiwix::opds_search(app, None, None, None, Some(name), 20, 0).await {
                    if let Some(e) = entries.into_iter().filter(|e| e.name == name && e.flavour == flavour).max_by(|a, b| a.issued.cmp(&b.issued)) {
                        let latest = e.issued.get(..10).unwrap_or("").to_string();
                        if i.version.as_deref().map(|v| is_older(v, &latest)).unwrap_or(true) {
                            out.push(Update { id: i.id.clone(), title: i.title.clone(), current: i.version.clone(), latest, size: e.size });
                        }
                    }
                }
            }
            "dataset" | "map" => {
                let old = i.version.as_deref().and_then(|v| chrono::NaiveDate::parse_from_str(v, "%Y-%m-%d").ok()).map(|d| (chrono::Local::now().date_naive() - d).num_days() > 30).unwrap_or(false);
                if old {
                    out.push(Update { id: i.id.clone(), title: i.title.clone(), current: i.version.clone(), latest: chrono::Local::now().format("%Y-%m-%d").to_string(), size: i.size });
                }
            }
            _ => {}
        }
    }
    Ok(out)
}

/// Kullanıcı onayıyla güncelleme: eski sürüm yeni sürüm indirildikten sonra silinir.
pub async fn update(app: &AppHandle, id: &str) -> Result<Vec<String>> {
    let old = installed(app).into_iter().find(|i| i.id == id);
    if let Some(o) = &old {
        if o.kind == "zim" {
            if let Some(meta) = &o.meta {
                if let (Some(name), Some(fl)) = (meta.get("name").and_then(|v| v.as_str()), meta.get("flavour").and_then(|v| v.as_str())) {
                    let (_, entries) = crate::kiwix::opds_search(app, None, None, None, Some(name), 20, 0).await?;
                    let e = entries.into_iter().filter(|e| e.name == name && e.flavour == fl).max_by(|a, b| a.issued.cmp(&b.issued)).ok_or_else(|| anyhow!("yeni sürüm yok"))?;
                    let id = enqueue_zim(app, &e, &o.section, Some(o.id.clone()), Some(o.title.clone())).await?;
                    // eski dosyayı yeni dosya adı farklıysa sil (yeni kayıt aynı paket kimliğine yazılır)
                    if let Some(p) = &o.path {
                        let new_name = e.url.rsplit('/').next().unwrap_or("").trim_end_matches(".meta4");
                        if Path::new(p).file_name().and_then(|n| n.to_str()) != Some(new_name) {
                            st(app).with_db(|c| {
                                crate::db::kv_set(c, &format!("pending_delete:{}", o.id), p)?;
                                Ok(())
                            }).map_err(|e| anyhow!(e))?;
                        }
                    }
                    return Ok(vec![id]);
                }
            }
        }
    }
    if let Some(code) = id.strip_prefix("map-tr-il-") {
        let z = old.as_ref().and_then(|o| o.meta.as_ref()).and_then(|m| m.get("maxzoom")).and_then(|z| z.as_u64()).map(|z| z as u8);
        return install_province_map(app, code, z).await;
    }
    install(app, id, old.as_ref().and_then(|o| o.meta.as_ref()).and_then(|m| m.get("bbox")).and_then(|b| serde_json::from_value(b.clone()).ok()), old.map(|o| o.title)).await
}

/// Güncelleme sonrası eski ZIM dosyalarını temizler.
pub fn cleanup_pending(app: &AppHandle) {
    let pending: Vec<(String, String)> = st(app)
        .try_db(|c| {
            let mut s = c.prepare("SELECT k, v FROM kv WHERE k LIKE 'pending_delete:%'")?;
            let r = s.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(r)
        })
        .unwrap_or_default();
    let root = st(app).cfg().data_dir;
    for (k, path) in pending {
        let id = k.trim_start_matches("pending_delete:");
        let path = root.as_ref().map(|r| crate::config::rebase(Path::new(&path), r)).unwrap_or_else(|| PathBuf::from(&path));
        let cur = installed(app).into_iter().find(|i| i.id == id).and_then(|i| i.path);
        // Dosya hâlâ kullanımdaysa kayıt kalır ve sonraki açılışta yeniden denenir
        if cur.as_deref().map(Path::new) != Some(path.as_path()) && delete_file(&path).is_ok() {
            let _ = st(app).try_db(|c| {
                c.execute("DELETE FROM kv WHERE k=?1", params![k])?;
                Ok(())
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_dates_compare_by_common_length() {
        assert!(!is_older("2026-09", "2026-09-14"));
        assert!(is_older("2026-08", "2026-09-14"));
        assert!(is_older("2026-09-01", "2026-09-14"));
        assert!(!is_older("2026-10", "2026-09-14"));
    }

    #[test]
    fn zim_names_cannot_escape_folder() {
        assert_eq!(zim_file_name("a_2026-09.zim", "").unwrap(), "a_2026-09.zim");
        assert_eq!(zim_file_name("", "https://x/zim/b.zim.meta4").unwrap(), "b.zim");
        for bad in ["../b.zim", "..\\b.zim", "C:\\b.zim", "b.exe", ".zim"] {
            assert!(zim_file_name(bad, "https://x/b.zim").is_err(), "{bad}");
        }
    }

    #[test]
    fn free_name_keeps_different_documents() {
        let d = tempfile::tempdir().unwrap();
        let (a, b) = (d.path().join("rapor.pdf"), d.path().join("kaynak.pdf"));
        std::fs::write(&a, b"bir").unwrap();
        std::fs::write(&b, b"iki").unwrap();
        assert_eq!(free_name(&a, &b), d.path().join("rapor (2).pdf"));
        std::fs::write(&b, b"bir").unwrap();
        assert_eq!(free_name(&a, &b), a);
    }

    #[test]
    fn catalogs_parse_and_profiles_valid() {
        for s in ["dunya", "turkiye"] {
            let c = catalog(s).unwrap();
            assert!(!c.packages.is_empty());
            let profiles: Vec<String> = c.profiles.iter().map(|p| p["id"].as_str().unwrap().to_string()).collect();
            assert_eq!(profiles, vec!["temel", "standart", "tam"]);
            for p in &c.packages {
                assert!(p.title.get("tr").is_some() && p.title.get("en").is_some(), "{}", p.id);
                assert!(!p.license.is_empty() && !p.source.is_empty(), "{}", p.id);
                for pr in &p.profiles {
                    assert!(profiles.contains(pr), "{} {}", p.id, pr);
                }
                match p.kind.as_str() {
                    "zim" => assert!(p.kiwix.is_some()),
                    "map" => assert!(p.bbox.is_some() && p.maxzoom.is_some()),
                    "dataset" => assert!(p.import.is_some()),
                    "tool" => assert!(p.tool.is_some()),
                    k => panic!("tür {k}"),
                }
            }
        }
        assert!(find("data-assembly-afad").is_some());
    }
}
