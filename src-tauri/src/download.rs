//! Kaldığı yerden devam eden (HTTP Range) indirme ve hash doğrulama çekirdeği.

use anyhow::{anyhow, Result};
use futures_util::StreamExt;
use md5::Md5;
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::Path;
use std::sync::atomic::{AtomicU8, Ordering};
use tokio::io::AsyncWriteExt;

/// Durdurma bayrağı değerleri.
pub const STOP_NONE: u8 = 0;
pub const STOP_PAUSE: u8 = 1;
pub const STOP_CANCEL: u8 = 2;

/// Yeniden denemenin işe yaramayacağı hata (ör. 404: dosya sunucudan kaldırılmış).
#[derive(Debug)]
pub struct Permanent(pub String);

impl std::fmt::Display for Permanent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Permanent {}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Completed,
    Interrupted,
}

fn parse_content_range_total(v: &str) -> Option<u64> {
    // "bytes 100-199/1000"
    v.rsplit('/').next().and_then(|t| t.trim().parse().ok())
}

/// `url` adresini `part` dosyasına indirir. Dosya kısmen varsa HTTP Range ile
/// kaldığı yerden devam eder. Sunucu Range desteklemiyorsa baştan başlar.
pub async fn download_resumable(
    client: &reqwest::Client,
    url: &str,
    part: &Path,
    expected_size: Option<u64>,
    stop: &AtomicU8,
    mut progress: impl FnMut(u64, u64),
) -> Result<Outcome> {
    let mut existing = tokio::fs::metadata(part).await.map(|m| m.len()).unwrap_or(0);
    if let Some(sz) = expected_size {
        if existing == sz && sz > 0 {
            progress(existing, sz);
            return Ok(Outcome::Completed);
        }
        if existing > sz {
            existing = 0;
            let _ = tokio::fs::remove_file(part).await;
        }
    }
    let mut req = client.get(url);
    if existing > 0 {
        req = req.header(reqwest::header::RANGE, format!("bytes={existing}-"));
    }
    let resp = req.send().await.map_err(|e| anyhow!("Bağlantı hatası: {e}"))?;
    let status = resp.status();
    if status == reqwest::StatusCode::RANGE_NOT_SATISFIABLE && existing > 0 {
        // Sunucu toplam boyutu bildirdiyse ("bytes */N") ve elimizdeki parça farklıysa dosya değişmiştir
        let total = resp.headers().get(reqwest::header::CONTENT_RANGE).and_then(|v| v.to_str().ok()).and_then(parse_content_range_total);
        if total.is_some_and(|t| t != existing) {
            let _ = tokio::fs::remove_file(part).await;
            return Err(anyhow!("Sunucudaki dosya değişmiş; indirme baştan başlatılıyor"));
        }
        progress(existing, existing);
        return Ok(Outcome::Completed);
    }
    if !status.is_success() {
        let msg = format!("Sunucu hatası: HTTP {}", status.as_u16());
        // 408 (zaman aşımı) ve 429 (istek sınırı) dışındaki 4xx hataları kalıcıdır
        if status.is_client_error() && !matches!(status.as_u16(), 408 | 429) {
            return Err(Permanent(msg).into());
        }
        return Err(anyhow!(msg));
    }
    let resumed = status == reqwest::StatusCode::PARTIAL_CONTENT;
    if !resumed {
        existing = 0;
    }
    let total = if resumed {
        resp.headers()
            .get(reqwest::header::CONTENT_RANGE)
            .and_then(|v| v.to_str().ok())
            .and_then(parse_content_range_total)
            .or_else(|| resp.content_length().map(|l| l + existing))
            .unwrap_or(0)
    } else {
        resp.content_length().or(expected_size).unwrap_or(0)
    };
    if let Some(p) = part.parent() {
        tokio::fs::create_dir_all(p).await?;
    }
    let file = if resumed {
        tokio::fs::OpenOptions::new().append(true).open(part).await?
    } else {
        tokio::fs::File::create(part).await?
    };
    let mut w = tokio::io::BufWriter::with_capacity(1 << 20, file);
    let mut done = existing;
    progress(done, total);
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| anyhow!("Aktarım kesildi: {e}"))?;
        w.write_all(&chunk).await?;
        done += chunk.len() as u64;
        progress(done, total);
        if stop.load(Ordering::Relaxed) != STOP_NONE {
            w.flush().await?;
            return Ok(Outcome::Interrupted);
        }
    }
    w.flush().await?;
    if total > 0 && done < total {
        return Err(anyhow!("Bağlantı erken kapandı ({done}/{total} bayt)"));
    }
    Ok(Outcome::Completed)
}

fn hash_file<D: Digest>(path: &Path) -> Result<String> {
    let mut f = std::fs::File::open(path)?;
    let mut h = D::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(hex::encode(h.finalize()))
}

pub fn file_sha256(path: &Path) -> Result<String> {
    hash_file::<Sha256>(path)
}

pub fn file_md5(path: &Path) -> Result<String> {
    hash_file::<Md5>(path)
}

