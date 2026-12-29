<script lang="ts">
  import { onMount } from 'svelte';
  import { Hospital, Pill, Droplet, Stethoscope, Tent, Search, Crosshair, FileUp, Map as MapIcon, Phone, Plus, Trash2 } from 'lucide-svelte';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import Notice from '$lib/components/Notice.svelte';
  import Empty from '$lib/components/Empty.svelte';
  import DownloadPanel from '$lib/components/DownloadPanel.svelte';
  import Combobox from '$lib/components/Combobox.svelte';
  import { toast } from '$lib/stores/toast.svelte';
  import { call, tryCall, pickFiles, openExternal } from '$lib/api';
  import { app, ss, go, kvGet } from '$lib/stores/app.svelte';
  import { t, fmtDate, fmtNum } from '$lib/i18n/index.svelte';
  import { haversine, type Loc } from '$lib/geo';
  import provinces from '$catalog/provinces.json';

  type Tab = 'health' | 'shelters' | 'contacts';
  const st = ss();
  let tab = $state<Tab>('health');
  let me = $state<Loc | null>(null);
  let list = $state<any[]>([]);
  let counts = $state<any[]>([]);
  let contacts = $state<any[]>([]);
  let near = $state(false);
  let importCat = $state('hospital');
  let cForm = $state({ il: '', name: '', phone: '', web: '' });

  const HCATS = [
    { id: 'hospital', icon: Hospital },
    { id: 'clinic', icon: Stethoscope },
    { id: 'pharmacy', icon: Pill },
    { id: 'blood', icon: Droplet }
  ];
  const SCATS = ['shelter_school', 'shelter_mosque', 'shelter_sports'];
  const ICON: Record<string, any> = { hospital: Hospital, clinic: Stethoscope, pharmacy: Pill, blood: Droplet };
  const provOpts = provinces.provinces.map((p: any) => ({ value: p.name, label: p.name, hint: p.code }));
  // Sekmeye göre ilgili veri paketleri (sayfa içinden indirilebilir)
  const PKGS: Record<Tab, string[]> = { health: ['data-health'], shelters: ['data-shelters'], contacts: [] };

  let seq = 0; // yalnızca son aramanın yanıtı gösterilir
  async function load() {
    const n = ++seq;
    counts = await tryCall<any[]>('poi_counts', undefined, []);
    if (n !== seq) return;
    const cats = tab === 'shelters' ? SCATS : st.health.cats;
    if (tab === 'contacts') {
      contacts = await tryCall<any[]>('contacts_list', { il: st.health.il || null }, []);
      return;
    }
    if (!cats.length) {
      list = [];
      return;
    }
    const nearArg = near && me ? [me.lat, me.lon] : null;
    if (!nearArg && !st.health.il && !st.health.q.trim()) {
      list = [];
      return;
    }
    const r = await tryCall<any[]>('poi_search', { categories: cats, il: st.health.il || null, q: st.health.q.trim() || null, near: nearArg, limit: 200 }, []);
    if (n === seq) list = r;
  }
  onMount(async () => {
    me = await kvGet<Loc | null>('my_location', null);
  });
  $effect(() => {
    void tab;
    void app.installedVersion;
    load();
  });

  function toggleCat(c: string) {
    const s = st.health.cats;
    const i = s.indexOf(c);
    if (i >= 0) s.splice(i, 1);
    else s.push(c);
    load();
  }
  function nearMe() {
    if (!me) {
      toast.warn(t('assembly.need_location'));
      return;
    }
    near = !near;
    load();
  }
  function showOnMap(p: any) {
    st.map.center = [p.lon, p.lat];
    st.map.focus = true; // harita açılınca bu noktada kalsın
    st.map.zoom = 16;
    const L = st.map.layers;
    if (p.category === 'pharmacy') L.pharmacy = true;
    else if (p.category === 'blood') L.blood = true;
    else if (p.category.startsWith('shelter')) L.shelters = true;
    else L.hospital = true;
    go('map');
  }
  async function importCsv() {
    const f = await pickFiles([{ name: 'CSV', extensions: ['csv'] }], false);
    if (!f.length) return;
    try {
      const n = await call<number>('health_import_csv', { path: f[0], category: importCat });
      toast.ok(t('assembly.imported', { n }));
      load();
    } catch (e) {
      toast.error(e);
    }
  }
  async function saveContact() {
    const name = cForm.name.trim();
    let web = cForm.web.trim();
    if (web && !/^https?:\/\//i.test(web)) web = 'https://' + web;
    if (!cForm.il || !name) {
      toast.warn(t('health.contact_need'));
      return;
    }
    try {
      await call('contact_save', { il: cForm.il, name, phone: cForm.phone.trim() || null, web: web || null });
      cForm = { il: cForm.il, name: '', phone: '', web: '' };
      toast.ok(t('common.saved'));
    } catch (e) {
      toast.error(e);
    }
    load();
  }
  async function delContact(id: number) {
    if (!confirm(t('common.confirm_delete'))) return;
    await call('contact_remove', { id }).then(() => toast.ok(t('common.removed'))).catch(toast.error);
    load();
  }
  const total = $derived(counts.filter((c) => (tab === 'shelters' ? SCATS.includes(c.category) : !SCATS.includes(c.category))).reduce((s, c) => s + c.count, 0));
  // uygulama penceresi gezinmesin: numara, sistemdeki arama uygulamasında açılır
  const dial = (phone: string) => openExternal('tel:' + phone.replace(/[^\d+]/g, ''));
  const dist = (p: any) => (p.distance_km != null ? p.distance_km : me ? haversine(me.lat, me.lon, p.lat, p.lon) : null);
</script>

<PageHeader title={t('health.title')} subtitle={t('health.subtitle')}>
  {#snippet actions()}
    <Segmented label={t('health.title')} bind:value={tab} options={[{ value: 'health' as Tab, label: t('health.tab.health') }, { value: 'shelters' as Tab, label: t('health.tab.shelters') }, { value: 'contacts' as Tab, label: t('health.tab.contacts') }]} />
  {/snippet}
</PageHeader>


{#if tab !== 'contacts'}
  {#if tab === 'health'}<div class="mb-3"><Notice kind="warn">{t('health.duty_pharmacy')}</Notice></div>{:else}<div class="mb-3"><Notice kind="warn">{t('health.shelter_note')}</Notice></div>{/if}
  {#if counts.length}
    <div class="mb-3 flex flex-wrap gap-2 text-xs">
      {#each counts.filter((c) => (tab === 'shelters' ? SCATS.includes(c.category) : !SCATS.includes(c.category))) as c (c.category)}
        <span class="chip">{t('health.cat.' + c.category)} · {fmtNum(c.count, 0)} · {t('common.data_date')}: {fmtDate(c.data_date)}</span>
      {/each}
    </div>
  {/if}

  {#if !total}
    <Empty icon={tab === 'shelters' ? Tent : Hospital} title={t('health.no_data')} text={t('health.no_data_inline')} />
    <div class="mt-4"><DownloadPanel ids={PKGS[tab]} section="turkiye" title={t('pkg.panel_for_page')} /></div>
  {:else}
    <div class="card mb-4 flex flex-wrap items-end gap-3 px-5 py-4">
      {#if tab === 'health'}
        <div class="flex flex-wrap gap-1.5" role="group" aria-label={t('health.categories')}>
          {#each HCATS as c (c.id)}
            <button class="btn btn-sm {st.health.cats.includes(c.id) ? '!border-accent bg-accent-soft !text-accent-text' : ''}" aria-pressed={st.health.cats.includes(c.id)} onclick={() => toggleCat(c.id)}><c.icon size={15} />{t('health.cat.' + c.id)}</button>
          {/each}
        </div>
      {/if}
      <div class="w-56">
        <span class="label">{t('common.province')}</span>
        <Combobox options={provOpts} bind:value={st.health.il} placeholder={t('pkg.province_ph')} label={t('common.province')} onchange={() => ((near = false), load())} />
      </div>
      <form
        class="flex flex-1 gap-1.5"
        onsubmit={(e) => {
          e.preventDefault();
          load();
        }}
      >
        <input class="input" placeholder={t('health.search_ph')} aria-label={t('health.search_ph')} bind:value={st.health.q} />
        <button class="btn" aria-label={t('common.search')}><Search size={16} />{t('common.search')}</button>
      </form>
      <button class="btn {near ? '!border-accent bg-accent-soft !text-accent-text' : ''}" aria-pressed={near} onclick={nearMe}><Crosshair size={15} />{t('health.near_me')}</button>
    </div>
    {#if list.length}
      <div class="card divide-y divide-line">
        {#each list as p (p.id)}
          {@const I = ICON[p.category] ?? Tent}
          {@const d = dist(p)}
          <div class="flex flex-wrap items-start gap-3 px-5 py-3">
            <I size={17} class="mt-0.5 shrink-0 text-accent-text" />
            <div class="min-w-0 flex-1">
              <div class="text-sm font-semibold">{p.name || t('health.cat.' + p.category)}</div>
              <div class="text-xs text-muted">{t('health.cat.' + p.category)}{p.il ? ' · ' + p.il : ''}{p.address ? ' · ' + p.address : ''}</div>
              <div class="text-[0.7rem] text-muted">{p.source} · {t('common.data_date')}: {fmtDate(p.data_date)}</div>
            </div>
            {#if p.phone}<button class="btn btn-sm" onclick={() => dial(p.phone)}><Phone size={13} />{p.phone}</button>{/if}
            {#if d != null}<span class="text-sm font-medium">{d < 1 ? Math.round(d * 1000) + ' m' : fmtNum(d, 1) + ' km'}</span>{/if}
            <button class="btn btn-sm" onclick={() => showOnMap(p)}><MapIcon size={14} />{t('common.show_on_map')}</button>
          </div>
        {/each}
      </div>
    {:else}
      <Notice>{st.health.il || st.health.q || near ? t('lib.no_results') : t('health.pick_hint')}</Notice>
    {/if}
  {/if}
  {#if tab === 'health'}
    <div class="card mt-5 flex flex-wrap items-center gap-3 px-5 py-3 text-sm">
      <span class="flex-1 text-muted">{t('health.import_desc')}</span>
      <select class="input !w-auto" bind:value={importCat} aria-label={t('health.categories')}>
        {#each HCATS as c (c.id)}<option value={c.id}>{t('health.cat.' + c.id)}</option>{/each}
      </select>
      <button class="btn" onclick={importCsv}><FileUp size={15} />{t('common.import_file')}</button>
    </div>
  {/if}
  {#if total}<div class="mt-5"><DownloadPanel ids={PKGS[tab]} section="turkiye" title={t('pkg.panel_update')} open={false} /></div>{/if}
{:else}
  <p class="mb-3 text-sm text-muted">{t('health.contacts_desc')}</p>
  <form
    class="card mb-4 grid gap-3 px-5 py-4 sm:grid-cols-[12rem_1fr_10rem_1fr_auto]"
    onsubmit={(e) => {
      e.preventDefault();
      saveContact();
    }}
  >
    <Combobox options={provOpts} bind:value={cForm.il} placeholder={t('common.province')} label={t('common.province')} />
    <input class="input" placeholder={t('health.contact_name')} aria-label={t('health.contact_name')} bind:value={cForm.name} required />
    <input class="input" placeholder={t('common.phone')} aria-label={t('common.phone')} bind:value={cForm.phone} />
    <input class="input" placeholder="https://" aria-label="Web" bind:value={cForm.web} />
    <button class="btn btn-primary"><Plus size={15} />{t('common.add')}</button>
  </form>
  <div class="mb-3 w-56">
    <span class="label">{t('common.province')}</span>
    <Combobox options={provOpts} bind:value={st.health.il} placeholder={t('lib.lang_all')} label={t('common.province')} onchange={load} />
  </div>
  {#if contacts.length}
    <div class="card divide-y divide-line">
      {#each contacts as c (c.id)}
        <div class="flex flex-wrap items-center gap-3 px-5 py-2.5 text-sm">
          <span class="w-28 text-xs text-muted">{c.il}</span>
          <span class="flex-1 font-medium">{c.name}</span>
          {#if c.phone}<button class="text-accent-text hover:underline" onclick={() => dial(c.phone)}>{c.phone}</button>{/if}
          {#if c.web}<button class="text-xs text-muted underline" onclick={() => openExternal(/^https?:\/\//i.test(c.web) ? c.web : 'https://' + c.web)}>{c.web.replace(/^https?:\/\//, '')}</button>{/if}
          <button class="btn-icon danger" aria-label={t('common.remove')} title={t('common.remove')} onclick={() => delContact(c.id)}><Trash2 size={15} /></button>
        </div>
      {/each}
    </div>
  {:else}
    <Notice>{t('health.no_contacts')}</Notice>
  {/if}
{/if}
