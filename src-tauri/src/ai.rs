//! Kaynak gösteren yanıtlar için içerik toplama (RAG): Türkçe afet kütüphanesi, rehber,
//! kurulu ZIM içerikleri ve (izin verilirse) Belge Kasası. Model çalıştırma: `llm.rs`.

use crate::state::{st, Guard};
use crate::textnorm::{content_tokens, fold};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::AppHandle;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Source {
    pub n: usize,
    pub kind: String,
    pub title: String,
    pub location: String,
    pub passage: String,
    pub reference: Value,
}

/// Metinden soruyla en ilgili paragrafları seçer.
pub fn best_passage(text: &str, terms: &[String], max_chars: usize) -> String {
    let paras: Vec<&str> = text.split("\n").map(|p| p.trim()).filter(|p| p.len() > 1).collect();
    if paras.is_empty() {
        return String::new();
    }
    let mut scored: Vec<(usize, usize)> = paras.iter().enumerate().map(|(i, p)| (i, crate::textnorm::score(p, terms))).collect();
    scored.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut chosen: Vec<usize> = Vec::new();
    let mut len = 0;
    for (i, s) in scored {
        if s == 0 && !chosen.is_empty() {
            break;
        }
        let l = paras[i].chars().count();
        if len + l > max_chars && !chosen.is_empty() {
            continue;
        }
        chosen.push(i);
        len += l;
        if len >= max_chars {
            break;
        }
    }
    chosen.sort();
    let out = chosen.iter().map(|i| paras[*i]).collect::<Vec<_>>().join("\n");
    if out.chars().count() > max_chars {
        out.chars().take(max_chars).collect::<String>() + "…"
    } else {
        out
    }
}

pub struct AskOptions {
    pub section: String,
    pub lang: String,
    pub include_zim: bool,
    pub include_vault: bool,
}

/// Soruya göre kaynakları toplar.
pub async fn gather_sources(app: &AppHandle, question: &str, opt: &AskOptions) -> Vec<Source> {
    let terms = content_tokens(question);
    let mut out: Vec<Source> = Vec::new();
    let langs: Vec<String> = if opt.section == "turkiye" { vec!["tr".into()] } else if opt.lang == "tr" { vec!["en".into(), "tr".into()] } else { vec!["en".into()] };
    // 1) Türkçe afet kütüphanesi + hayatta kalma rehberi (FTS5)
    let hits = st(app)
        .try_db(|c| {
            let mut h = crate::library::search(c, question, &langs, &[], true, 5)?;
            if h.len() < 2 {
                h.extend(crate::library::search(c, question, &[], &[], true, 3)?.into_iter().filter(|x| !h.iter().any(|y| y.page_id == x.page_id)).collect::<Vec<_>>());
            }
            let mut v = Vec::new();
            for x in h.into_iter().take(5) {
                let body: String = c.query_row("SELECT body FROM lib_pages WHERE id=?1", [x.page_id], |r| r.get(0))?;
                v.push((x, body));
            }
            Ok(v)
        })
        .unwrap_or_default();
    for (h, body) in hits {
        out.push(Source {
            n: 0,
            kind: if h.source == "guide" { "guide".into() } else { "library".into() },
            title: h.title.clone(),
            location: if h.kind == "pdf" { format!("s. {}", h.page) } else { h.heading.clone() },
            passage: best_passage(&body, &terms, 1100),
            reference: json!({"doc_id": h.doc_id, "page": h.page}),
        });
    }
    // 2) Kurulu ZIM içerikleri (kiwix-serve tam metin araması)
    if opt.include_zim {
        let books: Vec<String> = {
            let s = crate::kiwix::scan_books(app);
            let want = if opt.section == "turkiye" { "tur" } else { "" };
            s.into_iter().filter(|b| want.is_empty() || b.lang.as_deref().map(|l| l.contains(want)).unwrap_or(b.id.contains("_tr_"))).map(|b| b.id).collect()
        };
        if !books.is_empty() {
            let q = terms.join(" ");
            if let Ok(hits) = crate::kiwix::search(app, &q, &books, 3).await {
                for h in hits.into_iter().take(3) {
                    if let Ok(a) = crate::kiwix::fetch_article(app, &h.path).await {
                        let text = crate::kiwix::html_to_text(&a.html);
                        out.push(Source {
                            n: 0,
                            kind: "zim".into(),
                            title: if h.title.is_empty() { a.title } else { h.title.clone() },
                            location: h.book_title.clone(),
                            passage: best_passage(&text, &terms, 1100),
                            reference: json!({"book": h.book, "path": h.path}),
                        });
                    }
                }
            }
        }
    }
    // 3) Belge Kasası (kasa açıksa ve kullanıcı izin verdiyse)
    if opt.include_vault {
        let texts = st(app).vault.guard().as_ref().map(|s| s.texts.clone()).unwrap_or_default();
        let mut scored: Vec<(usize, &(String, String))> = texts.iter().map(|t| (crate::textnorm::score(&t.1, &terms), t)).filter(|x| x.0 > 0).collect();
        scored.sort_by_key(|x| std::cmp::Reverse(x.0));
        for (_, (id, text)) in scored.into_iter().take(2) {
            let title = text.lines().next().unwrap_or("").to_string();
            out.push(Source { n: 0, kind: "vault".into(), title, location: String::new(), passage: best_passage(text, &terms, 900), reference: json!({"vault_id": id}) });
        }
    }
    let q_f = fold(question);
    out.retain(|s| !s.passage.trim().is_empty() || q_f.is_empty());
    // Sorudaki kelimelerle hiç örtüşmeyen sonuçlar (ör. ZIM tam metin aramasının uzak eşleşmeleri) atılır
    if !terms.is_empty() {
        out.retain(|s| crate::textnorm::score(&format!("{} {}", s.title, s.passage), &terms) > 0);
    }
    for (i, s) in out.iter_mut().enumerate() {
        s.n = i + 1;
    }
    out
}

