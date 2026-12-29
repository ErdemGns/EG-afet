//! Kiwix: OPDS kataloğu, ZIM indirme bilgisi (meta4), `kiwix-serve` yardımcı
//! programı (sidecar) yönetimi, makale getirme ve tam metin arama.
//!
//! `kiwix-serve` GPL lisanslıdır; uygulamaya gömülmez, kullanıcı isteğiyle
//! resmi sürüm sunucusundan (download.kiwix.org) indirilir ve MD5 ile doğrulanır.

use crate::state::st;
use anyhow::{anyhow, Context, Result};
use serde::Serialize;
use std::path::{Path, PathBuf};
use tauri::AppHandle;

pub const OPDS_BASE: &str = "https://opds.library.kiwix.org/catalog/v2/entries";
pub const TOOLS_INDEX: &str = "https://download.kiwix.org/release/kiwix-tools/";

#[derive(Default)]
pub struct Server {
    pub child: Option<tokio::process::Child>,
    pub port: u16,
    pub books: Vec<Book>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Book {
    pub id: String,
    pub title: String,
    pub path: String,
    pub size: u64,
    pub lang: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ZimEntry {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub language: String,
    pub name: String,
    pub flavour: String,
    pub category: String,
    pub tags: String,
    pub size: u64,
    pub url: String,
    pub issued: String,
    pub article_count: u64,
}

fn child_text(n: roxmltree::Node, name: &str) -> String {
    n.children().find(|c| c.tag_name().name() == name).and_then(|c| c.text()).unwrap_or("").trim().to_string()
}

pub fn parse_opds(xml: &str) -> Result<(u64, Vec<ZimEntry>)> {
    let doc = roxmltree::Document::parse(xml).context("OPDS XML çözümlenemedi")?;
    let root = doc.root_element();
    let total = child_text(root, "totalResults").parse().unwrap_or(0);
    let mut out = Vec::new();
    for e in root.children().filter(|c| c.tag_name().name() == "entry") {
        let acq = e.children().find(|c| c.tag_name().name() == "link" && c.attribute("rel") == Some("http://opds-spec.org/acquisition/open-access"));
        let Some(acq) = acq else { continue };
        out.push(ZimEntry {
            id: child_text(e, "id"),
            title: child_text(e, "title"),
            summary: child_text(e, "summary"),
            language: child_text(e, "language"),
            name: child_text(e, "name"),
            flavour: child_text(e, "flavour"),
            category: child_text(e, "category"),
            tags: child_text(e, "tags"),
            size: acq.attribute("length").and_then(|l| l.parse().ok()).unwrap_or(0),
            url: acq.attribute("href").unwrap_or("").to_string(),
            issued: child_text(e, "issued"),
            article_count: child_text(e, "articleCount").parse().unwrap_or(0),
        });
    }
    Ok((total, out))
}

#[derive(Debug, Clone, Serialize)]
pub struct Meta4 {
    pub file_name: String,
    pub size: u64,
    pub sha256: Option<String>,
    pub md5: Option<String>,
    pub urls: Vec<String>,
}

pub fn parse_meta4(xml: &str) -> Result<Meta4> {
    let doc = roxmltree::Document::parse(xml).context("meta4 çözümlenemedi")?;
    let file = doc.descendants().find(|n| n.tag_name().name() == "file").ok_or_else(|| anyhow!("meta4: dosya yok"))?;
    let mut m = Meta4 { file_name: file.attribute("name").unwrap_or("").to_string(), size: 0, sha256: None, md5: None, urls: vec![] };
    for c in file.children() {
        match c.tag_name().name() {
            "size" => m.size = c.text().and_then(|t| t.trim().parse().ok()).unwrap_or(0),
            "hash" => match c.attribute("type") {
                Some("sha-256") => m.sha256 = c.text().map(|t| t.trim().to_string()),
                Some("md5") => m.md5 = c.text().map(|t| t.trim().to_string()),
                _ => {}
            },
            "url" => {
                if let Some(t) = c.text() {
                    let t = t.trim();
                    if t.starts_with("https://") {
                        m.urls.push(t.to_string());
                    }
                }
            }
            _ => {}
        }
    }
    Ok(m)
}

pub async fn opds_search(app: &AppHandle, lang: Option<&str>, query: Option<&str>, category: Option<&str>, name: Option<&str>, count: u32, start: u32) -> Result<(u64, Vec<ZimEntry>)> {
    let cfg = st(app).cfg();
    crate::net::check_url(OPDS_BASE, &cfg.extra_hosts)?;
    let mut q: Vec<(&str, String)> = vec![("count", count.to_string()), ("start", start.to_string())];
    if let Some(l) = lang.filter(|s| !s.is_empty()) {
        q.push(("lang", l.to_string()));
    }
    if let Some(s) = query.filter(|s| !s.is_empty()) {
        q.push(("q", s.to_string()));
    }
    if let Some(c) = category.filter(|s| !s.is_empty()) {
        q.push(("category", c.to_string()));
    }
    if let Some(n) = name.filter(|s| !s.is_empty()) {
        q.push(("name", n.to_string()));
    }
    let text = st(app).http.get(OPDS_BASE).query(&q).timeout(std::time::Duration::from_secs(60)).send().await?.error_for_status()?.text().await?;
    let cache = cfg.sub("cache").ok();
    if let Some(c) = cache {
        let _ = std::fs::write(c.join("opds_last.xml"), &text);
    }
    parse_opds(&text)
}

/// OPDS adresinden (ZIM dosyası, meta4 adresi). Katalog 2026 sonunda `.zim.meta4` yerine
/// doğrudan `.zim` adresi vermeye başladı; iki biçim de kabul edilir.
pub fn zim_and_meta4_url(url: &str) -> (String, String) {
    let direct = url.trim_end_matches(".meta4");
    (direct.to_string(), format!("{direct}.meta4"))
}

/// Bir OPDS girişinin gerçek indirme bilgisini (boyut, özet, adresler) çözer.
pub async fn resolve_meta4(app: &AppHandle, url: &str) -> Result<Meta4> {
    let cfg = st(app).cfg();
    let (direct, meta4) = zim_and_meta4_url(url);
    crate::net::check_url(&meta4, &cfg.extra_hosts)?;
    let text = st(app).http.get(&meta4).timeout(std::time::Duration::from_secs(60)).send().await?.error_for_status()?.text().await?;
    let mut m = parse_meta4(&text)?;
    // doğrudan adres (yük dengeleyici) ilk sırada
    m.urls.retain(|u| u != &direct);
    m.urls.insert(0, direct);
    Ok(m)
}

fn platform_asset_prefix() -> Result<&'static str> {
    Ok(match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => "kiwix-tools_win-x86_64-",
        ("windows", "x86") => "kiwix-tools_win-i686-",
        ("linux", "x86_64") => "kiwix-tools_linux-x86_64-",
        ("linux", "aarch64") => "kiwix-tools_linux-aarch64-",
        ("macos", "aarch64") => "kiwix-tools_macos-arm64-",
        ("macos", "x86_64") => "kiwix-tools_macos-x86_64-",
        (os, arch) => return Err(anyhow!("kiwix-tools bu platform için yok: {os}/{arch}")),
    })
}

