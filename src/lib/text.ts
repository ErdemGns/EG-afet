// Türkçe duyarlı metin katlama (arama için): büyük/küçük harf ve aksan farkını kaldırır.
// Arka uçtaki textnorm::fold ile aynı kuralları izler.
const MAP: Record<string, string> = { ı: 'i', İ: 'i', I: 'i', ş: 's', Ş: 's', ğ: 'g', Ğ: 'g', ü: 'u', Ü: 'u', ö: 'o', Ö: 'o', ç: 'c', Ç: 'c', â: 'a', Â: 'a', î: 'i', Î: 'i', û: 'u', Û: 'u' };

export function foldTr(s: string): string {
  let out = '';
  for (const ch of s) {
    const m = MAP[ch];
    if (m) out += m;
    else out += ch.toLowerCase();
  }
  return out.normalize('NFD').replace(/[̀-ͯ]/g, '');
}

/** Yerel saate göre bugünün tarihi (YYYY-AA-GG). */
export function localDate(d = new Date()): string {
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
}
