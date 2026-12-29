<script lang="ts">
  import { Search, X } from 'lucide-svelte';
  import { tick } from 'svelte';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import Markdown from '$lib/components/Markdown.svelte';
  import Notice from '$lib/components/Notice.svelte';
  import { ss } from '$lib/stores/app.svelte';
  import { t, i18n, type Lang } from '$lib/i18n/index.svelte';
  import { foldTr } from '$lib/text';

  // Rehber içerikleri uygulamaya gömülüdür (content/tr, content/en).
  const files = import.meta.glob('/content/*/*.md', { query: '?raw', import: 'default', eager: true }) as Record<string, string>;
  interface Doc { id: string; lang: Lang; title: string; body: string }
  const docs: Doc[] = Object.entries(files)
    .map(([p, body]) => {
      const m = p.match(/\/content\/(tr|en)\/(.+)\.md$/)!;
      const title = body.match(/^#\s+(.+)$/m)?.[1]?.trim() ?? m[2];
      return { id: m[2], lang: m[1] as Lang, title, body };
    })
    .sort((a, b) => a.id.localeCompare(b.id));

  const st = ss();
  let lang = $state<Lang>(i18n.lang);
  let q = $state(st.guide.q);
  const list = $derived(docs.filter((d) => d.lang === lang));
  let sel = $state(st.guide.topic || '');
  $effect(() => {
    if (!list.some((d) => d.id === sel)) sel = list[0]?.id ?? '';
    st.guide.topic = sel;
    st.guide.q = q;
  });

  // Türkçe katlamalı (ı/i, ş/s ...) basit tam metin arama; bölüm başlığı + parça döner
  const hits = $derived.by(() => {
    const terms = foldTr(q).split(/\s+/).filter((x) => x.length > 1);
    if (!terms.length) return [];
    const out: { id: string; title: string; section: string; snippet: string; score: number }[] = [];
    for (const d of list) {
      const parts = d.body.split(/\n(?=##\s)/);
      for (const part of parts) {
        const f = foldTr(part);
        const score = terms.reduce((s, x) => s + (f.split(x).length - 1), 0);
        if (score && terms.every((x) => f.includes(x))) {
          const at = f.indexOf(terms[0]);
          const snippet = part.slice(Math.max(0, at - 60), at + 140).replace(/[#*_>]/g, '').replace(/\s+/g, ' ');
          out.push({ id: d.id, title: d.title, section: part.match(/^##\s+(.+)$/m)?.[1] ?? '', snippet, score });
        }
      }
    }
    return out.sort((a, b) => b.score - a.score).slice(0, 30);
  });
  const doc = $derived(list.find((d) => d.id === sel));

  let article = $state<HTMLElement | null>(null);
  /** Arama sonucunu açar ve eşleşen bölüme kaydırır. */
  async function openHit(h: { id: string; section: string }) {
    sel = h.id;
    await tick();
    const want = foldTr(h.section.replace(/[*_`]/g, '')).trim();
    const at = want ? [...(article?.querySelectorAll('h2') ?? [])].find((x) => foldTr(x.textContent ?? '').trim() === want) : null;
    (at ?? article)?.scrollIntoView({ block: 'start', behavior: 'smooth' });
  }
</script>

<PageHeader title={t('guide.title')} subtitle={t('guide.subtitle')}>
  {#snippet actions()}
    <Segmented label={t('common.language')} bind:value={lang} options={[{ value: 'tr' as Lang, label: 'Türkçe' }, { value: 'en' as Lang, label: 'English' }]} size="sm" />
  {/snippet}
</PageHeader>

<div class="no-print mb-4 flex items-center gap-3 rounded-[10px] border border-line bg-surface px-4 py-2.5" role="search">
  <Search size={18} class="text-muted" aria-hidden="true" />
  <input class="min-w-0 flex-1 bg-transparent py-1 outline-none" placeholder={t('guide.search_ph')} aria-label={t('guide.search_ph')} bind:value={q} />
  {#if q}<button class="btn-icon -my-1" aria-label={t('common.clear')} title={t('common.clear')} onclick={() => (q = '')}><X size={16} /></button>{/if}
</div>

{#if q.trim().length > 1}
  {#if hits.length}
    <div class="card no-print mb-5 divide-y divide-line">
      {#each hits as h, i (i)}
        <button class="block w-full px-5 py-2.5 text-left hover:bg-surface-2/60" onclick={() => openHit(h)}>
          <div class="text-sm font-semibold">{h.title}{h.section ? ' · ' + h.section : ''}</div>
          <div class="mt-0.5 text-xs text-muted">…{h.snippet}…</div>
        </button>
      {/each}
    </div>
  {:else}
    <div class="no-print mb-5"><Notice>{t('lib.no_results')}</Notice></div>
  {/if}
{/if}

<div class="grid gap-5 lg:grid-cols-[16rem_minmax(0,1fr)]">
  <nav class="no-print card h-fit py-2" aria-label={t('guide.topics')}>
    {#each list as d (d.id)}
      <button class="block w-full px-4 py-2 text-left text-sm {sel === d.id ? 'bg-accent-soft font-semibold text-accent-text' : 'hover:bg-surface-2'}" aria-current={sel === d.id} onclick={() => (sel = d.id)}>{d.title}</button>
    {/each}
  </nav>
  {#if doc}
    <article bind:this={article} class="card print-area prose-eg px-7 py-6">
      <Markdown source={doc.body} highlight={q} />
    </article>
  {/if}
</div>
<p class="mt-4 text-xs text-muted">{t('guide.note')}</p>
