//! Yerleşik yapay zekâ motoru: llama.cpp `llama-server` (MIT lisanslı) uygulamanın kendi
//! klasörüne indirilir ve yalnızca 127.0.0.1 üzerinde çalıştırılır. Modeller Hugging Face'ten
//! GGUF dosyası olarak indirilir (SHA-256 doğrulamalı). Ayrı bir program kurulmaz.
//!
//! Akış: `ensure_server(model)` → sunucu yoksa ya da başka model yüklüyse yeniden başlatılır,
//! `/health` 200 dönene kadar beklenir (model belleğe yükleniyor) → `/v1/chat/completions`
//! akışı (SSE) okunur; düşünme (`reasoning_content`) ve yanıt parçaları ayrı olaylarla gönderilir.

use crate::download::{Outcome, STOP_CANCEL, STOP_NONE};
use crate::state::{st, Guard};
use crate::tasks::Progress;
use anyhow::{anyhow, Context, Result};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

pub const RELEASES_API: &str = "https://api.github.com/repos/ggml-org/llama.cpp/releases?per_page=15";
pub const HF_API: &str = "https://huggingface.co/api/models";
/// Model kullanılmadığında bellekten çıkarılma süresi.
const IDLE_UNLOAD: Duration = Duration::from_secs(20 * 60);

#[derive(Default)]
pub struct Server {
    pub child: Option<tokio::process::Child>,
    pub port: u16,
    pub model: Option<PathBuf>,
    pub last_used: Option<Instant>,
}

fn stops() -> &'static Mutex<HashMap<String, Arc<AtomicU8>>> {
    static S: OnceLock<Mutex<HashMap<String, Arc<AtomicU8>>>> = OnceLock::new();
    S.get_or_init(Default::default)
}

// ------------------------------------------------------------------ Motor (llama.cpp)

pub fn engine_dir(app: &AppHandle) -> Result<PathBuf> {
    Ok(st(app).cfg().bin_dir()?.join("llama"))
}

pub fn server_binary(app: &AppHandle) -> Option<PathBuf> {
    crate::archive::find_binary(&engine_dir(app).ok()?, "llama-server")
}

fn log_path(app: &AppHandle) -> Option<PathBuf> {
    st(app).cfg().sub("cache").ok().map(|d| d.join("llama-server.log"))
}

/// Bu platform için llama.cpp sürüm dosyası. Windows/Linux x64'te Vulkan derlemesi seçilir:
/// NVIDIA, AMD ve Intel ekran kartlarında çalışır, ekran kartı yoksa işlemciye düşer
/// (arka uçlar çalışma anında yüklenir). macOS'ta Metal yerleşiktir.
pub fn engine_asset_suffix() -> Result<&'static str> {
    Ok(match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => "-bin-win-vulkan-x64.zip",
        ("windows", "aarch64") => "-bin-win-cpu-arm64.zip",
        ("linux", "x86_64") => "-bin-ubuntu-vulkan-x64.tar.gz",
        ("linux", "aarch64") => "-bin-ubuntu-arm64.tar.gz",
        ("macos", "aarch64") => "-bin-macos-arm64.tar.gz",
        ("macos", "x86_64") => "-bin-macos-x64.tar.gz",
        (o, a) => return Err(anyhow!("Yapay zekâ motoru bu platformu desteklemiyor: {o}/{a}")),
    })
}

/// Son llama.cpp sürümünden bu platformun dosyasını bulur: (adres, ad, sha256, boyut, sürüm).
pub async fn resolve_engine(app: &AppHandle) -> Result<(String, String, String, u64, String)> {
    let suffix = engine_asset_suffix()?;
    let v: Value = st(app)
        .http
        .get(RELEASES_API)
        .header("Accept", "application/vnd.github+json")
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .context("GitHub'a ulaşılamadı")?
        .error_for_status()?
        .json()
        .await?;
    for rel in v.as_array().cloned().unwrap_or_default() {
        let tag = rel.get("tag_name").and_then(|t| t.as_str()).unwrap_or("").to_string();
        let assets = rel.get("assets").and_then(|a| a.as_array()).cloned().unwrap_or_default();
        let Some(a) = assets.iter().find(|a| {
            let n = a.get("name").and_then(|n| n.as_str()).unwrap_or("");
            n.starts_with("llama-") && n.ends_with(suffix)
        }) else {
            continue;
        };
        let Some(sha) = crate::download::github_asset_sha256(a) else { continue };
        let name = a.get("name").and_then(|n| n.as_str()).unwrap_or("").to_string();
        let url = a.get("browser_download_url").and_then(|n| n.as_str()).unwrap_or("").to_string();
        let size = a.get("size").and_then(|n| n.as_u64()).unwrap_or(0);
        return Ok((url, name, sha, size, tag));
    }
    Err(anyhow!("llama.cpp sürümlerinde bu platform için doğrulanabilir dosya bulunamadı"))
}

/// İndirilen motor arşivini açar.
pub async fn install_engine(app: &AppHandle, archive: &Path, version: &str) -> Result<()> {
    stop_server(app).await;
    let dir = engine_dir(app)?;
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir)?;
    let (a, d) = (archive.to_path_buf(), dir.clone());
    tokio::task::spawn_blocking(move || crate::archive::extract(&a, &d)).await??;
    let _ = std::fs::remove_file(archive);
    let bin = server_binary(app).ok_or_else(|| anyhow!("Arşivde llama-server bulunamadı"))?;
    crate::archive::make_executable(&bin);
    std::fs::write(dir.join("VERSION"), version)?;
    Ok(())
}

pub fn engine_version(app: &AppHandle) -> Option<String> {
    std::fs::read_to_string(engine_dir(app).ok()?.join("VERSION")).ok().map(|s| s.trim().to_string())
}

