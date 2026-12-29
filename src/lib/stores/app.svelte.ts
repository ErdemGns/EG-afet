// Uygulama durumu: aktif bölüm (Dünya/Türkiye), her bölümün kendi açık sayfası,
// harita konumu ve aramaları; görev listesi; çevrim içi durumu.

import { call, on, tryCall } from '$lib/api';

export type Section = 'dunya' | 'turkiye';
export type Page =
  | 'dashboard'
  | 'library'
  | 'map'
  | 'assistant'
  | 'tools'
  | 'assembly'
  | 'health'
  | 'quakes'
  | 'guide'
  | 'vault'
  | 'packages'
  | 'settings';

export interface Source {
  n: number;
  kind: string;
  title: string;
  location: string;
  passage: string;
  reference: Record<string, unknown>;
}

export interface SectionState {
  page: Page;
  prevPage: Page;
  map: { center: [number, number]; zoom: number; layers: Record<string, boolean>; query: string; focus?: boolean };
  library: { query: string; tab: string; readerTabs: { id: string; book: string; path: string; title: string }[]; activeTab: string | null };
  tools: { tool: string };
  assembly: { il: string; ilce: string; mahalle: string; q: string };
  health: { cats: string[]; il: string; q: string };
  packages: { tab: Section };
  guide: { topic: string; q: string };
}

function sectionDefaults(s: Section): SectionState {
  return {
    page: 'dashboard',
    prevPage: 'dashboard',
    map: {
      center: s === 'turkiye' ? [35.2, 39.0] : [15, 25],
      zoom: s === 'turkiye' ? 5.2 : 1.6,
      layers: { assembly: true, hospital: true, pharmacy: false, blood: true, faults: s === 'turkiye', quakes: true, markers: true, shelters: false },
      query: ''
    },
    library: { query: '', tab: 'zim', readerTabs: [], activeTab: null },
    tools: { tool: 'bag' },
    assembly: { il: '', ilce: '', mahalle: '', q: '' },
    health: { cats: ['hospital', 'pharmacy', 'blood'], il: '', q: '' },
    packages: { tab: s },
    guide: { topic: '', q: '' }
  };
}

export const app = $state({
  section: 'turkiye' as Section,
  sections: { dunya: sectionDefaults('dunya'), turkiye: sectionDefaults('turkiye') } as Record<Section, SectionState>,
  online: typeof navigator !== 'undefined' ? navigator.onLine : true,
  info: null as null | { version: string; os: string; arch: string; data_dir: string | null; db_ready: boolean; config: Config },
  tasks: [] as TaskInfo[],
  installedVersion: 0,
  flash: null as null | { mode: 'light' | 'sos' | 'morse'; text?: string }
});

export interface Config {
  data_dir: string | null;
  ai_model: string | null;
  ai_ctx: number;
  ai_gpu: boolean;
  ai_include_vault: boolean;
  ai_include_zim: boolean;
  map_mirrors: string[];
  extra_hosts: string[];
  max_concurrent: number;
}

export interface TaskInfo {
  id: string;
  label: string;
  section: string;
  package_id: string | null;
  kind: string;
  state: 'queued' | 'running' | 'paused' | 'verifying' | 'done' | 'error' | 'canceled';
  downloaded: number;
  total: number;
  speed: number;
  message: string | null;
  error: string | null;
}

export function ss(): SectionState {
  return app.sections[app.section];
}

export function go(page: Page) {
  const s = ss();
  if (s.page !== page) {
    s.prevPage = s.page === 'settings' ? s.prevPage : s.page;
    s.page = page;
  }
}

export function back() {
  const s = ss();
  s.page = s.prevPage && s.prevPage !== 'settings' ? s.prevPage : 'dashboard';
}

export function setSection(s: Section) {
  app.section = s;
  try {
    localStorage.setItem('egacil.section', s);
  } catch {
    /* yok say */
  }
  // Türkiye'ye özel sayfa Dünya bölümünde açık kalmasın
  const cur = app.sections[s];
  if (s === 'dunya' && ['assembly', 'health', 'quakes', 'guide'].includes(cur.page)) cur.page = 'dashboard';
}

export async function refreshInfo() {
  app.info = await tryCall('app_info', undefined, null);
}

export async function initApp() {
  try {
    const saved = localStorage.getItem('egacil.section');
    if (saved === 'dunya' || saved === 'turkiye') app.section = saved;
  } catch {
    /* yok say */
  }
  window.addEventListener('online', () => (app.online = true));
  window.addEventListener('offline', () => (app.online = false));
  await refreshInfo();
  await on<TaskInfo>('task', (t) => {
    const i = app.tasks.findIndex((x) => x.id === t.id);
    if (i >= 0) app.tasks[i] = t;
    else app.tasks.push(t);
  });
  // Görev listesi toptan değişti (veri klasörü değişimi, eski kayıtların temizlenmesi)
  await on('tasks-changed', loadTasks);
  await on<string>('installed-changed', () => {
    app.installedVersion++;
  });
  await loadTasks();
}

export async function loadTasks() {
  app.tasks = await tryCall<TaskInfo[]>('tasks_list', undefined, app.tasks);
}

// Yazmalar sıraya konur: arka uç komutları eşzamanlı çalıştığı için aynı anahtara art arda
// yapılan iki yazmadan eskisi sonra bitip yenisini ezmesin. Okumalar bekleyen yazmaları bekler.
let kvQueue: Promise<unknown> = Promise.resolve();

export async function kvGet<T>(key: string, fallback: T): Promise<T> {
  await kvQueue;
  try {
    const v = await call<T | null>('kv_get', { key });
    if (v != null) return v;
  } catch {
    /* veri klasörü yoksa yerel depolamaya düş */
  }
  try {
    const raw = localStorage.getItem('egacil.kv.' + key);
    if (raw) return JSON.parse(raw) as T;
  } catch {
    /* yok say */
  }
  return fallback;
}

export async function kvSet(key: string, value: unknown) {
  const raw = JSON.stringify(value ?? null);
  try {
    localStorage.setItem('egacil.kv.' + key, raw);
  } catch {
    /* yok say */
  }
  // değer çağrı anındaki hâliyle yazılır (sıra beklerken değişmiş olabilir)
  const job = kvQueue.then(() => call('kv_set', { key, value: JSON.parse(raw) })).catch(() => {
    /* veri klasörü yoksa yerel depolama yeterli */
  });
  kvQueue = job;
  await job;
}

/** Kütüphane okuyucusuna sekme ekler; aynı sayfa zaten açıksa o sekmeye geçer. En fazla 8 sekme tutulur. */
export function addReaderTab(book: string, path: string, title: string) {
  const lib = ss().library;
  let tb = lib.readerTabs.find((x) => x.book === book && x.path === path);
  if (tb) tb.title = title;
  else {
    tb = { id: uid(), book, path, title };
    lib.readerTabs.push(tb);
    if (lib.readerTabs.length > 8) lib.readerTabs.shift();
  }
  lib.activeTab = tb.id;
}

export function activeTasks(): TaskInfo[] {
  return app.tasks.filter((t) => ['queued', 'running', 'verifying', 'paused'].includes(t.state));
}

export function uid(): string {
  return Date.now().toString(36) + Math.random().toString(36).slice(2, 7);
}
