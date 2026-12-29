<script lang="ts">
  import data from '$lib/data/radio.json';
  import { t, loc } from '$lib/i18n/index.svelte';
  import Notice from '$lib/components/Notice.svelte';
</script>

<div class="mb-4"><Notice kind="warn">{t('tools.radio.legal')}</Notice></div>
{#each data as g, gi (gi)}
  <h3 class="mt-4 mb-2 text-sm font-semibold">{loc(g.group)}</h3>
  <div class="card divide-y divide-line">
    {#each g.rows as r (r.name)}
      <div class="grid gap-1 px-5 py-2.5 xl:grid-cols-[14rem_12rem_1fr] xl:gap-4">
        <span class="text-sm font-semibold">{r.name}</span>
        <span class="font-mono text-xs text-accent-text">{r.freq}</span>
        <span class="text-sm text-muted">{loc(r)}</span>
      </div>
    {/each}
  </div>
{/each}
<div class="card mt-5 px-5 py-4 text-sm leading-relaxed">
  <div class="mb-1 font-semibold">{t('tools.radio.protocol_title')}</div>
  <ol class="list-decimal space-y-1 pl-5 text-muted">
    {#each [0, 1, 2, 3, 4] as i (i)}<li>{t('tools.radio.protocol.' + i)}</li>{/each}
  </ol>
</div>