// ------------------------------------------------------------------ Modeller

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ModelMeta {
    pub title: String,
    pub repo: Option<String>,
    pub file: String,
    pub source: String,
    pub license: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LocalModel {
    pub file: String,
    pub title: String,
    pub size: u64,
    pub repo: Option<String>,
    pub source: String,
    pub license: Option<String>,
}

pub fn models_dir(app: &AppHandle) -> Result<PathBuf> {
    let d = st(app).cfg().sub("ai_models")?.join("gguf");
    std::fs::create_dir_all(&d)?;
    Ok(d)
}

/// Yardımcı dosyalar (görüntü projektörü, taslak/MTP katmanları) sohbet modeli değildir.
pub fn is_aux_gguf(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.starts_with("mmproj") || n.starts_with("mtp-") || n.starts_with("dflash-") || n.contains("-mmproj") || n.contains("imatrix")
}

/// "Model-00002-of-00003.gguf" gibi parçalı dosyalar.
pub fn is_split_gguf(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.contains("-of-0") && n.ends_with(".gguf")
}

pub fn title_from_file(file: &str) -> String {
    file.trim_end_matches(".gguf").replace(['_', '-'], " ")
}

pub fn list_models(app: &AppHandle) -> Vec<LocalModel> {
    let Ok(dir) = models_dir(app) else { return vec![] };
    let mut out = Vec::new();
    for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if !name.to_ascii_lowercase().ends_with(".gguf") || is_aux_gguf(&name) {
            continue;
        }
        let size = e.metadata().map(|m| m.len()).unwrap_or(0);
        let meta: ModelMeta = std::fs::read_to_string(dir.join(format!("{name}.json"))).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        out.push(LocalModel {
            title: if meta.title.is_empty() { title_from_file(&name) } else { meta.title },
            file: name,
            size,
            repo: meta.repo,
            source: if meta.source.is_empty() { "local".into() } else { meta.source },
            license: meta.license,
        });
    }
    out.sort_by_key(|a| a.title.to_lowercase());
    out
}

pub fn write_meta(app: &AppHandle, meta: &ModelMeta) -> Result<()> {
    let p = models_dir(app)?.join(format!("{}.json", meta.file));
    std::fs::write(p, serde_json::to_vec_pretty(meta)?)?;
    Ok(())
}

/// Model dosyası adı klasör dışını gösteremez.
fn check_file(file: &str) -> Result<()> {
    if file.is_empty() || file.contains(['/', '\\', ':']) || file.contains("..") {
        return Err(anyhow!("geçersiz dosya adı"));
    }
    Ok(())
}

pub async fn delete_model(app: &AppHandle, file: &str) -> Result<()> {
    check_file(file)?;
    let dir = models_dir(app)?;
    let path = dir.join(file);
    let loaded = st(app).llm.lock().await.model.clone();
    if loaded.as_deref() == Some(path.as_path()) {
        stop_server(app).await;
    }
    std::fs::remove_file(&path).with_context(|| format!("{file} silinemedi"))?;
    let _ = std::fs::remove_file(dir.join(format!("{file}.json")));
    Ok(())
}

#[derive(Debug, Clone, Serialize)]
pub struct HfRepo {
    pub id: String,
    pub downloads: u64,
    pub likes: u64,
    pub updated: Option<String>,
}

/// Hugging Face'te GGUF modeli arar (LM Studio'daki "Keşfet" gibi).
pub async fn hf_search(app: &AppHandle, query: &str) -> Result<Vec<HfRepo>> {
    let q = query.trim();
    let mut url = url::Url::parse(HF_API)?;
    url.query_pairs_mut()
        .append_pair("search", q)
        .append_pair("filter", "gguf")
        .append_pair("sort", "downloads")
        .append_pair("direction", "-1")
        .append_pair("limit", "30");
    let v: Value = st(app).http.get(url).timeout(Duration::from_secs(25)).send().await.context("Hugging Face'e ulaşılamadı")?.error_for_status()?.json().await?;
    Ok(v.as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|m| {
            Some(HfRepo {
                id: m.get("id")?.as_str()?.to_string(),
                downloads: m.get("downloads").and_then(|x| x.as_u64()).unwrap_or(0),
                likes: m.get("likes").and_then(|x| x.as_u64()).unwrap_or(0),
                updated: m.get("lastModified").and_then(|x| x.as_str()).map(|s| s.to_string()),
            })
        })
        .collect())
}

#[derive(Debug, Clone, Serialize)]
pub struct HfFile {
    pub file: String,
    pub size: u64,
    pub sha256: Option<String>,
    pub split: bool,
    pub quant: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct HfRepoFiles {
    pub repo: String,
    pub gated: bool,
    pub license: Option<String>,
    pub files: Vec<HfFile>,
}

/// "Qwen3.5-9B-Q4_K_M.gguf" → "Q4_K_M"
pub fn quant_of(file: &str) -> String {
    let stem = file.trim_end_matches(".gguf");
    let up = stem.to_ascii_uppercase();
    for pat in ["IQ1", "IQ2", "IQ3", "IQ4", "Q2_", "Q3_", "Q4_", "Q5_", "Q6_", "Q8_", "MXFP4", "NVFP4", "BF16", "F16", "F32", "Q4", "Q5", "Q6", "Q8"] {
        if let Some(i) = up.rfind(pat) {
            let rest = &stem[i..];
            let end = rest.find(['-', '.']).unwrap_or(rest.len());
            return rest[..end].to_string();
        }
    }
    String::new()
}

pub fn parse_repo_tree(repo: &str, tree: &Value, info: &Value) -> HfRepoFiles {
    let mut files: Vec<HfFile> = tree
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|f| {
            let path = f.get("path")?.as_str()?.to_string();
            if !path.to_ascii_lowercase().ends_with(".gguf") || path.contains(['/', '\\', ':']) || is_aux_gguf(&path) {
                return None;
            }
            let lfs = f.get("lfs");
            Some(HfFile {
                size: lfs.and_then(|l| l.get("size")).and_then(|s| s.as_u64()).or_else(|| f.get("size").and_then(|s| s.as_u64())).unwrap_or(0),
                sha256: lfs.and_then(|l| l.get("oid")).and_then(|s| s.as_str()).map(|s| s.to_string()),
                split: is_split_gguf(&path),
                quant: quant_of(&path),
                file: path,
            })
        })
        .collect();
    files.sort_by_key(|f| f.size);
    HfRepoFiles {
        repo: repo.to_string(),
        gated: info.get("gated").map(|g| g.as_bool() != Some(false) && !g.is_null()).unwrap_or(false),
        license: info.get("cardData").and_then(|c| c.get("license")).and_then(|l| l.as_str()).map(|s| s.to_string()),
        files,
    }
}