fn version_key(v: &str) -> Vec<u32> {
    v.split(['.', '-']).filter_map(|p| p.parse().ok()).collect()
}

/// Sürüm dizininden platform için en yeni kiwix-tools arşiv adını seçer.
pub fn pick_tools_asset(listing: &str, prefix: &str) -> Option<String> {
    let mut best: Option<(Vec<u32>, String)> = None;
    let mut rest = listing;
    while let Some(i) = rest.find(prefix) {
        let s = &rest[i..];
        let end = s.find(['"', '<', ' ', '\'']).unwrap_or(s.len());
        let name = &s[..end];
        rest = &s[prefix.len()..];
        if !(name.ends_with(".zip") || name.ends_with(".tar.gz")) {
            continue;
        }
        let ver = name.trim_start_matches(prefix).trim_end_matches(".zip").trim_end_matches(".tar.gz");
        let key = version_key(ver);
        if best.as_ref().map(|b| key > b.0).unwrap_or(true) {
            best = Some((key, name.to_string()));
        }
    }
    best.map(|b| b.1)
}

pub struct ToolsAsset {
    pub url: String,
    pub file_name: String,
    pub md5: Option<String>,
}

pub async fn resolve_tools(app: &AppHandle) -> Result<ToolsAsset> {
    let http = st(app).http.clone();
    let listing = http.get(TOOLS_INDEX).timeout(std::time::Duration::from_secs(30)).send().await?.error_for_status()?.text().await?;
    let name = pick_tools_asset(&listing, platform_asset_prefix()?).ok_or_else(|| anyhow!("kiwix-tools sürümü bulunamadı"))?;
    let url = format!("{TOOLS_INDEX}{name}");
    let md5 = match http.get(format!("{url}.md5")).timeout(std::time::Duration::from_secs(30)).send().await {
        Ok(r) if r.status().is_success() => r.text().await.ok().and_then(|t| t.split_whitespace().next().map(|s| s.to_string())),
        _ => None,
    };
    Ok(ToolsAsset { url, file_name: name, md5 })
}