#[cfg(test)]
pub fn sha256_bytes(b: &[u8]) -> String {
    hex::encode(Sha256::digest(b))
}

/// Dosyanın hash değerini doğrular. Beklenen değer verilmemişse SHA-256 hesaplanıp döndürülür.
pub fn verify(path: &Path, sha256: Option<&str>, md5: Option<&str>) -> Result<String> {
    let actual = file_sha256(path)?;
    if let Some(exp) = sha256 {
        if !exp.trim().eq_ignore_ascii_case(&actual) {
            return Err(anyhow!("SHA-256 doğrulaması başarısız (beklenen {exp}, bulunan {actual})"));
        }
    }
    if let Some(exp) = md5 {
        let m = file_md5(path)?;
        if !exp.trim().eq_ignore_ascii_case(&m) {
            return Err(anyhow!("MD5 doğrulaması başarısız (beklenen {exp}, bulunan {m})"));
        }
    }
    Ok(actual)
}

/// GitHub sürüm API'sindeki bir dosyanın `"digest": "sha256:…"` alanından SHA-256 değeri.
/// (Bazı projeler artık ayrı checksums.txt yayımlamıyor; GitHub bu değeri her dosya için verir.)
pub fn github_asset_sha256(asset: &serde_json::Value) -> Option<String> {
    let d = asset.get("digest")?.as_str()?;
    let h = d.strip_prefix("sha256:")?;
    (h.len() == 64 && h.chars().all(|c| c.is_ascii_hexdigit())).then(|| h.to_ascii_lowercase())
}

