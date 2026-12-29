// Açılışta ve uygulama açıkken güncel olması gereken verileri kendiliğinden yeniler.
//
// - Depremler: internet varken açılışta ve her 10 dakikada bir (Kandilli, AFAD, EMSC, USGS).
//   Türkiye ve çevresinde yeni bir M4,5+ deprem varsa bildirim gösterilir.
// - Veri paketleri: günde bir kez güncelleme denetimi. 30 günden eski küçük veri paketleri
//   (≤ 150 MB) kendiliğinden güncellenir; harita ve ZIM gibi büyük paketler için bildirim
//   gösterilir (kullanıcının kotasını habersiz harcamamak için).
// Ayar: Ayarlar → Veri ve Depolama → "Verileri kendiliğinden güncelle" (kv: auto_update).

import { call, tryCall } from '$lib/api';
import { app, kvGet, kvSet, go, setSection } from '$lib/stores/app.svelte';
import { toast } from '$lib/stores/toast.svelte';
import { t, fmtBytes } from '$lib/i18n/index.svelte';
import { localDate } from '$lib/text';

const QUAKE_INTERVAL_MS = 10 * 60 * 1000;
const SMALL_DATASET = 150 * 1024 * 1024;
const TR_REGION: [number, number, number, number] = [24, 34.5, 46, 43.5];

export const auto = $state({
  enabled: true,
  quakesAt: '' as string,
  quakesVersion: 0,
  running: false
});

let timer: ReturnType<typeof setInterval> | null = null;
let soon: ReturnType<typeof setTimeout> | null = null;
let started = false;

export async function loadAutoPref() {
  auto.enabled = await kvGet<boolean>('auto_update', true);
}

export async function setAutoUpdate(on: boolean) {
  auto.enabled = on;
  await kvSet('auto_update', on);
  if (on) startAutoUpdate();
  else stopAutoUpdate();
}

/** Deprem listesini yeniler; yeni büyük depremler için bildirim gösterir. */
export async function refreshQuakes(silent = true): Promise<boolean> {
  if (!app.online) return false;
  try {
    const r = await call<{ saved: number; errors: string[]; updated_at: string }>('quakes_refresh');
    auto.quakesAt = r.updated_at;
    auto.quakesVersion++;
    if (!silent) toast.ok(t('quakes.refreshed', { n: r.saved }));
    await notifyBigQuakes();
    return true;
  } catch (e) {
    if (!silent) toast.error(e);
    return false;
  }
}

async function notifyBigQuakes() {
  const res = await tryCall<{ quakes: any[] }>('quakes_list', { source: null, minMag: 4.5, region: TR_REGION, limit: 20 }, { quakes: [] });
  const seen = await kvGet<string>('quake_seen_until', '');
  const dayAgo = Date.now() - 24 * 3600 * 1000;
  const fresh = res.quakes.filter((q) => {
    const tm = Date.parse(q.time);
    return tm > dayAgo && (!seen || q.time > seen);
  });
  if (!fresh.length) return;
  const top = fresh.reduce((a, b) => ((b.mag ?? 0) > (a.mag ?? 0) ? b : a));
  await kvSet('quake_seen_until', fresh.map((q) => q.time).sort().pop());
  toast.warn(t('auto.big_quake', { mag: (top.mag ?? 0).toFixed(1), place: top.place ?? "" }), { label: t('auto.show'), run: showQuakes });
}

/** Depremler sayfası Türkiye bölümündedir; bildirim Dünya bölümündeyken de gelebilir. */
function showQuakes() {
  setSection('turkiye');
  go('quakes');
}

/** Günde bir kez veri paketi güncellemelerini denetler. */
async function checkPackages() {
  const today = localDate();
  if ((await kvGet<string>('auto_update_checked', '')) === today) return;
  const ups = await tryCall<any[] | null>('updates_check', undefined, null);
  if (!ups) return; // denetim başarısız: bugün yeniden denensin
  await kvSet('auto_update_checked', today);
  const small = ups.filter((u) => u.id.startsWith('data-') && (u.size ?? 0) <= SMALL_DATASET);
  const big = ups.filter((u) => !small.includes(u));
  for (const u of small) {
    // aynı paket zaten iniyorsa yenisini başlatma
    if (app.tasks.some((x) => x.package_id === u.id && ['queued', 'running', 'verifying'].includes(x.state))) continue;
    await call('package_update', { id: u.id }).catch(() => {});
  }
  if (small.length) toast.info(t('auto.datasets_updating', { n: small.length }));
  if (big.length) {
    const size = big.reduce((a, u) => a + (u.size ?? 0), 0);
    toast.info(t('auto.big_updates', { n: big.length, size: fmtBytes(size) }), { label: t('auto.open_packages'), run: () => go('packages') });
  }
}

function tickSoon(ms: number) {
  if (soon) clearTimeout(soon);
  soon = setTimeout(tick, ms);
}

async function tick() {
  if (!auto.enabled || !app.online || auto.running) return;
  auto.running = true;
  try {
    await refreshQuakes(true);
    await checkPackages();
  } finally {
    auto.running = false;
  }
}

export function startAutoUpdate() {
  if (!auto.enabled) return;
  if (!started) {
    started = true;
    // İnternet geri geldiğinde hemen güncelle
    window.addEventListener('online', () => tickSoon(1500));
  }
  if (timer) clearInterval(timer);
  timer = setInterval(tick, QUAKE_INTERVAL_MS);
  // Açılışı yavaşlatmamak için kısa bir gecikmeyle başla
  tickSoon(2500);
}

function stopAutoUpdate() {
  if (timer) clearInterval(timer);
  timer = null;
  if (soon) clearTimeout(soon);
  soon = null;
}
