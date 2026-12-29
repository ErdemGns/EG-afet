<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { Play, Pause, RotateCcw } from 'lucide-svelte';
  import { kvGet, kvSet } from '$lib/stores/app.svelte';
  import { timer, timerStart, timerPause, timerReset, timerPreset } from '$lib/stores/timer.svelte';
  import { t } from '$lib/i18n/index.svelte';

  let notes = $state('');
  let saved = $state(false);
  let saveT: ReturnType<typeof setTimeout> | undefined;

  onMount(async () => {
    notes = await kvGet('tool_notes', '');
  });
  // Sayfadan çıkarken bekleyen not kaydı hemen yazılır
  onDestroy(() => {
    if (!saveT) return;
    clearTimeout(saveT);
    kvSet('tool_notes', notes);
  });
  function onNotes() {
    saved = false;
    clearTimeout(saveT);
    saveT = setTimeout(async () => {
      saveT = undefined;
      await kvSet('tool_notes', notes);
      saved = true;
    }, 500);
  }
  const mm = $derived(String(Math.floor(timer.left / 60)).padStart(2, '0'));
  const ss = $derived(String(timer.left % 60).padStart(2, '0'));
</script>

<div class="grid gap-4 lg:grid-cols-2">
  <div class="card px-5 py-5 text-center">
    <div class="font-mono text-6xl font-bold tabular-nums {timer.left === 0 ? 'text-danger' : ''}" role="timer" aria-live="off">{mm}:{ss}</div>
    {#if timer.left === 0}<div class="mt-1 text-sm font-semibold text-danger" role="alert">{t('tools.timer.done')}</div>{/if}
    <div class="mt-4 flex justify-center gap-2">
      {#if timer.running}<button class="btn" onclick={timerPause}><Pause size={16} />{t('tools.timer.pause')}</button>
      {:else}<button class="btn btn-primary" onclick={timerStart}><Play size={16} />{t('tools.timer.start')}</button>{/if}
      <button class="btn" onclick={timerReset}><RotateCcw size={16} />{t('common.reset')}</button>
    </div>
    <div class="mt-4 flex flex-wrap justify-center gap-1.5">
      {#each [1, 5, 10, 15, 30, 60] as m (m)}<button class="chip" onclick={() => timerPreset(m)}>{m} {t('tools.timer.min')}</button>{/each}
    </div>
    <label class="mt-3 inline-flex items-center gap-2 text-sm">{t('tools.timer.custom')}<input class="input !w-24" type="number" min="1" max="1440" bind:value={timer.minutes} onchange={timerReset} /></label>
  </div>
  <div class="card flex flex-col px-5 py-4">
    <div class="mb-2 flex items-center justify-between text-sm font-semibold">{t('tools.timer.notes')}<span class="text-xs font-normal text-muted">{saved ? t('common.saved') : ''}</span></div>
    <textarea class="input min-h-48 flex-1" bind:value={notes} oninput={onNotes} placeholder={t('tools.timer.notes_ph')} aria-label={t('tools.timer.notes')}></textarea>
  </div>
</div>
