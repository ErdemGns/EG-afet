//! Çevrimdışı harita: PMTiles dosyalarının yerel özel protokolle (egmap://)
//! sunulması, bbox ile bölge çıkarma (go-pmtiles), aynalar ve yerel içe aktarma.

use crate::download::find_checksum;
use crate::state::st;
use crate::tasks::{part_path, Progress};
use anyhow::{anyhow, Context, Result};
use serde::Serialize;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
use tauri::AppHandle;
use tokio::io::AsyncReadExt;

pub const BUILDS_URL: &str = "https://build-metadata.protomaps.dev/builds.json";
pub const BUILD_BASE: &str = "https://build.protomaps.com/";
pub const PMTILES_RELEASE_API: &str = "https://api.github.com/repos/protomaps/go-pmtiles/releases/latest";

/// Harita protokolünün tek yanıtta belleğe alacağı en büyük parça.
const MAX_CHUNK: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Header {
    pub version: u8,
    pub min_zoom: u8,
    pub max_zoom: u8,
    pub bounds: [f64; 4],
    pub center: [f64; 2],
    pub center_zoom: u8,
    pub tile_type: u8,
}

/// PMTiles v3 başlığını (127 bayt) çözer.
pub fn parse_header(b: &[u8]) -> Result<Header> {
    if b.len() < 127 || &b[0..7] != b"PMTiles" {
        return Err(anyhow!("Geçerli bir PMTiles dosyası değil"));
    }
    let i32_at = |o: usize| i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as f64 / 1e7;
    Ok(Header {
        version: b[7],
        tile_type: b[99],
        min_zoom: b[100],
        max_zoom: b[101],
        bounds: [i32_at(102), i32_at(106), i32_at(110), i32_at(114)],
        center_zoom: b[118],
        center: [i32_at(119), i32_at(123)],
    })
}

pub fn read_header(path: &Path) -> Result<Header> {
    let mut f = std::fs::File::open(path)?;
    let mut b = [0u8; 127];
    f.read_exact(&mut b)?;
    parse_header(&b)
}

#[derive(Debug, Clone, Serialize)]
pub struct MapFile {
    pub file: String,
    pub id: String,
    pub title: String,
    pub size: u64,
    pub header: Option<Header>,
    pub section: Option<String>,
}

pub fn list(app: &AppHandle) -> Vec<MapFile> {
    let Ok(dir) = st(app).cfg().sub("maps") else { return vec![] };
    let meta: Vec<(String, String, String, String)> = st(app)
        .try_db(|c| {
            let mut s = c.prepare("SELECT id, title, path, section FROM installed WHERE kind='map'")?;
            let r = s.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?.collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(r)
        })
        .unwrap_or_default();
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for e in rd.flatten() {
            let p = e.path();
            if !p.extension().is_some_and(|x| x.eq_ignore_ascii_case("pmtiles")) {
                continue;
            }
            let file = p.file_name().unwrap().to_string_lossy().to_string();
            let m = meta.iter().find(|x| Path::new(&x.2).file_name().map(|f| f.to_string_lossy() == file).unwrap_or(false));
            out.push(MapFile {
                id: m.map(|x| x.0.clone()).unwrap_or_else(|| file.clone()),
                title: m.map(|x| x.1.clone()).unwrap_or_else(|| file.trim_end_matches(".pmtiles").to_string()),
                section: m.map(|x| x.3.clone()),
                size: e.metadata().map(|m| m.len()).unwrap_or(0),
                header: read_header(&p).ok(),
                file,
            });
        }
    }
    out
}

