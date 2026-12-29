<script lang="ts">
  import type { Snippet } from 'svelte';
  import { Package, HardDrive, CalendarClock, Wifi, WifiOff, ShieldCheck, Download } from 'lucide-svelte';
  import { tryCall } from '$lib/api';
  import { app, go, kvGet, activeTasks } from '$lib/stores/app.svelte';
  import { t, fmtBytes, fmtDate, loc, bt } from '$lib/i18n/index.svelte';
  import Progress from './Progress.svelte';
  import PageHeader from './PageHeader.svelte';
  import checklist from '$lib/data/checklist.json';
  import { installPackages, taskFor, progressText } from '$lib/stores/packages.svelte';

  let { title, subtitle, quick }: { title: string; subtitle: string; quick: Snippet } = $props();

  let installed = $state<any[]>([]);
  let catalog = $state<any>(null);
  let status = $state<any>(null);
  let bag = $state<Record<string, boolean>>({});

  async function load() {
    const r = await tryCall<any>('catalog_get', { section: app.section }, null);
    if (r) {
      catalog = r.catalog;
      installed = r.installed;
    }
    status = await tryCall('datadir_status', undefined, null);
    bag = await kvGet('bag_checked', {});
  }
  $effect(() => {
    void app.installedVersion;
    load();
  });

  // Çanta sayfasıyla aynı anahtarlar (grup.öğe); listeden kaldırılmış eski öğeler sayılmaz
  const bagIds = checklist.items.flatMap((g) => g.items.map((i) => g.id + '.' + i.id));
  const totalItems = bagIds.length;
  const bagDone = $derived(bagIds.filter((k) => bag[k]).length);
  const basic = $derived<any[]>(catalog ? catalog.packages.filter((p: any) => p.profiles.includes('temel')) : []);
  const basicDone = $derived(basic.filter((p) => installed.some((i) => i.id === p.id)).length);
  const dataPct = $derived(basic.length ? basicDone / basic.length : 0);
  const bagPct = $derived(totalItems ? bagDone / totalItems : 0);
  const score = $derived(Math.round((dataPct * 0.6 + bagPct * 0.4) * 100));
  const sectionInstalled = $derived(installed.filter((i) => i.section === app.section || i.section === '*'));
  const running = $derived(activeTasks());
  const basicMissing = $derived(basic.filter((p) => !installed.some((i) => i.id === p.id) && !taskFor(p.id)));
  let busy = $state(false);
  // Temel paketleri doğrudan buradan indir (önce boyutu göstererek onay al)
  async function installBasic() {
    const size = basicMissing.reduce((n, p) => n + (p.size ?? 0), 0);
    if (!confirm(t('dash.confirm_basic', { n: basicMissing.length, size: fmtBytes(size) }))) return;
    busy = true;
    await installPackages(basicMissing.map((p) => p.id));
    busy = false;
  }
</script>

<PageHeader {title} {subtitle} />

