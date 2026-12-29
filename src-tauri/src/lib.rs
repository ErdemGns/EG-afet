//! EG AFET — çevrimdışı acil durum bilgi ve hazırlık uygulaması (Tauri 2 arka ucu).

pub mod ai;
pub mod archive;
pub mod config;
pub mod db;
pub mod download;
pub mod hardware;
pub mod kiwix;
pub mod library;
pub mod llm;
pub mod maps;
pub mod net;
pub mod packages;
pub mod places;
pub mod scan;
pub mod state;
pub mod tasks;
pub mod textnorm;
pub mod turkiye;
pub mod vault;

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use state::{err, st, AppState, CmdResult, Guard};
use std::path::PathBuf;
use tasks::{new_id, Job, PostAction, TaskSpec};
use tauri::{AppHandle, Emitter, Manager, State};

// ------------------------------------------------------------------ Uygulama / veri klasörü

#[tauri::command(async)]
fn app_info(state: State<'_, AppState>) -> Value {
    let cfg = state.cfg();
    json!({
        "version": env!("CARGO_PKG_VERSION"),
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "data_dir": cfg.data_dir,
        "config": cfg,
        "db_ready": state.db.guard().is_some(),
    })
}

#[derive(Deserialize)]
struct ConfigPatch {
    ai_model: Option<String>,
    ai_ctx: Option<u32>,
    ai_gpu: Option<bool>,
    ai_include_vault: Option<bool>,
    ai_include_zim: Option<bool>,
    map_mirrors: Option<Vec<String>>,
    max_concurrent: Option<usize>,
}

#[tauri::command(async)]
fn config_set(state: State<'_, AppState>, patch: ConfigPatch) -> CmdResult<config::Config> {
    state
        .update_cfg(|c| {
            if let Some(v) = patch.ai_ctx {
                c.ai_ctx = v.clamp(2048, 131072);
            }
            if let Some(v) = patch.ai_gpu {
                c.ai_gpu = v;
            }
            if let Some(v) = patch.ai_model {
                c.ai_model = Some(v);
            }
            if let Some(v) = patch.ai_include_vault {
                c.ai_include_vault = v;
            }
            if let Some(v) = patch.ai_include_zim {
                c.ai_include_zim = v;
            }
            if let Some(v) = patch.map_mirrors {
                // kullanıcı tarafından eklenen ayna alan adları izin listesine eklenir
                c.extra_hosts = v.iter().filter_map(|m| net::host_from_url(&m.replace("{key}", "x"))).collect();
                c.map_mirrors = v;
            }
            if let Some(v) = patch.max_concurrent {
                c.max_concurrent = v.clamp(1, 8);
            }
        })
        .map_err(err)
}

#[tauri::command(async)]
fn disks_list() -> Vec<config::DiskInfo> {
    config::disks()
}

#[tauri::command(async)]
fn disk_info(path: String) -> Option<config::DiskInfo> {
    config::disk_for(&PathBuf::from(path))
}

/// Var olan (ya da yeni) bir veri klasörünü kullanmaya başlar. Klasörde önceden konmuş
/// haritalar, ZIM dosyaları, veri paketleri ve belgeler hemen uygulamaya kaydedilir.
#[tauri::command]
async fn datadir_choose(app: AppHandle, path: String) -> CmdResult<Value> {
    let state = st(&app);
    let root = config::prepare_root(&PathBuf::from(&path)).map_err(err)?;
    let current = state.cfg().data_dir;
    let switching = current.is_some() && current.as_ref() != Some(&root);
    if switching {
        // eski klasördeki görevler, sunucular ve oturumlar kapatılır
        state.tasks.pause_all(&app).await.map_err(err)?;
        close_sessions(&app).await;
        state.tasks.reset(&app);
    }
    if let Err(e) = state.update_cfg(|c| c.data_dir = Some(root.clone())).and_then(|_| state.open_db()) {
        // yeni klasör açılamadı: önceki klasörle devam edilir
        let _ = state.update_cfg(|c| c.data_dir = current);
        if state.open_db().is_ok() {
            state.tasks.restore(&app);
        }
        return Err(err(e));
    }
    state.tasks.restore(&app);
    // Klasör seçildi; tarama hatası seçimi geçersiz kılmaz, özet içinde bildirilir
    let summary = import_folder(&app, None, None).await.unwrap_or_else(|e| scan::Summary { errors: vec![e], ..Default::default() });
    Ok(json!({"data_dir": root, "imported": summary}))
}

/// Veri klasöründeki dosyaları açık tutan her şeyi kapatır (okuyucu, model, kasa, veritabanı).
async fn close_sessions(app: &AppHandle) {
    kiwix::stop(app).await;
    llm::stop_server(app).await;
    let state = st(app);
    *state.vault.guard() = None;
    state.close_db();
}

/// Veri klasörü taraması ve kayıt (ağır iş arka planda yürür).
async fn import_folder(app: &AppHandle, kind: Option<String>, paths: Option<Vec<String>>) -> CmdResult<scan::Summary> {
    let a = app.clone();
    let s = tokio::task::spawn_blocking(move || scan::import(&a, kind.as_deref(), paths.as_deref())).await.map_err(err)?.map_err(err)?;
    if s.zim > 0 {
        let _ = kiwix::ensure_running(app, true).await;
    }
    if s.total() > 0 {
        let _ = app.emit("installed-changed", "scan");
    }
    Ok(s)
}

#[tauri::command]
async fn datadir_scan(app: AppHandle, kind: Option<String>) -> CmdResult<Vec<scan::Found>> {
    let a = app.clone();
    tokio::task::spawn_blocking(move || scan::scan(&a, kind.as_deref())).await.map_err(err)?.map_err(err)
}