fn check_repo(repo: &str) -> Result<()> {
    let ok = repo.split('/').count() == 2 && repo.chars().all(|c| c.is_ascii_alphanumeric() || "-_./".contains(c)) && !repo.contains("..");
    if ok {
        Ok(())
    } else {
        Err(anyhow!("geçersiz depo adı: {repo}"))
    }
}

pub async fn hf_files(app: &AppHandle, repo: &str) -> Result<HfRepoFiles> {
    check_repo(repo)?;
    let http = &st(app).http;
    let tree: Value = http.get(format!("{HF_API}/{repo}/tree/main")).timeout(Duration::from_secs(25)).send().await?.error_for_status()?.json().await?;
    let info: Value = http.get(format!("{HF_API}/{repo}")).timeout(Duration::from_secs(25)).send().await?.json().await.unwrap_or(Value::Null);
    Ok(parse_repo_tree(repo, &tree, &info))
}

/// İndirme bilgisi: (adres, sha256, boyut, lisans). SHA-256 olmadan indirme yapılmaz.
pub async fn resolve_download(app: &AppHandle, repo: &str, file: &str) -> Result<(String, String, u64, Option<String>)> {
    let files = hf_files(app, repo).await?;
    if files.gated {
        return Err(anyhow!("Bu model Hugging Face'te erişim onayı (hesap) istiyor; uygulama içinden indirilemez. Başka bir model seçin."));
    }
    let f = files.files.iter().find(|f| f.file == file).ok_or_else(|| anyhow!("{file} depoda bulunamadı"))?;
    if f.split {
        return Err(anyhow!("Parçalı model dosyaları desteklenmiyor; tek dosyalı bir sürüm seçin."));
    }
    let sha = f.sha256.clone().ok_or_else(|| anyhow!("Dosyanın SHA-256 değeri bulunamadı; güvenlik için indirilmedi"))?;
    Ok((format!("https://huggingface.co/{repo}/resolve/main/{file}"), sha, f.size, files.license))
}

// ------------------------------------------------------------------ Ollama'dan aktarma

#[derive(Debug, Clone, Serialize)]
pub struct OllamaFound {
    pub name: String,
    pub blob: String,
    pub size: u64,
    pub sha256: String,
    pub file: String,
}

fn ollama_roots(app: &AppHandle) -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(d) = st(app).cfg().sub("ai_models") {
        v.push(d.join("models"));
    }
    if let Some(p) = std::env::var_os("OLLAMA_MODELS") {
        v.push(PathBuf::from(p));
    }
    if let Some(h) = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }) {
        v.push(PathBuf::from(h).join(".ollama").join("models"));
    }
    #[cfg(target_os = "linux")]
    v.push(PathBuf::from("/usr/share/ollama/.ollama/models"));
    v
}

fn walk_files(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth == 0 {
        return;
    }
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            walk_files(&p, depth - 1, out);
        } else if p.is_file() {
            out.push(p);
        }
    }
}

/// "llama3.1:8b" → "ollama-llama3.1-8b.gguf"
pub fn ollama_file_name(name: &str) -> String {
    let s: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '-' }).collect();
    format!("ollama-{}.gguf", s.trim_matches('-'))
}

/// Daha önce Ollama ile indirilmiş modelleri bulur (GGUF katmanı doğrudan kullanılabilir).
pub fn ollama_scan(app: &AppHandle) -> Vec<OllamaFound> {
    let mut out: Vec<OllamaFound> = Vec::new();
    let installed: Vec<String> = list_models(app).into_iter().map(|m| m.file).collect();
    for root in ollama_roots(app) {
        let man = root.join("manifests");
        if !man.is_dir() {
            continue;
        }
        let mut files = Vec::new();
        walk_files(&man, 5, &mut files);
        for path in files {
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            let Ok(v) = serde_json::from_str::<Value>(&text) else { continue };
            let Some(layer) = v.get("layers").and_then(|l| l.as_array()).and_then(|l| l.iter().find(|x| x.get("mediaType").and_then(|m| m.as_str()) == Some("application/vnd.ollama.image.model"))) else { continue };
            let Some(digest) = layer.get("digest").and_then(|d| d.as_str()) else { continue };
            let sha = digest.trim_start_matches("sha256:").to_string();
            let blob = root.join("blobs").join(format!("sha256-{sha}"));
            if !blob.is_file() {
                continue;
            }
            // .../manifests/<kayıt>/<ad alanı>/<model>/<etiket>
            let rel: Vec<String> = path.strip_prefix(&man).map(|p| p.iter().map(|x| x.to_string_lossy().to_string()).collect()).unwrap_or_default();
            if rel.len() < 2 {
                continue;
            }
            let tag = rel[rel.len() - 1].clone();
            let model = rel[rel.len() - 2].clone();
            let ns = if rel.len() >= 3 { rel[rel.len() - 3].clone() } else { "library".into() };
            let name = if ns == "library" { format!("{model}:{tag}") } else { format!("{ns}/{model}:{tag}") };
            let file = ollama_file_name(&name);
            if installed.contains(&file) || out.iter().any(|o| o.sha256 == sha) {
                continue;
            }
            out.push(OllamaFound { name, size: layer.get("size").and_then(|s| s.as_u64()).unwrap_or(0), blob: blob.to_string_lossy().to_string(), sha256: sha, file });
        }
    }
    out
}

