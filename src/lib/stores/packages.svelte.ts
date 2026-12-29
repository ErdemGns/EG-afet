// Paket kataloğu ve kurulu içerikler için ortak durum. Paket Yöneticisi ile
// sayfa içi indirme panelleri aynı veriyi ve aynı işlemleri kullanır.

import { call } from '$lib/api';
import { app, loadTasks, type Section, type TaskInfo } from '$lib/stores/app.svelte';
import { toast } from '$lib/stores/toast.svelte';
import { t, bt, fmtBytes } from '$lib/i18n/index.svelte';

export interface Pkg {
  id: string;
  kind: 'tool' | 'map' | 'dataset' | 'zim';
  title: { tr: string; en: string };
  description: { tr: string; en: string };
  source: string;
  license: string;
  version: string;
  size: number;
  size_estimated?: boolean;
  profiles: string[];
}
export interface Installed {
  id: string;
  section: string;
  kind: string;
  title: string;
  version: string | null;
  size: number;
  installed_at: string;
}
interface Entry {
  catalog: { profiles: { id: string; title: { tr: string; en: string }; approx: string }[]; packages: Pkg[] } | null;
  installed: Installed[];
  version: number;
  error: string;
}

const cache = $state<Record<Section, Entry>>({
  dunya: { catalog: null, installed: [], version: -1, error: '' },
  turkiye: { catalog: null, installed: [], version: -1, error: '' }
});
// Reaktif olmayan yükleme bayrakları ($derived içinde durum değiştirmemek için)
const pending: Record<string, boolean> = {};

async function load(section: Section) {
  const v = app.installedVersion;
  const e = cache[section];
  try {
    const r = await call<any>('catalog_get', { section });
    e.catalog = r.catalog;
    e.installed = r.installed;
    e.error = '';
  } catch (err) {
    e.error = (err as Error).message;
  }
  e.version = v;
  pending[section] = false;
}

/** Bölümün kataloğunu döndürür; kurulum değiştiğinde (installed-changed) arka planda yeniler.
 *  $derived içinde güvenle çağrılabilir: yükleme bir mikro göreve ertelenir. */
export function catalogOf(section: Section): Entry {
  const e = cache[section];
  if (e.version !== app.installedVersion && !pending[section]) {
    pending[section] = true;
    queueMicrotask(() => load(section));
  }
  return e;
}

const ACTIVE = ['queued', 'running', 'verifying', 'paused', 'error'];

export function taskFor(id: string): TaskInfo | undefined {
  // En son eklenen görev geçerlidir
  for (let i = app.tasks.length - 1; i >= 0; i--) {
    const x = app.tasks[i];
    if (x.package_id === id && ACTIVE.includes(x.state)) return x;
  }
  return undefined;
}

export function isInstalled(section: Section, id: string): boolean {
  return cache[section].installed.some((i) => i.id === id);
}

/** Paketleri kuyruğa ekler; sonucu bildirim olarak gösterir. */
export async function installPackages(ids: string[]): Promise<boolean> {
  if (!ids.length) return false;
  if (!app.online) {
    toast.warn(t('common.needs_internet'));
    return false;
  }
  try {
    const r = await call<any>('packages_install', { ids });
    for (const e of r.errors) toast.error(`${e.id}: ${bt(e.error)}`);
    if (r.tasks.length) toast.ok(t('pkg.started', { n: r.tasks.length }));
    return r.tasks.length > 0;
  } catch (e) {
    toast.error(e);
    return false;
  }
}

export async function removePackage(id: string): Promise<void> {
  if (!confirm(t('pkg.confirm_remove'))) return;
  try {
    await call('package_remove', { id });
    toast.ok(t('pkg.removed'));
    app.installedVersion++;
  } catch (e) {
    toast.error(e);
  }
}

/** Görev ilerlemesinin okunur metni: indirmelerde bayt ve hız, il il işlerde "12 / 81 il". */
export function progressText(tk: TaskInfo): string {
  if (tk.kind === 'download' || tk.kind === 'ai_model') {
    const sz = `${fmtBytes(tk.downloaded)} / ${tk.total ? fmtBytes(tk.total) : '?'}`;
    return tk.speed > 0 && tk.state === 'running' ? `${sz} · ${fmtBytes(tk.speed)}/s` : sz;
  }
  if (tk.kind === 'import' && tk.total > 1) return t('tasks.provinces_done', { n: tk.downloaded, total: tk.total });
  return tk.total ? Math.round((tk.downloaded / tk.total) * 100) + '%' : '';
}

export async function taskControl(id: string, action: 'pause' | 'resume' | 'cancel') {
  // Düğmeye basıldığı an arayüz güncellenir; arka uç olayı birkaç yüz ms içinde kesin durumu getirir.
  const tk = app.tasks.find((x) => x.id === id);
  if (tk) {
    tk.state = action === 'pause' ? 'paused' : action === 'cancel' ? 'canceled' : 'queued';
    if (action !== 'resume') tk.speed = 0;
    else tk.error = null;
  }
  try {
    await call('task_control', { id, action });
  } catch (e) {
    toast.error(e);
    await loadTasks(); // gerçek durum geri gelsin
  }
}