#[tauri::command]
async fn datadir_import(app: AppHandle, kind: Option<String>, paths: Option<Vec<String>>) -> CmdResult<scan::Summary> {
    import_folder(&app, kind, paths).await
}

/// Veri klasörünü (ya da bir alt klasörünü) dosya yöneticisinde açar.
#[tauri::command(async)]
fn datadir_open(app: AppHandle, sub: Option<String>) -> CmdResult<()> {
    use tauri_plugin_opener::OpenerExt;
    let root = st(&app).cfg().data().map_err(err)?;
    let dir = match sub.as_deref() {
        Some(s) if config::SUBDIRS.contains(&s) => root.join(s),
        Some(_) => return Err("Bilinmeyen klasör".into()),
        None => root,
    };
    std::fs::create_dir_all(&dir).map_err(err)?;
    app.opener().open_path(dir.to_string_lossy(), None::<&str>).map_err(err)
}

#[tauri::command(async)]
fn datadir_status(state: State<'_, AppState>) -> CmdResult<Value> {
    let cfg = state.cfg();
    let root = cfg.data().map_err(err)?;
    let mut sizes = serde_json::Map::new();
    let mut counts = serde_json::Map::new();
    let mut total = 0;
    for s in config::SUBDIRS {
        let n = config::dir_size(&root.join(s));
        total += n;
        sizes.insert(s.to_string(), json!(n));
        let files = std::fs::read_dir(root.join(s)).map(|d| d.flatten().filter(|e| e.path().is_file()).count()).unwrap_or(0);
        counts.insert(s.to_string(), json!(files));
    }
    let last_update = state.try_db(|c| Ok(c.query_row("SELECT MAX(installed_at) FROM installed", [], |r| r.get::<_, Option<String>>(0))?)).flatten();
    Ok(json!({"data_dir": root, "disk": config::disk_for(&root), "sizes": sizes, "counts": counts, "total": total, "last_update": last_update}))
}

#[tauri::command]
async fn datadir_move(app: AppHandle, new_parent: String) -> CmdResult<Value> {
    let state = st(&app);
    let from = state.cfg().data().map_err(err)?;
    let to = config::move_target(&PathBuf::from(&new_parent));
    if to == from || to.starts_with(&from) {
        return Err("Hedef klasör mevcut veri klasörünün içinde olamaz".into());
    }
    if to.exists() && std::fs::read_dir(&to).map(|mut d| d.next().is_some()).unwrap_or(false) {
        return Err("Hedefte dolu bir EG_AFET_Veri klasörü var; o klasörü kullanmak için \"Mevcut klasörü kullan\" seçeneğini seçin".into());
    }
    let paused = state.tasks.pause_all(&app).await.map_err(err)?;
    close_sessions(&app).await;
    let app2 = app.clone();
    let (f2, t2) = (from.clone(), to.clone());
    let res = tokio::task::spawn_blocking(move || {
        let mut last = std::time::Instant::now();
        config::move_data(&f2, &t2, |c, t| {
            if last.elapsed().as_millis() > 200 || c == t {
                last = std::time::Instant::now();
                let _ = app2.emit("datadir-move", json!({"copied": c, "total": t}));
            }
        })
    })
    .await
    .map_err(err)?;
    let target = if res.is_ok() { to.clone() } else { from.clone() };
    state.update_cfg(|c| c.data_dir = Some(target.clone())).map_err(err)?;
    state.open_db().map_err(err)?;
    // görevler yeni klasörün yollarıyla yeniden yüklenir ve kaldığı yerden sürer
    state.tasks.reset(&app);
    state.tasks.restore(&app);
    paused.iter().for_each(|id| state.tasks.resume(&app, id));
    let old_removed = res.map_err(err)?;
    let _ = app.emit("installed-changed", "move");
    Ok(json!({"data_dir": to, "old_removed": old_removed}))
}

#[tauri::command(async)]
fn kv_get(state: State<'_, AppState>, key: String) -> CmdResult<Option<Value>> {
    state.with_db(|c| Ok(db::kv_get(c, &key)?.and_then(|v| serde_json::from_str(&v).ok())))
}

#[tauri::command(async)]
fn kv_set(state: State<'_, AppState>, key: String, value: Value) -> CmdResult<()> {
    state.with_db(|c| db::kv_set(c, &key, &value.to_string()))
}

// ------------------------------------------------------------------ Görevler ve paketler

#[tauri::command(async)]
fn tasks_list(state: State<'_, AppState>) -> Vec<tasks::TaskInfo> {
    state.tasks.list()
}

#[tauri::command(async)]
fn task_control(app: AppHandle, id: String, action: String) {
    let s = st(&app);
    match action.as_str() {
        "pause" => s.tasks.pause(&app, &id),
        "resume" => s.tasks.resume(&app, &id),
        "cancel" => s.tasks.cancel(&app, &id),
        _ => {}
    }
}

#[tauri::command(async)]
fn tasks_clear(app: AppHandle) {
    st(&app).tasks.clear_finished(&app);
}

#[tauri::command(async)]
fn catalog_get(app: AppHandle, section: String) -> CmdResult<Value> {
    let c = packages::catalog(&section).map_err(err)?;
    Ok(json!({"catalog": c, "installed": packages::installed(&app)}))
}

#[tauri::command]
async fn packages_install(app: AppHandle, ids: Vec<String>) -> CmdResult<Value> {
    let mut started = Vec::new();
    let mut errors = Vec::new();
    let inst: Vec<String> = packages::installed(&app).into_iter().map(|i| i.id).collect();
    for id in ids {
        if inst.contains(&id) {
            continue;
        }
        // duraklatılmış indirme "kur" denince kaldığı yerden sürer
        if let Some(t) = st(&app).tasks.resume_package(&app, &id) {
            started.push(t);
            continue;
        }
        if st(&app).tasks.is_active(&id) {
            continue;
        }
        match packages::install(&app, &id, None, None).await {
            Ok(t) => started.extend(t),
            Err(e) => errors.push(json!({"id": id, "error": e.to_string()})),
        }
    }
    Ok(json!({"tasks": started, "errors": errors}))
}

