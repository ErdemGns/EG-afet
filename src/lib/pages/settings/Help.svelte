<script lang="ts">
  import { t, tv } from '$lib/i18n/index.svelte';
  const steps = $derived(tv<{ title: string; text: string }[]>('help.steps'));
  const faq = $derived(tv<{ q: string; a: string }[]>('help.faq'));
</script>

<h2 class="text-xl font-bold">{t('help.title')}</h2>
<p class="mt-1 mb-5 text-sm text-muted">{t('help.subtitle')}</p>
<ol class="card mb-6 divide-y divide-line">
  {#each steps as s, i (i)}
    <li class="flex gap-4 px-5 py-4">
      <span class="flex h-7 w-7 shrink-0 items-center justify-center rounded-full bg-accent text-sm font-bold text-on-accent">{i + 1}</span>
      <div><div class="text-sm font-semibold">{s.title}</div><p class="mt-0.5 text-sm text-muted">{s.text}</p></div>
    </li>
  {/each}
</ol>
<h3 class="mb-2 text-sm font-semibold">{t('help.faq_title')}</h3>
<div class="card divide-y divide-line">
  {#each faq as f, i (i)}
    <details class="group px-5 py-3">
      <summary class="cursor-pointer text-sm font-medium">{f.q}</summary>
      <p class="mt-2 text-sm leading-relaxed text-muted">{f.a}</p>
    </details>
  {/each}
</div>
