<script lang="ts">
  import { onMount } from 'svelte';
  import { RefreshCw, Activity, Map as MapIcon, Search, FileUp } from 'lucide-svelte';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import Empty from '$lib/components/Empty.svelte';
  import DownloadPanel from '$lib/components/DownloadPanel.svelte';
  import { toast } from '$lib/stores/toast.svelte';
  import { call, tryCall, pickFiles } from '$lib/api';
  import { app, ss, go, kvGet } from '$lib/stores/app.svelte';
  import { t, i18n, fmtDate, fmtNum } from '$lib/i18n/index.svelte';
  import { haversine, inTurkey, type Loc } from '$lib/geo';
  import { auto, refreshQuakes } from '$lib/stores/autoupdate.svelte';

  const st = ss();
  let quakes = $state<any[]>([]);
  let updated = $state<string | null>(null);
  let minMag = $state(3);
  let source = $state('');
  let onlyTr = $state(true);
  let loading = $state(false);
  let me = $state<Loc | null>(null);
  let faultCount = $state(0);
  let riskQ = $state('');
  let risk = $state<any[] | null>(null);

  let seq = 0; // yalnızca son süzgecin yanıtı gösterilir
  async function load() {
    const n = ++seq;
    const r = await tryCall<any>('quakes_list', { source: source || null, minMag: Number(minMag), region: onlyTr ? [25.5, 35.8, 44.9, 42.2] : null, limit: 500 }, null);
    if (n !== seq) return;
    quakes = r?.quakes ?? [];
    updated = r?.updated_at ?? null;
  }
  async function loadFaults() {
    const f = await tryCall<any>('faults_geojson', undefined, null);
    faultCount = f?.features?.length ?? 0;
  }
  onMount(async () => {
    me = await kvGet<Loc | null>('my_location', null);
  });
  // Paket kurulunca/kaldırılınca kendiliğinden yenilenir
  $effect(() => {
    void app.installedVersion;
    loadFaults();
  });
  // Süzgeç değişince (load içinde okunur) ve arka planda yeni deprem listesi geldikçe yenilenir
  $effect(() => {
    void auto.quakesVersion;
    load();
  });

  async function refresh() {
    if (!app.online) {
      toast.warn(t('common.needs_internet'));
      return;
    }
    loading = true;
    await refreshQuakes(false);
    loading = false;
  }
  /** Tüm depremleri ve fayları Türkiye görünümünde gösterir. */
  function showAllOnMap() {
    st.map.layers.quakes = true;
    st.map.layers.faults = true;
    st.map.center = [35.2, 39.0];
    st.map.focus = true; // harita açılınca bu noktada kalsın
    st.map.zoom = 5;
    go('map');
  }
  function showOnMap(q: any) {
    st.map.center = [q.lon, q.lat];
    st.map.focus = true; // harita açılınca bu noktada kalsın
    st.map.zoom = 8;
    st.map.layers.quakes = true;
    st.map.layers.faults = true;
    go('map');
  }
  async function searchRisk() {
    risk = riskQ.trim() ? await tryCall<any[]>('risk_search', { q: riskQ.trim() }, []) : null;
  }
  async function importRisk() {
    const f = await pickFiles([{ name: 'CSV', extensions: ['csv'] }], false);
    if (!f.length) return;
    try {
      const n = await call<number>('risk_import', { path: f[0] });
      toast.ok(t('assembly.imported', { n }));
      if (riskQ) searchRisk();
    } catch (e) {
      toast.error(e);
    }
  }
  const magColor = (m: number | null) => (m == null ? 'bg-surface-2' : m >= 6 ? 'bg-danger text-white' : m >= 4.5 ? 'bg-[#F97316] text-black' : m >= 3 ? 'bg-warn text-black' : 'bg-surface-2');
  const ago = (iso: string) => {
    const s = (Date.now() - new Date(iso).getTime()) / 1000;
    if (s < 3600) return t('quakes.min_ago', { n: Math.max(1, Math.round(s / 60)) });
    if (s < 86400) return t('quakes.h_ago', { n: Math.round(s / 3600) });
    return t('quakes.d_ago', { n: Math.round(s / 86400) });
  };
  const stale = $derived(updated ? Date.now() - new Date(updated).getTime() > 6 * 3600_000 : true);
</script>

