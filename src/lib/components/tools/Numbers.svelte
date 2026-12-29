<script lang="ts">
  import { Phone } from 'lucide-svelte';
  import data from '$lib/data/emergency.json';
  import { app } from '$lib/stores/app.svelte';
  import { t, loc, i18n } from '$lib/i18n/index.svelte';
  import { openExternal } from '$lib/api';
  import Combobox from '$lib/components/Combobox.svelte';

  let country = $state(app.section === 'turkiye' ? 'TR' : 'EU');
  const world = $derived([...data.world].sort((a, b) => loc(a).localeCompare(loc(b), i18n.lang)).map((c) => ({ value: c.code, label: loc(c), hint: c.code })));
  const sel = $derived(data.world.find((c) => c.code === country));
</script>

{#if app.section === 'turkiye'}
  <h3 class="mb-2 text-sm font-semibold">{t('tools.numbers.turkey')}</h3>
  <div class="card mb-6 divide-y divide-line">
    {#each data.turkiye as n (n.number)}
      <div class="flex items-center gap-4 px-5 py-2.5">
        <span class="w-16 text-xl font-bold text-accent-text tabular-nums">{n.number}</span>
        <span class="flex-1 text-sm">{loc(n)}</span>
        <button class="btn btn-sm" onclick={() => openExternal('tel:' + n.number)} aria-label={t('tools.numbers.call', { n: n.number })}><Phone size={15} />{t('tools.numbers.call_short')}</button>
      </div>
    {/each}
  </div>
{/if}

<h3 class="mb-2 text-sm font-semibold">{t('tools.numbers.world')}</h3>
<div class="card px-5 py-4">
  <div class="flex flex-wrap gap-3">
    <div class="w-80 max-w-full"><Combobox options={world} bind:value={country} placeholder={t('tools.numbers.filter')} label={t('tools.numbers.country')} /></div>
  </div>
  {#if sel}
    <div class="mt-4 flex items-baseline gap-3">
      <span class="text-sm text-muted">{loc(sel)}</span>
      <span class="text-2xl font-bold text-accent-text">{sel.numbers}</span>
    </div>
  {/if}
</div>
<p class="mt-3 text-xs text-muted">{loc(data.note)}</p>
