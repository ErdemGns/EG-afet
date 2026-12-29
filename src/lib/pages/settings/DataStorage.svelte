<script lang="ts">
  import { auto, setAutoUpdate } from '$lib/stores/autoupdate.svelte';
  import { toast } from '$lib/stores/toast.svelte';
  import { onMount } from 'svelte';
  import { FolderOpen, FolderInput, FolderSync, HardDrive, Plus, Trash2, RefreshCw, Map, BookOpen, Bot, Database, Library, Lock, Archive, FileUp } from 'lucide-svelte';
  import { call, on, pickFolder } from '$lib/api';
  import { app, refreshInfo } from '$lib/stores/app.svelte';
  import { importFromFolder, reportSummary, type ImportKind, type ImportSummary } from '$lib/stores/dataimport.svelte';
  import { reloadAi } from '$lib/stores/ai.svelte';
  import { t, fmtBytes, fmtDate } from '$lib/i18n/index.svelte';
  import Progress from '$lib/components/Progress.svelte';
  import ImportDialog from '$lib/components/ImportDialog.svelte';

  let status = $state<any>(null);
  let moving = $state<{ copied: number; total: number } | null>(null);
  let mirrors = $state<string[]>([]);
  let newMirror = $state('');
  let sources = $state<any[] | null>(null);
  let checking = $state(false);
  let scanning = $state(false);
  let switching = $state(false);
  let maxc = $state(2);
  let importKind = $state<ImportKind | null>(null);

  /** Alt klasörlerin kullanıcıya görünen adları; içe aktarılabilenler `kind` taşır. */
  const FOLDERS: { dir: string; icon: any; kind?: ImportKind }[] = [
    { dir: 'maps', icon: Map, kind: 'map' },
    { dir: 'zim', icon: BookOpen, kind: 'zim' },
    { dir: 'ai_models', icon: Bot },
    { dir: 'turkiye', icon: Database, kind: 'pack' },
    { dir: 'library_tr', icon: Library, kind: 'library' },
    { dir: 'documents', icon: Lock },
    { dir: 'db', icon: HardDrive },
    { dir: 'cache', icon: Archive }
  ];

  async function load() {
    try {
      status = await call('datadir_status');
    } catch (e) {
      toast.error(e);
    }
    mirrors = [...(app.info?.config.map_mirrors ?? [])];
    maxc = app.info?.config.max_concurrent ?? 2;
  }
  onMount(() => {
    load();
    const un = on<{ copied: number; total: number }>('datadir-move', (p) => (moving = p));
    return () => {
      un.then((f) => f());
    };
  });
  // içe aktarma ya da indirme bitince boyutlar yenilensin
  let seen = -1;
  $effect(() => {
    const v = app.installedVersion;
    if (seen !== -1 && v !== seen) load();
    seen = v;
  });

  /** Verileri yeni bir konuma kopyalar (eski klasör silinir); ardından klasör taranır. */
  async function move() {
    const dir = await pickFolder(t('settings.data.move_pick')).catch((e) => (toast.error(e), null));
    if (!dir) return;
    moving = { copied: 0, total: 1 };
    try {
      const r = await call<{ old_removed: boolean }>('datadir_move', { newParent: dir });
      await refreshInfo();
      if (r.old_removed) toast.ok(t('settings.data.moved'));
      else toast.warn(t('settings.data.old_left'));
      await importFromFolder(undefined, true);
      await load();
    } catch (e) {
      toast.error(e);
    }
    moving = null;
  }
  /** Başka bir yerdeki (ör. USB bellek) hazır veri klasörüne geçer ve içindekileri içe aktarır. */
  async function useExisting() {
    const dir = await pickFolder(t('settings.data.use_pick')).catch((e) => (toast.error(e), null));
    if (!dir) return;
    switching = true;
    try {
      const r = await call<{ data_dir: string; imported: ImportSummary }>('datadir_choose', { path: dir });
      await refreshInfo();
      toast.ok(t('settings.data.switched', { dir: r.data_dir }));
      reportSummary(r.imported, true);
      app.installedVersion++;
      await reloadAi();
      await load();
    } catch (e) {
      toast.error(e);
    }
    switching = false;
  }
  async function scanAll() {
    scanning = true;
    await importFromFolder();
    await load();
    scanning = false;
  }
  function openDir(sub?: string) {
    call('datadir_open', { sub: sub ?? null }).catch(toast.error);
  }
  /** Ayarı kaydeder; başarısızsa ekrandaki değerler kayıtlı hâline döner. */
  async function savePatch(patch: Record<string, unknown>) {
    try {
      await call('config_set', { patch });
      toast.ok(t('common.saved'));
    } catch (e) {
      toast.error(e);
    }
    await refreshInfo();
    await load();
  }
  async function addMirror() {
    const m = newMirror.trim();
    if (!m) return;
    if (!/^https:\/\//i.test(m) || !URL.canParse(m)) return toast.warn(t('settings.data.mirror_invalid'));
    if (mirrors.includes(m)) return toast.warn(t('settings.data.mirror_exists'));
    newMirror = '';
    await savePatch({ map_mirrors: [...mirrors, m] });
  }
  async function delMirror(i: number) {
    await savePatch({ map_mirrors: mirrors.filter((_, j) => j !== i) });
  }
  async function check() {
    checking = true;
    try {
      sources = await call<any[]>('map_sources');
    } catch (e) {
      toast.error(e);
    }
    checking = false;
  }
  async function saveMax() {
    await savePatch({ max_concurrent: Number(maxc) });
  }
</script>

<h2 class="text-xl font-bold">{t('settings.data.title')}</h2>
<p class="mt-1 mb-5 text-sm text-muted">{t('settings.data.subtitle')}</p>

{#if importKind}<ImportDialog kind={importKind} onclose={() => (importKind = null)} />{/if}

<div class="card mb-5 divide-y divide-line">
  <div class="px-5 py-4">
    <div class="flex items-start gap-4">
      <HardDrive size={22} class="mt-0.5 shrink-0 text-accent-text" aria-hidden="true" />
      <div class="min-w-0 flex-1">
        <div class="text-sm font-semibold">{t('settings.data.folder')}</div>
        <div class="font-mono text-xs break-all text-muted">{status?.data_dir ?? app.info?.data_dir ?? '—'}</div>
      </div>
    </div>
    <div class="mt-4 flex flex-wrap gap-2">
      <button class="btn" onclick={() => openDir()} title={t('settings.data.open_hint')}><FolderOpen size={16} />{t('settings.data.open')}</button>
      <button class="btn" onclick={scanAll} disabled={scanning} title={t('settings.data.scan_hint')}><RefreshCw size={16} class={scanning ? 'animate-spin' : ''} />{t('settings.data.scan')}</button>
      <button class="btn" onclick={useExisting} disabled={switching || !!moving} title={t('settings.data.use_hint')}><FolderInput size={16} />{t('settings.data.use_existing')}</button>
      <button class="btn" onclick={move} disabled={!!moving || switching} title={t('settings.data.move_hint')}><FolderSync size={16} />{t('settings.data.move')}</button>
    </div>
    <p class="mt-3 text-xs leading-relaxed text-muted">{t('settings.data.auto_import_note')}</p>
  </div>
  {#if moving}
    <div class="px-5 py-4">
      <div class="mb-2 text-sm">{t('settings.data.moving', { a: fmtBytes(moving.copied), b: fmtBytes(moving.total) })}</div>
      <Progress value={moving.copied} max={moving.total} label={t('settings.data.move')} />
    </div>
  {/if}
  {#if status}
    <div class="grid gap-3 px-5 py-4 sm:grid-cols-3">
      <div><div class="label">{t('settings.data.used')}</div><div class="text-lg font-semibold">{fmtBytes(status.total)}</div></div>
      <div><div class="label">{t('settings.data.free')}</div><div class="text-lg font-semibold">{fmtBytes(status.disk?.free)}</div></div>
      <div><div class="label">{t('settings.data.last_update')}</div><div class="text-lg font-semibold">{fmtDate(status.last_update)}</div></div>
    </div>
    <div class="px-5 py-4">
      <div class="mb-3 text-sm font-semibold">{t('settings.data.contents')}</div>
      <ul class="grid gap-2 sm:grid-cols-2">
        {#each FOLDERS as f (f.dir)}
          {@const size = status.sizes?.[f.dir] ?? 0}
          {@const count = status.counts?.[f.dir] ?? 0}
          <li class="flex items-center gap-3 rounded-[10px] border border-line bg-surface-2/40 px-3 py-2.5">
            <f.icon size={18} class="shrink-0 text-accent-text" aria-hidden="true" />
            <div class="min-w-0 flex-1">
              <div class="truncate text-sm font-medium">{t('settings.data.dir.' + f.dir)}</div>
              <div class="truncate text-xs text-muted"><span class="font-mono">{f.dir}/</span> · {fmtBytes(size)}{count ? ' · ' + t('settings.data.n_files', { n: count }) : ''}</div>
            </div>
            {#if f.kind}
              <button class="btn btn-sm" onclick={() => (importKind = f.kind!)} title={t('import.title.' + f.kind)}><FileUp size={15} />{t('settings.data.import')}</button>
            {/if}
            <button class="btn-icon" aria-label={t('settings.data.open_dir', { dir: f.dir })} title={t('settings.data.open_dir', { dir: f.dir })} onclick={() => openDir(f.dir)}><FolderOpen size={16} /></button>
          </li>
        {/each}
      </ul>
    </div>
  {/if}
</div>

<div class="card mb-5 flex items-start gap-4 px-5 py-4">
  <div class="min-w-0 flex-1">
    <div class="text-sm font-semibold">{t('auto.setting')}</div>
    <p class="mt-1 text-xs leading-relaxed text-muted">{t('auto.setting_desc')}</p>
  </div>
  <label class="flex shrink-0 items-center gap-2 text-sm">
    <input type="checkbox" class="h-5 w-5 cursor-pointer accent-[var(--accent)]" checked={auto.enabled} onchange={(e) => setAutoUpdate((e.currentTarget as HTMLInputElement).checked)} />
    {auto.enabled ? t('common.on') : t('common.off')}
  </label>
</div>

<div class="card mb-5 px-5 py-4">
  <div class="text-sm font-semibold">{t('settings.data.concurrency')}</div>
  <div class="mb-3 text-xs text-muted">{t('settings.data.concurrency_desc')}</div>
  <div class="flex items-center gap-3">
    <input type="range" min="1" max="6" bind:value={maxc} onchange={saveMax} class="w-48 accent-[var(--accent)]" aria-label={t('settings.data.concurrency')} />
    <span class="text-sm font-semibold">{maxc}</span>
  </div>
</div>

<div class="card px-5 py-4">
  <div class="text-sm font-semibold">{t('settings.data.mirrors')}</div>
  <p class="mt-1 mb-3 text-xs leading-relaxed text-muted">{t('settings.data.mirrors_desc')}</p>
  <ul class="mb-3 space-y-2">
    {#each mirrors as m, i (m + i)}
      <li class="flex items-center gap-2 rounded-md bg-surface-2/60 px-3 py-2 text-xs">
        <span class="min-w-0 flex-1 truncate font-mono">{m}</span>
        <button class="btn-icon danger" aria-label={t('common.remove')} title={t('common.remove')} onclick={() => delMirror(i)}><Trash2 size={15} /></button>
      </li>
    {/each}
  </ul>
  <form class="flex gap-2" onsubmit={(e) => { e.preventDefault(); addMirror(); }}>
    <input class="input" placeholder={t('settings.data.mirror_ph')} bind:value={newMirror} aria-label={t('settings.data.mirrors')} />
    <button class="btn" type="submit"><Plus size={16} />{t('common.add')}</button>
  </form>
  <div class="mt-3 flex items-center gap-3">
    <button class="btn" onclick={check} disabled={checking || !app.online}><RefreshCw size={16} class={checking ? 'animate-spin' : ''} />{t('settings.data.check_sources')}</button>
    {#if !app.online}<span class="text-xs text-muted">{t('common.needs_internet')}</span>{/if}
  </div>
  {#if sources}
    <ul class="mt-3 space-y-1 text-xs">
      {#each sources as s (s.url)}
        <li class="flex items-center gap-2"><span class="h-2 w-2 rounded-full {s.ok ? 'bg-ok' : 'bg-danger'}"></span><span class="truncate font-mono">{s.url}</span>{#if s.official}<span class="chip">{t('settings.data.official')}</span>{/if}</li>
      {:else}
        <li class="text-muted">{t('settings.data.no_sources')}</li>
      {/each}
    </ul>
  {/if}
</div>
