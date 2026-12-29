//! Türkçe karakterlere duyarlı metin katlama (folding) ve arama yardımcıları.
//!
//! Katlama karakter başına 1:1 yapılır; böylece katlanmış metindeki konumlar
//! özgün metindeki konumlarla birebir eşleşir ve vurgulu pasaj üretilebilir.

/// Tek bir karakteri aramaya uygun biçime katlar (ı/İ/I → i, ş → s, ğ → g ...).
pub fn fold_char(c: char) -> char {
    match c {
        'İ' | 'I' | 'ı' | 'i' | 'î' | 'Î' | 'ì' | 'í' | 'ï' => 'i',
        'Ş' | 'ş' => 's',
        'Ğ' | 'ğ' => 'g',
        'Ü' | 'ü' | 'û' | 'Û' | 'ù' | 'ú' => 'u',
        'Ö' | 'ö' | 'ô' | 'ò' | 'ó' => 'o',
        'Ç' | 'ç' => 'c',
        'Â' | 'â' | 'à' | 'á' | 'ä' | 'À' | 'Á' | 'Ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' => 'e',
        'ñ' | 'Ñ' => 'n',
        _ => {
            let mut l = c.to_lowercase();
            let first = l.next().unwrap_or(c);
            if l.next().is_some() {
                c
            } else {
                first
            }
        }
    }
}

/// Bir metni katlar.
pub fn fold(s: &str) -> String {
    s.chars().map(fold_char).collect()
}

// "su" bilerek yok: "şu" ile aynı katlanır ama içme suyu aramalarının ana kelimesidir.
const STOPWORDS: &[&str] = &[
    // Türkçe
    "ve", "ile", "bir", "bu", "da", "de", "mi", "mu", "ne", "icin", "gibi", "cok", "daha", "en", "ya",
    "veya", "ama", "ki", "o", "olan", "olarak", "nasil", "neden", "nedir", "hangi", "kadar", "sonra", "once",
    "her", "ben", "sen", "biz", "siz", "onlar", "var", "yok", "mudur", "midir", "yapmali", "yapilir",
    // English
    "the", "a", "an", "and", "or", "of", "to", "in", "on", "for", "is", "are", "be", "how", "what", "why",
    "when", "with", "do", "does", "i", "my", "we", "you", "it", "can", "should", "at", "by", "from", "as",
];

/// Arama sorgusunu katlanmış, anlamlı kelimelere böler.
pub fn tokens(q: &str) -> Vec<String> {
    let folded = fold(q);
    let mut out: Vec<String> = Vec::new();
    for t in folded.split(|c: char| !c.is_alphanumeric()) {
        if t.chars().count() < 2 {
            continue;
        }
        if !out.iter().any(|x| x == t) {
            out.push(t.to_string());
        }
    }
    out
}

/// Tokenlerden stopword'leri çıkarır (en az bir token kalmasını sağlar).
pub fn content_tokens(q: &str) -> Vec<String> {
    let all = tokens(q);
    let filtered: Vec<String> = all.iter().filter(|t| !STOPWORDS.contains(&t.as_str())).cloned().collect();
    if filtered.is_empty() {
        all
    } else {
        filtered
    }
}

/// FTS5 sorgusu üretir. `all` true ise tüm kelimeler (AND), değilse herhangi biri (OR).
/// Her kelime önek araması olarak kullanılır (ör. "canta"* → çantası).
pub fn fts_query(terms: &[String], all: bool) -> Option<String> {
    if terms.is_empty() {
        return None;
    }
    let parts: Vec<String> = terms.iter().map(|t| format!("\"{}\"*", t.replace('"', ""))).collect();
    Some(parts.join(if all { " AND " } else { " OR " }))
}

fn html_escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '&' => o.push_str("&amp;"),
            '"' => o.push_str("&quot;"),
            _ => o.push(c),
        }
    }
    o
}

