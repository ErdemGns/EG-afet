import { describe, it, expect } from 'vitest';
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join } from 'node:path';
import tr from '../src/lib/i18n/tr.json';
import en from '../src/lib/i18n/en.json';
import { t, i18n, loc } from '../src/lib/i18n/index.svelte';

type J = Record<string, unknown>;
function leaves(o: unknown, p = ''): Map<string, string> {
  const m = new Map<string, string>();
  if (Array.isArray(o)) {
    m.set(p, `array:${o.length}`);
    o.forEach((v, i) => leaves(v, `${p}.${i}`).forEach((x, k) => m.set(k, x)));
  } else if (o && typeof o === 'object') {
    for (const [k, v] of Object.entries(o as J)) leaves(v, p ? `${p}.${k}` : k).forEach((x, kk) => m.set(kk, x));
  } else m.set(p, typeof o);
  return m;
}
function walk(dir: string, out: string[] = []): string[] {
  for (const f of readdirSync(dir)) {
    const p = join(dir, f);
    if (statSync(p).isDirectory()) walk(p, out);
    else if (/\.(svelte|ts)$/.test(f)) out.push(p);
  }
  return out;
}

describe('i18n', () => {
  it('tr ve en aynı anahtar yapısına sahip', () => {
    const a = leaves(tr);
    const b = leaves(en);
    expect([...a.keys()].filter((k) => !b.has(k))).toEqual([]);
    expect([...b.keys()].filter((k) => !a.has(k))).toEqual([]);
    for (const [k, v] of a) expect(b.get(k), k).toBe(v);
  });

  it('kodda kullanılan tüm sabit anahtarlar tanımlı', () => {
    const files = walk(join(process.cwd(), 'src'));
    const missing: string[] = [];
    const re = /\b(?:t|tv)\(\s*'([a-zA-Z0-9_.-]+)'/g;
    const keys = leaves(tr);
    for (const f of files) {
      const src = readFileSync(f, 'utf8');
      for (const m of src.matchAll(re)) {
        const k = m[1];
        if (k.endsWith('.') || k === 'a.b') continue;
        if (!keys.has(k) && ![...keys.keys()].some((x) => x.startsWith(k + '.'))) missing.push(`${f}: ${k}`);
      }
    }
    expect(missing).toEqual([]);
  });

  it('yer tutucular iki dilde aynı', () => {
    const a = leaves(tr);
    const get = (o: unknown, k: string) => k.split('.').reduce<unknown>((c, p) => (c as J)?.[p], o) as string;
    for (const [k, typ] of a) {
      if (typ !== 'string') continue;
      const vars = (s: string) => [...s.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort().join(',');
      expect(vars(get(en, k)), k).toBe(vars(get(tr, k)));
    }
  });

  it('t() değişkenleri yerleştirir ve dile göre seçer', () => {
    i18n.lang = 'tr';
    expect(t('pkg.started', { n: 3 })).toBe('3 indirme kuyruğa alındı.');
    i18n.lang = 'en';
    expect(t('pkg.started', { n: 3 })).toBe('3 downloads queued.');
    expect(t('yok.boyle.anahtar')).toBe('yok.boyle.anahtar');
    expect(loc({ tr: 'Su', en: 'Water' })).toBe('Water');
    i18n.lang = 'tr';
  });

  it('Ayarlar ve Hakkında metinleri şartnameyle birebir', () => {
    expect(tr.settings.appearance.subtitle).toBe('Tema, renk şablonu, dil ve yazı boyutu');
    expect(tr.about.title).toBe('EG AFET hakkında');
    expect(tr.ai.warning).toBe("Yapay zekâ hata yapabilir. Hayati durumlarda 112'yi arayın ve resmi kaynakları kontrol edin.");
    expect(Object.values(tr.settings.menu)).toEqual(['Görünüm', 'Veri ve Depolama', 'Yapay Zekâ', 'Yardım / hızlı başlangıç', 'Geri bildirim', 'Hakkında', 'Sorumluluk reddi']);
  });
});
