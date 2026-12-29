// Tauri arka uç çağrıları. Tarayıcıda (geliştirme önizlemesi) çalışırken
// arka uç yoksa anlamlı bir hata döner; arayüz yine açılır.

import { invoke as tauriInvoke } from '@tauri-apps/api/core';
import { listen as tauriListen, type UnlistenFn } from '@tauri-apps/api/event';
import { toast } from '$lib/stores/toast.svelte';
import { t } from '$lib/i18n/index.svelte';

export const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

class BackendMissing extends Error {
  constructor() {
    super(t('app.backend_missing'));
  }
}

export async function call<T = unknown>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauri) throw new BackendMissing();
  try {
    return await tauriInvoke<T>(cmd, args);
  } catch (e) {
    throw new Error(typeof e === 'string' ? e : (e as Error)?.message ?? String(e));
  }
}

/** Hata vermeden çağır; başarısızlıkta varsayılan değer döner. */
export async function tryCall<T>(cmd: string, args: Record<string, unknown> | undefined, fallback: T): Promise<T> {
  try {
    return await call<T>(cmd, args);
  } catch {
    return fallback;
  }
}

export async function on<T>(event: string, cb: (payload: T) => void): Promise<UnlistenFn> {
  if (!isTauri) return () => {};
  return tauriListen<T>(event, (e) => cb(e.payload));
}

export async function pickFolder(title?: string): Promise<string | null> {
  if (!isTauri) return null;
  const { open } = await import('@tauri-apps/plugin-dialog');
  const r = await open({ directory: true, multiple: false, title });
  return typeof r === 'string' ? r : null;
}

export async function pickFiles(filters?: { name: string; extensions: string[] }[], multiple = true, defaultPath?: string): Promise<string[]> {
  if (!isTauri) return [];
  const { open } = await import('@tauri-apps/plugin-dialog');
  const r = await open({ multiple, directory: false, filters, defaultPath });
  if (!r) return [];
  return Array.isArray(r) ? r : [r];
}

export async function pickSave(defaultPath: string, filters?: { name: string; extensions: string[] }[]): Promise<string | null> {
  if (!isTauri) return null;
  const { save } = await import('@tauri-apps/plugin-dialog');
  return (await save({ defaultPath, filters })) ?? null;
}

/** Veri klasörünün bir alt klasörünün tam yolu (dosya seçme penceresinin açılacağı yer). */
export function dataSubdir(dataDir: string | null | undefined, sub: string): string | undefined {
  if (!dataDir) return undefined;
  const sep = dataDir.includes('\\') ? '\\' : '/';
  return dataDir.replace(/[\\/]+$/, '') + sep + sub;
}

/** Bağlantıyı sistem tarayıcısında (veya e-posta istemcisinde) açar. Açılabilecek adresler
 *  capabilities/default.json ile sınırlıdır; diğerleri panoya kopyalanır ve kullanıcıya bildirilir. */
export async function openExternal(url: string): Promise<void> {
  if (!isTauri) {
    window.open(url, '_blank', 'noopener');
    return;
  }
  try {
    const { openUrl } = await import('@tauri-apps/plugin-opener');
    await openUrl(url);
  } catch (e) {
    try {
      await navigator.clipboard.writeText(url);
      toast.info(t('common.link_copied', { url }));
    } catch {
      toast.error(e);
    }
  }
}

/** egmap:// protokolü tabanı (Windows'ta http://egmap.localhost) */
export function egmapBase(): string {
  const win = typeof navigator !== 'undefined' && /windows/i.test(navigator.userAgent);
  return win ? 'http://egmap.localhost/' : 'egmap://localhost/';
}
