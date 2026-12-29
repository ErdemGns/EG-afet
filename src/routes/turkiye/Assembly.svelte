<script lang="ts">
  import { onMount } from 'svelte';
  import { MapPin, Search, Crosshair, Plus, Trash2, FileUp, Map as MapIcon } from 'lucide-svelte';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import Notice from '$lib/components/Notice.svelte';
  import Empty from '$lib/components/Empty.svelte';
  import DownloadPanel from '$lib/components/DownloadPanel.svelte';
  import Combobox from '$lib/components/Combobox.svelte';
  import { toast } from '$lib/stores/toast.svelte';
  import { call, tryCall, pickFiles } from '$lib/api';
  import { app, ss, go, kvGet } from '$lib/stores/app.svelte';
  import { t, fmtDate, fmtNum } from '$lib/i18n/index.svelte';
  import { haversine, bearing, compassKey, type Loc } from '$lib/geo';
  import provinces from '$catalog/provinces.json';

  const st = ss();
  const provOpts = provinces.provinces.map((p) => ({ value: p.name, label: p.name, hint: p.code }));
  let ils = $state<string[]>([]);
  let ilces = $state<string[]>([]);
  let mahs = $state<string[]>([]);
  let list = $state<any[]>([]);
  let stats = $state<any[]>([]);
  let me = $state<Loc | null>(null);
  let showAdd = $state(false);
  let form = $state({ il: '', ilce: '', mahalle: '', name: '', address: '', lat: '', lon: '' });

  async function loadAdmin() {
    ils = await tryCall<string[]>('assembly_admin', { il: null, ilce: null }, []);
    ilces = st.assembly.il ? await tryCall<string[]>('assembly_admin', { il: st.assembly.il, ilce: null }, []) : [];
    mahs = st.assembly.il && st.assembly.ilce ? await tryCall<string[]>('assembly_admin', { il: st.assembly.il, ilce: st.assembly.ilce }, []) : [];
  }
  let seq = 0; // yalnızca son aramanın yanıtı gösterilir
  async function search() {
    const a = st.assembly;
    const n = ++seq;
    const r = await tryCall<any[]>('assembly_search', { il: a.il || null, ilce: a.ilce || null, mahalle: a.mahalle || null, q: a.q.trim() || null, limit: 300 }, []);
    if (n === seq) list = r;
  }
  async function loadAll() {
    stats = await tryCall<any[]>('assembly_stats', undefined, []);
    await loadAdmin();
    if (st.assembly.il || st.assembly.q) await search();
  }
  onMount(async () => {
    me = await kvGet<Loc | null>('my_location', null);
  });
  $effect(() => {
    void app.installedVersion;
    loadAll();
  });

  async function setIl(v: string) {
    st.assembly.il = v;
    st.assembly.ilce = '';
    st.assembly.mahalle = '';
    await loadAdmin();
    search();
  }
  async function setIlce(v: string) {
    st.assembly.ilce = v;
    st.assembly.mahalle = '';
    await loadAdmin();
    search();
  }
  async function nearest() {
    if (!me) {
      toast.warn(t('assembly.need_location'));
      return;
    }
    const n = ++seq;
    const r = await tryCall<any[]>('assembly_nearest', { lat: me.lat, lon: me.lon, limit: 20 }, []);
    if (n !== seq) return;
    list = r.map((x) => x.area);
    if (!list.length) toast.info(t('assembly.none_near'));
  }
  function showOnMap(a: any) {
    st.map.center = [a.lon, a.lat];
    st.map.focus = true; // harita açılınca bu noktada kalsın
    st.map.zoom = 16;
    st.map.layers.assembly = true;
    go('map');
  }
  async function add() {
    const lat = parseFloat(form.lat.replace(',', '.'));
    const lon = parseFloat(form.lon.replace(',', '.'));
    if (!form.il || !form.name.trim() || !(Math.abs(lat) <= 90) || !(Math.abs(lon) <= 180)) {
      toast.warn(t('assembly.add_invalid'));
      return;
    }
    try {
      await call('assembly_add', { il: form.il, ilce: form.ilce.trim(), mahalle: form.mahalle.trim(), name: form.name.trim(), address: form.address.trim() || null, lat, lon });
      toast.ok(t('common.saved'));
      form = { il: form.il, ilce: form.ilce, mahalle: form.mahalle, name: '', address: '', lat: '', lon: '' };
      showAdd = false;
      loadAll();
    } catch (e) {
      toast.error(e);
    }
  }
  async function del(a: any) {
    if (!confirm(t('assembly.confirm_delete', { name: a.name }))) return;
    try {
      await call('assembly_delete', { id: a.id });
      list = list.filter((x) => x.id !== a.id); // "en yakın" listesi de korunur
      toast.ok(t('common.removed'));
      stats = await tryCall<any[]>('assembly_stats', undefined, stats);
    } catch (e) {
      toast.error(e);
    }
  }
  async function importFile() {
    const f = await pickFiles([{ name: 'CSV / GeoJSON / JSON', extensions: ['csv', 'geojson', 'json'] }], false);
    if (!f.length) return;
    try {
      const n = await call<number>('assembly_import_file', { path: f[0] });
      toast.ok(t('assembly.imported', { n }));
      loadAll();
    } catch (e) {
      toast.error(e);
    }
  }
  function useMe() {
    if (me) {
      form.lat = me.lat.toFixed(6);
      form.lon = me.lon.toFixed(6);
    }
  }
  const total = $derived(stats.reduce((s, x) => s + x.count, 0));
  const rel = (a: any) => (me ? { d: haversine(me.lat, me.lon, a.lat, a.lon), b: bearing(me.lat, me.lon, a.lat, a.lon) } : null);