<PageHeader title={t('quakes.title')} subtitle={t('quakes.subtitle')}>
  {#snippet actions()}
    <button class="btn btn-primary" disabled={loading || !app.online} onclick={refresh}><RefreshCw size={15} class={loading ? 'animate-spin' : ''} />{t('quakes.refresh')}</button>
    <button class="btn" onclick={showAllOnMap}><MapIcon size={15} />{t('quakes.on_map')}</button>
  {/snippet}
</PageHeader>

<div class="mb-3 flex flex-wrap items-center gap-2 text-sm">
  <span class="chip {stale ? '!text-warn' : ''}">{t('quakes.updated_at')}: {updated ? fmtDate(updated, true) : t('quakes.never')}</span>
  {#if !app.online}<span class="chip">{t('net.offline')}</span>{:else if auto.enabled}<span class="chip !text-ok">{t('auto.quakes_auto')}</span>{/if}
  <span class="text-xs text-muted">{t('quakes.sources_note')}</span>
</div>

<div class="card mb-4 flex flex-wrap items-end gap-4 px-5 py-3">
  <label class="label">{t('quakes.min_mag')}
    <select class="input mt-1 !w-28" bind:value={minMag}>
      {#each [0, 2, 3, 4, 5, 6] as m (m)}<option value={m}>≥ {m}</option>{/each}
    </select>
  </label>
  <label class="label">{t('common.source')}
    <select class="input mt-1 !w-36" bind:value={source}>
      <option value="">{t('lib.lang_all')}</option>
      {#each ['Kandilli', 'AFAD', 'EMSC', 'USGS'] as s (s)}<option value={s}>{s}</option>{/each}
    </select>
  </label>
  <label class="flex items-center gap-2 pb-2 text-sm"><input type="checkbox" class="h-4 w-4 accent-[var(--accent)]" bind:checked={onlyTr} />{t('quakes.only_tr')}</label>
</div>

{#if quakes.length}
  <div class="card divide-y divide-line">
    {#each quakes as q (q.id)}
      <div class="flex flex-wrap items-center gap-4 px-5 py-2.5">
        <span class="flex h-10 w-12 shrink-0 items-center justify-center rounded-md text-base font-bold {magColor(q.mag)}">{q.mag != null ? fmtNum(q.mag, 1) : '?'}</span>
        <div class="min-w-0 flex-1">
          <div class="truncate text-sm font-semibold">{q.place ?? `${q.lat.toFixed(2)}, ${q.lon.toFixed(2)}`}</div>
          <div class="text-xs text-muted">
            {new Date(q.time).toLocaleString(i18n.lang === 'tr' ? 'tr-TR' : 'en-GB')} · {ago(q.time)} · {t('quakes.depth')}: {q.depth != null ? fmtNum(q.depth, 1) + ' km' : '—'} · {q.source}
            {#if me && inTurkey(q.lat, q.lon)} · {t('quakes.from_you', { d: fmtNum(haversine(me.lat, me.lon, q.lat, q.lon), 0) })}{/if}
          </div>
        </div>
        <button class="btn btn-sm" onclick={() => showOnMap(q)}><MapIcon size={14} />{t('common.show_on_map')}</button>
      </div>
    {/each}
  </div>
{:else}
  <Empty icon={Activity} title={t('quakes.empty')} text={t('quakes.empty_desc')}>
    <button class="btn btn-primary" disabled={loading || !app.online} onclick={refresh}><RefreshCw size={16} class={loading ? 'animate-spin' : ''} />{t('quakes.refresh')}</button>
  </Empty>
{/if}

<div class="mt-6 grid gap-4 lg:grid-cols-2">
  <div class="card px-5 py-4">
    <div class="mb-1 text-sm font-semibold">{t('quakes.faults_title')}</div>
    {#if faultCount}
      <p class="text-sm text-muted">{t('quakes.faults_loaded', { n: fmtNum(faultCount, 0) })}</p>
    {:else}
      <p class="mb-2 text-sm text-muted">{t('quakes.faults_missing')}</p>
      <DownloadPanel ids={['data-faults']} section="turkiye" title={t('pkg.panel_for_page')} />
    {/if}
    <p class="mt-2 text-xs leading-relaxed text-muted">{t('quakes.faults_license')}</p>
  </div>
  <div class="card px-5 py-4">
    <div class="mb-1 text-sm font-semibold">{t('quakes.risk_title')}</div>
    <p class="mb-2 text-xs text-muted">{t('quakes.risk_desc')}</p>
    <form
      class="flex gap-2"
      onsubmit={(e) => {
        e.preventDefault();
        searchRisk();
      }}
    >
      <input class="input" placeholder={t('quakes.risk_ph')} aria-label={t('quakes.risk_ph')} bind:value={riskQ} />
      <button class="btn" aria-label={t('common.search')} title={t('common.search')}><Search size={16} /></button>
      <button type="button" class="btn" onclick={importRisk}><FileUp size={15} />CSV</button>
    </form>
    {#if risk}
      {#if risk.length}
        <ul class="mt-3 space-y-2 text-sm">
          {#each risk as r, i (i)}
            <li class="rounded-md border border-line px-3 py-2">
              <div class="font-medium">{[r.mahalle, r.ilce, r.il].filter(Boolean).join(', ')}</div>
              <div class="mt-1 grid grid-cols-2 gap-x-3 text-xs">
                {#each Object.entries(r.data ?? {}) as [k, v] (k)}<span class="text-muted">{k}</span><span>{String(v)}</span>{/each}
              </div>
              <div class="mt-1 text-[0.7rem] text-muted">{r.source ?? ''}{r.data_date ? ' · ' + r.data_date : ''}</div>
            </li>
          {/each}
        </ul>
      {:else}
        <p class="mt-3 text-sm text-muted">{t('quakes.risk_none')}</p>
      {/if}
    {/if}
  </div>
</div>
<p class="mt-4 text-xs text-muted">{t('quakes.disclaimer')}</p>
