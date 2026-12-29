//! Ağ erişimi: yalnızca bilinen kaynak listesine bağlantı (en az yetki ilkesi).
//!
//! İnternet yalnızca kullanıcı bir indirme, güncelleme veya veri çekme işlemi
//! başlattığında kullanılır. Telemetri yoktur.

use anyhow::{anyhow, Result};
use std::time::Duration;
use url::Url;

/// İzin verilen ana makineler (alt alan adları dahil).
pub const ALLOWED_HOSTS: &[&str] = &[
    // Kiwix (katalog ve ZIM indirmeleri; aynalar meta4 dosyasından gelir)
    "kiwix.org",
    // Protomaps temel harita
    "protomaps.com",
    "protomaps.dev",
    // GitHub (go-pmtiles, Ollama sürümleri, açık veri depoları)
    "github.com",
    "githubusercontent.com",
    "api.github.com",
    // Yerleşik yapay zekâ: GGUF modelleri (Hugging Face; indirmeler *.hf.co CDN'ine yönlenir)
    "huggingface.co",
    "hf.co",
    // OpenStreetMap / Overpass / Geofabrik
    "overpass-api.de",
    "overpass.kumi.systems",
    "overpass.private.coffee",
    "geofabrik.de",
    "maps.mail.ru",
    // HOT / HDX OpenStreetMap ülke dışa aktarımları (haftalık; sağlık, okul, ilgi noktası, yerleşim)
    "production-raw-data-api.s3.amazonaws.com",
    // Deprem kaynakları
    "koeri.boun.edu.tr",
    "afad.gov.tr",
    "seismicportal.eu",
    "usgs.gov",
    // Resmi belge kaynakları (Türkçe afet kütüphanesi için URL ile ekleme)
    "kizilay.org.tr",
    "saglik.gov.tr",
    "turkiye.gov.tr",
    "mta.gov.tr",
    "who.int",
    "ifrc.org",
    "redcross.org",
    "ready.gov",
    "fema.gov",
    "data.ibb.gov.tr",
    "ibb.istanbul",
];

pub fn host_allowed(host: &str, extra: &[String]) -> bool {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    if host == "127.0.0.1" || host == "localhost" || host == "::1" {
        return true;
    }
    let matches = |d: &str| host == d || host.ends_with(&format!(".{d}"));
    ALLOWED_HOSTS.iter().any(|d| matches(d)) || extra.iter().any(|d| matches(d.trim().to_ascii_lowercase().as_str()))
}

/// URL'yi doğrular: http(s) olmalı ve ana makine izin listesinde bulunmalı.
pub fn check_url(raw: &str, extra: &[String]) -> Result<Url> {
    let u = Url::parse(raw).map_err(|e| anyhow!("Geçersiz adres: {e}"))?;
    match u.scheme() {
        "https" => {}
        "http" => {
            // Yalnızca yerel servisler ve https sunmayan Kandilli için http
            let h = u.host_str().unwrap_or("");
            if !(h == "127.0.0.1" || h == "localhost" || h.ends_with("koeri.boun.edu.tr")) {
                return Err(anyhow!("Yalnızca https bağlantılarına izin verilir: {raw}"));
            }
        }
        s => return Err(anyhow!("Desteklenmeyen protokol: {s}")),
    }
    let host = u.host_str().ok_or_else(|| anyhow!("Ana makine yok"))?;
    if !host_allowed(host, extra) {
        return Err(anyhow!("Bu kaynağa bağlantıya izin verilmiyor: {host}. Ayarlar → Veri ve Depolama'dan ayna ekleyebilirsiniz."));
    }
    Ok(u)
}

pub fn host_from_url(raw: &str) -> Option<String> {
    Url::parse(raw).ok().and_then(|u| u.host_str().map(|s| s.to_string()))
}

/// Ortak HTTP istemcisi. Yönlendirmeler yalnızca https hedeflerine (veya yerel)
/// izlenir; dosya bütünlüğü ayrıca SHA-256 ile doğrulanır.
pub fn client() -> reqwest::Client {
    let policy = reqwest::redirect::Policy::custom(|attempt| {
        if attempt.previous().len() > 10 {
            return attempt.error("çok fazla yönlendirme");
        }
        let ok = attempt.url().scheme() == "https"
            || matches!(attempt.url().host_str(), Some("127.0.0.1") | Some("localhost"));
        if ok {
            attempt.follow()
        } else {
            attempt.stop()
        }
    });
    reqwest::Client::builder()
        .user_agent(concat!("EG-ACIL/", env!("CARGO_PKG_VERSION"), " (+https://muhendis.me)"))
        .connect_timeout(Duration::from_secs(20))
        // Bağlantı açık kalıp veri gelmezse (takılan sunucu) istek 2 dk sonra hata verir;
        // indirmeler bu hatada kaldığı yerden yeniden dener. Toplam süre sınırı yoktur (GB'lık dosyalar).
        .read_timeout(Duration::from_secs(120))
        .redirect(policy)
        .build()
        .expect("http istemcisi")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlist() {
        assert!(check_url("https://library.kiwix.org/catalog/v2/entries", &[]).is_ok());
        assert!(check_url("https://download.kiwix.org/zim/x.zim", &[]).is_ok());
        assert!(check_url("https://evil.example.com/x", &[]).is_err());
        assert!(check_url("https://kiwix.org.evil.com/x", &[]).is_err());
        assert!(check_url("http://download.kiwix.org/x", &[]).is_err());
        assert!(check_url("http://www.koeri.boun.edu.tr/scripts/lst0.asp", &[]).is_ok());
        assert!(check_url("https://harita.ornek.com.tr/t.pmtiles", &["ornek.com.tr".into()]).is_ok());
        assert!(check_url("file:///etc/passwd", &[]).is_err());
    }
}