#[tauri::command]
async fn package_remove(app: AppHandle, id: String) -> CmdResult<()> {
    let r = packages::remove(&app, &id).await.map_err(err);
    // silme sırasında kapatılan okuyucu, sonuç ne olursa olsun kalan içerikle yeniden açılır
    let a = app.clone();
    tauri::async_runtime::spawn(async move {
        let _ = kiwix::ensure_running(&a, false).await;
    });
    r
}

#[tauri::command(async)]
fn disk_check(app: AppHandle, ids: Vec<String>) -> CmdResult<packages::DiskCheck> {
    packages::disk_check(&app, &ids).map_err(err)
}

#[tauri::command]
async fn updates_check(app: AppHandle) -> CmdResult<Vec<packages::Update>> {
    packages::check_updates(&app).await.map_err(err)
}

#[tauri::command]
async fn package_update(app: AppHandle, id: String) -> CmdResult<Vec<String>> {
    packages::update(&app, &id).await.map_err(err)
}

// ------------------------------------------------------------------ Kütüphane

#[tauri::command(async)]
fn library_search(state: State<'_, AppState>, query: String, langs: Vec<String>, sources: Vec<String>, any: bool, limit: usize) -> CmdResult<Vec<library::Hit>> {
    state.with_db(|c| library::search(c, &query, &langs, &sources, any, limit.clamp(1, 200)))
}

#[tauri::command(async)]
fn library_docs(state: State<'_, AppState>) -> CmdResult<Vec<library::Doc>> {
    state.with_db(library::list_docs)
}

#[tauri::command(async)]
fn library_page(state: State<'_, AppState>, doc_id: i64, page: i64) -> CmdResult<library::PageText> {
    state.with_db(|c| library::get_page(c, doc_id, page))
}

#[tauri::command(async)]
fn library_remove(state: State<'_, AppState>, doc_id: i64) -> CmdResult<()> {
    let path: Option<String> = state.try_db(|c| Ok(c.query_row("SELECT path FROM lib_docs WHERE id=?1 AND source='library_tr'", [doc_id], |r| r.get(0))?));
    if let (Some(p), Ok(root)) = (path, state.cfg().data()) {
        match std::fs::remove_file(root.join(p)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(format!("Dosya silinemedi: {e}")),
            _ => {}
        }
    }
    state.with_db(|c| library::remove_doc(c, doc_id))
}

#[tauri::command]
async fn library_import(app: AppHandle, paths: Vec<String>, lang: String, publisher: Option<String>) -> CmdResult<Value> {
    let a = app.clone();
    tokio::task::spawn_blocking(move || {
        let mut ok = 0;
        let mut errors = Vec::new();
        for p in paths {
            let pb = PathBuf::from(&p);
            let files: Vec<PathBuf> = if pb.is_dir() {
                std::fs::read_dir(&pb).map(|rd| rd.flatten().map(|e| e.path()).filter(|x| x.is_file()).collect()).unwrap_or_default()
            } else {
                vec![pb]
            };
            for f in files {
                match packages::import_library_file(&a, &f, &lang, None, publisher.as_deref()) {
                    Ok(_) => ok += 1,
                    Err(e) => errors.push(format!("{}: {e}", f.file_name().unwrap_or_default().to_string_lossy())),
                }
            }
        }
        json!({"imported": ok, "errors": errors})
    })
    .await
    .map_err(err)
}

#[tauri::command(async)]
fn library_import_url(app: AppHandle, url: String, lang: String, title: Option<String>, publisher: Option<String>) -> CmdResult<String> {
    let u = net::check_url(&url, &[]).map_err(err)?;
    let name = u.path_segments().and_then(|mut s| s.next_back()).filter(|s| !s.is_empty()).unwrap_or("belge.pdf").to_string();
    let lower = name.to_lowercase();
    if !(lower.ends_with(".pdf") || lower.ends_with(".txt") || lower.ends_with(".md")) {
        return Err("Yalnızca PDF, TXT veya MD dosyası eklenebilir".into());
    }
    let dest = st(&app).cfg().sub("cache").map_err(err)?.join("downloads").join(&name);
    Ok(st(&app).tasks.enqueue(&app, TaskSpec {
        id: new_id(),
        label: title.clone().unwrap_or(name),
        section: "turkiye".into(),
        package_id: Some(format!("libdoc-{}", db::now())),
        job: Job::Http { url, dest: dest.to_string_lossy().into(), sha256: None, md5: None, size: None },
        then: vec![PostAction::IndexLibrary { lang, title, publisher }],
    }))
}

// ------------------------------------------------------------------ Kiwix / ZIM

#[tauri::command]
async fn kiwix_catalog(app: AppHandle, lang: Option<String>, query: Option<String>, category: Option<String>, count: u32, start: u32) -> CmdResult<Value> {
    let (total, entries) = kiwix::opds_search(&app, lang.as_deref(), query.as_deref(), category.as_deref(), None, count.clamp(1, 100), start).await.map_err(err)?;
    Ok(json!({"total": total, "entries": entries}))
}