pub fn tools_dir(app: &AppHandle) -> Result<PathBuf> {
    Ok(st(app).cfg().bin_dir()?.join("kiwix"))
}

pub fn serve_binary(app: &AppHandle) -> Option<PathBuf> {
    tools_dir(app).ok().and_then(|d| crate::archive::find_binary(&d, "kiwix-serve"))
}

/// zim/ klasöründeki tüm ZIM dosyalarını listeler (USB'ye elle kopyalananlar dahil).
pub fn scan_books(app: &AppHandle) -> Vec<Book> {
    let Ok(dir) = st(app).cfg().sub("zim") else { return vec![] };
    let meta: Vec<(String, String, Option<String>)> = st(app)
        .try_db(|c| {
            let mut s = c.prepare("SELECT path, title, meta FROM installed WHERE kind='zim'")?;
            let r = s.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(r)
        })
        .unwrap_or_default();
    let mut books = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for e in rd.flatten() {
            let p = e.path();
            if !p.extension().is_some_and(|x| x.eq_ignore_ascii_case("zim")) {
                continue;
            }
            let id = p.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
            let path = p.to_string_lossy().to_string();
            let m = meta.iter().find(|(mp, _, _)| Path::new(mp).file_name() == p.file_name());
            let lang = m
                .and_then(|(_, _, j)| j.as_ref())
                .and_then(|j| serde_json::from_str::<serde_json::Value>(j).ok())
                .and_then(|v| v.get("language").and_then(|l| l.as_str()).map(|s| s.to_string()));
            books.push(Book { title: m.map(|x| x.1.clone()).unwrap_or_else(|| id.clone()), id, path, size: e.metadata().map(|m| m.len()).unwrap_or(0), lang });
        }
    }
    books.sort_by(|a, b| a.title.cmp(&b.title));
    books
}

/// kiwix-serve'e verilecek ZIM yolu: ZIM klasöründeyse yalın dosya adı, değilse
/// işletim sisteminin yerel ayırıcılarıyla mutlak yol.
pub fn zim_arg(path: &Path, zim_dir: Option<&Path>) -> std::ffi::OsString {
    if let (Some(dir), Some(name)) = (zim_dir, path.file_name()) {
        let same = path.parent().map(|p| normalize(p) == normalize(dir)).unwrap_or(false);
        if same {
            return name.to_os_string();
        }
    }
    normalize(path).into_os_string()
}

fn normalize(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    if cfg!(windows) {
        PathBuf::from(s.replace('/', "\\").trim_end_matches('\\').to_lowercase())
    } else {
        PathBuf::from(s.trim_end_matches('/').to_string())
    }
}

fn free_port() -> Result<u16> {
    let l = std::net::TcpListener::bind("127.0.0.1:0")?;
    Ok(l.local_addr()?.port())
}

#[derive(Debug, Clone, Serialize)]
pub struct Status {
    pub tools_installed: bool,
    pub running: bool,
    pub port: u16,
    pub base: String,
    pub books: Vec<Book>,
    /// Başka bir istek sunucuyu başlatırken true; arayüz kısa süre sonra yeniden sorar.
    pub starting: bool,
    /// Sunucu açılamadıysa nedeni (arayüzde gösterilir).
    pub error: Option<String>,
}