/// Dosyayı ilerleme göstererek kopyalar ve SHA-256 ile doğrular.
pub async fn copy_verified(src: &str, dest: &str, sha256: Option<&str>, stop: &AtomicU8, p: &Progress) -> Result<Outcome> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let src = PathBuf::from(src);
    let dest = PathBuf::from(dest);
    let part = crate::tasks::part_path(&dest);
    let total = tokio::fs::metadata(&src).await.with_context(|| format!("{} bulunamadı", src.display()))?.len();
    let mut r = tokio::fs::File::open(&src).await?;
    let mut w = tokio::fs::File::create(&part).await?;
    let mut buf = vec![0u8; 4 << 20];
    let mut done = 0u64;
    loop {
        if stop.load(Ordering::Relaxed) != STOP_NONE {
            drop(w);
            let _ = tokio::fs::remove_file(&part).await;
            return Ok(Outcome::Interrupted);
        }
        let n = r.read(&mut buf).await?;
        if n == 0 {
            break;
        }
        w.write_all(&buf[..n]).await?;
        done += n as u64;
        p.bytes(done, total);
    }
    w.flush().await?;
    drop(w);
    p.message("Doğrulanıyor…");
    let (pp, sha) = (part.clone(), sha256.map(|s| s.to_string()));
    let ok = tokio::task::spawn_blocking(move || crate::download::verify(&pp, sha.as_deref(), None)).await?;
    if let Err(e) = ok {
        let _ = tokio::fs::remove_file(&part).await;
        return Err(e);
    }
    tokio::fs::rename(&part, &dest).await?;
    Ok(Outcome::Completed)
}

// ------------------------------------------------------------------ Sunucu

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0").and_then(|l| l.local_addr()).map(|a| a.port()).unwrap_or(18080)
}

pub async fn stop_server(app: &AppHandle) {
    let stt = st(app);
    let mut s = stt.llm.lock().await;
    if let Some(mut c) = s.child.take() {
        let _ = c.start_kill();
        let _ = tokio::time::timeout(Duration::from_secs(5), c.wait()).await;
    }
    s.model = None;
}

/// Pencere kapanırken (eşzamansız çalışma ortamı dışında) sunucuyu kapatır.
pub fn kill_blocking(app: &AppHandle) {
    if let Ok(mut s) = st(app).llm.try_lock() {
        if let Some(mut c) = s.child.take() {
            let _ = c.start_kill();
        }
    }
}

fn log_tail(app: &AppHandle, lines: usize) -> String {
    let Some(p) = log_path(app) else { return String::new() };
    let t = String::from_utf8_lossy(&std::fs::read(p).unwrap_or_default()).to_string();
    let v: Vec<&str> = t.lines().filter(|l| !l.trim().is_empty()).collect();
    v[v.len().saturating_sub(lines)..].join("\n")
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct DeviceInfo {
    pub gpu: Option<String>,
    pub layers_gpu: Option<String>,
}

/// Sunucu günlüğünden kullanılan ekran kartını ve GPU'ya yüklenen katman sayısını çıkarır.
pub fn parse_device(log: &str) -> DeviceInfo {
    let mut d = DeviceInfo::default();
    for l in log.lines() {
        // "ggml_vulkan: 0 = NVIDIA GeForce RTX 4060 Ti (NVIDIA) | uma: 0 | ..."
        if d.gpu.is_none() {
            if let Some(i) = l.find("ggml_vulkan: 0 = ") {
                let rest = &l[i + 17..];
                d.gpu = Some(rest.split(" | ").next().unwrap_or(rest).trim().to_string());
            } else if let Some(i) = l.find("Device 0: ") {
                let rest = &l[i + 10..];
                d.gpu = Some(rest.split(',').next().unwrap_or(rest).trim().to_string());
            } else if l.contains("using device Metal") || l.contains("MTL0") {
                d.gpu = Some("Apple Metal".into());
            }
        }
        // "load_tensors: offloaded 29/29 layers to GPU"
        if let Some(i) = l.find("offloaded ") {
            let rest = &l[i + 10..];
            if let Some(n) = rest.split_whitespace().next() {
                if n.contains('/') && rest.contains("layers to GPU") {
                    d.layers_gpu = Some(n.to_string());
                }
            }
        }
    }
    d
}

#[derive(Debug, Clone, Serialize)]
pub struct Status {
    pub engine: bool,
    pub engine_version: Option<String>,
    pub running: bool,
    pub model: Option<String>,
    pub device: DeviceInfo,
    pub models: Vec<LocalModel>,
}

pub async fn status(app: &AppHandle) -> Status {
    let (running, model) = {
        let stt = st(app);
        let mut s = stt.llm.lock().await;
        let alive = match s.child.as_mut() {
            Some(c) => matches!(c.try_wait(), Ok(None)),
            None => false,
        };
        if !alive {
            s.child = None;
            s.model = None;
        }
        (alive, s.model.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().to_string()))
    };
    let device = if running { log_path(app).and_then(|p| std::fs::read(p).ok()).map(|t| parse_device(&String::from_utf8_lossy(&t))).unwrap_or_default() } else { DeviceInfo::default() };
    Status { engine: server_binary(app).is_some(), engine_version: engine_version(app), running, model, device, models: list_models(app) }
}

