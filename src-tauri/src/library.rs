//! Türkçe afet kütüphanesi (İmece mantığı): belgeleri SQLite FTS5'te tek
//! indekste toplar, Türkçe karakterlere duyarlı çevrimdışı tam metin arama yapar.

use crate::textnorm::{content_tokens, fold, fts_query, snippet};
use anyhow::{anyhow, Result};
use include_dir::{include_dir, Dir};
use rusqlite::{params, Connection};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::path::Path;

pub static CONTENT: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../content");

#[derive(Debug, Clone, Serialize)]
pub struct Hit {
    pub doc_id: i64,
    pub page_id: i64,
    pub title: String,
    pub heading: String,
    pub page: i64,
    pub source: String,
    pub lang: String,
    pub path: String,
    pub kind: String,
    pub snippet: String,
    pub score: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Doc {
    pub id: i64,
    pub source: String,
    pub lang: String,
    pub title: String,
    pub path: String,
    pub kind: String,
    pub publisher: Option<String>,
    pub pages: i64,
    pub added_at: String,
}

pub struct NewPage {
    pub page: i64,
    pub heading: String,
    pub body: String,
}

/// Belgeyi (varsa öncekini silerek) indeksler.
#[allow(clippy::too_many_arguments)]
pub fn index_doc(
    conn: &Connection,
    source: &str,
    lang: &str,
    title: &str,
    path: &str,
    kind: &str,
    publisher: Option<&str>,
    pages: &[NewPage],
) -> Result<i64> {
    let tx = conn.unchecked_transaction()?;
    if let Ok(old) = tx.query_row("SELECT id FROM lib_docs WHERE source=?1 AND path=?2", params![source, path], |r| r.get::<_, i64>(0)) {
        remove_doc_tx(&tx, old)?;
    }
    tx.execute(
        "INSERT INTO lib_docs(source, lang, title, path, kind, publisher, added_at) VALUES(?1,?2,?3,?4,?5,?6,?7)",
        params![source, lang, title, path, kind, publisher, crate::db::now()],
    )?;
    let doc_id = tx.last_insert_rowid();
    {
        let mut ins_page = tx.prepare("INSERT INTO lib_pages(doc_id, page, heading, body) VALUES(?1,?2,?3,?4)")?;
        let mut ins_fts = tx.prepare("INSERT INTO lib_fts(rowid, heading, body) VALUES(?1,?2,?3)")?;
        for p in pages {
            if p.body.trim().is_empty() {
                continue;
            }
            ins_page.execute(params![doc_id, p.page, p.heading, p.body])?;
            let pid = tx.last_insert_rowid();
            ins_fts.execute(params![pid, fold(&format!("{} {}", title, p.heading)), fold(&p.body)])?;
        }
    }
    tx.commit()?;
    Ok(doc_id)
}

fn remove_doc_tx(conn: &Connection, doc_id: i64) -> Result<()> {
    conn.execute("DELETE FROM lib_fts WHERE rowid IN (SELECT id FROM lib_pages WHERE doc_id=?1)", params![doc_id])?;
    conn.execute("DELETE FROM lib_pages WHERE doc_id=?1", params![doc_id])?;
    conn.execute("DELETE FROM lib_docs WHERE id=?1", params![doc_id])?;
    Ok(())
}

pub fn remove_doc(conn: &Connection, doc_id: i64) -> Result<()> {
    let tx = conn.unchecked_transaction()?;
    remove_doc_tx(&tx, doc_id)?;
    tx.commit()?;
    Ok(())
}

/// Tam metin arama. `langs` boşsa tüm diller. `sources` boşsa tüm kaynaklar.
pub fn search(conn: &Connection, query: &str, langs: &[String], sources: &[String], any: bool, limit: usize) -> Result<Vec<Hit>> {
    let terms = content_tokens(query);
    let Some(q) = fts_query(&terms, !any) else { return Ok(vec![]) };
    let mut stmt = conn.prepare(
        "SELECT p.id, p.doc_id, d.title, p.heading, p.page, d.source, d.lang, d.path, d.kind, p.body, bm25(lib_fts, 4.0, 1.0) AS s
         FROM lib_fts JOIN lib_pages p ON p.id = lib_fts.rowid JOIN lib_docs d ON d.id = p.doc_id
         WHERE lib_fts MATCH ?1
           AND (json_array_length(?3) = 0 OR d.lang IN (SELECT value FROM json_each(?3)))
           AND (json_array_length(?4) = 0 OR d.source IN (SELECT value FROM json_each(?4)))
         ORDER BY s LIMIT ?2",
    )?;
    let rows = stmt.query_map(params![q, limit as i64, serde_json::to_string(langs)?, serde_json::to_string(sources)?], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, i64>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, i64>(4)?,
            r.get::<_, String>(5)?,
            r.get::<_, String>(6)?,
            r.get::<_, String>(7)?,
            r.get::<_, String>(8)?,
            r.get::<_, String>(9)?,
            r.get::<_, f64>(10)?,
        ))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (page_id, doc_id, title, heading, page, source, lang, path, kind, body, s) = row?;
        out.push(Hit { doc_id, page_id, title, heading, page, source, lang, path, kind, snippet: snippet(&body, &terms, 260), score: -s });
    }
    Ok(out)
}

