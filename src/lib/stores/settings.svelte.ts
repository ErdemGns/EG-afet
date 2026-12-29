// Görünüm ayarları: tema, dil, boyut ve renk şablonu (yerel depolamada saklanır).

import { applyTheme, type Mode, type SizeId, type TemplateId } from '$lib/themes/themes';
import { i18n, systemLang, type Lang } from '$lib/i18n/index.svelte';

export type ThemePref = 'system' | 'light' | 'dark';
export type LangPref = 'system' | 'tr' | 'en';

interface Prefs {
  theme: ThemePref;
  lang: LangPref;
  size: SizeId;
  template: TemplateId;
}

const KEY = 'egacil.prefs.v1';

const DEFAULT_PREFS: Prefs = { theme: 'system', lang: 'system', size: 'medium', template: 'gece' };

function load(): Prefs {
  try {
    const raw = localStorage.getItem(KEY);
    if (raw) return { ...DEFAULT_PREFS, ...JSON.parse(raw) };
  } catch {
    /* yok say */
  }
  return { ...DEFAULT_PREFS };
}

export const prefs = $state<Prefs>(load());
export const ui = $state({ systemDark: true });

export function effectiveMode(p: Prefs = prefs, systemDark = ui.systemDark): Mode {
  return p.theme === 'system' ? (systemDark ? 'dark' : 'light') : p.theme;
}

function effectiveLang(p: Prefs = prefs): Lang {
  return p.lang === 'system' ? systemLang() : p.lang;
}

export function apply() {
  i18n.lang = effectiveLang();
  document.documentElement.lang = i18n.lang;
  applyTheme(prefs.template, effectiveMode(), prefs.size);
}

export function save() {
  try {
    localStorage.setItem(KEY, JSON.stringify(prefs));
  } catch {
    /* yok say */
  }
  apply();
}

export function initSettings() {
  const mq = window.matchMedia('(prefers-color-scheme: dark)');
  ui.systemDark = mq.matches;
  mq.addEventListener('change', (e) => {
    ui.systemDark = e.matches;
    apply();
  });
  window.addEventListener('languagechange', apply);
  apply();
}