/// İstenen model yüklü bir sunucu hazırlar ve portunu döndürür. Yükleme sürerken
/// `on_wait(saniye)` her saniye çağrılır; `stop` ayarlanırsa beklemeden çıkılır.
pub async fn ensure_server(app: &AppHandle, model_file: &str, stop: &AtomicU8, on_wait: impl Fn(u64)) -> Result<u16> {
    let bin = server_binary(app).ok_or_else(|| anyhow!("Yapay zekâ motoru kurulu değil. Yapay Zekâ → Modeller bölümünden kurun."))?;
    check_file(model_file)?;
    let model = models_dir(app)?.join(model_file);
    if !model.is_file() {
        return Err(anyhow!("Model dosyası bulunamadı: {model_file}"));
    }
    let cfg = st(app).cfg();
    let port = {
        let stt = st(app);
        let mut s = stt.llm.lock().await;
        let alive = s.child.as_mut().map(|c| matches!(c.try_wait(), Ok(None))).unwrap_or(false);
        if alive && s.model.as_deref() == Some(model.as_path()) {
            s.last_used = Some(Instant::now());
            s.port
        } else {
            if let Some(mut c) = s.child.take() {
                let _ = c.start_kill();
                let _ = tokio::time::timeout(Duration::from_secs(5), c.wait()).await;
            }
            let port = free_port();
            let log = log_path(app).ok_or_else(|| anyhow!("günlük dosyası açılamadı"))?;
            let out = std::fs::File::create(&log)?;
            let err = out.try_clone()?;
            let mut c = crate::archive::hidden_command(&bin);
            c.current_dir(bin.parent().unwrap_or(Path::new(".")))
                .arg("-m")
                .arg(&model)
                .args(["--host", "127.0.0.1", "--port", &port.to_string(), "-c", &cfg.ai_ctx.to_string(), "-np", "1"])
                .stdin(std::process::Stdio::null())
                .stdout(out)
                .stderr(err)
                .kill_on_drop(true);
            if !cfg.ai_gpu {
                c.args(["-ngl", "0"]);
            }
            let child = c.spawn().context("Yapay zekâ motoru başlatılamadı")?;
            s.child = Some(child);
            s.port = port;
            s.model = Some(model.clone());
            s.last_used = Some(Instant::now());
            port
        }
    };
    let http = st(app).http.clone();
    let started = Instant::now();
    loop {
        if stop.load(Ordering::Relaxed) != STOP_NONE {
            return Err(anyhow!("durduruldu"));
        }
        if let Ok(r) = http.get(format!("http://127.0.0.1:{port}/health")).timeout(Duration::from_secs(2)).send().await {
            if r.status().is_success() {
                return Ok(port);
            }
        }
        {
            let stt = st(app);
            let mut s = stt.llm.lock().await;
            if let Some(c) = s.child.as_mut() {
                if let Ok(Some(code)) = c.try_wait() {
                    s.child = None;
                    s.model = None;
                    let tail = log_tail(app, 12);
                    let hint = if tail.contains("out of memory") || tail.contains("failed to allocate") || tail.contains("ErrorOutOfDeviceMemory") {
                        "\nBellek yetmedi: daha küçük bir model seçin ya da Ayarlar → Yapay zekâ'dan ekran kartı kullanımını kapatın."
                    } else {
                        ""
                    };
                    return Err(anyhow!("Yapay zekâ motoru kapandı (kod {code}).{hint}\n{tail}"));
                }
            } else {
                return Err(anyhow!("Yapay zekâ motoru durduruldu"));
            }
        }
        let secs = started.elapsed().as_secs();
        if secs > 600 {
            return Err(anyhow!("Model 10 dakikada yüklenemedi.\n{}", log_tail(app, 8)));
        }
        on_wait(secs);
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

/// Uzun süre kullanılmayan modeli bellekten çıkarır (RAM/VRAM'i diğer işlere bırakır).
pub fn spawn_idle_watch(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(60)).await;
            let idle = {
                let stt = st(&app);
                let s = stt.llm.lock().await;
                s.child.is_some() && s.last_used.map(|t| t.elapsed() > IDLE_UNLOAD).unwrap_or(false) && stops().guard().is_empty()
            };
            if idle {
                stop_server(&app).await;
                let _ = app.emit("ai-unloaded", ());
            }
        }
    });
}

// ------------------------------------------------------------------ Sohbet