<div class="grid gap-4 md:grid-cols-2 xl:grid-cols-4">
  <div class="card px-5 py-4">
    <div class="flex items-center gap-2 text-xs text-muted"><Package size={15} />{t('dash.installed')}</div>
    <div class="mt-1 text-2xl font-bold">{sectionInstalled.length}</div>
    <div class="text-xs text-muted">{t('dash.packages_section')}</div>
  </div>
  <div class="card px-5 py-4">
    <div class="flex items-center gap-2 text-xs text-muted"><HardDrive size={15} />{t('dash.disk')}</div>
    <div class="mt-1 text-2xl font-bold">{fmtBytes(status?.total)}</div>
    <div class="text-xs text-muted">{t('dash.free', { free: fmtBytes(status?.disk?.free) })}</div>
  </div>
  <div class="card px-5 py-4">
    <div class="flex items-center gap-2 text-xs text-muted"><CalendarClock size={15} />{t('dash.last_update')}</div>
    <div class="mt-1 text-2xl font-bold">{fmtDate(status?.last_update)}</div>
    <div class="text-xs text-muted">{t('dash.update_hint')}</div>
  </div>
  <div class="card px-5 py-4">
    <div class="flex items-center gap-2 text-xs text-muted">{#if app.online}<Wifi size={15} />{:else}<WifiOff size={15} />{/if}{t('dash.connection')}</div>
    <div class="mt-1 text-2xl font-bold {app.online ? 'text-ok' : 'text-warn'}">{app.online ? t('net.online') : t('net.offline')}</div>
    <div class="text-xs text-muted">{app.online ? t('dash.online_hint') : t('dash.offline_hint')}</div>
  </div>
</div>

<div class="mt-4 grid gap-4 lg:grid-cols-3">
  <div class="card px-5 py-5 lg:col-span-1">
    <div class="flex items-center gap-2 text-sm font-semibold"><ShieldCheck size={18} class="text-accent-text" />{t('dash.readiness')}</div>
    <div class="mt-3 flex items-end gap-2">
      <span class="text-5xl font-extrabold text-accent-text">{score}</span><span class="mb-1.5 text-lg text-muted">/100</span>
    </div>
    <div class="mt-4 space-y-3 text-sm">
      <div>
        <div class="mb-1 flex justify-between"><span>{t('dash.data_ready')}</span><span class="text-muted">{basicDone}/{basic.length}</span></div>
        <Progress value={dataPct * 100} label={t('dash.data_ready')} />
      </div>
      <div>
        <div class="mb-1 flex justify-between"><span>{t('dash.bag_ready')}</span><span class="text-muted">{bagDone}/{totalItems}</span></div>
        <Progress value={bagPct * 100} label={t('dash.bag_ready')} />
      </div>
    </div>
    <div class="mt-4 flex flex-wrap gap-2">
      {#if basicMissing.length}
        <button class="btn btn-primary" disabled={busy || !app.online} onclick={installBasic}><Download size={16} />{t('dash.get_basic')}</button>
      {/if}
      <button class="btn" onclick={() => { app.sections[app.section].tools.tool = 'bag'; go('tools'); }}>{t('dash.open_bag')}</button>
    </div>
  </div>
  <div class="lg:col-span-2">
    <div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">{@render quick()}</div>
  </div>
</div>

<div class="mt-4 grid gap-4 lg:grid-cols-2">
  <div class="card px-5 py-4">
    <div class="mb-3 text-sm font-semibold">{t('dash.packages_status')}</div>
    {#if sectionInstalled.length === 0}
      <p class="text-sm text-muted">{t('dash.no_packages')}</p>
    {:else}
      <ul class="divide-y divide-line text-sm">
        {#each sectionInstalled.slice(0, 8) as p (p.id)}
          <li class="flex items-center justify-between gap-3 py-2">
            <span class="min-w-0 truncate">{catalog?.packages.find((x: any) => x.id === p.id) ? loc(catalog.packages.find((x: any) => x.id === p.id).title) : p.title}</span>
            <span class="shrink-0 text-xs text-muted">{[p.size ? fmtBytes(p.size) : '', p.installed_at ? fmtDate(p.installed_at) : ''].filter(Boolean).join(' · ')}</span>
          </li>
        {/each}
      </ul>
    {/if}
  </div>
  <div class="card px-5 py-4">
    <div class="mb-3 text-sm font-semibold">{t('dash.downloads')}</div>
    {#if running.length === 0}
      <p class="text-sm text-muted">{t('dash.no_downloads')}</p>
    {:else}
      <ul class="space-y-3 text-sm">
        {#each running.slice(0, 5) as tk (tk.id)}
          <li>
            <div class="mb-1 flex justify-between gap-2"><span class="truncate">{bt(tk.label)}</span><span class="shrink-0 text-xs text-muted">{t('tasks.state.' + tk.state)}{progressText(tk) ? ' · ' + progressText(tk) : ''}</span></div>
            <Progress value={tk.downloaded} max={tk.total || 1} indeterminate={tk.total === 0 && tk.state === 'running'} label={bt(tk.label)} />
          </li>
        {/each}
      </ul>
    {/if}
  </div>
</div>
