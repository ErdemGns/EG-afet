// Uluslararası Mors alfabesi (ITU-R M.1677-1) + Türkçe harfler.
// Türkçe özel harfler için yaygın kullanılan kodlar eklenmiştir;
// karşı tarafın bilmeyebileceği durumlar için sadeleştirme seçeneği vardır.

export const MORSE: Record<string, string> = {
  A: '.-', B: '-...', C: '-.-.', D: '-..', E: '.', F: '..-.', G: '--.', H: '....', I: '..', J: '.---',
  K: '-.-', L: '.-..', M: '--', N: '-.', O: '---', P: '.--.', Q: '--.-', R: '.-.', S: '...', T: '-',
  U: '..-', V: '...-', W: '.--', X: '-..-', Y: '-.--', Z: '--..',
  '0': '-----', '1': '.----', '2': '..---', '3': '...--', '4': '....-', '5': '.....', '6': '-....', '7': '--...', '8': '---..', '9': '----.',
  '.': '.-.-.-', ',': '--..--', '?': '..--..', "'": '.----.', '!': '-.-.--', '/': '-..-.', '(': '-.--.', ')': '-.--.-', '&': '.-...',
  ':': '---...', ';': '-.-.-.', '=': '-...-', '+': '.-.-.', '-': '-....-', '_': '..--.-', '"': '.-..-.', '$': '...-..-', '@': '.--.-.',
  Ç: '-.-..', Ğ: '--.-.', İ: '.-..-', Ö: '---.', Ş: '.--..', Ü: '..--'
};

const PLAIN: Record<string, string> = { Ç: 'C', Ğ: 'G', İ: 'I', I: 'I', Ö: 'O', Ş: 'S', Ü: 'U' };
const REVERSE: Record<string, string> = Object.fromEntries(Object.entries(MORSE).map(([k, v]) => [v, k]));

function upper(s: string): string {
  return s.toLocaleUpperCase('tr');
}

/** Metni Mors koduna çevirir. Harfler boşluk, kelimeler " / " ile ayrılır. */
export function encode(text: string, plainTurkish = false): string {
  return upper(text)
    .replace(/ı/g, 'I')
    .split(/\s+/)
    .filter(Boolean)
    .map((w) =>
      [...w]
        .map((ch) => {
          const c = plainTurkish && PLAIN[ch] ? PLAIN[ch] : ch;
          return MORSE[c] ?? '';
        })
        .filter(Boolean)
        .join(' ')
    )
    .filter(Boolean)
    .join(' / ');
}

/** Mors kodunu metne çevirir. Nokta için . veya ·, çizgi için - veya – kabul edilir. */
export function decode(code: string): string {
  return code
    .replace(/[·•]/g, '.')
    .replace(/[–—_]/g, '-')
    .trim()
    .split(/\s*(?:\/|\|)\s*|\s{3,}/)
    .map((w) =>
      w
        .trim()
        .split(/\s+/)
        .map((c) => REVERSE[c] ?? (c ? '�' : ''))
        .join('')
    )
    .join(' ');
}

/**
 * Işık/ses için zamanlama dizisi: [açık mı, birim sayısı].
 * Nokta=1, çizgi=3, harf içi boşluk=1, harfler arası=3, kelimeler arası=7 birim.
 */
export function timeline(code: string): [boolean, number][] {
  const out: [boolean, number][] = [];
  const words = code.split(' / ');
  words.forEach((w, wi) => {
    const letters = w.split(' ');
    letters.forEach((l, li) => {
      [...l].forEach((s, si) => {
        out.push([true, s === '-' ? 3 : 1]);
        if (si < l.length - 1) out.push([false, 1]);
      });
      if (li < letters.length - 1) out.push([false, 3]);
    });
    if (wi < words.length - 1) out.push([false, 7]);
  });
  return out;
}

/** SOS: ... --- ... (tek işaret, harf arası boşluksuz geleneksel biçim) */
export const SOS = '... --- ...';

/** PARIS standardına göre WPM → birim süresi (ms) */
export function unitMs(wpm: number): number {
  return 1200 / Math.max(1, wpm);
}
