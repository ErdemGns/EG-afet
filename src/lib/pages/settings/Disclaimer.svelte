<script lang="ts">
  import { ShieldAlert } from 'lucide-svelte';
  import { t, tv } from '$lib/i18n/index.svelte';
  const items = $derived(tv<{ title: string; text: string }[]>('disclaimer.items'));
</script>

<h2 class="text-xl font-bold">{t('disclaimer.title')}</h2>
<p class="mt-1 mb-5 text-sm text-muted">{t('disclaimer.subtitle')}</p>
<div class="card divide-y divide-line">
  {#each items as it, i (i)}
    <div class="flex gap-4 px-5 py-4">
      <ShieldAlert size={20} class="mt-0.5 shrink-0 text-warn" aria-hidden="true" />
      <div><div class="text-sm font-semibold">{it.title}</div><p class="mt-1 text-sm leading-relaxed text-muted">{it.text}</p></div>
    </div>
  {/each}
</div>