/// kiwix-serve olaylarını `cache/kiwix-serve.log` dosyasına yazar (sorun gidermek için).
fn klog(app: &AppHandle, msg: &str) {
    use std::io::Write;
    if let Ok(dir) = st(app).cfg().sub("cache") {
        let p = dir.join("kiwix-serve.log");
        // dosya 1 MB'ı geçerse baştan başla
        if std::fs::metadata(&p).map(|m| m.len() > 1_048_576).unwrap_or(false) {
            let _ = std::fs::remove_file(&p);
        }
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&p) {
            let _ = writeln!(f, "[{}] {msg}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"));
        }
    }
}

fn log_tail(app: &AppHandle) -> String {
    let Ok(dir) = st(app).cfg().sub("cache") else { return String::new() };
    let t = String::from_utf8_lossy(&std::fs::read(dir.join("kiwix-serve.out")).unwrap_or_default()).to_string();
    let lines: Vec<&str> = t.lines().filter(|l| !l.trim().is_empty()).collect();
    lines[lines.len().saturating_sub(3)..].join(" · ")
}

/// kiwix-serve'i (gerekiyorsa yeniden) başlatır.
///
/// Hiçbir adım sonsuza kadar beklemez: kilit, süreç sonlandırma ve hazır olma
/// denetimi zaman aşımlıdır. Böylece arayüz "kurulu değil" gibi yanlış bir durumda takılı kalmaz.
pub async fn ensure_running(app: &AppHandle, restart: bool) -> Result<Status> {
    use std::time::Duration;
    let books = scan_books(app);
    let bin = serve_binary(app);
    let state = st(app);
    let mut srv = match tokio::time::timeout(Duration::from_secs(15), state.kiwix.lock()).await {
        Ok(g) => g,
        Err(_) => {
            klog(app, "durum istendi ama başka bir başlatma sürüyor (15 sn)");
            return Ok(Status { tools_installed: bin.is_some(), running: false, port: 0, base: String::new(), books, starting: true, error: None });
        }
    };
    let same_books = srv.books.iter().map(|b| &b.path).eq(books.iter().map(|b| &b.path));
    let alive = match srv.child.as_mut() {
        Some(c) => c.try_wait().ok().flatten().is_none(),
        None => false,
    };
    if alive && same_books && !restart {
        return Ok(status_of(&srv, bin.is_some()));
    }
    if let Some(mut c) = srv.child.take() {
        let _ = c.start_kill();
        let _ = tokio::time::timeout(Duration::from_secs(3), c.wait()).await;
    }
    srv.books = books.clone();
    let Some(bin) = bin else {
        return Ok(status_of(&srv, false));
    };
    if books.is_empty() {
        return Ok(status_of(&srv, true));
    }
    let port = free_port()?;
    klog(app, &format!("başlatılıyor: port {port}, {} ZIM", books.len()));
    let mut cmd = crate::archive::hidden_command(&bin);
    cmd.arg("--address=127.0.0.1").arg(format!("--port={port}"));
    // kiwix-serve (Windows) "/" içeren ya da ASCII dışı karakterli (ör. "Masaüstü") mutlak
    // yolları açamıyor. Bu yüzden ZIM klasörüne geçip dosyaları yalın adlarıyla veriyoruz.
    let zim_dir = state.cfg().sub("zim").ok();
    if let Some(d) = &zim_dir {
        cmd.current_dir(d);
    }
    for b in &books {
        cmd.arg(zim_arg(Path::new(&b.path), zim_dir.as_deref()));
    }
    cmd.stdin(std::process::Stdio::null());
    let out = state.cfg().sub("cache").ok().and_then(|d| std::fs::File::create(d.join("kiwix-serve.out")).ok());
    match out.as_ref().and_then(|f| f.try_clone().ok().map(|g| (f.try_clone().ok(), g))) {
        Some((Some(a), b)) => {
            cmd.stdout(a).stderr(b);
        }
        _ => {
            cmd.stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
        }
    }
    let child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            klog(app, &format!("başlatılamadı: {e}"));
            let mut st = status_of(&srv, true);
            st.error = Some(format!("ZIM okuyucu (kiwix-serve) başlatılamadı: {e}"));
            return Ok(st);
        }
    };
    srv.child = Some(child);
    srv.port = port;
    // hazır olana kadar bekle (en çok ~15 sn); süreç kapanırsa hemen bildir
    let client = state.http.clone();
    let url = format!("http://127.0.0.1:{port}/");
    let t0 = std::time::Instant::now();
    let mut ready = false;
    while t0.elapsed() < Duration::from_secs(15) {
        tokio::time::sleep(Duration::from_millis(200)).await;
        if let Some(c) = srv.child.as_mut() {
            if let Ok(Some(code)) = c.try_wait() {
                srv.child = None;
                let tail = log_tail(app);
                klog(app, &format!("kapandı (çıkış kodu {code}): {tail}"));
                let mut st = status_of(&srv, true);
                st.error = Some(format!("ZIM okuyucu (kiwix-serve) açılır açılmaz kapandı. {tail}"));
                return Ok(st);
            }
        }
        if client.get(&url).timeout(Duration::from_secs(2)).send().await.is_ok() {
            ready = true;
            break;
        }
    }
    klog(app, &format!("{} ({} ms)", if ready { "hazır" } else { "15 sn içinde yanıt vermedi" }, t0.elapsed().as_millis()));
    // büyük ZIM'lerde açılış 15 saniyeyi aşabilir: arayüz kısa süre sonra yeniden sorar
    Ok(Status { starting: !ready, ..status_of(&srv, true) })
}

