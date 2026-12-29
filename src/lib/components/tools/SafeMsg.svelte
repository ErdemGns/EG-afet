<script lang="ts">
  import { toast } from '$lib/stores/toast.svelte';
  import { onMount } from 'svelte';
  import { Copy, MessageSquare } from 'lucide-svelte';
  import { kvGet, kvSet } from '$lib/stores/app.svelte';
  import { t, tv, i18n } from '$lib/i18n/index.svelte';
  import type { Loc } from '$lib/geo';

  let name = $state('');
  let place = $state('');
  let people = $state('');
  let needs = $state('');
  let tpl = $state(0);
  let withCoords = $state(true);
  let me = $state<Loc | null>(null);
  let copied = $state(false);
  onMount(async () => {
    const s = await kvGet<any>('safe_msg', {});
    name = s.name ?? '';
    place = s.place ?? '';
    me = await kvGet<Loc | null>('my_location', null);
  });
  const templates = $derived(tv<{ title: string; body: string }[]>('tools.safe.templates') ?? []);
  const msg = $derived.by(() => {
    const tp = templates[tpl];
    if (!tp) return '';
    const now = new Date().toLocaleString(i18n.lang === 'tr' ? 'tr-TR' : 'en-GB', { dateStyle: 'short', timeStyle: 'short' });
    const vars: Record<string, string> = { name: name || '…', place: place || '…', people: people || '—', needs: needs || '—', time: now };
    let s = tp.body.replace(/\{(\w+)\}/g, (m, k: string) => vars[k] ?? m);
    if (withCoords && me) s += ` (${me.lat.toFixed(5)}, ${me.lon.toFixed(5)})`;
    return s;
  });
  async function copy() {
    await kvSet('safe_msg', { name, place });
    try {
      await navigator.clipboard.writeText(msg);
      copied = true;
      toast.ok(t('common.copied'));
      setTimeout(() => (copied = false), 1500);
    } catch {
      toast.warn(t('common.copy_failed'));
    }
  }
</script>

<div class="grid gap-4 lg:grid-cols-2">
  <div class="card grid gap-3 px-5 py-4">
    <div class="flex flex-wrap gap-1.5" role="radiogroup" aria-label={t('tools.safe.template')}>
      {#each templates as tp, i (i)}
        <button role="radio" aria-checked={tpl === i} class="chip {tpl === i ? '!border-accent !text-accent-text' : ''}" onclick={() => (tpl = i)}>{tp.title}</button>
      {/each}
    </div>
    <label class="label">{t('tools.safe.name')}<input class="input mt-1" bind:value={name} /></label>
    <label class="label">{t('tools.safe.place')}<input class="input mt-1" bind:value={place} /></label>
    <label class="label">{t('tools.safe.people')}<input class="input mt-1" bind:value={people} /></label>
    <label class="label">{t('tools.safe.needs')}<input class="input mt-1" bind:value={needs} /></label>
    <label class="flex items-center gap-2 text-sm"><input type="checkbox" class="accent-[var(--accent)]" bind:checked={withCoords} disabled={!me} />{t('tools.safe.coords')}{!me ? ' (' + t('map.no_location') + ')' : ''}</label>
  </div>
  <div class="card px-5 py-4">
    <div class="mb-2 flex items-center gap-2 text-sm font-semibold"><MessageSquare size={16} />{t('tools.safe.preview')}</div>
    <div class="rounded-md bg-surface-2/60 px-3 py-2 text-sm whitespace-pre-line" aria-live="polite">{msg}</div>
    <div class="mt-1 text-xs {msg.length > 160 ? 'text-warn' : 'text-muted'}">{t('tools.safe.chars', { n: msg.length })}</div>
    <button class="btn btn-primary mt-3" onclick={copy}><Copy size={15} />{copied ? t('common.copied') : t('common.copy')}</button>
    <p class="mt-4 text-xs leading-relaxed text-muted">{t('tools.safe.tips')}</p>
  </div>
</div>
