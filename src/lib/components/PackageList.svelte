<script lang="ts">
  // Katalog paketlerini durumlarıyla listeler: kurulu, indiriliyor (ilerleme + duraklat/sürdür/iptal),
  // hata (nedeni ve yeniden dene) veya tek tıkla "İndir". Kurulu içerikler her zaman üstte gösterilir.
  import { Download, Trash2, CheckCircle2 } from 'lucide-svelte';
  import TaskInline from '$lib/components/TaskInline.svelte';
  import { app } from '$lib/stores/app.svelte';
  import { taskFor, installPackages, removePackage, type Pkg, type Installed } from '$lib/stores/packages.svelte';
  import { t, loc, fmtBytes } from '$lib/i18n/index.svelte';

  let {
    packages,
    installed,
    selectable = false,
    selected = $bindable(new Set<string>()),
    details = true
  }: { packages: Pkg[]; installed: Installed[]; selectable?: boolean; selected?: Set<string>; details?: boolean } = $props();

  const inst = (id: string) => installed.find((i) => i.id === id);
  const sorted = $derived([...packages].sort((a, b) => Number(!!inst(b.id)) - Number(!!inst(a.id))));
  let busy = $state<Record<string, boolean>>({});

  function toggle(id: string) {
    const s = new Set(selected);
    s.has(id) ? s.delete(id) : s.add(id);
    selected = s;
  }
  async function install(id: string) {
    busy[id] = true;
    await installPackages([id]);
    busy[id] = false;
  }
</script>

<ul class="card divide-y divide-line">
  {#each sorted as p (p.id)}
    {@const done = inst(p.id)}
    {@const tk = taskFor(p.id)}
    <li class="flex flex-wrap items-start gap-3 px-4 py-3.5 sm:px-5">
      {#if selectable}
        <input
          type="checkbox"
          class="mt-0.5 h-5 w-5 shrink-0 cursor-pointer accent-[var(--accent)] disabled:cursor-not-allowed"
          disabled={!!done || !!tk}
          checked={selected.has(p.id)}
          onchange={() => toggle(p.id)}
          aria-label={loc(p.title)}
        />
      {/if}
      <div class="min-w-0 flex-1">
        <div class="flex flex-wrap items-center gap-2 text-sm font-semibold">
          {loc(p.title)}
          {#if done}<span class="chip !border-ok/40 !text-ok"><CheckCircle2 size={12} />{t('pkg.installed')}</span>{/if}
          {#if details}{#each p.profiles as pr (pr)}<span class="chip">{t('pkg.profile.' + pr)}</span>{/each}{/if}
        </div>
        <p class="mt-0.5 text-xs leading-relaxed text-muted">{loc(p.description)}</p>
        <div class="mt-1 flex flex-wrap gap-x-4 gap-y-0.5 text-[0.72rem] text-muted">
          <span>{t('pkg.size')}: {done && done.size ? fmtBytes(done.size) : (p.size_estimated ? '≈ ' : '') + fmtBytes(p.size)}</span>
          {#if details}
            <span>{t('pkg.source')}: {p.source}</span>
            <span>{t('pkg.license')}: {p.license}</span>
          {/if}
          {#if done?.version}<span>{t('pkg.version')}: {done.version}</span>{/if}
        </div>
        {#if tk}
          <div class="mt-2.5"><TaskInline task={tk} label={loc(p.title)} /></div>
        {/if}
      </div>
      {#if !tk}
      <div class="flex shrink-0 items-center gap-1.5">
        {#if done}
          <button class="btn btn-sm btn-ghost btn-danger" title={t('common.remove')} onclick={() => removePackage(p.id)}><Trash2 size={15} />{t('common.remove')}</button>
        {:else}
          <button class="btn btn-sm btn-primary" disabled={busy[p.id] || !app.online} title={app.online ? '' : t('common.needs_internet')} onclick={() => install(p.id)}>
            <Download size={15} />{busy[p.id] ? t('common.loading') : t('common.download')}
          </button>
        {/if}
      </div>
      {/if}
    </li>
  {/each}
</ul>
