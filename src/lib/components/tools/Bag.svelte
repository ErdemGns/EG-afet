<script lang="ts">
  import { onMount } from 'svelte';
  import { RotateCcw } from 'lucide-svelte';
  import Progress from '$lib/components/Progress.svelte';
  import data from '$lib/data/checklist.json';
  import { kvGet, kvSet } from '$lib/stores/app.svelte';
  import { t, loc } from '$lib/i18n/index.svelte';

  let checked = $state<Record<string, boolean>>({});
  onMount(async () => {
    checked = await kvGet('bag_checked', {});
  });
  function toggle(id: string) {
    checked[id] = !checked[id];
    kvSet('bag_checked', checked);
  }
  function reset() {
    if (!confirm(t('tools.bag.confirm_reset'))) return;
    checked = {};
    kvSet('bag_checked', checked);
  }
  const all = data.items.flatMap((g) => g.items.map((i) => g.id + '.' + i.id));
  const done = $derived(all.filter((k) => checked[k]).length);
</script>

<div class="print-area">
  <div class="mb-4 flex flex-wrap items-center gap-3">
    <div class="min-w-48 flex-1">
      <div class="mb-1 text-sm">{t('tools.bag.progress', { n: done, total: all.length })}</div>
      <Progress value={done} max={all.length} label={t('tools.bag.title')} />
    </div>
    <button class="btn no-print" onclick={reset}><RotateCcw size={15} />{t('common.reset')}</button>
  </div>
  <div class="grid gap-4 md:grid-cols-2">
    {#each data.items as g (g.id)}
      <fieldset class="card px-5 py-4">
        <legend class="sr-only">{loc(g.title)}</legend>
        <div class="mb-2 text-sm font-semibold" aria-hidden="true">{loc(g.title)}</div>
        {#each g.items as i (i.id)}
          {@const k = g.id + '.' + i.id}
          <label class="flex cursor-pointer items-start gap-2.5 py-1 text-sm">
            <input type="checkbox" class="mt-0.5 h-4 w-4 shrink-0 accent-[var(--accent)]" checked={!!checked[k]} onchange={() => toggle(k)} />
            <span class={checked[k] ? 'text-muted line-through' : ''}>{loc(i)}</span>
          </label>
        {/each}
      </fieldset>
    {/each}
  </div>
  <p class="mt-4 text-xs text-muted">{t('common.source')}: {data.source}. {t('tools.bag.note')}</p>
</div>