pub fn list_docs(conn: &Connection) -> Result<Vec<Doc>> {
    let mut stmt = conn.prepare(
        "SELECT d.id, d.source, d.lang, d.title, d.path, d.kind, d.publisher, d.added_at, (SELECT COUNT(*) FROM lib_pages p WHERE p.doc_id=d.id)
         FROM lib_docs d ORDER BY d.source, d.title",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(Doc {
            id: r.get(0)?,
            source: r.get(1)?,
            lang: r.get(2)?,
            title: r.get(3)?,
            path: r.get(4)?,
            kind: r.get(5)?,
            publisher: r.get(6)?,
            added_at: r.get(7)?,
            pages: r.get(8)?,
        })
    })?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

#[derive(Serialize)]
pub struct PageText {
    pub doc_id: i64,
    pub title: String,
    pub page: i64,
    pub heading: String,
    pub body: String,
    pub pages: Vec<(i64, String)>,
}

pub fn get_page(conn: &Connection, doc_id: i64, page: i64) -> Result<PageText> {
    let title: String = conn.query_row("SELECT title FROM lib_docs WHERE id=?1", params![doc_id], |r| r.get(0))?;
    // Metinsiz (yalnızca resim) PDF sayfaları kaydedilmez; istenen sayfa yoksa en yakını açılır
    let (page, heading, body): (i64, String, String) = conn.query_row(
        "SELECT page, heading, body FROM lib_pages WHERE doc_id=?1 ORDER BY ABS(page - ?2), page LIMIT 1",
        params![doc_id, page],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    let mut stmt = conn.prepare("SELECT page, heading FROM lib_pages WHERE doc_id=?1 ORDER BY page")?;
    let pages = stmt.query_map(params![doc_id], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(PageText { doc_id, title, page, heading, body, pages })
}

/// Markdown/metni başlıklara ve ~1800 karakterlik parçalara böler.
pub fn split_text(text: &str, default_heading: &str) -> Vec<NewPage> {
    let mut pages = Vec::new();
    let mut heading = default_heading.to_string();
    let mut buf = String::new();
    let mut n = 1;
    let flush = |heading: &str, buf: &mut String, pages: &mut Vec<NewPage>, n: &mut i64| {
        if !buf.trim().is_empty() {
            pages.push(NewPage { page: *n, heading: heading.to_string(), body: buf.trim().to_string() });
            *n += 1;
        }
        buf.clear();
    };
    for line in text.lines() {
        let t = line.trim_start();
        if t.starts_with("## ") || t.starts_with("# ") {
            flush(&heading, &mut buf, &mut pages, &mut n);
            heading = t.trim_start_matches('#').trim().to_string();
            continue;
        }
        buf.push_str(line);
        buf.push('\n');
        if buf.len() > 1800 && line.trim().is_empty() {
            flush(&heading, &mut buf, &mut pages, &mut n);
        }
    }
    flush(&heading, &mut buf, &mut pages, &mut n);
    pages
}

fn md_title(text: &str, fallback: &str) -> String {
    text.lines()
        .find(|l| l.starts_with("# "))
        .map(|l| l.trim_start_matches('#').trim().to_string())
        .unwrap_or_else(|| fallback.to_string())
}

/// Uygulamaya gömülü hayatta kalma rehberini indeksler (içerik değiştiyse).
pub fn index_bundled_guide(conn: &Connection) -> Result<()> {
    let mut hasher = Sha256::new();
    let mut files = Vec::new();
    for lang in ["tr", "en"] {
        if let Some(dir) = CONTENT.get_dir(lang) {
            for f in dir.files() {
                if f.path().extension().and_then(|e| e.to_str()) == Some("md") {
                    hasher.update(f.path().to_string_lossy().as_bytes());
                    hasher.update(f.contents());
                    files.push((lang, f));
                }
            }
        }
    }
    let digest = hex::encode(hasher.finalize());
    if crate::db::kv_get(conn, "guide_index")?.as_deref() == Some(digest.as_str()) {
        return Ok(());
    }
    // Önceki sürümde olup kaldırılan rehber sayfaları da temizlensin
    let old: Vec<i64> = conn.prepare("SELECT id FROM lib_docs WHERE source='guide'")?.query_map([], |r| r.get(0))?.collect::<std::result::Result<_, _>>()?;
    for id in old {
        remove_doc(conn, id)?;
    }
    for (lang, f) in files {
        let text = f.contents_utf8().ok_or_else(|| anyhow!("utf8"))?;
        let stem = f.path().file_stem().and_then(|s| s.to_str()).unwrap_or("guide");
        let title = md_title(text, stem);
        let pages = split_text(text, &title);
        let path = f.path().to_string_lossy().replace('\\', "/");
        index_doc(conn, "guide", lang, &title, &path, "md", Some("EG AFET"), &pages)?;
    }
    crate::db::kv_set(conn, "guide_index", &digest)?;
    Ok(())
}

/// Bir dosyayı (PDF, Markdown, metin) metne ve sayfalara dönüştürür.
pub fn extract_pages(path: &Path) -> Result<(String, Vec<NewPage>)> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Belge").to_string();
    match ext.as_str() {
        "pdf" => {
            let bytes = std::fs::read(path)?;
            let pages = extract_pdf_pages(&bytes)?;
            Ok((stem.clone(), pages))
        }
        "md" | "markdown" => {
            let text = decode_text(&std::fs::read(path)?);
            let title = md_title(&text, &stem);
            Ok((title.clone(), split_text(&text, &title)))
        }
        "txt" | "text" => {
            let bytes = std::fs::read(path)?;
            let text = decode_text(&bytes);
            Ok((stem.clone(), split_text(&text, &stem)))
        }
        other => Err(anyhow!("Desteklenmeyen dosya türü: {other}")),
    }
}

pub fn extract_pdf_pages(bytes: &[u8]) -> Result<Vec<NewPage>> {
    let texts = std::panic::catch_unwind(|| pdf_extract::extract_text_from_mem_by_pages(bytes))
        .map_err(|_| anyhow!("PDF çözümlenemedi"))?
        .map_err(|e| anyhow!("PDF okunamadı: {e}"))?;
    Ok(texts
        .into_iter()
        .enumerate()
        .map(|(i, t)| NewPage { page: i as i64 + 1, heading: format!("Sayfa {}", i + 1), body: normalize_ws(&t) })
        .filter(|p| !p.body.is_empty())
        .collect())
}

fn normalize_ws(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut blank = 0;
    for line in s.lines() {
        let l = line.split_whitespace().collect::<Vec<_>>().join(" ");
        if l.is_empty() {
            blank += 1;
            if blank == 1 {
                out.push('\n');
            }
        } else {
            blank = 0;
            out.push_str(&l);
            out.push('\n');
        }
    }
    out.trim().to_string()
}

/// UTF-8 değilse Windows-1254 (Türkçe) olarak çözer.
pub fn decode_text(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => s.trim_start_matches('\u{feff}').to_string(),
        Err(_) => encoding_rs::WINDOWS_1254.decode(bytes).0.into_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(conn: &Connection) {
        let pages = vec![
            NewPage { page: 1, heading: "Afet Çantası".into(), body: "Afet çantasında su, düdük, el feneri ve IŞIK çubuğu bulunmalıdır.".into() },
            NewPage { page: 2, heading: "Deprem Anında".into(), body: "Çök, kapan, tutun. Asansör kullanmayın. Iğdır ve İzmir'de tatbikat yapıldı.".into() },
        ];
        index_doc(conn, "library_tr", "tr", "AFAD Afet Bilinci", "afad.pdf", "pdf", Some("AFAD"), &pages).unwrap();
        let en = vec![NewPage { page: 1, heading: "Water".into(), body: "Store at least one gallon of water per person per day.".into() }];
        index_doc(conn, "guide", "en", "Water", "en/water.md", "md", None, &en).unwrap();
    }

    #[test]
    fn turkish_search_folds_characters() {
        let conn = crate::db::open_memory().unwrap();
        sample(&conn);
        // ı/i, ş/s, ç/c farkı olmadan bulmalı
        let h = search(&conn, "isik", &[], &[], false, 10).unwrap();
        assert_eq!(h.len(), 1);
        assert!(h[0].snippet.contains("<mark>IŞIK</mark>"), "{}", h[0].snippet);
        let h = search(&conn, "CANTA", &[], &[], false, 10).unwrap();
        assert_eq!(h[0].page, 1);
        let h = search(&conn, "igdir izmir", &[], &[], false, 10).unwrap();
        assert_eq!(h[0].page, 2);
        assert!(h[0].snippet.contains("<mark>Iğdır</mark>"));
        let h = search(&conn, "ığdır", &[], &[], false, 10).unwrap();
        assert_eq!(h.len(), 1);
    }

    #[test]
    fn search_filters_language_and_any_mode() {
        let conn = crate::db::open_memory().unwrap();
        sample(&conn);
        assert!(search(&conn, "water", &["tr".into()], &[], false, 10).unwrap().is_empty());
        assert_eq!(search(&conn, "water", &["en".into()], &[], false, 10).unwrap().len(), 1);
        // AND modunda iki ayrı sayfadaki kelimeler eşleşmez, OR modunda eşleşir
        assert!(search(&conn, "düdük asansör", &[], &[], false, 10).unwrap().is_empty());
        assert_eq!(search(&conn, "düdük asansör", &[], &[], true, 10).unwrap().len(), 2);
    }

    #[test]
    fn reindex_replaces_and_remove_works() {
        let conn = crate::db::open_memory().unwrap();
        sample(&conn);
        sample(&conn);
        assert_eq!(list_docs(&conn).unwrap().len(), 2);
        let id = list_docs(&conn).unwrap().into_iter().find(|d| d.source == "library_tr").unwrap().id;
        remove_doc(&conn, id).unwrap();
        assert!(search(&conn, "isik", &[], &[], false, 10).unwrap().is_empty());
    }

    #[test]
    fn split_markdown_by_heading() {
        let p = split_text("# Başlık\nGiriş\n## Su\nSu bul\n## Ateş\nAteş yak", "x");
        assert_eq!(p.len(), 3);
        assert_eq!(p[1].heading, "Su");
    }

    #[test]
    fn decodes_windows_1254() {
        let (bytes, _, _) = encoding_rs::WINDOWS_1254.encode("Işık şişe");
        assert_eq!(decode_text(&bytes), "Işık şişe");
    }
}
