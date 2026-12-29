<script lang="ts">
  import { Download, Pause, Play, X, Trash2, RefreshCw, HardDrive, FileUp, Wrench, Database, BookOpen, Map, RotateCcw, CheckCircle2 } from 'lucide-svelte';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import Progress from '$lib/components/Progress.svelte';
  import Notice from '$lib/components/Notice.svelte';
  import PackageList from '$lib/components/PackageList.svelte';
  import ProvinceMapDownloader from '$lib/components/ProvinceMapDownloader.svelte';
  import ImportDialog from '$lib/components/ImportDialog.svelte';
  import type { ImportKind } from '$lib/stores/dataimport.svelte';
  import { call } from '$lib/api';
  import { app, ss, type Section } from '$lib/stores/app.svelte';
  import { catalogOf, taskFor, installPackages, removePackage, taskControl, progressText } from '$lib/stores/packages.svelte';
  import { toast } from '$lib/stores/toast.svelte';
  import { t, loc, fmtBytes, fmtDate, bt } from '$lib/i18n/index.svelte';

  const st = ss();
  let tab = $state<Section>(st.packages.tab);
  $effect(() => {
    st.packages.tab = tab;
  });
  const entry = $derived(catalogOf(tab));
  const catalog = $derived(entry.catalog);
  const installed = $derived(entry.installed);
  let selected = $state<Set<string>>(new Set());
  let disk = $state<any>(null);
  let updates = $state<any[] | null>(null);
  let checking = $state(false);
  let installing = $state(false);

  // Bölüm değişince seçim sıfırlansın (başka katalogdaki kimlikler kalmasın)
  $effect(() => {
    void tab;
    selected = new Set();
  });
  $effect(() => {
    const ids = [...selected];
    if (!ids.length) {
      disk = null;
      return;
    }
    // seçim hızla değişirse eski yanıt yenisini ezmesin
    let stale = false;
    call('disk_check', { ids }).then((d) => !stale && (disk = d)).catch(() => !stale && (disk = null));
    return () => (stale = true);
  });

  const isInstalled = (id: string) => installed.some((i) => i.id === id);
  function profile(pid: string) {
    if (!catalog) return;
    selected = new Set(catalog.packages.filter((p) => p.profiles.includes(pid) && !isInstalled(p.id) && !taskFor(p.id)).map((p) => p.id));
    if (!selected.size) toast.ok(t('pkg.profile_complete'));
  }
  async function installSel() {
    installing = true;
    if (await installPackages([...selected])) selected = new Set();
    installing = false;
  }
  async function checkUpdates() {
    checking = true;
    try {
      updates = await call('updates_check');
      if (!updates?.length) toast.ok(t('pkg.no_updates'));
    } catch (e) {
      toast.error(e);
    }
    checking = false;
  }
  async function applyUpdate(id: string) {
    try {
      await call('package_update', { id });
      updates = (updates ?? []).filter((u) => u.id !== id);
      toast.ok(t('pkg.started', { n: 1 }));
    } catch (e) {
      toast.error(e);
    }
  }
  let importKind = $state<ImportKind | null>(null);
  async function clearDone() {
    await call('tasks_clear').catch(toast.error);
    app.tasks = await call<any[]>('tasks_list').catch(() => app.tasks);
  }

  const kinds = [
    { id: 'map', icon: Map },
    { id: 'dataset', icon: Database },
    { id: 'zim', icon: BookOpen },
    { id: 'tool', icon: Wrench }
  ];
  // Etkin görevler üstte, bitenler altta
  const order: Record<string, number> = { running: 0, verifying: 0, queued: 1, paused: 2, error: 3, done: 4, canceled: 5 };
  const tasks = $derived(app.tasks.slice().reverse().sort((a, b) => order[a.state] - order[b.state]));
  const hasFinished = $derived(app.tasks.some((x) => x.state === 'done' || x.state === 'canceled'));
</script>

