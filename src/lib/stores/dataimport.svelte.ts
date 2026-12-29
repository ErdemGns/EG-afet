// Veri klasöründeki dosyaların (zim/, maps/, turkiye/, library_tr/) uygulamaya kaydı.
// Klasör seçilince, taşınınca ve uygulama açılınca kendiliğinden çalışır.

import { call } from '$lib/api';
import { app } from '$lib/stores/app.svelte';
import { toast } from '$lib/stores/toast.svelte';
import { t } from '$lib/i18n/index.svelte';

export type ImportKind = 'zim' | 'map' | 'pack' | 'library';

export interface Found {
  kind: ImportKind;
  file: string;
  path: string;
  id: string;
  title: string;
  section: string;
  version: string | null;
  size: number;
  registered: boolean;
}

export interface ImportSummary {
  zim: number;
  map: number;
  pack: number;
  library: number;
  errors: string[];
}

/** Alt klasör adları (Rust `scan::subdir_of` ile aynı) */
export const SUBDIR: Record<ImportKind, string> = { zim: 'zim', map: 'maps', pack: 'turkiye', library: 'library_tr' };

function summaryTotal(s: ImportSummary | null | undefined): number {
  return s ? s.zim + s.map + s.pack + s.library : 0;
}

/** "2 harita, 6 ZIM içeriği eklendi" */
function summaryText(s: ImportSummary): string {
  const parts: string[] = [];
  if (s.map) parts.push(t('import.n_map', { n: s.map }));
  if (s.zim) parts.push(t('import.n_zim', { n: s.zim }));
  if (s.pack) parts.push(t('import.n_pack', { n: s.pack }));
  if (s.library) parts.push(t('import.n_library', { n: s.library }));
  return parts.join(', ');
}

/** Bildirimle birlikte sonuç gösterir; `quiet` ise hiçbir şey bulunmadığında sessiz kalır. */
export function reportSummary(s: ImportSummary | null | undefined, quiet = false) {
  if (!s) return;
  const n = summaryTotal(s);
  if (n) {
    toast.ok(t('import.done', { what: summaryText(s) }));
    app.installedVersion++;
  } else if (!quiet && !s.errors.length) toast.info(t('import.nothing_new'));
  for (const e of s.errors.slice(0, 3)) toast.error(e);
}

let running = false;

/** Veri klasörünü tarar ve yeni dosyaları kaydeder. */
export async function importFromFolder(kind?: ImportKind, quiet = false): Promise<ImportSummary | null> {
  if (running) return null;
  running = true;
  try {
    const s = await call<ImportSummary>('datadir_import', { kind: kind ?? null, paths: null });
    reportSummary(s, quiet);
    return s;
  } catch (e) {
    if (!quiet) toast.error(e);
    return null;
  } finally {
    running = false;
  }
}