/// Numaralı kaynakları ve soruyu tek kullanıcı mesajında birleştirir (sistem yönergesi: `llm::system_prompt`).
pub fn build_prompt(question: &str, sources: &[Source], lang: &str) -> String {
    let mut ctx = String::new();
    for s in sources {
        ctx.push_str(&format!("[{}] {}{}\n{}\n\n", s.n, s.title, if s.location.is_empty() { String::new() } else { format!(" — {}", s.location) }, s.passage));
    }
    if lang == "tr" {
        if sources.is_empty() {
            format!("KAYNAKLAR: (ilgili kaynak bulunamadı)\n\nSORU: {question}")
        } else {
            format!("KAYNAKLAR:\n{ctx}SORU: {question}")
        }
    } else if sources.is_empty() {
        format!("SOURCES: (no relevant sources found)\n\nQUESTION: {question}")
    } else {
        format!("SOURCES:\n{ctx}QUESTION: {question}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passage_prefers_relevant_paragraphs() {
        let text = "Giriş paragrafı.\nSu arıtma için suyu en az 1 dakika kaynatın.\nAteş yakma konusu.\nKlor tableti ile su arıtma da mümkündür.";
        let p = best_passage(text, &content_tokens("su nasıl arıtılır"), 500);
        assert!(p.contains("kaynatın") && p.contains("Klor"));
        assert!(!p.contains("Ateş"));
    }

    #[test]
    fn prompt_has_numbered_sources() {
        let s = vec![Source { n: 1, kind: "guide".into(), title: "Su".into(), location: "Arıtma".into(), passage: "Kaynatın.".into(), reference: Value::Null }];
        let user = build_prompt("Su nasıl arıtılır?", &s, "tr");
        assert!(user.contains("[1] Su — Arıtma\nKaynatın."));
        assert!(user.ends_with("SORU: Su nasıl arıtılır?"));
    }
}