#[tauri::command]
async fn kiwix_install(app: AppHandle, entry: Value, section: String) -> CmdResult<String> {
    let e = kiwix::ZimEntry {
        id: entry["id"].as_str().unwrap_or("").into(),
        title: entry["title"].as_str().unwrap_or("").into(),
        summary: entry["summary"].as_str().unwrap_or("").into(),
        language: entry["language"].as_str().unwrap_or("").into(),
        name: entry["name"].as_str().unwrap_or("").into(),
        flavour: entry["flavour"].as_str().unwrap_or("").into(),
        category: entry["category"].as_str().unwrap_or("").into(),
        tags: entry["tags"].as_str().unwrap_or("").into(),
        size: entry["size"].as_u64().unwrap_or(0),
        url: entry["url"].as_str().unwrap_or("").into(),
        issued: entry["issued"].as_str().unwrap_or("").into(),
        article_count: entry["article_count"].as_u64().unwrap_or(0),
    };
    packages::enqueue_zim(&app, &e, &section, None, None).await.map_err(err)
}

#[tauri::command]
async fn kiwix_status(app: AppHandle, restart: Option<bool>) -> CmdResult<kiwix::Status> {
    kiwix::ensure_running(&app, restart.unwrap_or(false)).await.map_err(err)
}

#[tauri::command]
async fn kiwix_article(app: AppHandle, path: String) -> CmdResult<kiwix::Article> {
    kiwix::fetch_article(&app, &path).await.map_err(err)
}

#[tauri::command]
async fn kiwix_search(app: AppHandle, query: String, books: Vec<String>, limit: usize) -> CmdResult<Vec<kiwix::SearchHit>> {
    kiwix::search(&app, &query, &books, limit.clamp(1, 50)).await.map_err(err)
}

#[derive(Serialize)]
struct Bookmark {
    id: i64,
    book: String,
    path: String,
    title: String,
    created_at: String,
}

#[tauri::command(async)]
fn bookmarks_list(state: State<'_, AppState>) -> CmdResult<Vec<Value>> {
    state.with_db(|c| {
        let mut s = c.prepare("SELECT id, book, path, title, created_at FROM bookmarks ORDER BY created_at DESC")?;
        let r = s
            .query_map([], |r| Ok(Bookmark { id: r.get(0)?, book: r.get(1)?, path: r.get(2)?, title: r.get(3)?, created_at: r.get(4)? }))?
            .filter_map(|x| x.ok())
            .map(|b| serde_json::to_value(b).unwrap())
            .collect();
        Ok(r)
    })
}

#[tauri::command(async)]
fn bookmark_add(state: State<'_, AppState>, book: String, path: String, title: String) -> CmdResult<()> {
    state.with_db(|c| {
        c.execute("INSERT OR IGNORE INTO bookmarks(book, path, title, created_at) VALUES(?1,?2,?3,?4)", rusqlite::params![book, path, title, db::now()])?;
        Ok(())
    })
}

#[tauri::command(async)]
fn bookmark_remove(state: State<'_, AppState>, id: i64) -> CmdResult<()> {
    state.with_db(|c| {
        c.execute("DELETE FROM bookmarks WHERE id=?1", [id])?;
        Ok(())
    })
}

// ------------------------------------------------------------------ Harita

#[tauri::command(async)]
fn maps_list(app: AppHandle) -> Vec<maps::MapFile> {
    maps::list(&app)
}

#[tauri::command]
async fn map_sources(app: AppHandle) -> Vec<maps::SourceCheck> {
    maps::candidate_sources(&app).await
}

#[tauri::command]
async fn map_install_province(app: AppHandle, code: String, maxzoom: Option<u8>) -> CmdResult<Vec<String>> {
    packages::install_province_map(&app, &code, maxzoom).await.map_err(err)
}

#[tauri::command(async)]
fn places_search(state: State<'_, AppState>, query: String, country: Option<String>, limit: usize) -> CmdResult<Vec<places::Place>> {
    state.with_db(|c| places::search(c, &query, country.as_deref(), limit.clamp(1, 50)))
}

#[derive(Serialize, Deserialize)]
struct Marker {
    id: Option<i64>,
    section: String,
    kind: String,
    name: String,
    note: Option<String>,
    lat: f64,
    lon: f64,
    created_at: Option<String>,
}

#[tauri::command(async)]
fn markers_list(state: State<'_, AppState>, section: String) -> CmdResult<Vec<Value>> {
    state.with_db(|c| {
        let mut s = c.prepare("SELECT id, section, kind, name, note, lat, lon, created_at FROM markers WHERE section=?1 OR kind IN ('home','work','school') ORDER BY id")?;
        let r = s
            .query_map([section], |r| Ok(Marker { id: r.get(0)?, section: r.get(1)?, kind: r.get(2)?, name: r.get(3)?, note: r.get(4)?, lat: r.get(5)?, lon: r.get(6)?, created_at: r.get(7)? }))?
            .filter_map(|x| x.ok())
            .map(|m| serde_json::to_value(m).unwrap())
            .collect();
        Ok(r)
    })
}

#[tauri::command(async)]
fn marker_save(state: State<'_, AppState>, marker: Value) -> CmdResult<i64> {
    let m: Marker = serde_json::from_value(marker).map_err(err)?;
    state.with_db(|c| {
        let name = m.name.trim();
        if name.is_empty() {
            return Err(anyhow::anyhow!("Nokta adı boş olamaz"));
        }
        if !(-90.0..=90.0).contains(&m.lat) || !(-180.0..=180.0).contains(&m.lon) {
            return Err(anyhow::anyhow!("Koordinatlar geçersiz"));
        }
        let c = c.unchecked_transaction()?;
        // ev/iş/okul konumları tektir: aynı türden başka kayıt kalmaz
        if matches!(m.kind.as_str(), "home" | "work" | "school") {
            c.execute("DELETE FROM markers WHERE kind=?1 AND id IS NOT ?2", rusqlite::params![m.kind, m.id])?;
        }
        let exists = m.id.map(|id| c.query_row("SELECT COUNT(*) FROM markers WHERE id=?1", [id], |r| r.get::<_, i64>(0)).unwrap_or(0) > 0).unwrap_or(false);
        let m = Marker { name: name.to_string(), ..m };
        let id = match m.id {
            Some(id) if exists => {
                c.execute("UPDATE markers SET name=?1, note=?2, lat=?3, lon=?4, kind=?5 WHERE id=?6", rusqlite::params![m.name, m.note, m.lat, m.lon, m.kind, id])?;
                id
            }
            _ => {
                c.execute(
                    "INSERT INTO markers(section, kind, name, note, lat, lon, created_at) VALUES(?1,?2,?3,?4,?5,?6,?7)",
                    rusqlite::params![m.section, m.kind, m.name, m.note, m.lat, m.lon, db::now()],
                )?;
                c.last_insert_rowid()
            }
        };
        c.commit()?;
        Ok(id)
    })
}

