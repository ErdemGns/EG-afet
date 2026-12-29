<script lang="ts">
  // Sayfa içi indirme paneli: yalnızca o sayfayla ilgili paketleri gösterir ve
  // doğrudan buradan indirmeyi sağlar (Paket Yöneticisi'ne gitmeye gerek kalmaz).
  import { Download, PackageOpen } from 'lucide-svelte';
  import PackageList from '$lib/components/PackageList.svelte';
  import { app, go, type Section } from '$lib/stores/app.svelte';
  import { catalogOf, installPackages, taskFor } from '$lib/stores/packages.svelte';
  import { t, bt, fmtBytes } from '$lib/i18n/index.svelte';

  let {
    ids,
    section = app.section,
    title = '',
    text = '',
    open = true
  }: { ids: string[]; section?: Section; title?: string; text?: string; open?: boolean } = $props();

  const entry = $derived(catalogOf(section));
  const pkgs = $derived((entry.catalog?.packages ?? []).filter((p) => ids.includes(p.id)).sort((a, b) => ids.indexOf(a.id) - ids.indexOf(b.id)));
  const missing = $derived(pkgs.filter((p) => !entry.installed.some((i) => i.id === p.id) && !taskFor(p.id)));
  const missingSize = $derived(missing.reduce((n, p) => n + p.size, 0));
  let busy = $state(false);
  async function all() {
    busy = true;
    await installPackages(missing.map((p) => p.id));
    busy = false;
  }
</script>

{#if pkgs.length}
  <details class="group mb-4" {open}>
    <summary class="mb-2 flex cursor-pointer list-none items-center gap-2 rounded-lg py-1 text-sm font-semibold select-none">
      <PackageOpen size={17} class="text-accent-text" />
      <span class="flex-1">{title || t('pkg.panel_title')}</span>
      <span class="text-xs font-normal text-muted group-open:hidden">{t('pkg.panel_show')}</span>
    </summary>
    {#if text}<p class="mb-2 text-xs text-muted">{text}</p>{/if}
    <PackageList packages={pkgs} installed={entry.installed} details={false} />
    <div class="mt-2 flex flex-wrap items-center justify-end gap-2">
      <button class="btn btn-sm btn-ghost" onclick={() => go('packages')}>{t('pkg.open_manager')}</button>
      {#if missing.length > 1}
        <button class="btn btn-sm btn-primary" disabled={busy || !app.online} onclick={all}><Download size={15} />{t('pkg.download_all', { n: missing.length, size: fmtBytes(missingSize) })}</button>
      {/if}
    </div>
  </details>
{:else if entry.error}
  <p class="mb-4 text-xs text-danger">{bt(entry.error)}</p>
{/if}
