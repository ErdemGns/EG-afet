import tr from './tr.json';
import en from './en.json';

export type Lang = 'tr' | 'en';
type Dict = Record<string, unknown>;

const dicts: Record<Lang, Dict> = { tr, en };

export const i18n = $state({ lang: 'tr' as Lang });

/** Sistem dili Türkçe ise tr, değilse en */
export function systemLang(): Lang {
  const l = (typeof navigator !== 'undefined' && (navigator.languages?.[0] || navigator.language)) || 'en';
  return l.toLowerCase().startsWith('tr') ? 'tr' : 'en';
}

function lookup(d: Dict, key: string): unknown {
  let cur: unknown = d;
  for (const part of key.split('.')) {
    if (cur && typeof cur === 'object' && part in (cur as Dict)) cur = (cur as Dict)[part];
    else return undefined;
  }
  return cur;
}

/** Çeviri: t('a.b', {n: 3}) — {n} yer tutucuları değiştirilir. */
export function t(key: string, vars?: Record<string, string | number | undefined | null>): string {
  let v = lookup(dicts[i18n.lang], key);
  if (typeof v !== 'string') v = lookup(dicts.tr, key);
  if (typeof v !== 'string') return key;
  let s = v as string;
  if (vars) for (const [k, val] of Object.entries(vars)) s = s.split(`{${k}}`).join(val == null ? '' : String(val));
  return s;
}

/** Dizi/nesne döndüren anahtarlar için */
export function tv<T = unknown>(key: string): T {
  const v = lookup(dicts[i18n.lang], key) ?? lookup(dicts.tr, key);
  return v as T;
}

/** {tr: '', en: ''} biçimindeki veri alanlarını seçer */
export function loc(v: unknown): string {
  if (v == null) return '';
  if (typeof v === 'string') return v;
  const o = v as Record<string, string>;
  return o[i18n.lang] ?? o.tr ?? o.en ?? '';
}

export function fmtBytes(n: number | undefined | null): string {
  if (!n || n <= 0) return '0 B';
  const u = ['B', 'KB', 'MB', 'GB', 'TB'];
  let i = 0;
  let x = n;
  while (x >= 1024 && i < u.length - 1) {
    x /= 1024;
    i++;
  }
  return `${x.toLocaleString(i18n.lang === 'tr' ? 'tr-TR' : 'en-US', { maximumFractionDigits: x < 10 && i > 0 ? 1 : 0 })} ${u[i]}`;
}

export function fmtDate(iso: string | undefined | null, withTime = false): string {
  if (!iso) return '—';
  const d = new Date(iso);
  if (isNaN(d.getTime())) return iso;
  return d.toLocaleString(i18n.lang === 'tr' ? 'tr-TR' : 'en-GB', withTime ? { dateStyle: 'medium', timeStyle: 'short' } : { dateStyle: 'medium' });
}

export function fmtNum(n: number, digits = 1): string {
  return n.toLocaleString(i18n.lang === 'tr' ? 'tr-TR' : 'en-US', { maximumFractionDigits: digits });
}

import { backendText } from './backend';
/** Arka uçtan gelen (Türkçe) metni arayüz diline çevirir. */
export function bt(s: string | null | undefined): string {
  return backendText(s, i18n.lang);
}
