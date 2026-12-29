<script lang="ts">
  import { toast } from '$lib/stores/toast.svelte';
  import { Flashlight, Copy, ArrowDownUp } from 'lucide-svelte';
  import { encode, decode, MORSE } from '$lib/morse';
  import { app } from '$lib/stores/app.svelte';
  import { t } from '$lib/i18n/index.svelte';

  let text = $state('SOS');
  let code = $state('');
  let plain = $state(app.section !== 'turkiye');
  let dir = $state<'enc' | 'dec'>('enc');
  const out = $derived(dir === 'enc' ? encode(text, plain) : decode(code));
  async function copy() {
    try {
      await navigator.clipboard.writeText(out);
      toast.ok(t('common.copied'));
    } catch {
      toast.warn(t('common.copy_failed'));
    }
  }
</script>

<div class="grid gap-4 lg:grid-cols-2">
  <div class="card px-5 py-4">
    <div class="mb-2 flex items-center justify-between">
      <span class="text-sm font-semibold">{dir === 'enc' ? t('tools.morse.text') : t('tools.morse.code')}</span>
      <button class="btn btn-sm" onclick={() => (dir = dir === 'enc' ? 'dec' : 'enc')}><ArrowDownUp size={14} />{t('tools.morse.swap')}</button>
    </div>
    {#if dir === 'enc'}
      <textarea class="input min-h-28" bind:value={text} aria-label={t('tools.morse.text')}></textarea>
      <label class="mt-2 flex items-center gap-2 text-xs text-muted"><input type="checkbox" class="accent-[var(--accent)]" bind:checked={plain} />{t('tools.morse.plain')}</label>
    {:else}
      <textarea class="input min-h-28 font-mono" bind:value={code} placeholder="... --- ... / .... . .-.. .--." aria-label={t('tools.morse.code')}></textarea>
      <p class="mt-2 text-xs text-muted">{t('tools.morse.dec_hint')}</p>
    {/if}
  </div>
  <div class="card px-5 py-4">
    <div class="mb-2 text-sm font-semibold">{t('tools.morse.result')}</div>
    <div class="min-h-28 rounded-md bg-surface-2/60 px-3 py-2 font-mono text-lg break-words" aria-live="polite">{out}</div>
    <div class="mt-3 flex flex-wrap gap-2">
      <button class="btn" onclick={copy}><Copy size={15} />{t('common.copy')}</button>
      {#if dir === 'enc'}<button class="btn btn-primary" disabled={!out} onclick={() => (app.flash = { mode: 'morse', text })}><Flashlight size={15} />{t('tools.morse.flash')}</button>{/if}
    </div>
  </div>
</div>
<details class="card mt-4 px-5 py-3">
  <summary class="cursor-pointer text-sm font-semibold">{t('tools.morse.table')}</summary>
  <div class="mt-3 grid grid-cols-3 gap-x-6 gap-y-1 font-mono text-sm sm:grid-cols-5 lg:grid-cols-8">
    {#each Object.entries(MORSE) as [k, v] (k)}<div><span class="font-bold">{k}</span> <span class="text-muted">{v}</span></div>{/each}
  </div>
</details>
