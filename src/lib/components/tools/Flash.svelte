<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { X, Volume2, VolumeX } from 'lucide-svelte';
  import { app } from '$lib/stores/app.svelte';
  import { t } from '$lib/i18n/index.svelte';
  import { encode, timeline, SOS, unitMs } from '$lib/morse';

  // Tam ekran fener / SOS / Mors ışığı. Ekran parlaklığı işletim sisteminden
  // ayarlanır; uygulama ekranı beyaz yapar ve uyku kilidi ister.
  const mode = app.flash?.mode ?? 'light';
  const text = app.flash?.text ?? '';
  let on = $state(mode === 'light');
  let sound = $state(false);
  let wpm = $state(mode === 'sos' ? 8 : 10);
  let color = $state('#ffffff');
  let timer: ReturnType<typeof setTimeout> | undefined;
  let audio: AudioContext | null = null;
  let osc: OscillatorNode | null = null;
  let gain: GainNode | null = null;
  let wake: any = null;
  let closeBtn: HTMLButtonElement;
  let gone = false; // izin beklerken kapatıldıysa kilit/tam ekran açık kalmasın

  const code = mode === 'sos' ? SOS : encode(text, true);
  const seq = timeline(code);

  function setTone(v: boolean) {
    if (!sound) return;
    if (!audio) {
      audio = new AudioContext();
      osc = audio.createOscillator();
      gain = audio.createGain();
      osc.frequency.value = 700;
      gain.gain.value = 0;
      osc.connect(gain).connect(audio.destination);
      osc.start();
    }
    gain!.gain.setTargetAtTime(v ? 0.25 : 0, audio.currentTime, 0.005);
  }

  function run(i = 0) {
    if (mode === 'light') return;
    if (i >= seq.length) {
      on = false;
      setTone(false);
      timer = setTimeout(() => run(0), unitMs(wpm) * 7);
      return;
    }
    const [v, n] = seq[i];
    on = v;
    setTone(v);
    timer = setTimeout(() => run(i + 1), unitMs(wpm) * n);
  }

  function close() {
    app.flash = null;
  }
  function key(e: KeyboardEvent) {
    if (e.key === 'Escape') close();
  }

  onMount(async () => {
    closeBtn?.focus();
    try {
      wake = await (navigator as any).wakeLock?.request('screen');
      if (gone) wake?.release?.();
    } catch {
      /* desteklenmiyor */
    }
    try {
      if (!gone) await document.documentElement.requestFullscreen?.();
      if (gone) leaveFullscreen();
    } catch {
      /* izin yok */
    }
    if (!gone) run(0);
  });
  function leaveFullscreen() {
    if (document.fullscreenElement) document.exitFullscreen().catch(() => {});
  }
  onDestroy(() => {
    gone = true;
    clearTimeout(timer);
    try {
      osc?.stop();
      audio?.close();
      wake?.release?.();
    } catch {
      /* yok say */
    }
    leaveFullscreen();
  });
</script>

<svelte:window onkeydown={key} />

<div
  class="fixed inset-0 z-[100] flex flex-col"
  style="background:{on ? color : '#000'}"
  role="dialog"
  aria-modal="true"
  aria-label={t('tools.flash.' + mode)}
>
  <div class="flex items-center gap-2 p-4" style="color:{on ? '#000' : '#fff'}">
    <span class="flex-1 text-lg font-bold">{t('tools.flash.' + mode)}{mode === 'morse' ? ': ' + text : ''}</span>
    {#if mode !== 'light'}
      <label class="flex items-center gap-2 text-sm">
        {t('tools.flash.speed')}
        <input type="range" min="4" max="20" bind:value={wpm} aria-label={t('tools.flash.speed')} />
      </label>
      <button class="rounded-md border border-current px-3 py-2" aria-pressed={sound} aria-label={t('tools.flash.sound')} onclick={() => ((sound = !sound), !sound && gain && (gain.gain.value = 0))}>
        {#if sound}<Volume2 size={20} />{:else}<VolumeX size={20} />{/if}
      </button>
    {:else}
      {#each ['#ffffff', '#ff2a2a', '#ffcc00'] as c (c)}
        <button class="h-9 w-9 rounded-full border-2 border-black/40" style="background:{c}" aria-label={c} onclick={() => (color = c)}></button>
      {/each}
    {/if}
    <button bind:this={closeBtn} class="rounded-md border border-current px-3 py-2 text-base font-semibold" onclick={close}><X size={20} class="inline" /> {t('common.close')} (Esc)</button>
  </div>
  <div class="flex flex-1 items-center justify-center">
    {#if mode !== 'light'}<span class="font-mono text-2xl tracking-widest" style="color:{on ? '#000' : '#555'}">{code}</span>{/if}
  </div>
  <p class="p-4 text-center text-sm" style="color:{on ? '#333' : '#888'}">{t('tools.flash.hint')}</p>
</div>