#[tauri::command(async)]
fn marker_remove(state: State<'_, AppState>, id: i64) -> CmdResult<()> {
    state.with_db(|c| {
        c.execute("DELETE FROM markers WHERE id=?1", [id])?;
        Ok(())
    })
}

#[tauri::command(async)]
fn faults_geojson(state: State<'_, AppState>) -> CmdResult<Value> {
    state.with_db(|c| {
        let mut v = turkiye::faults_geojson(c)?;
        v["updated"] = json!(db::kv_get(c, "faults_date")?);
        Ok(v)
    })
}

// ------------------------------------------------------------------ Türkiye verileri

#[tauri::command(async)]
fn assembly_admin(state: State<'_, AppState>, il: Option<String>, ilce: Option<String>) -> CmdResult<Vec<String>> {
    state.with_db(|c| turkiye::assembly_admin(c, il.as_deref(), ilce.as_deref()))
}

#[tauri::command(async)]
fn assembly_search(state: State<'_, AppState>, il: Option<String>, ilce: Option<String>, mahalle: Option<String>, q: Option<String>, limit: usize) -> CmdResult<Vec<turkiye::Assembly>> {
    state.with_db(|c| turkiye::assembly_search(c, il.as_deref(), ilce.as_deref(), mahalle.as_deref(), q.as_deref(), limit.clamp(1, 2000)))
}

#[tauri::command(async)]
fn assembly_bbox(state: State<'_, AppState>, bbox: [f64; 4], limit: usize) -> CmdResult<Vec<turkiye::Assembly>> {
    state.with_db(|c| turkiye::assembly_bbox(c, bbox, limit.clamp(1, 5000)))
}

#[tauri::command(async)]
fn assembly_nearest(state: State<'_, AppState>, lat: f64, lon: f64, limit: usize) -> CmdResult<Vec<Value>> {
    state.with_db(|c| Ok(turkiye::assembly_nearest(c, lat, lon, limit.clamp(1, 50))?.into_iter().map(|(a, d)| json!({"area": a, "distance_km": d})).collect()))
}

#[tauri::command(async)]
#[allow(clippy::too_many_arguments)] // arayüzdeki form alanları
fn assembly_add(state: State<'_, AppState>, il: String, ilce: String, mahalle: String, name: String, address: Option<String>, lat: f64, lon: f64) -> CmdResult<()> {
    if !turkiye::valid_coord(lat, lon) {
        return Err("Koordinatlar geçersiz".into());
    }
    let a = turkiye::Assembly {
        id: format!("user-{}", new_id()),
        il,
        ilce,
        mahalle,
        name,
        address,
        lat,
        lon,
        source: "Kullanıcı".into(),
        data_date: chrono::Local::now().format("%Y-%m-%d").to_string(),
        user_added: true,
    };
    state.with_db(|c| turkiye::insert_assembly(c, &a))
}

#[tauri::command(async)]
fn assembly_delete(state: State<'_, AppState>, id: String) -> CmdResult<()> {
    state.with_db(|c| {
        c.execute("DELETE FROM assembly WHERE id=?1 AND user_added=1", [id])?;
        Ok(())
    })
}

#[tauri::command(async)]
fn assembly_import_file(state: State<'_, AppState>, path: String) -> CmdResult<usize> {
    state.with_db(|c| turkiye::import_assembly_file(c, &PathBuf::from(path)))
}

#[tauri::command(async)]
fn assembly_stats(state: State<'_, AppState>) -> CmdResult<Value> {
    state.with_db(|c| {
        let mut s = c.prepare("SELECT source, COUNT(*), MAX(data_date), COUNT(DISTINCT il) FROM assembly GROUP BY source")?;
        let r: Vec<Value> = s.query_map([], |r| Ok(json!({"source": r.get::<_, String>(0)?, "count": r.get::<_, i64>(1)?, "data_date": r.get::<_, Option<String>>(2)?, "provinces": r.get::<_, i64>(3)?})))?.filter_map(|x| x.ok()).collect();
        Ok(json!(r))
    })
}

#[tauri::command(async)]
fn poi_search(state: State<'_, AppState>, categories: Vec<String>, il: Option<String>, q: Option<String>, near: Option<[f64; 2]>, limit: usize) -> CmdResult<Vec<turkiye::Poi>> {
    state.with_db(|c| turkiye::poi_search(c, &categories, il.as_deref(), q.as_deref(), near.map(|n| (n[0], n[1])), limit.clamp(1, 5000)))
}

#[tauri::command(async)]
fn poi_counts(state: State<'_, AppState>) -> CmdResult<Value> {
    state.with_db(|c| Ok(json!(turkiye::poi_counts(c)?.into_iter().map(|(k, n, d)| json!({"category": k, "count": n, "data_date": d})).collect::<Vec<_>>())))
}

#[tauri::command(async)]
fn health_import_csv(state: State<'_, AppState>, path: String, category: String) -> CmdResult<usize> {
    state.with_db(|c| turkiye::import_health_csv(c, &PathBuf::from(path), &category))
}