fn status_of(srv: &Server, tools: bool) -> Status {
    let running = srv.child.is_some();
    Status { tools_installed: tools, running, port: srv.port, base: if running { format!("http://127.0.0.1:{}", srv.port) } else { String::new() }, books: srv.books.clone(), starting: false, error: None }
}

pub async fn stop(app: &AppHandle) {
    let state = st(app);
    let mut srv = state.kiwix.lock().await;
    if let Some(mut c) = srv.child.take() {
        let _ = c.start_kill();
        let _ = tokio::time::timeout(std::time::Duration::from_secs(3), c.wait()).await;
    }
}

async fn base_url(app: &AppHandle) -> Result<String> {
    let s = ensure_running(app, false).await?;
    if let Some(e) = s.error {
        return Err(anyhow!(e));
    }
    if !s.running {
        return Err(anyhow!(if s.tools_installed { "Kurulu ZIM içeriği yok" } else { "kiwix-serve kurulu değil" }));
    }
    Ok(s.base)
}

#[derive(Debug, Clone, Serialize)]
pub struct Article {
    pub url: String,
    pub path: String,
    pub html: String,
    pub title: String,
    /// Sayfa içeriğini JavaScript ile oluşturuyorsa (zimit/zimgit, PhET…) true: arayüz
    /// sayfayı temizlenmiş kopya yerine yerel sunucudan yalıtılmış çerçevede açar.
    pub needs_js: bool,
}

/// Betikler silinince sayfada okunacak metin kalmıyorsa içerik JavaScript'e bağımlıdır.
pub fn needs_js(original: &str, cleaned: &str) -> bool {
    let lower = original.to_ascii_lowercase();
    if !lower.contains("<script") {
        return false;
    }
    let body = cleaned.to_ascii_lowercase();
    let start = body.find("<body").unwrap_or(0);
    let mut text = 0usize;
    let mut in_tag = false;
    let mut skip = false; // style içeriğini sayma
    let bytes = &cleaned.as_bytes()[start..];
    let lb = &body.as_bytes()[start..];
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if c == b'<' {
            in_tag = true;
            if lb[i..].starts_with(b"<style") {
                skip = true;
            } else if lb[i..].starts_with(b"</style") {
                skip = false;
            }
        } else if c == b'>' {
            in_tag = false;
        } else if !in_tag && !skip && !c.is_ascii_whitespace() {
            text += 1;
        }
        i += 1;
    }
    text < 400
}

