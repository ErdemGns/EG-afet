<script lang="ts">
  // "İçe aktar" penceresi: önce veri klasöründeki ilgili alt klasörde (ör. maps/) bulunan
  // dosyaları anlamlı adlarıyla listeler; istenirse başka bir yerden dosya seçtirir.
  import { onMount } from 'svelte';
  import { FolderOpen, FileUp, X, CheckCircle2, RefreshCw, Download } from 'lucide-svelte';
  import { call, pickFiles, dataSubdir } from '$lib/api';
  import { app } from '$lib/stores/app.svelte';
  import { toast } from '$lib/stores/toast.svelte';
  import { SUBDIR, reportSummary, type Found, type ImportKind, type ImportSummary } from '$lib/stores/dataimport.svelte';
  import { t, fmtBytes } from '$lib/i18n/index.svelte';

  let { kind, onclose }: { kind: ImportKind; onclose: () => void } = $props();

  const FILTERS: Record<ImportKind, { name: string; extensions: string[] }[]> = {
    zim: [{ name: 'ZIM', extensions: ['zim'] }],
    map: [{ name: 'PMTiles', extensions: ['pmtiles'] }],
    pack: [{ name: 'SQLite', extensions: ['sqlite', 'db'] }],
    library: [{ name: 'PDF / Markdown / TXT', extensions: ['pdf', 'md', 'markdown', 'txt'] }]
  };

  let list = $state<Found[] | null>(null);
  let chosen = $state<Set<string>>(new Set());
  let busy = $state(false);
  const sub = $derived(SUBDIR[kind]);
  const fresh = $derived((list ?? []).filter((f) => !f.registered));

  async function load() {
    list = null;
    try {
      list = await call<Found[]>('datadir_scan', { kind });
      chosen = new Set(list.filter((f) => !f.registered).map((f) => f.path));
    } catch (e) {
      list = [];
      toast.error(e);
    }
  }
  $effect(() => {
    void kind;
    load();
  });

  async function run(paths: string[]) {
    if (!paths.length) return;
    busy = true;
    try {
      const s = await call<ImportSummary>('datadir_import', { kind, paths });
      reportSummary(s);
      await load();
    } catch (e) {
      toast.error(e);
    }
    busy = false;
  }
  async function browse() {
    try {
      await run(await pickFiles(FILTERS[kind], kind !== 'pack', dataSubdir(app.info?.data_dir, sub)));
    } catch (e) {
      toast.error(e);
    }
  }
  function toggle(p: string) {
    const n = new Set(chosen);
    if (n.has(p)) n.delete(p);
    else n.add(p);
    chosen = n;
  }
  let dialog: HTMLDivElement;
  // Odak pencereye alınır, kapanınca açan düğmeye döner
  onMount(() => {
    const before = document.activeElement as HTMLElement | null;
    dialog.focus();
    return () => before?.focus?.();
  });
  function onkey(e: KeyboardEvent) {
    if (e.key === 'Escape') onclose();
    if (e.key !== 'Tab') return;
    // Sekme tuşu pencerenin içinde döner
    const f = [...dialog.querySelectorAll<HTMLElement>('button:not(:disabled), input:not(:disabled)')];
    const edge = e.shiftKey ? f[0] : f[f.length - 1];
    if (document.activeElement === edge || !dialog.contains(document.activeElement) || (e.shiftKey && document.activeElement === dialog)) {
      e.preventDefault();
      (e.shiftKey ? f[f.length - 1] : f[0])?.focus();
    }
  }
</script>

<svelte:window onkeydown={onkey} />

<div class="no-print fixed inset-0 z-50 flex items-center justify-center bg-black/55 p-4" role="presentation" onclick={(e) => e.target === e.currentTarget && onclose()}>
  <div class="card flex max-h-[85vh] w-full max-w-2xl flex-col shadow-2xl outline-none" bind:this={dialog} tabindex="-1" role="dialog" aria-modal="true" aria-labelledby="imp-title">
    <div class="flex items-center gap-3 border-b border-line px-5 py-4">
      <FileUp size={20} class="text-accent-text" aria-hidden="true" />
      <div class="min-w-0 flex-1">
        <h2 id="imp-title" class="text-base font-semibold">{t('import.title.' + kind)}</h2>
        <p class="text-xs text-muted">{t('import.from_folder', { dir: sub + '/' })}</p>
      </div>
      <button class="btn-icon" aria-label={t('common.close')} title={t('common.close')} onclick={onclose}><X size={18} /></button>
    </div>

    <div class="min-h-0 flex-1 overflow-y-auto px-5 py-4">
      {#if list === null}
        <p class="flex items-center gap-2 text-sm text-muted"><RefreshCw size={15} class="animate-spin" />{t('import.scanning')}</p>
      {:else if !list.length}
        <div class="rounded-[10px] bg-surface-2/60 px-4 py-5 text-center text-sm">
          <p class="font-medium">{t('import.empty', { dir: sub + '/' })}</p>
          <p class="mt-1 text-xs text-muted">{t('import.empty_hint.' + kind)}</p>
        </div>
      {:else}
        <ul class="space-y-2">
          {#each list as f (f.path)}
            <li>
              <label class="flex cursor-pointer items-center gap-3 rounded-[10px] border px-4 py-3 transition-colors {f.registered ? 'border-line opacity-75' : chosen.has(f.path) ? 'border-accent bg-accent-soft' : 'border-line hover:border-muted'}">
                {#if f.registered}
                  <CheckCircle2 size={20} class="shrink-0 text-ok" aria-hidden="true" />
                {:else}
                  <input type="checkbox" class="h-5 w-5 shrink-0 accent-[var(--accent)]" checked={chosen.has(f.path)} onchange={() => toggle(f.path)} />
                {/if}
                <span class="min-w-0 flex-1">
                  <span class="block truncate text-sm font-semibold">{f.title}</span>
                  <span class="block truncate font-mono text-xs text-muted">{f.file} · {fmtBytes(f.size)}{f.version ? ' · ' + f.version : ''}</span>
                </span>
                <span class="chip shrink-0">{f.registered ? t('import.added') : f.section === 'turkiye' ? t('section.turkey') : t('section.world')}</span>
              </label>
            </li>
          {/each}
        </ul>
      {/if}
    </div>

    <div class="flex flex-wrap items-center gap-2 border-t border-line px-5 py-4">
      <button class="btn" onclick={() => call('datadir_open', { sub }).catch(toast.error)}><FolderOpen size={16} />{t('import.open_folder')}</button>
      <button class="btn" onclick={browse} disabled={busy}><FileUp size={16} />{t('import.browse')}</button>
      <span class="flex-1"></span>
      <button class="btn btn-primary" disabled={busy || !chosen.size || !fresh.length} onclick={() => run([...chosen])}>
        <Download size={16} />{t('import.add_selected', { n: [...chosen].filter((p) => fresh.some((f) => f.path === p)).length })}
      </button>
    </div>
  </div>
</div>