#[tauri::command]
async fn quakes_refresh(app: AppHandle) -> CmdResult<turkiye::QuakeRefresh> {
    turkiye::refresh_quakes(&app).await.map_err(err)
}

#[tauri::command(async)]
fn quakes_list(state: State<'_, AppState>, source: Option<String>, min_mag: f64, region: Option<[f64; 4]>, limit: usize) -> CmdResult<Value> {
    state.with_db(|c| {
        let list = turkiye::quakes_list(c, source.as_deref(), min_mag, region, limit.clamp(1, 2000))?;
        Ok(json!({"quakes": list, "updated_at": db::kv_get(c, "quakes_updated")?}))
    })
}

#[tauri::command(async)]
fn risk_import(state: State<'_, AppState>, path: String) -> CmdResult<usize> {
    state.with_db(|c| turkiye::import_risk_csv(c, &PathBuf::from(path)))
}

#[tauri::command(async)]
fn risk_search(state: State<'_, AppState>, q: String) -> CmdResult<Vec<turkiye::RiskRow>> {
    state.with_db(|c| turkiye::risk_search(c, &q))
}

#[tauri::command(async)]
fn contacts_list(state: State<'_, AppState>, il: Option<String>) -> CmdResult<Vec<Value>> {
    state.with_db(|c| {
        let mut s = c.prepare("SELECT id, il, name, phone, web FROM contacts WHERE (?1 IS NULL OR il=?1) ORDER BY il, name")?;
        let r = s
            .query_map([il], |r| Ok(json!({"id": r.get::<_, i64>(0)?, "il": r.get::<_, String>(1)?, "name": r.get::<_, String>(2)?, "phone": r.get::<_, Option<String>>(3)?, "web": r.get::<_, Option<String>>(4)?})))?
            .filter_map(|x| x.ok())
            .collect();
        Ok(r)
    })
}

#[tauri::command(async)]
fn contact_save(state: State<'_, AppState>, il: String, name: String, phone: Option<String>, web: Option<String>) -> CmdResult<()> {
    state.with_db(|c| {
        c.execute("INSERT INTO contacts(il, name, phone, web, user_added) VALUES(?1,?2,?3,?4,1)", rusqlite::params![il, name, phone, web])?;
        Ok(())
    })
}

#[tauri::command(async)]
fn contact_remove(state: State<'_, AppState>, id: i64) -> CmdResult<()> {
    state.with_db(|c| {
        c.execute("DELETE FROM contacts WHERE id=?1", [id])?;
        Ok(())
    })
}

// ------------------------------------------------------------------ Yapay zekâ

#[tauri::command]
async fn hw_scan(app: AppHandle) -> CmdResult<Value> {
    let dir = st(&app).cfg().data_dir.clone();
    let hw = tokio::task::spawn_blocking(move || hardware::scan(dir.as_deref())).await.map_err(err)?;
    let rec = hardware::recommend(&hw);
    Ok(json!({"hardware": hw, "recommendation": rec, "models": hardware::models_for(&hw)}))
}

#[tauri::command]
async fn llm_status(app: AppHandle) -> llm::Status {
    llm::status(&app).await
}

#[tauri::command]
async fn llm_engine_install(app: AppHandle) -> CmdResult<String> {
    if st(&app).tasks.is_active("tool-llama") {
        return Err("Yapay zekâ motoru zaten indiriliyor".into());
    }
    let (url, name, sha, size, version) = llm::resolve_engine(&app).await.map_err(err)?;
    let dest = st(&app).cfg().sub("cache").map_err(err)?.join("downloads").join(&name);
    Ok(st(&app).tasks.enqueue(&app, TaskSpec {
        id: new_id(),
        label: format!("Yapay zekâ motoru (llama.cpp {version})"),
        section: "*".into(),
        package_id: Some("tool-llama".into()),
        job: Job::Http { url, dest: dest.to_string_lossy().into(), sha256: Some(sha), md5: None, size: Some(size) },
        then: vec![PostAction::InstallLlamaEngine { version }],
    }))
}

#[tauri::command]
async fn llm_stop_server(app: AppHandle) {
    llm::stop_server(&app).await;
}

#[tauri::command]
async fn llm_model_download(app: AppHandle, repo: String, file: String, title: Option<String>) -> CmdResult<String> {
    let pid = format!("llm-{file}");
    if st(&app).tasks.is_active(&pid) {
        return Err("Bu model zaten indiriliyor".into());
    }
    let (url, sha, size, license) = llm::resolve_download(&app, &repo, &file).await.map_err(err)?;
    let dir = llm::models_dir(&app).map_err(err)?;
    let title = title.unwrap_or_else(|| llm::title_from_file(&file));
    llm::write_meta(&app, &llm::ModelMeta { title: title.clone(), repo: Some(repo.clone()), file: file.clone(), source: "huggingface".into(), license }).map_err(err)?;
    Ok(st(&app).tasks.enqueue(&app, TaskSpec {
        id: new_id(),
        label: format!("Yapay zekâ modeli: {title}"),
        section: "*".into(),
        package_id: Some(pid),
        job: Job::Http { url, dest: dir.join(&file).to_string_lossy().into(), sha256: Some(sha), md5: None, size: Some(size) },
        then: vec![],
    }))
}

#[tauri::command]
async fn llm_model_delete(app: AppHandle, file: String) -> CmdResult<()> {
    llm::delete_model(&app, &file).await.map_err(err)
}

#[tauri::command]
async fn llm_hf_search(app: AppHandle, query: String) -> CmdResult<Vec<llm::HfRepo>> {
    llm::hf_search(&app, &query).await.map_err(err)
}

