<script lang="ts">
  // İl haritası indirici: il adını yazarak seçme, anlaşılır ayrıntı seçenekleri ve tahmini boyut,
  // indirme durumunun aynı kartta gösterilmesi.
  import { MapPinned, Download, CheckCircle2, Trash2 } from 'lucide-svelte';
  import Combobox from '$lib/components/Combobox.svelte';
  import TaskInline from '$lib/components/TaskInline.svelte';
  import { call } from '$lib/api';
  import { app } from '$lib/stores/app.svelte';
  import { catalogOf, taskFor, removePackage } from '$lib/stores/packages.svelte';
  import { toast } from '$lib/stores/toast.svelte';
  import { t, fmtBytes, bt } from '$lib/i18n/index.svelte';
  import provinces from '$catalog/provinces.json';

  let { compact = false }: { compact?: boolean } = $props();

  // Tüm Türkiye kutusu (katalogdaki map-tr-* paketleri) ve bu kutu için yaklaşık boyutlar
  const TR_AREA = (44.9 - 25.5) * (42.2 - 35.8);
  const TR_SIZE: Record<number, number> = { 12: 471_859_200, 14: 1_450_000_000, 15: 2_621_440_000 };
  const LEVELS = [12, 14, 15] as const;

  let code = $state('');
  let zoom = $state<12 | 14 | 15>(14);
  let busy = $state(false);

  const prov = $derived(provinces.provinces.find((p: any) => p.code === code) as any);
  const est = (z: number) => {
    if (!prov?.bbox) return 0;
    const [w, s, e, n] = prov.bbox;
    return Math.max(2_000_000, (TR_SIZE[z] * ((e - w) * (n - s))) / TR_AREA);
  };
  const pkgId = $derived(code ? `map-tr-il-${code}` : '');
  const entry = $derived(catalogOf('turkiye'));
  const installed = $derived(pkgId ? entry.installed.find((i) => i.id === pkgId) : undefined);
  const tk = $derived(pkgId ? taskFor(pkgId) : undefined);
  const options = provinces.provinces.map((p: any) => ({ value: p.code, label: p.name, hint: p.code }));
  // Kurulu il haritaları (öncelikli gösterim)
  const installedProvs = $derived(entry.installed.filter((i) => i.id.startsWith('map-tr-il-')));

  async function start() {
    if (!code) return;
    if (!app.online) {
      toast.warn(t('common.needs_internet'));
      return;
    }
    busy = true;
    try {
      await call('map_install_province', { code, maxzoom: zoom });
      toast.ok(t('pkg.province_started', { name: prov?.name ?? code }));
    } catch (e) {
      toast.error(e);
    }
    busy = false;
  }
</script>

<section class="card px-4 py-4 sm:px-5" aria-labelledby="pmd-title">
  <h3 id="pmd-title" class="mb-1 flex items-center gap-2 text-sm font-semibold"><MapPinned size={17} class="text-accent-text" />{t('pkg.province_map')}</h3>
  <p class="mb-3 text-xs leading-relaxed text-muted">{t('pkg.province_map_desc2')}</p>

  {#if installedProvs.length}
    <div class="mb-3 flex flex-wrap gap-1.5">
      {#each installedProvs as ip (ip.id)}
        <button class="chip !border-ok/40 !py-1 !text-ok hover:!border-ok" onclick={() => (code = ip.id.replace('map-tr-il-', ''))}><CheckCircle2 size={12} />{ip.title}</button>
      {/each}
    </div>
  {/if}

  <div class="grid gap-3 {compact ? '' : 'md:grid-cols-[16rem_1fr]'}">
    <div>
      <label class="label" for="pmd-prov">{t('common.province')}</label>
      <Combobox id="pmd-prov" {options} bind:value={code} placeholder={t('pkg.province_ph')} label={t('common.province')} />
    </div>
    <fieldset>
      <legend class="label">{t('pkg.detail_level')}</legend>
      <div class="grid gap-2 sm:grid-cols-3">
        {#each LEVELS as z (z)}
          <label class="flex cursor-pointer flex-col gap-1 rounded-[10px] border p-3 text-sm transition-colors {zoom === z ? 'border-accent bg-accent-soft' : 'border-line hover:border-muted'}">
            <span class="flex items-center gap-2 font-semibold">
              <input type="radio" name="pmd-zoom" class="h-4 w-4 accent-[var(--accent)]" value={z} bind:group={zoom} />
              {t(`pkg.z${z}_title`)}
            </span>
            <span class="text-xs leading-relaxed text-muted">{t(`pkg.z${z}_desc`)}</span>
            <span class="text-xs font-medium {zoom === z ? 'text-accent-text' : 'text-muted'}">{prov ? '≈ ' + fmtBytes(est(z)) : t(`pkg.z${z}_rel`)}</span>
          </label>
        {/each}
      </div>
    </fieldset>
  </div>

  <div class="mt-3 flex flex-wrap items-center gap-3">
    {#if tk}
      <div class="min-w-0 flex-1"><TaskInline task={tk} label={bt(tk.label)} /></div>
    {:else}
      {#if installed}
        <span class="flex flex-1 items-center gap-2 text-sm text-ok"><CheckCircle2 size={16} />{t('pkg.province_installed', { name: prov?.name ?? '' })} · {fmtBytes(installed.size)}</span>
        <button class="btn btn-sm btn-ghost btn-danger" onclick={() => removePackage(pkgId)}><Trash2 size={15} />{t('common.remove')}</button>
      {:else}
        <span class="flex-1 text-xs text-muted">{code ? t('pkg.province_tool_note') : t('pkg.province_pick')}</span>
      {/if}
      <button class="btn btn-primary" disabled={!code || busy || !app.online} onclick={start}>
        <Download size={16} />{installed ? t('pkg.province_redownload') : t('pkg.download_province')}{prov ? ` (≈ ${fmtBytes(est(zoom))})` : ''}
      </button>
    {/if}
  </div>
</section>