</script>

<PageHeader title={t('assembly.title')} subtitle={t('assembly.subtitle')}>
  {#snippet actions()}
    <button class="btn" onclick={nearest}><Crosshair size={15} />{t('assembly.nearest')}</button>
    <button class="btn" aria-expanded={showAdd} onclick={() => (showAdd = !showAdd)}><Plus size={15} />{t('assembly.add')}</button>
    <button class="btn" onclick={importFile}><FileUp size={15} />{t('common.import_file')}</button>
  {/snippet}
</PageHeader>


{#if stats.length}
  <div class="mb-4 flex flex-wrap gap-2 text-xs">
    {#each stats as s (s.source)}
      <span class="chip">{s.source} · {fmtNum(s.count, 0)} {t('assembly.areas')} · {s.provinces} {t('assembly.provinces')} · {t('common.data_date')}: {fmtDate(s.data_date)}</span>
    {/each}
  </div>
{/if}

{#if showAdd}
  <form
    class="card mb-4 grid gap-3 px-5 py-4 sm:grid-cols-3"
    onsubmit={(e) => {
      e.preventDefault();
      add();
    }}
  >
    <div>
      <span class="label">{t('common.province')}</span>
      <Combobox options={provOpts} bind:value={form.il} placeholder={t('pkg.province_ph')} label={t('common.province')} />
    </div>
    <label class="label">{t('common.district')}<input class="input mt-1" bind:value={form.ilce} /></label>
    <label class="label">{t('common.neighborhood')}<input class="input mt-1" bind:value={form.mahalle} /></label>
    <label class="label sm:col-span-2">{t('common.name')}<input class="input mt-1" bind:value={form.name} required /></label>
    <label class="label">{t('common.address')}<input class="input mt-1" bind:value={form.address} /></label>
    <label class="label">{t('tools.sun.lat')}<input class="input mt-1" bind:value={form.lat} required /></label>
    <label class="label">{t('tools.sun.lon')}<input class="input mt-1" bind:value={form.lon} required /></label>
    <div class="flex items-end gap-2">
      <button type="button" class="btn" disabled={!me} onclick={useMe}><Crosshair size={14} />{t('assembly.use_my_location')}</button>
      <button class="btn btn-primary">{t('common.save')}</button>
    </div>
  </form>
{/if}

{#if !total}
  <Empty icon={MapPin} title={t('assembly.no_data')} text={t('assembly.no_data_inline')} />
  <div class="mt-4"><DownloadPanel ids={['data-assembly-afad', 'data-assembly-osm']} section="turkiye" title={t('pkg.panel_for_page')} /></div>
{:else}
  <div class="card mb-4 grid gap-3 px-5 py-4 sm:grid-cols-4">
    <div>
      <span class="label">{t('common.province')}</span>
      <Combobox options={ils.map((x) => ({ value: x, label: x }))} value={st.assembly.il} placeholder={t('common.type_to_search')} label={t('common.province')} onchange={setIl} />
    </div>
    <div>
      <span class="label">{t('common.district')}</span>
      <Combobox options={ilces.map((x) => ({ value: x, label: x }))} value={st.assembly.ilce} disabled={!ilces.length} placeholder={t('common.type_to_search')} label={t('common.district')} onchange={setIlce} />
    </div>
    <div>
      <span class="label">{t('common.neighborhood')}</span>
      <Combobox options={mahs.map((x) => ({ value: x, label: x }))} bind:value={st.assembly.mahalle} disabled={!mahs.length} placeholder={t('common.type_to_search')} label={t('common.neighborhood')} onchange={search} />
    </div>
    <form
      class="label"
      onsubmit={(e) => {
        e.preventDefault();
        search();
      }}
    >
      {t('common.search')}
      <div class="mt-1 flex gap-1.5">
        <input class="input" bind:value={st.assembly.q} placeholder={t('assembly.search_ph')} />
        <button class="btn" aria-label={t('common.search')} title={t('common.search')}><Search size={16} /></button>
      </div>
    </form>
  </div>

  {#if list.length}
    <div class="card divide-y divide-line">
      {#each list as a (a.id)}
        {@const r = rel(a)}
        <div class="flex flex-wrap items-start gap-3 px-5 py-3">
          <MapPin size={17} class="mt-0.5 shrink-0 text-ok" />
          <div class="min-w-0 flex-1">
            <div class="text-sm font-semibold">{a.name} {#if a.user_added}<span class="chip !text-[0.6rem]">{t('assembly.user_added')}</span>{/if}</div>
            <div class="text-xs text-muted">{[a.mahalle, a.ilce, a.il].filter(Boolean).join(', ')}{a.address ? ' · ' + a.address : ''}</div>
            <div class="mt-0.5 text-[0.7rem] text-muted">{a.source} · {t('common.data_date')}: {fmtDate(a.data_date)}</div>
          </div>
          {#if r}<span class="text-sm font-medium whitespace-nowrap">{r.d < 1 ? Math.round(r.d * 1000) + ' m' : fmtNum(r.d, 1) + ' km'} <span class="text-xs text-muted">{t('compass.' + compassKey(r.b))}</span></span>{/if}
          <button class="btn btn-sm" onclick={() => showOnMap(a)}><MapIcon size={14} />{t('common.show_on_map')}</button>
          {#if a.user_added}<button class="btn-icon danger" aria-label={t('common.remove')} title={t('common.remove')} onclick={() => del(a)}><Trash2 size={15} /></button>{/if}
        </div>
      {/each}
    </div>
  {:else if st.assembly.il || st.assembly.q}
    <Notice>{t('lib.no_results')}</Notice>
  {:else}
    <Notice>{t('assembly.pick_hint')}</Notice>
  {/if}
{/if}
{#if total}<div class="mt-5"><DownloadPanel ids={['data-assembly-afad', 'data-assembly-osm']} section="turkiye" title={t('pkg.panel_update')} open={false} /></div>{/if}
<p class="mt-4 text-xs leading-relaxed text-muted">{t('assembly.note')}</p>