/// Özgün metinden, terimlerin geçtiği yerin çevresinde HTML-güvenli ve
/// `<mark>` ile vurgulanmış bir pasaj üretir.
pub fn snippet(original: &str, terms: &[String], max_chars: usize) -> String {
    let chars: Vec<char> = original.chars().collect();
    let folded: Vec<char> = chars.iter().map(|c| fold_char(*c)).collect();
    let term_chars: Vec<Vec<char>> = terms.iter().map(|t| t.chars().collect()).filter(|t: &Vec<char>| !t.is_empty()).collect();

    let matches_at = |i: usize| -> Option<usize> {
        for t in &term_chars {
            if i + t.len() <= folded.len() && folded[i..i + t.len()] == t[..] {
                // kelime başında olmalı
                if i == 0 || !folded[i - 1].is_alphanumeric() {
                    return Some(t.len());
                }
            }
        }
        None
    };

    let mut first = None;
    for i in 0..folded.len() {
        if matches_at(i).is_some() {
            first = Some(i);
            break;
        }
    }
    let n = chars.len();
    let (start, end) = match first {
        Some(p) => {
            let s = p.saturating_sub(max_chars / 3);
            (s, (s + max_chars).min(n))
        }
        None => (0, max_chars.min(n)),
    };
    // kelime sınırına hizala
    let mut s = start;
    if s > 0 {
        while s < end && !chars[s - 1].is_whitespace() {
            s += 1;
        }
    }
    let mut out = String::new();
    if s > 0 {
        out.push('…');
    }
    let mut i = s;
    while i < end {
        if let Some(len) = matches_at(i) {
            let stop = (i + len).min(end);
            // eşleşmeyi kelime sonuna kadar uzat
            let mut j = stop;
            while j < end && chars[j].is_alphanumeric() {
                j += 1;
            }
            let seg: String = chars[i..j].iter().collect();
            out.push_str("<mark>");
            out.push_str(&html_escape(&seg));
            out.push_str("</mark>");
            i = j;
        } else {
            out.push_str(&html_escape(&chars[i].to_string()));
            i += 1;
        }
    }
    if end < n {
        out.push('…');
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Basit bir terim skorlaması (FTS dışı, ör. bellek içi kasa metinleri için).
/// Kelime başı eşleşmesi kullanılır; Türkçe ekler için uzun kelimelerin ilk
/// dört harfi (kaba kök) yeterli sayılır (ör. "arıtılır" ↔ "arıtma").
pub fn score(text: &str, terms: &[String]) -> usize {
    let f = fold(text);
    let stems: Vec<String> = terms.iter().map(|t| if t.chars().count() >= 5 { t.chars().take(4).collect() } else { t.clone() }).collect();
    f.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(|w| stems.iter().filter(|s| w.starts_with(s.as_str())).count()).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_turkish_letters() {
        assert_eq!(fold("IŞIK İzmir Ağrı Çanakkale Öğüt"), "isik izmir agri canakkale ogut");
        assert_eq!(fold("ığdır"), fold("IĞDIR"));
        assert_eq!(fold("ŞEHİR").chars().count(), "ŞEHİR".chars().count());
    }

    #[test]
    fn tokens_drop_stopwords() {
        let t = content_tokens("Deprem anında ne yapmalı ve nasıl korunmalı?");
        assert!(t.contains(&"deprem".to_string()));
        assert!(t.contains(&"aninda".to_string()));
        assert!(!t.contains(&"ve".to_string()));
        assert!(!t.contains(&"ne".to_string()));
    }

    #[test]
    fn water_is_a_content_word() {
        assert_eq!(content_tokens("su nasıl arıtılır"), vec!["su", "aritilir"]);
    }

    #[test]
    fn fts_query_prefix() {
        let q = fts_query(&["canta".into(), "su".into()], true).unwrap();
        assert_eq!(q, "\"canta\"* AND \"su\"*");
    }

    #[test]
    fn snippet_highlights_original_text() {
        let text = "Afet çantasında en az üç günlük SU ve gıda bulunmalıdır. Işık kaynağı da ekleyin.";
        let s = snippet(text, &tokens("canta isik"), 200);
        assert!(s.contains("<mark>çantasında</mark>"), "{s}");
        assert!(s.contains("<mark>Işık</mark>"), "{s}");
    }

    #[test]
    fn snippet_escapes_html() {
        let s = snippet("<b>deprem</b> & tsunami", &tokens("deprem"), 100);
        assert!(s.contains("&lt;b&gt;"));
        assert!(s.contains("<mark>deprem</mark>"));
    }
}