#[derive(Debug, Clone, Deserialize)]
pub struct ChatArgs {
    pub id: String,
    pub question: String,
    pub model: String,
    /// "general" (genel sohbet) | "sources" (indirilen verilerle, kaynaklı)
    pub mode: String,
    pub section: String,
    pub lang: String,
    pub include_zim: bool,
    pub include_vault: bool,
    pub think: bool,
    /// (soru, yanıt) çiftleri, eskiden yeniye
    pub history: Vec<(String, String)>,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct Stats {
    pub prompt_tokens: u64,
    pub tokens: u64,
    pub tokens_per_sec: f64,
    pub load_secs: f64,
    pub total_secs: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Answer {
    pub id: String,
    pub answer: String,
    pub reasoning: String,
    pub sources: Vec<crate::ai::Source>,
    pub model: String,
    pub stopped: bool,
    pub stats: Stats,
}

fn stage(app: &AppHandle, id: &str, stage: &str, extra: Value) {
    let mut v = json!({"id": id, "stage": stage});
    if let (Some(o), Some(e)) = (v.as_object_mut(), extra.as_object()) {
        for (k, x) in e {
            o.insert(k.clone(), x.clone());
        }
    }
    let _ = app.emit("ai-stage", v);
}

/// Geçmişi karakter bütçesine sığacak şekilde (yeniden eskiye) seçer.
pub fn trim_history(history: &[(String, String)], budget_chars: usize) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut used = 0;
    for (q, a) in history.iter().rev() {
        let l = q.chars().count() + a.chars().count();
        if used + l > budget_chars {
            break;
        }
        used += l;
        out.push((q.clone(), a.clone()));
    }
    out.reverse();
    out
}

/// `<think>…</think>` etiketlerini akış içinde ayıran küçük durum makinesi
/// (sunucu düşünmeyi ayrı alanda göndermezse).
#[derive(Default)]
pub struct ThinkSplitter {
    inside: bool,
    pending: String,
}

impl ThinkSplitter {
    /// (düşünce, yanıt) parçalarını döndürür.
    pub fn push(&mut self, s: &str) -> (String, String) {
        self.pending.push_str(s);
        let (mut think, mut text) = (String::new(), String::new());
        loop {
            let tag = if self.inside { "</think>" } else { "<think>" };
            if let Some(i) = self.pending.find(tag) {
                let before: String = self.pending[..i].to_string();
                if self.inside { think.push_str(&before) } else { text.push_str(&before) }
                self.pending = self.pending[i + tag.len()..].to_string();
                self.inside = !self.inside;
                continue;
            }
            // etiketin bir kısmı sonda olabilir: o kadarını beklet
            let keep = (1..tag.len()).rev().find(|k| self.pending.len() >= *k && self.pending.is_char_boundary(self.pending.len() - k) && tag.starts_with(&self.pending[self.pending.len() - k..])).unwrap_or(0);
            let cut = self.pending.len() - keep;
            let out: String = self.pending[..cut].to_string();
            self.pending = self.pending[cut..].to_string();
            if self.inside { think.push_str(&out) } else { text.push_str(&out) }
            break;
        }
        (think, text)
    }