#[tauri::command]
async fn llm_hf_files(app: AppHandle, repo: String) -> CmdResult<llm::HfRepoFiles> {
    llm::hf_files(&app, &repo).await.map_err(err)
}

#[tauri::command]
async fn llm_ollama_scan(app: AppHandle) -> Vec<llm::OllamaFound> {
    let a = app.clone();
    tokio::task::spawn_blocking(move || llm::ollama_scan(&a)).await.unwrap_or_default()
}

#[tauri::command(async)]
fn llm_ollama_import(app: AppHandle, name: String, blob: String, sha256: String) -> CmdResult<String> {
    let file = llm::ollama_file_name(&name);
    let dir = llm::models_dir(&app).map_err(err)?;
    llm::write_meta(&app, &llm::ModelMeta { title: format!("{name} (Ollama)"), repo: None, file: file.clone(), source: "ollama".into(), license: None }).map_err(err)?;
    Ok(st(&app).tasks.enqueue(&app, TaskSpec {
        id: new_id(),
        label: format!("Ollama'dan aktar: {name}"),
        section: "*".into(),
        package_id: Some(format!("llm-{file}")),
        job: Job::Copy { src: blob, dest: dir.join(&file).to_string_lossy().into(), sha256: Some(sha256) },
        then: vec![],
    }))
}

#[tauri::command]
async fn ai_chat(app: AppHandle, args: llm::ChatArgs) -> CmdResult<llm::Answer> {
    llm::chat(&app, args).await.map_err(err)
}

#[tauri::command]
fn ai_stop(id: String) {
    llm::stop_chat(&id);
}

// ------------------------------------------------------------------ Belge Kasası

fn vault_dir(state: &AppState) -> CmdResult<PathBuf> {
    Ok(state.cfg().sub("documents").map_err(err)?.join("kasa"))
}

#[tauri::command(async)]
fn vault_status(state: State<'_, AppState>) -> CmdResult<Value> {
    let d = vault_dir(&state)?;
    Ok(json!({"exists": vault::exists(&d), "unlocked": state.vault.guard().is_some()}))
}

#[tauri::command]
async fn vault_create(app: AppHandle, password: String) -> CmdResult<()> {
    let d = vault_dir(&st(&app))?;
    let s = tokio::task::spawn_blocking(move || vault::create(&d, &password, 64 * 1024)).await.map_err(err)?.map_err(err)?;
    *st(&app).vault.guard() = Some(s);
    Ok(())
}

#[tauri::command]
async fn vault_unlock(app: AppHandle, password: String) -> CmdResult<()> {
    let d = vault_dir(&st(&app))?;
    let s = tokio::task::spawn_blocking(move || vault::unlock(&d, &password)).await.map_err(err)?.map_err(err)?;
    *st(&app).vault.guard() = Some(s);
    Ok(())
}

#[tauri::command(async)]
fn vault_lock(state: State<'_, AppState>) {
    *state.vault.guard() = None;
}

fn with_vault<T>(state: &AppState, f: impl FnOnce(&mut vault::Session) -> anyhow::Result<T>) -> CmdResult<T> {
    let mut g = state.vault.guard();
    let s = g.as_mut().ok_or("Kasa kilitli")?;
    f(s).map_err(err)
}

#[tauri::command(async)]
fn vault_list(state: State<'_, AppState>) -> CmdResult<Vec<vault::Item>> {
    with_vault(&state, |s| Ok(s.items.clone()))
}

#[tauri::command(async)]
fn vault_add(state: State<'_, AppState>, paths: Vec<String>) -> CmdResult<Value> {
    with_vault(&state, |s| {
        // bir dosya eklenemezse diğerleri yine eklenir; hatalar dosya adıyla döner
        let (mut added, mut errors) = (0, Vec::new());
        for p in paths.iter().map(PathBuf::from) {
            match s.add_file(&p) {
                Ok(_) => added += 1,
                Err(e) => errors.push(format!("{}: {e}", p.file_name().unwrap_or_default().to_string_lossy())),
            }
        }
        Ok(json!({"added": added, "errors": errors}))
    })
}

#[tauri::command(async)]
fn vault_add_text(state: State<'_, AppState>, name: String, text: String) -> CmdResult<vault::Item> {
    let n = if name.to_lowercase().ends_with(".txt") { name } else { format!("{name}.txt") };
    with_vault(&state, |s| s.add_bytes(&n, text.as_bytes(), None))
}

#[tauri::command(async)]
fn vault_read(state: State<'_, AppState>, id: String) -> CmdResult<Value> {
    with_vault(&state, |s| {
        let (item, data) = s.read(&id)?;
        Ok(json!({"item": item, "data": base64::engine::general_purpose::STANDARD.encode(data)}))
    })
}

#[tauri::command(async)]
fn vault_export(state: State<'_, AppState>, id: String, dest: String) -> CmdResult<()> {
    with_vault(&state, |s| {
        let (_, data) = s.read(&id)?;
        std::fs::write(dest, data)?;
        Ok(())
    })
}

#[tauri::command(async)]
fn vault_remove(state: State<'_, AppState>, id: String) -> CmdResult<()> {
    with_vault(&state, |s| s.remove(&id))
}

#[tauri::command(async)]
fn vault_set_ai(state: State<'_, AppState>, id: String, on: bool) -> CmdResult<()> {
    with_vault(&state, |s| s.set_ai(&id, on))
}

#[tauri::command]
async fn vault_change_password(app: AppHandle, password: String) -> CmdResult<()> {
    let a = app.clone();
    tokio::task::spawn_blocking(move || with_vault(&st(&a), |s| s.change_password(&password))).await.map_err(err)?
}

// ------------------------------------------------------------------ Başlatma