/// "sha256  dosya" biçimindeki checksum listelerinden bir dosyanın hash'ini bulur.
pub fn find_checksum(list: &str, file_name: &str) -> Option<String> {
    list.lines().find_map(|l| {
        let mut it = l.split_whitespace();
        let h = it.next()?;
        let name = it.next()?.trim_start_matches('*').trim_start_matches("./");
        (name == file_name).then(|| h.to_string())
    })
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::sync::Arc;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    pub fn body(n: usize) -> Vec<u8> {
        (0..n).map(|i| ((i * 31 + i / 7) % 251) as u8).collect()
    }

    /// Range destekli (veya desteksiz) küçük bir test HTTP sunucusu.
    pub async fn serve(data: Arc<Vec<u8>>, support_range: bool) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            loop {
                let Ok((mut sock, _)) = listener.accept().await else { break };
                let data = data.clone();
                tokio::spawn(async move {
                    let mut req = Vec::new();
                    let mut buf = [0u8; 1024];
                    while !req.windows(4).any(|w| w == b"\r\n\r\n") {
                        let n = sock.read(&mut buf).await.unwrap_or(0);
                        if n == 0 {
                            return;
                        }
                        req.extend_from_slice(&buf[..n]);
                    }
                    let text = String::from_utf8_lossy(&req).to_lowercase();
                    let start = text
                        .lines()
                        .find_map(|l| l.strip_prefix("range: bytes="))
                        .and_then(|r| r.split('-').next())
                        .and_then(|s| s.trim().parse::<usize>().ok());
                    if text.starts_with("get /yok") {
                        let _ = sock.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await;
                        return;
                    }
                    let (status, from) = match (support_range, start) {
                        (true, Some(s)) if s >= data.len() => {
                            let _ = sock
                                .write_all(format!("HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */{}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n", data.len()).as_bytes())
                                .await;
                            return;
                        }
                        (true, Some(s)) => ("206 Partial Content", s),
                        _ => ("200 OK", 0),
                    };
                    let slice = &data[from..];
                    let mut head = format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n", slice.len());
                    if from > 0 {
                        head.push_str(&format!("Content-Range: bytes {}-{}/{}\r\n", from, data.len() - 1, data.len()));
                    }
                    head.push_str("\r\n");
                    if sock.write_all(head.as_bytes()).await.is_err() {
                        return;
                    }
                    for c in slice.chunks(4096) {
                        if sock.write_all(c).await.is_err() {
                            return;
                        }
                        let _ = sock.flush().await;
                        tokio::time::sleep(std::time::Duration::from_millis(1)).await;
                    }
                });
            }
        });
        format!("http://{addr}/file.bin")
    }

    #[tokio::test]
    async fn resumes_after_pause_with_range() {
        let data = Arc::new(body(256 * 1024));
        let url = serve(data.clone(), true).await;
        let dir = tempfile::tempdir().unwrap();
        let part = dir.path().join("file.bin.part");
        let client = reqwest::Client::new();

        let stop = AtomicU8::new(STOP_NONE);
        let r = download_resumable(&client, &url, &part, None, &stop, |d, _| {
            if d >= 64 * 1024 {
                stop.store(STOP_PAUSE, Ordering::Relaxed);
            }
        })
        .await
        .unwrap();
        assert_eq!(r, Outcome::Interrupted);
        let partial = std::fs::metadata(&part).unwrap().len();
        assert!(partial >= 64 * 1024 && partial < data.len() as u64, "partial={partial}");

        let stop = AtomicU8::new(STOP_NONE);
        let mut first_progress = None;
        let r = download_resumable(&client, &url, &part, Some(data.len() as u64), &stop, |d, t| {
            first_progress.get_or_insert((d, t));
        })
        .await
        .unwrap();
        assert_eq!(r, Outcome::Completed);
        // devam ederken baştan değil, kalınan yerden başlamalı
        assert_eq!(first_progress.unwrap(), (partial, data.len() as u64));
        let got = std::fs::read(&part).unwrap();
        assert_eq!(got.len(), data.len());
        assert!(got == *data);
        verify(&part, Some(&sha256_bytes(&data)), None).unwrap();

        // tamamlanmış dosya için yeniden çağrı hemen tamamlanmalı
        let r = download_resumable(&client, &url, &part, Some(data.len() as u64), &stop, |_, _| {}).await.unwrap();
        assert_eq!(r, Outcome::Completed);
    }

    #[tokio::test]
    async fn restarts_when_server_ignores_range() {
        let data = Arc::new(body(100 * 1024));
        let url = serve(data.clone(), false).await;
        let dir = tempfile::tempdir().unwrap();
        let part = dir.path().join("f.part");
        std::fs::write(&part, vec![0xFFu8; 5000]).unwrap(); // bozuk kısmi dosya
        let stop = AtomicU8::new(STOP_NONE);
        let r = download_resumable(&reqwest::Client::new(), &url, &part, None, &stop, |_, _| {}).await.unwrap();
        assert_eq!(r, Outcome::Completed);
        assert!(std::fs::read(&part).unwrap() == *data);
    }

    #[tokio::test]
    async fn missing_file_is_permanent_error() {
        let base = serve(Arc::new(body(10)), true).await;
        let d = tempfile::tempdir().unwrap();
        let url = base.replace("/file.bin", "/yok");
        let e = download_resumable(&reqwest::Client::new(), &url, &d.path().join("x.part"), None, &AtomicU8::new(0), |_, _| {}).await.unwrap_err();
        assert!(e.is::<Permanent>(), "{e}");
    }

    #[tokio::test]
    async fn oversized_part_is_discarded() {
        let base = serve(Arc::new(body(10)), true).await;
        let d = tempfile::tempdir().unwrap();
        let part = d.path().join("x.part");
        std::fs::write(&part, body(25)).unwrap();
        // sunucudaki dosya küçülmüş: elimizdeki parça "tamamlandı" sayılmaz
        assert!(download_resumable(&reqwest::Client::new(), &base, &part, None, &AtomicU8::new(0), |_, _| {}).await.is_err());
        assert!(!part.exists());
    }

    #[tokio::test]
    async fn range_not_satisfiable_means_complete() {
        let data = Arc::new(body(10_000));
        let url = serve(data.clone(), true).await;
        let dir = tempfile::tempdir().unwrap();
        let part = dir.path().join("f.part");
        std::fs::write(&part, &*data).unwrap();
        let stop = AtomicU8::new(STOP_NONE);
        let r = download_resumable(&reqwest::Client::new(), &url, &part, None, &stop, |_, _| {}).await.unwrap();
        assert_eq!(r, Outcome::Completed);
    }

    #[test]
    fn hash_verification() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a.txt");
        std::fs::write(&p, b"EG ACIL").unwrap();
        let sha = sha256_bytes(b"EG ACIL");
        assert_eq!(verify(&p, Some(&sha), None).unwrap(), sha);
        assert_eq!(verify(&p, Some(&sha.to_uppercase()), None).unwrap(), sha);
        assert!(verify(&p, Some("00ff"), None).is_err());
        let md5 = file_md5(&p).unwrap();
        assert!(verify(&p, None, Some(&md5)).is_ok());
        assert!(verify(&p, None, Some("abc")).is_err());
    }

    #[test]
    fn checksum_list_lookup() {
        let a = serde_json::json!({"name": "x.zip", "digest": "sha256:A658BAA4D7E55020AEF6CA17BD9FF9FAA1582671266B36F58C52DB0AC8E785A1"});
        assert_eq!(github_asset_sha256(&a).as_deref(), Some("a658baa4d7e55020aef6ca17bd9ff9faa1582671266b36f58c52db0ac8e785a1"));
        assert!(github_asset_sha256(&serde_json::json!({"digest": "sha1:abc"})).is_none());
        let list = "540e14  ./OllamaSetup.exe\nabcd *Ollama.dmg\nffff go-pmtiles_1.0_Linux_x86_64.tar.gz\n";
        assert_eq!(find_checksum(list, "OllamaSetup.exe").as_deref(), Some("540e14"));
        assert_eq!(find_checksum(list, "Ollama.dmg").as_deref(), Some("abcd"));
        assert_eq!(find_checksum(list, "go-pmtiles_1.0_Linux_x86_64.tar.gz").as_deref(), Some("ffff"));
        assert!(find_checksum(list, "yok").is_none());
    }
}