    /// Akış bitince, etiket başlangıcı sanılıp bekletilen son parçayı verir ("a <" gibi).
    pub fn finish(&mut self) -> (String, String) {
        let rest = std::mem::take(&mut self.pending);
        if self.inside { (rest, String::new()) } else { (String::new(), rest) }
    }
}

/// Selamlaşma ve teşekkür gibi kaynak araması gerektirmeyen kısa mesajlar.
pub fn is_smalltalk(q: &str) -> bool {
    let f = crate::textnorm::fold(q);
    let words: Vec<&str> = f.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    if words.is_empty() || words.len() > 4 {
        return words.is_empty();
    }
    const W: &[&str] = &[
        "selam", "selamlar", "merhaba", "merhabalar", "sa", "slm", "mrb", "selamunaleykum", "gunaydin", "iyi", "aksamlar", "geceler", "gunler", "nasilsin", "naber", "napiyorsun", "tesekkurler", "tesekkur", "ederim", "sagol", "sagolun", "eyvallah", "tamam", "ok", "peki", "hello", "hi", "hey", "thanks", "thank", "you", "good", "morning", "evening", "night", "how", "are", "bye", "hosca", "kal", "gorusuruz", "kimsin", "sen", "ne", "nesin",
    ];
    words.iter().all(|w| W.contains(w))
}

pub fn system_prompt(mode: &str, lang: &str, has_sources: bool) -> String {
    let tr = lang == "tr";
    match (mode, tr) {
        ("sources", true) => format!(
            "Sen EG AFET adlı çevrimdışı afet ve acil durum uygulamasının asistanısın. Türkçe, kısa, maddeli ve uygulanabilir yanıt ver.\n\
Öncelikle KAYNAKLAR bölümündeki bilgileri kullan ve kullandığın her bilgiden sonra kaynak numarasını köşeli parantezle yaz, örneğin [1].\n\
{}\
Hayati tehlike, ağır yaralanma veya acil durum söz konusuysa yanıtın başında 112'yi aramayı hatırlat. Tıbbi teşhis koyma.",
            if has_sources {
                "Kaynaklarda yanıt yoksa önce \"İndirilen kaynaklarda bu bilgi yok.\" yaz, ardından genel bilginle yanıt ver ve bu kısmın başına \"Genel bilgi (kaynaksız):\" yaz.\n"
            } else {
                "Bu soru için indirilen verilerde kaynak bulunamadı: yanıtın başına \"İndirilen kaynaklarda bu bilgi yok; genel bilgiyle yanıtlıyorum.\" yaz ve genel bilginle yardımcı ol.\n"
            }
        ),
        ("sources", false) => format!(
            "You are the assistant of EG AFET, an offline disaster and emergency app. Answer in English, concisely and practically.\n\
Use the SOURCES first and cite each fact with its number in square brackets, e.g. [1].\n\
{}\
If there is danger to life or serious injury, start by reminding the user to call the local emergency number (112 in Turkey/EU, 911 in the US). Do not diagnose.",
            if has_sources {
                "If the sources do not contain the answer, first write \"This is not in the downloaded sources.\", then answer from general knowledge and prefix that part with \"General knowledge (no source):\".\n"
            } else {
                "No sources were found in the downloaded data for this question: start with \"This is not in the downloaded sources; answering from general knowledge.\" and then help from general knowledge.\n"
            }
        ),
        (_, true) => "Sen bu bilgisayarda çevrimdışı çalışan yardımsever bir yapay zekâ asistanısın (EG AFET uygulaması). Kullanıcının dilinde, açık ve doğru yanıt ver; emin olmadığın konularda bunu belirt. Sağlık, hukuk ve güvenlik konularında gerektiğinde uzmana veya 112'ye yönlendir.".into(),
        (_, false) => "You are a helpful AI assistant running offline on this computer (EG AFET app). Answer in the user's language, clearly and accurately; say when you are unsure. For health, legal and safety matters refer to a professional or the emergency number when needed.".into(),
    }
}

pub async fn chat(app: &AppHandle, a: ChatArgs) -> Result<Answer> {
    let stop = Arc::new(AtomicU8::new(STOP_NONE));
    stops().guard().insert(a.id.clone(), stop.clone());
    let res = chat_inner(app, &a, &stop).await;
    stops().guard().remove(&a.id);
    if let Ok(mut s) = st(app).llm.try_lock() {
        s.last_used = Some(Instant::now());
    }
    match res {
        Err(_) if stop.load(Ordering::Relaxed) != STOP_NONE => {
            Ok(Answer { id: a.id.clone(), answer: String::new(), reasoning: String::new(), sources: vec![], model: a.model.clone(), stopped: true, stats: Stats::default() })
        }
        r => r,
    }
}

async fn chat_inner(app: &AppHandle, a: &ChatArgs, stop: &Arc<AtomicU8>) -> Result<Answer> {
    let t0 = Instant::now();
    let id = a.id.as_str();
    // 1) Kaynaklar (yalnızca "verilerimle" modunda ve sohbet cümlesi değilse)
    let mut sources = Vec::new();
    let sources_mode = a.mode == "sources";
    if sources_mode && !is_smalltalk(&a.question) {
        stage(app, id, "sources", json!({}));
        let opt = crate::ai::AskOptions { section: a.section.clone(), lang: a.lang.clone(), include_zim: a.include_zim, include_vault: a.include_vault };
        sources = crate::ai::gather_sources(app, &a.question, &opt).await;
        let _ = app.emit("ai-sources", json!({"id": id, "sources": sources}));
    }
    if stop.load(Ordering::Relaxed) != STOP_NONE {
        return Err(anyhow!("durduruldu"));
    }
    // 2) Model
    stage(app, id, "loading", json!({"secs": 0}));
    let t_load = Instant::now();
    let app2 = app.clone();
    let id2 = a.id.clone();
    let port = ensure_server(app, &a.model, stop, move |secs| stage(&app2, &id2, "loading", json!({"secs": secs}))).await?;
    let load_secs = t_load.elapsed().as_secs_f64();
    // 3) İstek
    let has_sources = !sources.is_empty();
    let system = if sources_mode && !is_smalltalk(&a.question) {
        system_prompt("sources", &a.lang, has_sources)
    } else {
        system_prompt("general", &a.lang, false)
    };
    let user = if sources_mode && has_sources {
        crate::ai::build_prompt(&a.question, &sources, &a.lang)
    } else {
        a.question.clone()
    };
    let ctx_chars = (st(app).cfg().ai_ctx as usize) * 3;
    let budget = ctx_chars.saturating_sub(user.chars().count() + system.chars().count() + 4000).max(1000);
    let mut messages = vec![json!({"role": "system", "content": system})];
    for (q, ans) in trim_history(&a.history, budget) {
        messages.push(json!({"role": "user", "content": q}));
        messages.push(json!({"role": "assistant", "content": ans}));
    }
    messages.push(json!({"role": "user", "content": user}));
    let body = json!({
        "messages": messages,
        "stream": true,
        "temperature": if sources_mode { 0.3 } else { 0.7 },
        "chat_template_kwargs": {"enable_thinking": a.think},
        "timings_per_token": false,
    });
    stage(app, id, if a.think { "thinking" } else { "waiting" }, json!({}));
    let req = st(app).http.post(format!("http://127.0.0.1:{port}/v1/chat/completions")).json(&body).send();
    let resp = tokio::select! {
        r = req => r.context("Yapay zekâ motoruna bağlanılamadı")?,
        _ = crate::turkiye::until_stopped(stop) => return Err(anyhow!("durduruldu")),
    };
    if !resp.status().is_success() {
        let t = resp.text().await.unwrap_or_default();
        let msg = serde_json::from_str::<Value>(&t).ok().and_then(|v| v.pointer("/error/message").and_then(|m| m.as_str()).map(|s| s.to_string())).unwrap_or(t);
        let hint = if msg.contains("context") { "\nSohbet çok uzadı: \"Yeni sohbet\" başlatın veya Ayarlar → Yapay zekâ'dan bağlam boyutunu artırın." } else { "" };
        return Err(anyhow!("Yapay zekâ motoru hata verdi: {msg}{hint}"));
    }
    let mut stream = resp.bytes_stream();
    let mut buf: Vec<u8> = Vec::new();
    let (mut answer, mut reasoning) = (String::new(), String::new());
    let mut splitter = ThinkSplitter::default();
    let mut stats = Stats { load_secs, ..Default::default() };
    let mut writing = false;
    let mut thinking = false;
    let mut stopped = false;
    'outer: loop {
        let next = tokio::select! {
            n = tokio::time::timeout(Duration::from_secs(300), stream.next()) => n,
            _ = crate::turkiye::until_stopped(stop) => { stopped = true; break; }
        };
        let chunk = match next {
            Err(_) => return Err(anyhow!("Yapay zekâ motoru 5 dakikadır yanıt vermiyor")),
            Ok(None) => break,
            Ok(Some(c)) => c?,
        };
        buf.extend_from_slice(&chunk);
        while let Some(i) = buf.iter().position(|b| *b == b'\n') {
            let line: Vec<u8> = buf.drain(..=i).collect();
            let line = String::from_utf8_lossy(&line);
            let Some(data) = line.trim().strip_prefix("data:") else { continue };
            let data = data.trim();
            if data == "[DONE]" {
                break 'outer;
            }
            let Ok(v) = serde_json::from_str::<Value>(data) else { continue };
            if let Some(e) = v.pointer("/error/message").and_then(|m| m.as_str()) {
                return Err(anyhow!("Yapay zekâ motoru: {e}"));
            }
            let delta = v.pointer("/choices/0/delta");
            let mut think_part = delta.and_then(|d| d.get("reasoning_content")).and_then(|s| s.as_str()).unwrap_or("").to_string();
            let raw = delta.and_then(|d| d.get("content")).and_then(|s| s.as_str()).unwrap_or("");
            let (t2, text) = splitter.push(raw);
            think_part.push_str(&t2);
            if !think_part.is_empty() {
                if !thinking {
                    thinking = true;
                    stage(app, id, "thinking", json!({}));
                }
                reasoning.push_str(&think_part);
                let _ = app.emit("ai-reasoning", json!({"id": id, "token": think_part}));
            }
            if !text.is_empty() {
                if !writing {
                    writing = true;
                    stage(app, id, "writing", json!({}));
                }
                answer.push_str(&text);
                let _ = app.emit("ai-token", json!({"id": id, "token": text}));
            }
            if let Some(tm) = v.get("timings") {
                stats.prompt_tokens = tm.get("prompt_n").and_then(|x| x.as_u64()).unwrap_or(0);
                stats.tokens = tm.get("predicted_n").and_then(|x| x.as_u64()).unwrap_or(0);
                stats.tokens_per_sec = tm.get("predicted_per_second").and_then(|x| x.as_f64()).unwrap_or(0.0);
            }
        }
    }
    let (rest_think, rest_text) = splitter.finish();
    reasoning.push_str(&rest_think);
    if !rest_text.is_empty() {
        answer.push_str(&rest_text);
        let _ = app.emit("ai-token", json!({"id": id, "token": rest_text}));
    }
    stats.total_secs = t0.elapsed().as_secs_f64();
    stage(app, id, "done", json!({}));
    Ok(Answer { id: a.id.clone(), answer: answer.trim().to_string(), reasoning: reasoning.trim().to_string(), sources, model: a.model.clone(), stopped, stats })
}