/// Görünen sayfayı (yazdırma görünümüyle) PDF dosyasına kaydeder. Yalnızca Windows'ta
/// (WebView2) doğrudan desteklenir; diğer sistemlerde arayüz yazdırma penceresini açar.
#[tauri::command]
async fn print_pdf(window: tauri::WebviewWindow, path: String, landscape: Option<bool>) -> CmdResult<()> {
    #[cfg(windows)]
    {
        use std::sync::{Arc, Mutex};
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            ICoreWebView2Environment6, ICoreWebView2_7, COREWEBVIEW2_PRINT_ORIENTATION_LANDSCAPE,
            COREWEBVIEW2_PRINT_ORIENTATION_PORTRAIT,
        };
        let landscape = landscape.unwrap_or(false);
        use windows_core::{Interface, HSTRING};
        let (tx, rx) = tokio::sync::oneshot::channel::<Result<(), String>>();
        let tx = Arc::new(Mutex::new(Some(tx)));
        let send = move |r: Result<(), String>| {
            if let Some(t) = tx.guard().take() {
                let _ = t.send(r);
            }
        };
        window
            .with_webview(move |wv| {
                let r = (|| -> windows_core::Result<()> {
                    unsafe {
                        let core = wv.controller().CoreWebView2()?;
                        let core7: ICoreWebView2_7 = core.cast()?;
                        let env6: ICoreWebView2Environment6 = wv.environment().cast()?;
                        let settings = env6.CreatePrintSettings()?;
                        settings.SetShouldPrintBackgrounds(true)?;
                        settings.SetShouldPrintHeaderAndFooter(false)?;
                        // A4 (inç); varsayılan Letter'dır. Yön ayarı sayfayı kendisi döndürür.
                        settings.SetPageWidth(8.27)?;
                        settings.SetPageHeight(11.69)?;
                        settings.SetOrientation(if landscape {
                            COREWEBVIEW2_PRINT_ORIENTATION_LANDSCAPE
                        } else {
                            COREWEBVIEW2_PRINT_ORIENTATION_PORTRAIT
                        })?;
                        let done = send.clone();
                        let handler = webview2_com::PrintToPdfCompletedHandler::create(Box::new(move |res, ok| {
                            done(match res {
                                Ok(()) if ok => Ok(()),
                                Ok(()) => Err("PDF oluşturulamadı".into()),
                                Err(e) => Err(e.to_string()),
                            });
                            Ok(())
                        }));
                        core7.PrintToPdf(&HSTRING::from(path.as_str()), &settings, &handler)?;
                    }
                    Ok(())
                })();
                if let Err(e) = r {
                    send(Err(e.to_string()));
                }
            })
            .map_err(err)?;
        match tokio::time::timeout(std::time::Duration::from_secs(120), rx).await {
            Ok(Ok(r)) => r,
            _ => Err("PDF oluşturma zaman aşımına uğradı".into()),
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (window, path, landscape);
        Err("unsupported".into())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .register_asynchronous_uri_scheme_protocol("egmap", |ctx, request, responder| {
            let app = ctx.app_handle().clone();
            std::thread::spawn(move || {
                responder.respond(maps::handle_protocol(&app, &request));
            });
        })
        .setup(|app| {
            let cfg_path = app.path().app_config_dir()?.join("config.json");
            let state = AppState::new(cfg_path);
            if let Err(e) = state.open_db() {
                eprintln!("veritabanı açılamadı: {e}");
            }
            app.manage(state);
            let handle = app.handle().clone();
            st(&handle).tasks.restore(&handle);
            llm::spawn_idle_watch(handle.clone());
            packages::cleanup_pending(&handle);
            Ok(())
        })
        .on_window_event(|w, e| {
            if let tauri::WindowEvent::Destroyed = e {
                let app = w.app_handle().clone();
                llm::kill_blocking(&app);
                tauri::async_runtime::block_on(kiwix::stop(&app));
            }
        })
        .invoke_handler(tauri::generate_handler![
            app_info,
            config_set,
            disks_list,
            disk_info,
            datadir_choose,
            datadir_status,
            datadir_move,
            datadir_scan,
            datadir_import,
            datadir_open,
            print_pdf,
            kv_get,
            kv_set,
            tasks_list,
            task_control,
            tasks_clear,
            catalog_get,
            packages_install,
            package_remove,
            disk_check,
            updates_check,
            package_update,
            library_search,
            library_docs,
            library_page,
            library_remove,
            library_import,
            library_import_url,
            kiwix_catalog,
            kiwix_install,
            kiwix_status,
            kiwix_article,
            kiwix_search,
            bookmarks_list,
            bookmark_add,
            bookmark_remove,
            maps_list,
            map_sources,
            map_install_province,
            places_search,
            markers_list,
            marker_save,
            marker_remove,
            faults_geojson,
            assembly_admin,
            assembly_search,
            assembly_nearest,
            assembly_bbox,
            assembly_add,
            assembly_delete,
            assembly_import_file,
            assembly_stats,
            poi_search,
            poi_counts,
            health_import_csv,
            quakes_refresh,
            quakes_list,
            risk_import,
            risk_search,
            contacts_list,
            contact_save,
            contact_remove,
            hw_scan,
            llm_status,
            llm_engine_install,
            llm_stop_server,
            llm_model_download,
            llm_model_delete,
            llm_hf_search,
            llm_hf_files,
            llm_ollama_scan,
            llm_ollama_import,
            ai_chat,
            ai_stop,
            vault_status,
            vault_create,
            vault_unlock,
            vault_lock,
            vault_list,
            vault_add,
            vault_add_text,
            vault_read,
            vault_export,
            vault_remove,
            vault_set_ai,
            vault_change_password,
        ])
        .run(tauri::generate_context!())
        .expect("EG AFET başlatılamadı");
}