/// HTML'den script etiketlerini çıkarır. Olay öznitelikleri (`onclick` vb.) kalabilir: makale,
/// `allow-scripts` izni olmayan bir çerçevede (Reader.svelte) gösterildiği için çalışmazlar.
pub fn sanitize_html(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let lower = html.to_ascii_lowercase();
    let mut i = 0;
    while i < html.len() {
        if lower[i..].starts_with("<script") {
            // "</script >" gibi boşluklu kapanışlar da geçerlidir
            match lower[i..].find("</script").and_then(|e| lower[i + e..].find('>').map(|g| e + g + 1)) {
                Some(end) => {
                    i += end;
                    continue;
                }
                None => break,
            }
        }
        let ch = html[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

pub fn html_title(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    if let (Some(s), Some(e)) = (lower.find("<title>"), lower.find("</title>")) {
        if e > s {
            return decode_entities(html[s + 7..e].trim());
        }
    }
    String::new()
}

pub async fn fetch_article(app: &AppHandle, path: &str) -> Result<Article> {
    let base = base_url(app).await?;
    let p = path.trim_start_matches('/');
    let url = format!("{base}/{p}");
    let resp = st(app).http.get(&url).timeout(std::time::Duration::from_secs(30)).send().await?.error_for_status()?;
    let final_url = resp.url().to_string();
    let html = resp.text().await?;
    let clean = sanitize_html(&html);
    let title = html_title(&clean);
    let fpath = final_url.strip_prefix(&base).unwrap_or(&final_url).to_string();
    let js = needs_js(&html, &clean);
    Ok(Article { url: final_url, path: fpath, html: clean, title, needs_js: js })
}

#[derive(Debug, Clone, Serialize)]
pub struct SearchHit {
    pub book: String,
    pub book_title: String,
    pub title: String,
    pub path: String,
    pub snippet: String,
}

pub fn parse_search_xml(xml: &str, book: &str, book_title: &str) -> Vec<SearchHit> {
    let Ok(doc) = roxmltree::Document::parse(xml) else { return vec![] };
    doc.descendants()
        .filter(|n| n.tag_name().name() == "item")
        .map(|it| SearchHit {
            book: book.to_string(),
            book_title: book_title.to_string(),
            title: child_text(it, "title"),
            path: child_text(it, "link"),
            snippet: child_text(it, "description"),
        })
        .collect()
}

/// Kurulu ZIM'lerde tam metin arama (kiwix-serve /search).
pub async fn search(app: &AppHandle, query: &str, books: &[String], limit: usize) -> Result<Vec<SearchHit>> {
    let base = base_url(app).await?;
    let all = st(app).kiwix.lock().await.books.clone();
    let targets: Vec<&Book> = all.iter().filter(|b| books.is_empty() || books.contains(&b.id)).collect();
    let client = st(app).http.clone();
    let mut out = Vec::new();
    for b in targets {
        let r = client
            .get(format!("{base}/search"))
            .query(&[("books.name", b.id.as_str()), ("pattern", query), ("format", "xml"), ("pageLength", &limit.to_string())])
            .timeout(std::time::Duration::from_secs(20))
            .send()
            .await;
        if let Ok(r) = r {
            if let Ok(t) = r.text().await {
                out.extend(parse_search_xml(&t, &b.id, &b.title));
            }
        }
    }
    Ok(out)
}

pub fn decode_entities(s: &str) -> String {
    s.replace("&nbsp;", " ").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&apos;", "'").replace("&amp;", "&")
}

/// HTML'yi düz metne çevirir (yapay zekâ bağlamı için).
pub fn html_to_text(html: &str) -> String {
    let mut out = String::new();
    let lower = html.to_ascii_lowercase();
    let mut i = 0;
    let bytes = html.as_bytes();
    while i < html.len() {
        if bytes[i] == b'<' {
            for skip in ["<style", "<script", "<nav", "<footer"] {
                if lower[i..].starts_with(skip) {
                    let close = format!("</{}>", &skip[1..]);
                    if let Some(e) = lower[i..].find(&close) {
                        i += e + close.len();
                    } else {
                        i = html.len();
                    }
                    break;
                }
            }
            if i >= html.len() {
                break;
            }
            if bytes[i] != b'<' {
                continue;
            }
            let block = ["<p", "<br", "<li", "<h1", "<h2", "<h3", "<h4", "<div", "<tr"].iter().any(|t| lower[i..].starts_with(t));
            match html[i..].find('>') {
                Some(e) => i += e + 1,
                None => break,
            }
            out.push(if block { '\n' } else { ' ' });
            continue;
        }
        let ch = html[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    let text = decode_entities(&out);
    text.lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_script_only_pages() {
        let app_shell = "<html><head><script src=a.js></script></head><body><div id=app>Loading…</div></body></html>";
        assert!(needs_js(app_shell, &sanitize_html(app_shell)));
        let article = format!("<html><head><script>x()</script></head><body><p>{}</p></body></html>", "Deprem sırasında çök, kapan, tutun. ".repeat(30));
        assert!(!needs_js(&article, &sanitize_html(&article)));
        assert!(!needs_js("<p>kısa</p>", "<p>kısa</p>"));
    }

    #[test]
    fn zim_arg_uses_bare_name_inside_zim_dir() {
        if cfg!(windows) {
            let dir = Path::new("C:/Veri/EG_AFET_Veri\\zim");
            assert_eq!(zim_arg(Path::new("C:/Veri\\EG_AFET_Veri\\zim\\a_b.zim"), Some(dir)), "a_b.zim");
            assert_eq!(zim_arg(Path::new("D:/Başka Klasör/x.zim"), Some(dir)), "d:\\başka klasör\\x.zim");
        } else {
            let dir = Path::new("/veri/zim/");
            assert_eq!(zim_arg(Path::new("/veri/zim/a.zim"), Some(dir)), "a.zim");
        }
    }

    const OPDS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns="http://www.w3.org/2005/Atom"><totalResults>382</totalResults>
<entry><id>urn:uuid:1</id><title>Vikipedi</title><summary>Özgür ansiklopedi</summary><language>tur</language>
<name>wikipedia_tr_all</name><flavour>mini</flavour><category>wikipedia</category><tags>_pictures:no</tags><articleCount>500</articleCount>
<link rel="http://opds-spec.org/acquisition/open-access" type="application/x-zim" href="https://download.kiwix.org/zim/wikipedia/wikipedia_tr_all_mini_2026-09.zim.meta4" length="1220962214" />
</entry></feed>"#;

    #[test]
    fn parses_opds() {
        let (total, e) = parse_opds(OPDS).unwrap();
        assert_eq!(total, 382);
        assert_eq!(e[0].name, "wikipedia_tr_all");
        assert_eq!(e[0].flavour, "mini");
        assert_eq!(e[0].size, 1220962214);
        assert!(e[0].url.ends_with(".zim.meta4"));
    }

    #[test]
    fn accepts_both_catalog_url_styles() {
        let want = ("https://lb.download.kiwix.org/zim/x/a.zim".to_string(), "https://lb.download.kiwix.org/zim/x/a.zim.meta4".to_string());
        assert_eq!(zim_and_meta4_url("https://lb.download.kiwix.org/zim/x/a.zim"), want);
        assert_eq!(zim_and_meta4_url("https://lb.download.kiwix.org/zim/x/a.zim.meta4"), want);
    }

    #[test]
    fn parses_meta4() {
        let x = r#"<?xml version="1.0"?><metalink xmlns="urn:ietf:params:xml:ns:metalink"><file name="a.zim"><size>123</size>
<hash type="md5">aa</hash><hash type="sha-256">bb</hash><url priority="1">https://mirror.example/a.zim</url><url>http://insecure/a.zim</url></file></metalink>"#;
        let m = parse_meta4(x).unwrap();
        assert_eq!(m.size, 123);
        assert_eq!(m.sha256.as_deref(), Some("bb"));
        assert_eq!(m.urls, vec!["https://mirror.example/a.zim".to_string()]);
    }

    #[test]
    fn picks_latest_tools() {
        let l = r#"<a href="kiwix-tools_win-x86_64-3.8.0.zip">x</a> <a href="kiwix-tools_win-x86_64-3.8.1.zip.md5">m</a>
<a href="kiwix-tools_win-x86_64-3.8.1.zip">y</a> <a href="kiwix-tools_win-x86_64-3.7.0-2.zip">z</a>"#;
        assert_eq!(pick_tools_asset(l, "kiwix-tools_win-x86_64-").as_deref(), Some("kiwix-tools_win-x86_64-3.8.1.zip"));
    }

    #[test]
    fn html_helpers() {
        let h = "<html><head><title>Deprem &amp; Tsunami</title><script>alert(1)</script></head><body><p>Bir</p><p>İki&nbsp;üç</p></body></html>";
        assert!(!sanitize_html(h).contains("alert"));
        assert_eq!(html_title(h), "Deprem & Tsunami");
        let t = html_to_text(h);
        assert!(t.contains("Bir\nİki üç"), "{t}");
        assert!(!t.contains("alert"));
    }
}
