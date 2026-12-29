<script lang="ts">
  import { Phone, Ban } from 'lucide-svelte';
  import data from '$lib/data/firstaid.json';
  import Notice from '$lib/components/Notice.svelte';
  import { t, loc, i18n } from '$lib/i18n/index.svelte';

  let sel = $state(data.topics[0].id);
  const topic = $derived(data.topics.find((x) => x.id === sel)!);
  const steps = $derived((topic.steps as Record<string, string[]>)[i18n.lang] ?? topic.steps.tr);
</script>

<div class="mb-4"><Notice kind="warn">{t('tools.firstaid.disclaimer')}</Notice></div>
<div class="grid gap-4 lg:grid-cols-[16rem_minmax(0,1fr)]">
  <nav class="card h-fit py-2" aria-label={t('tools.firstaid.title')}>
    {#each data.topics as tp (tp.id)}
      <button class="block w-full px-4 py-2 text-left text-sm {sel === tp.id ? 'bg-accent-soft font-semibold text-accent-text' : 'hover:bg-surface-2'}" aria-current={sel === tp.id} onclick={() => (sel = tp.id)}>{loc(tp.title)}</button>
    {/each}
  </nav>
  <article class="card print-area px-6 py-5">
    <h3 class="text-lg font-bold">{loc(topic.title)}</h3>
    <ol class="mt-3 space-y-2.5">
      {#each steps as s, i (i)}
        <li class="flex gap-3 text-[0.95rem] leading-relaxed">
          <span class="flex h-6 w-6 shrink-0 items-center justify-center rounded-full bg-accent text-xs font-bold text-on-accent">{i + 1}</span>
          <span>{s}</span>
        </li>
      {/each}
    </ol>
    <div class="mt-4 flex items-start gap-2 rounded-md border border-danger/40 bg-danger/10 px-3 py-2 text-sm"><Ban size={16} class="mt-0.5 shrink-0 text-danger" />{loc(topic.dont)}</div>
    <div class="mt-4 flex items-center gap-2 text-sm font-semibold"><Phone size={15} class="text-accent-text" />{t('tools.firstaid.call')}</div>
    <div class="mt-4 border-t border-line pt-3 text-xs text-muted">
      <div class="mb-1 font-semibold">{t('common.sources')}</div>
      <ul class="space-y-0.5">
        {#each topic.sources as sid (sid)}
          {@const s = data.sources.find((x) => x.id === sid)}
          {#if s}<li>{s.title} — {s.url.replace('https://', '')}</li>{/if}
        {/each}
      </ul>
    </div>
  </article>
</div>