<PageHeader title={t('pkg.title')} subtitle={t('pkg.subtitle')}>
  {#snippet actions()}
    <button class="btn" onclick={checkUpdates} disabled={checking || !app.online}><RefreshCw size={16} class={checking ? 'animate-spin' : ''} />{t('pkg.check_updates')}</button>
    <button class="btn" onclick={() => (importKind = 'zim')} title={t('import.hint.zim')}><BookOpen size={16} />{t('pkg.import_zim')}</button>
    <button class="btn" onclick={() => (importKind = 'map')} title={t('import.hint.map')}><Map size={16} />{t('pkg.import_map')}</button>
    <button class="btn" onclick={() => (importKind = 'pack')} title={t('pkg.import_pack_hint')}><Database size={16} />{t('pkg.import_pack')}</button>
    <button class="btn" onclick={() => (importKind = 'library')} title={t('import.hint.library')}><FileUp size={16} />{t('import.library_btn')}</button>
  {/snippet}
</PageHeader>

{#if importKind}<ImportDialog kind={importKind} onclose={() => (importKind = null)} />{/if}

{#if !app.online}<div class="mb-4"><Notice kind="warn">{t('pkg.offline_note')}</Notice></div>{/if}
{#if entry.error}<div class="mb-4"><Notice kind="error">{bt(entry.error)}</Notice></div>{/if}

{#if updates?.length}
  <div class="card mb-4 px-5 py-4">
    <div class="mb-2 text-sm font-semibold">{t('pkg.updates')}</div>
    <ul class="divide-y divide-line text-sm">
      {#each updates as u (u.id)}
        <li class="flex items-center justify-between gap-3 py-2">
          <span>{u.title} <span class="text-xs text-muted">{u.current ?? '—'} → {u.latest}</span></span>
          <button class="btn btn-sm" onclick={() => applyUpdate(u.id)}><Download size={15} />{t('pkg.update')} ({fmtBytes(u.size)})</button>
        </li>
      {/each}
    </ul>
  </div>
{/if}

{#if tasks.length}
  <section class="card mb-5 px-4 py-4 sm:px-5" aria-labelledby="queue-title">
    <div class="mb-3 flex items-center justify-between gap-2">
      <h2 id="queue-title" class="text-sm font-semibold">{t('pkg.queue')}</h2>
      {#if hasFinished}<button class="btn btn-sm btn-ghost" onclick={clearDone}>{t('pkg.clear_done')}</button>{/if}
    </div>
    <ul class="space-y-2.5">
      {#each tasks as tk (tk.id)}
        <li class="rounded-[10px] bg-surface-2/50 px-4 py-3">
          <div class="flex items-center gap-2 text-sm">
            <span class="min-w-0 flex-1 truncate font-medium">{bt(tk.label)}</span>
            <span class="text-xs {tk.state === 'error' ? 'font-semibold text-danger' : tk.state === 'done' ? 'text-ok' : 'text-muted'}">
              {#if tk.state === 'done'}<CheckCircle2 size={13} class="mr-1 inline" />{/if}{t('tasks.state.' + tk.state)}
            </span>
            {#if tk.state === 'running' || tk.state === 'queued' || tk.state === 'verifying'}
              <button class="btn-icon" title={t('pkg.pause')} aria-label={t('pkg.pause')} onclick={() => taskControl(tk.id, 'pause')}><Pause size={16} /></button>
            {/if}
            {#if tk.state === 'paused'}
              <button class="btn btn-sm" onclick={() => taskControl(tk.id, 'resume')}><Play size={15} />{t('pkg.resume')}</button>
            {/if}
            {#if tk.state === 'error'}
              <button class="btn btn-sm" onclick={() => taskControl(tk.id, 'resume')}><RotateCcw size={15} />{t('pkg.retry')}</button>
            {/if}
            {#if !['done', 'canceled'].includes(tk.state)}
              <button class="btn-icon" title={t('pkg.cancel')} aria-label={t('pkg.cancel')} onclick={() => taskControl(tk.id, 'cancel')}><X size={16} /></button>
            {/if}
          </div>
          {#if !['done', 'canceled', 'error'].includes(tk.state)}
            <div class="mt-2"><Progress value={tk.downloaded} max={tk.total || 1} indeterminate={tk.total === 0 && tk.state === 'running'} label={bt(tk.label)} /></div>
            <div class="mt-1 flex justify-between gap-3 text-xs text-muted">
              <span class="shrink-0">
                {progressText(tk)}
              </span>
              <span class="truncate">{bt(tk.message)}</span>
            </div>
          {/if}
          {#if tk.error}<p class="mt-1.5 text-xs leading-relaxed text-danger">{bt(tk.error)}</p>{/if}
        </li>
      {/each}
    </ul>
  </section>
{/if}

<div class="mb-4 flex flex-wrap items-center justify-between gap-3">
  <Segmented label={t('pkg.catalog')} bind:value={tab} options={[{ value: 'dunya' as Section, label: '🌍 ' + t('section.world') }, { value: 'turkiye' as Section, label: '🇹🇷 ' + t('section.turkey') }]} />
  {#if catalog}
    <div class="flex flex-wrap gap-2" role="group" aria-label={t('pkg.profiles')}>
      {#each catalog.profiles as p (p.id)}
        <button class="btn" onclick={() => profile(p.id)}>{loc(p.title)} <span class="text-xs font-normal text-muted">({p.approx})</span></button>
      {/each}
      <button class="btn" onclick={() => (selected = new Set())}>{t('pkg.custom')}</button>
    </div>
  {/if}
</div>

{#if catalog}
  <div class="card sticky top-0 z-10 mb-4 flex flex-wrap items-center gap-4 px-5 py-3 shadow-lg">
    <HardDrive size={18} class="text-accent-text" />
    <div class="flex-1 text-sm">
      {#if disk}
        {t('pkg.disk_calc', { n: selected.size, req: fmtBytes(disk.required), free: fmtBytes(disk.free) })}
        {#if !disk.fits}<span class="ml-2 font-semibold text-danger">{t('pkg.no_space')}</span>{/if}
      {:else}
        <span class="text-muted">{t('pkg.select_hint')}</span>
      {/if}
    </div>
    {#if selected.size}<button class="btn btn-ghost" onclick={() => (selected = new Set())}>{t('common.clear')}</button>{/if}
    <button class="btn btn-primary" disabled={!selected.size || installing || (disk && !disk.fits)} onclick={installSel}><Download size={16} />{t('pkg.install_selected')}{selected.size ? ` (${selected.size})` : ''}</button>
  </div>

  {#if tab === 'turkiye'}
    <div class="mb-4"><ProvinceMapDownloader /></div>
  {/if}

  {#each kinds as k (k.id)}
    {@const list = catalog.packages.filter((p) => p.kind === k.id)}
    {#if list.length}
      <h2 class="mt-6 mb-2 flex items-center gap-2 text-sm font-semibold text-muted uppercase"><k.icon size={16} />{t('pkg.kind.' + k.id)}</h2>
      <PackageList packages={list} {installed} selectable bind:selected />
    {/if}
  {/each}

  {@const extra = installed.filter((i) => i.section === tab && !catalog.packages.some((p) => p.id === i.id) && !i.id.startsWith('map-tr-il-'))}
  {#if extra.length}
    <h2 class="mt-6 mb-2 text-sm font-semibold text-muted uppercase">{t('pkg.other_installed')}</h2>
    <ul class="card divide-y divide-line">
      {#each extra as i (i.id)}
        <li class="flex items-center gap-4 px-5 py-3 text-sm">
          <span class="flex-1">{i.title} <span class="text-xs text-muted">{[i.size ? fmtBytes(i.size) : '', i.installed_at ? fmtDate(i.installed_at) : ''].filter(Boolean).join(' · ')}</span></span>
          <button class="btn btn-sm btn-ghost btn-danger" onclick={() => removePackage(i.id)}><Trash2 size={15} />{t('common.remove')}</button>
        </li>
      {/each}
    </ul>
  {/if}
{:else if !entry.error}
  <p class="text-sm text-muted">{t('common.loading')}</p>
{/if}