pub fn stop_chat(id: &str) {
    if let Some(s) = stops().guard().get(id) {
        s.store(STOP_CANCEL, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_think_tags_across_chunks() {
        let mut s = ThinkSplitter::default();
        let mut think = String::new();
        let mut text = String::new();
        for part in ["<thi", "nk>Plan: su", " kaynat</th", "ink>Suyu 1 dk ", "kaynatın."] {
            let (a, b) = s.push(part);
            think.push_str(&a);
            text.push_str(&b);
        }
        assert_eq!(think, "Plan: su kaynat");
        assert_eq!(text, "Suyu 1 dk kaynatın.");
        assert_eq!(s.finish(), (String::new(), String::new()));
        // yanıt "<" ile biterse son karakter kaybolmaz
        assert_eq!(s.push("5 <").1 + &s.finish().1, "5 <");
    }

    #[test]
    fn detects_smalltalk() {
        assert!(is_smalltalk("selam"));
        assert!(is_smalltalk("Merhaba, nasılsın?"));
        assert!(is_smalltalk("teşekkürler"));
        assert!(!is_smalltalk("deprem çantasında ne olmalı"));
        assert!(!is_smalltalk("su nasıl arıtılır"));
    }

    #[test]
    fn parses_device_from_log() {
        let log = "ggml_vulkan: Found 1 Vulkan devices:\nggml_vulkan: 0 = NVIDIA GeForce RTX 4060 Ti (NVIDIA) | uma: 0 | fp16: 1\nload_tensors: offloaded 29/29 layers to GPU\n";
        let d = parse_device(log);
        assert_eq!(d.gpu.as_deref(), Some("NVIDIA GeForce RTX 4060 Ti (NVIDIA)"));
        assert_eq!(d.layers_gpu.as_deref(), Some("29/29"));
    }

    #[test]
    fn repo_tree_filters_aux_and_flags_splits() {
        let tree: Value = serde_json::from_str(
            r#"[{"path":"M-Q4_K_M.gguf","size":10,"lfs":{"oid":"aa","size":3000}},{"path":"mmproj-F16.gguf","size":5,"lfs":{"oid":"bb","size":900}},{"path":"M-Q8_0-00001-of-00002.gguf","lfs":{"oid":"cc","size":5000}},{"path":"..\\\\kotu.gguf","lfs":{"oid":"dd","size":1}},{"path":"README.md","size":1}]"#,
        )
        .unwrap();
        let r = parse_repo_tree("a/b", &tree, &json!({"gated": false, "cardData": {"license": "apache-2.0"}}));
        assert_eq!(r.files.len(), 2);
        assert_eq!(r.files[0].quant, "Q4_K_M");
        assert_eq!(r.files[0].sha256.as_deref(), Some("aa"));
        assert!(r.files[1].split);
        assert!(!r.gated);
        assert_eq!(r.license.as_deref(), Some("apache-2.0"));
    }

    #[test]
    fn history_trimmed_from_newest() {
        let h = vec![("a".repeat(50), "b".repeat(50)), ("c".into(), "d".into())];
        assert_eq!(trim_history(&h, 10).len(), 1);
        assert_eq!(trim_history(&h, 1000).len(), 2);
    }

    #[test]
    fn ollama_names_are_safe_files() {
        assert_eq!(ollama_file_name("llama3.1:8b"), "ollama-llama3.1-8b.gguf");
        assert_eq!(ollama_file_name("hf.co/x/y:Q4"), "ollama-hf.co-x-y-Q4.gguf");
    }
}