/// `egmap://` protokolü: maps/ klasöründeki dosyaları HTTP Range desteğiyle sunar.
pub fn handle_protocol(app: &AppHandle, req: &tauri::http::Request<Vec<u8>>) -> tauri::http::Response<Vec<u8>> {
    use tauri::http::{header, Response, StatusCode};
    let cors = |b: tauri::http::response::Builder| {
        b.header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
            .header(header::ACCESS_CONTROL_ALLOW_HEADERS, "Range, If-Match")
            .header(header::ACCESS_CONTROL_EXPOSE_HEADERS, "Content-Range, Content-Length, ETag, Accept-Ranges")
            .header(header::ACCESS_CONTROL_ALLOW_METHODS, "GET, HEAD, OPTIONS")
    };
    if req.method() == tauri::http::Method::OPTIONS {
        return cors(Response::builder()).status(StatusCode::NO_CONTENT).body(vec![]).unwrap();
    }
    let fail = |code: StatusCode, msg: &str| cors(Response::builder()).status(code).body(msg.as_bytes().to_vec()).unwrap();
    let Ok(dir) = st(app).cfg().sub("maps") else { return fail(StatusCode::NOT_FOUND, "no data dir") };
    let raw = req.uri().path().trim_start_matches('/');
    let rel = percent_decode(raw);
    if rel.is_empty() || rel.contains("..") || rel.contains('\\') || rel.contains(':') {
        return fail(StatusCode::BAD_REQUEST, "bad path");
    }
    let path = dir.join(&rel);
    let Ok(mut f) = std::fs::File::open(&path) else { return fail(StatusCode::NOT_FOUND, "not found") };
    let len = f.metadata().map(|m| m.len()).unwrap_or(0);
    let mtime = f.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
    let etag = format!("\"{len:x}-{mtime:x}\"");
    let ctype = if rel.ends_with(".json") { "application/json" } else { "application/octet-stream" };
    let range = req.headers().get(header::RANGE).and_then(|v| v.to_str().ok()).and_then(|v| parse_range(v, len));
    match range {
        Some((start, end)) => {
            // tek yanıtta en çok 64 MB (206 yanıtı istenenden kısa olabilir)
            let end = end.min(start + MAX_CHUNK - 1);
            let n = (end - start + 1) as usize;
            let mut buf = vec![0u8; n];
            if f.seek(SeekFrom::Start(start)).is_err() || f.read_exact(&mut buf).is_err() {
                return fail(StatusCode::RANGE_NOT_SATISFIABLE, "range");
            }
            cors(Response::builder())
                .status(StatusCode::PARTIAL_CONTENT)
                .header(header::CONTENT_TYPE, ctype)
                .header(header::CONTENT_RANGE, format!("bytes {start}-{end}/{len}"))
                .header(header::ACCEPT_RANGES, "bytes")
                .header(header::ETAG, etag)
                .body(buf)
                .unwrap()
        }
        None => {
            if len > MAX_CHUNK {
                return fail(StatusCode::RANGE_NOT_SATISFIABLE, "use range requests");
            }
            let mut buf = Vec::with_capacity(len as usize);
            let _ = f.read_to_end(&mut buf);
            cors(Response::builder()).status(StatusCode::OK).header(header::CONTENT_TYPE, ctype).header(header::ACCEPT_RANGES, "bytes").header(header::ETAG, etag).body(buf).unwrap()
        }
    }
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 3 <= b.len() {
            if let Some(v) = std::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

/// "bytes=a-b" / "bytes=a-" / "bytes=-n" başlığını [start, end] aralığına çevirir.
pub fn parse_range(v: &str, len: u64) -> Option<(u64, u64)> {
    let r = v.strip_prefix("bytes=")?.split(',').next()?.trim();
    let (a, b) = r.split_once('-')?;
    if len == 0 {
        return None;
    }
    let (start, end) = if a.is_empty() {
        let n: u64 = b.parse().ok()?;
        (len.saturating_sub(n), len - 1)
    } else {
        let s: u64 = a.parse().ok()?;
        let e: u64 = if b.is_empty() { len - 1 } else { b.parse::<u64>().ok()?.min(len - 1) };
        (s, e)
    };
    (start <= end && start < len).then_some((start, end))
}

/// En güncel Protomaps günlük derlemesinin anahtarı (ör. 20261210.pmtiles).
pub async fn latest_build_key(app: &AppHandle) -> Result<String> {
    let v: serde_json::Value = st(app).http.get(BUILDS_URL).timeout(std::time::Duration::from_secs(30)).send().await?.error_for_status()?.json().await?;
    v.as_array()
        .and_then(|a| a.iter().filter_map(|x| x.get("key").and_then(|k| k.as_str())).filter(|k| k.ends_with(".pmtiles")).max().map(|s| s.to_string()))
        .ok_or_else(|| anyhow!("Harita derlemesi bulunamadı"))
}

async fn probe(app: &AppHandle, url: &str) -> bool {
    let r = st(app).http.get(url).header("Range", "bytes=0-126").timeout(std::time::Duration::from_secs(20)).send().await;
    match r {
        Ok(r) if r.status().is_success() => r.bytes().await.map(|b| b.starts_with(b"PMTiles")).unwrap_or(false),
        _ => false,
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SourceCheck {
    pub url: String,
    pub ok: bool,
    pub official: bool,
}

/// Kaynak adayları: kullanıcı aynaları (önce), sonra resmi Protomaps derlemesi.
/// Türkiye'de resmi sunucuya erişim sorunu yaşanırsa aynalar devreye girer.
pub async fn candidate_sources(app: &AppHandle) -> Vec<SourceCheck> {
    let cfg = st(app).cfg();
    let key = latest_build_key(app).await.ok();
    let mut list = Vec::new();
    for m in &cfg.map_mirrors {
        let m = m.trim();
        if m.is_empty() {
            continue;
        }
        if Path::new(m).is_file() {
            list.push(SourceCheck { url: m.to_string(), ok: read_header(Path::new(m)).is_ok(), official: false });
            continue;
        }
        let url = match (&key, m.contains("{key}")) {
            (Some(k), true) => m.replace("{key}", k),
            (None, true) => continue,
            _ => m.to_string(),
        };
        if crate::net::check_url(&url, &cfg.extra_hosts).is_ok() {
            let ok = probe(app, &url).await;
            list.push(SourceCheck { url, ok, official: false });
        }
    }
    if let Some(k) = key {
        let url = format!("{BUILD_BASE}{k}");
        let ok = probe(app, &url).await;
        list.push(SourceCheck { url, ok, official: true });
    }
    list
}

pub async fn pick_source(app: &AppHandle) -> Result<String> {
    candidate_sources(app)
        .await
        .into_iter()
        .find(|s| s.ok)
        .map(|s| s.url)
        .ok_or_else(|| anyhow!("Harita kaynağına ulaşılamadı. Ayarlar → Veri ve Depolama bölümünden bir ayna adresi veya yerel .pmtiles dosyası ekleyin."))
}

fn platform_tag() -> Result<&'static str> {
    Ok(match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => "Windows_x86_64",
        ("windows", "aarch64") => "Windows_arm64",
        ("linux", "x86_64") => "Linux_x86_64",
        ("linux", "aarch64") => "Linux_arm64",
        ("macos", "aarch64") => "Darwin_arm64",
        ("macos", "x86_64") => "Darwin_x86_64",
        (o, a) => return Err(anyhow!("go-pmtiles bu platform için yok: {o}/{a}")),
    })
}

pub struct ToolAsset {
    pub url: String,
    pub file_name: String,
    pub sha256: Option<String>,
}

/// go-pmtiles için en güncel resmi sürüm dosyasını ve SHA-256 değerini bulur.
pub async fn resolve_pmtiles_tool(app: &AppHandle) -> Result<ToolAsset> {
    let http = st(app).http.clone();
    let v: serde_json::Value = http.get(PMTILES_RELEASE_API).header("Accept", "application/vnd.github+json").timeout(std::time::Duration::from_secs(30)).send().await?.error_for_status()?.json().await?;
    let assets = v.get("assets").and_then(|a| a.as_array()).ok_or_else(|| anyhow!("sürüm bilgisi yok"))?;
    let tag = platform_tag()?;
    let pick = |pred: &dyn Fn(&str) -> bool| {
        assets.iter().find_map(|a| {
            let n = a.get("name")?.as_str()?;
            if pred(n) { Some((n.to_string(), a.get("browser_download_url")?.as_str()?.to_string())) } else { None }
        })
    };
    let (name, url) = pick(&|n: &str| n.contains(tag) && (n.ends_with(".zip") || n.ends_with(".tar.gz"))).ok_or_else(|| anyhow!("platform dosyası yok"))?;
    // Önce GitHub'ın dosya başına verdiği SHA-256 özeti, yoksa checksums.txt
    let mut sha = assets.iter().find(|a| a.get("name").and_then(|n| n.as_str()) == Some(name.as_str())).and_then(crate::download::github_asset_sha256);
    if sha.is_none() {
        if let Some((_, curl)) = pick(&|n: &str| n.contains("checksums")) {
            if let Ok(r) = http.get(curl).timeout(std::time::Duration::from_secs(30)).send().await {
                if let Ok(t) = r.text().await {
                    sha = find_checksum(&t, &name);
                }
            }
        }
    }
    Ok(ToolAsset { url, file_name: name, sha256: sha })
}

pub fn pmtiles_binary(app: &AppHandle) -> Option<PathBuf> {
    st(app).cfg().bin_dir().ok().and_then(|d| crate::archive::find_binary(&d.join("pmtiles"), "pmtiles"))
}

/// go-pmtiles çıktısından yüzde değerini ayıklar.
pub fn parse_percent(line: &str) -> Option<u8> {
    let idx = line.find('%')?;
    let digits: String = line[..idx].chars().rev().take_while(|c| c.is_ascii_digit()).collect::<Vec<_>>().into_iter().rev().collect();
    digits.parse::<u8>().ok().filter(|v| *v <= 100)
}

/// Metin `max` baytı aşınca yalnızca son `keep` baytı (karakter sınırına hizalı) bırakır.
fn keep_tail(s: &mut String, max: usize, keep: usize) {
    if s.len() > max {
        let mut cut = s.len() - keep;
        while !s.is_char_boundary(cut) {
            cut += 1;
        }
        s.drain(..cut);
    }
}

/// bbox ile bölge çıkarma işi (pmtiles extract).
pub async fn run_extract(app: &AppHandle, source: &str, dest: &str, bbox: [f64; 4], maxzoom: u8, stop: &AtomicU8, progress: &Progress) -> Result<crate::download::Outcome> {
    // Araç aynı anda kuruluyorsa (kuyrukta önce eklenmiş görev) bitmesini bekle.
    let mut waited = false;
    while pmtiles_binary(app).is_none() && st(app).tasks.is_active("tool-pmtiles") {
        if stop.load(std::sync::atomic::Ordering::Relaxed) != 0 {
            return Ok(crate::download::Outcome::Interrupted);
        }
        if !waited {
            progress.message("go-pmtiles aracının kurulması bekleniyor…");
            waited = true;
        }
        tokio::time::sleep(std::time::Duration::from_millis(700)).await;
    }
    let bin = pmtiles_binary(app).ok_or_else(|| anyhow!("Harita aracı (go-pmtiles) kurulu değil. Paket Yöneticisi → Araçlar bölümünden kurun ya da indirmeyi ▶ ile yeniden başlatın."))?;
    let source = if source == "auto" { pick_source(app).await? } else { source.to_string() };
    progress.message(format!("Kaynak: {source}"));
    let dest = PathBuf::from(dest);
    let part = part_path(&dest);
    let _ = std::fs::remove_file(&part);
    let mut cmd = crate::archive::hidden_command(&bin);
    cmd.arg("extract")
        .arg(&source)
        .arg(&part)
        .arg(format!("--bbox={},{},{},{}", bbox[0], bbox[1], bbox[2], bbox[3]))
        .arg(format!("--maxzoom={maxzoom}"))
        .arg("--download-threads=4")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let mut child = cmd.spawn().context("pmtiles başlatılamadı")?;
    let mut stderr = child.stderr.take().unwrap();
    let mut stdout = child.stdout.take().unwrap();
    let mut tail = String::new();
    let mut buf = [0u8; 4096];
    let mut obuf = [0u8; 4096];
    let mut stdout_open = true;
    loop {
        if stop.load(Ordering::Relaxed) != 0 {
            let _ = child.kill().await;
            let _ = std::fs::remove_file(&part);
            return Ok(crate::download::Outcome::Interrupted);
        }
        tokio::select! {
            n = stderr.read(&mut buf) => {
                let n = n.unwrap_or(0);
                if n == 0 { break; }
                let s = String::from_utf8_lossy(&buf[..n]).to_string();
                for seg in s.split(['\r', '\n']) {
                    if let Some(p) = parse_percent(seg) { progress.bytes(p as u64, 100); }
                }
                tail.push_str(&s);
                keep_tail(&mut tail, 4000, 2000);
            }
            n = stdout.read(&mut obuf), if stdout_open => {
                let n = n.unwrap_or(0);
                stdout_open = n > 0; // kapanan akış döngüyü boşa çevirmesin
                if n > 0 {
                    let s = String::from_utf8_lossy(&obuf[..n]).to_string();
                    for seg in s.split(['\r', '\n']) {
                        if let Some(p) = parse_percent(seg) { progress.bytes(p as u64, 100); }
                    }
                }
            }
            _ = tokio::time::sleep(std::time::Duration::from_millis(500)) => {}
        }
    }
    let status = child.wait().await?;
    if !status.success() {
        let _ = std::fs::remove_file(&part);
        let last: String = tail.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").chars().filter(|c| !c.is_control()).collect();
        return Err(anyhow!("Harita çıkarma başarısız: {last}"));
    }
    read_header(&part).context("Çıkarılan dosya doğrulanamadı")?;
    if dest.exists() {
        std::fs::remove_file(&dest)?;
    }
    std::fs::rename(&part, &dest)?;
    progress.bytes(100, 100);
    Ok(crate::download::Outcome::Completed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header_bytes() -> Vec<u8> {
        let mut b = vec![0u8; 127];
        b[0..7].copy_from_slice(b"PMTiles");
        b[7] = 3;
        b[99] = 1;
        b[100] = 0;
        b[101] = 14;
        let put = |b: &mut Vec<u8>, o: usize, v: f64| b[o..o + 4].copy_from_slice(&((v * 1e7) as i32).to_le_bytes());
        put(&mut b, 102, 25.5);
        put(&mut b, 106, 35.8);
        put(&mut b, 110, 44.9);
        put(&mut b, 114, 42.2);
        b[118] = 6;
        put(&mut b, 119, 35.0);
        put(&mut b, 123, 39.0);
        b
    }

    #[test]
    fn parses_pmtiles_header() {
        let h = parse_header(&header_bytes()).unwrap();
        assert_eq!(h.version, 3);
        assert_eq!(h.max_zoom, 14);
        assert!((h.bounds[0] - 25.5).abs() < 1e-6 && (h.bounds[3] - 42.2).abs() < 1e-6);
        assert!((h.center[1] - 39.0).abs() < 1e-6);
        assert!(parse_header(b"nope").is_err());
    }

    #[test]
    fn ranges() {
        assert_eq!(parse_range("bytes=0-126", 1000), Some((0, 126)));
        assert_eq!(parse_range("bytes=900-", 1000), Some((900, 999)));
        assert_eq!(parse_range("bytes=-100", 1000), Some((900, 999)));
        assert_eq!(parse_range("bytes=990-5000", 1000), Some((990, 999)));
        assert_eq!(parse_range("bytes=2000-", 1000), None);
    }

    #[test]
    fn tail_respects_char_boundaries() {
        // ilerleme çubuğu "█" 3 bayttır; kesim noktası karakterin ortasına denk gelebilir
        let mut s = "█".repeat(1500);
        keep_tail(&mut s, 4000, 2000);
        assert!(s.len() <= 2000 && s.chars().all(|c| c == '█'));
    }

    #[test]
    fn percent_and_decode() {
        assert_eq!(parse_percent(" 45% |████      | (12/30 MB)"), Some(45));
        assert_eq!(parse_percent("100%"), Some(100));
        assert_eq!(parse_percent("no"), None);
        assert_eq!(percent_decode("t%C3%BCrkiye.pmtiles"), "türkiye.pmtiles");
    }
}
