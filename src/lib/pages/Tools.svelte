<script lang="ts">
  import { Backpack, Users, Droplets, HeartPulse, Phone, Flashlight, Radio, Ruler, Sunrise, BatteryCharging, Timer, MessageSquareText, AudioWaveform, Siren } from 'lucide-svelte';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import Bag from '$lib/components/tools/Bag.svelte';
  import FamilyPlan from '$lib/components/tools/FamilyPlan.svelte';
  import WaterFood from '$lib/components/tools/WaterFood.svelte';
  import FirstAid from '$lib/components/tools/FirstAid.svelte';
  import Numbers from '$lib/components/tools/Numbers.svelte';
  import Morse from '$lib/components/tools/Morse.svelte';
  import RadioGuide from '$lib/components/tools/Radio.svelte';
  import Units from '$lib/components/tools/Units.svelte';
  import Sun from '$lib/components/tools/Sun.svelte';
  import Power from '$lib/components/tools/Power.svelte';
  import TimerTool from '$lib/components/tools/Timer.svelte';
  import SafeMsg from '$lib/components/tools/SafeMsg.svelte';
  import { app, ss } from '$lib/stores/app.svelte';
  import { t } from '$lib/i18n/index.svelte';

  const st = ss();
  const TOOLS = [
    { id: 'bag', icon: Backpack, c: Bag },
    { id: 'family', icon: Users, c: FamilyPlan },
    { id: 'water', icon: Droplets, c: WaterFood },
    { id: 'firstaid', icon: HeartPulse, c: FirstAid },
    { id: 'numbers', icon: Phone, c: Numbers },
    { id: 'flash', icon: Flashlight, c: null },
    { id: 'morse', icon: AudioWaveform, c: Morse },
    { id: 'safe', icon: MessageSquareText, c: SafeMsg },
    { id: 'radio', icon: Radio, c: RadioGuide },
    { id: 'units', icon: Ruler, c: Units },
    { id: 'sun', icon: Sunrise, c: Sun },
    { id: 'power', icon: BatteryCharging, c: Power },
    { id: 'timer', icon: Timer, c: TimerTool }
  ];
  const cur = $derived(TOOLS.find((x) => x.id === st.tools.tool) ?? TOOLS[0]);
</script>

<PageHeader title={t('tools.title')} subtitle={t('tools.subtitle')} />

<div class="grid gap-5 lg:grid-cols-[15rem_minmax(0,1fr)]">
  <nav class="no-print card h-fit py-2" aria-label={t('tools.title')}>
    {#each TOOLS as x (x.id)}
      <button
        class="flex w-full items-center gap-2.5 px-4 py-2 text-left text-sm {cur.id === x.id ? 'bg-accent-soft font-semibold text-accent-text' : 'hover:bg-surface-2'}"
        aria-current={cur.id === x.id ? 'page' : undefined}
        onclick={() => (st.tools.tool = x.id)}
      >
        <x.icon size={17} aria-hidden="true" />{t('tools.' + x.id + '.title')}
      </button>
    {/each}
  </nav>
  <section aria-labelledby="tool-h">
    <h2 id="tool-h" class="no-print mb-1 text-lg font-semibold">{t('tools.' + cur.id + '.title')}</h2>
    <p class="no-print mb-4 text-sm text-muted">{t('tools.' + cur.id + '.desc')}</p>
    {#if cur.id === 'flash'}
      <div class="grid gap-4 sm:grid-cols-3">
        <button class="card flex flex-col items-center gap-2 px-5 py-8 hover:border-accent" onclick={() => (app.flash = { mode: 'light' })}>
          <Flashlight size={34} class="text-accent-text" /><span class="font-semibold">{t('tools.flash.light')}</span><span class="text-xs text-muted">{t('tools.flash.light_desc')}</span>
        </button>
        <button class="card flex flex-col items-center gap-2 px-5 py-8 hover:border-danger" onclick={() => (app.flash = { mode: 'sos' })}>
          <Siren size={34} class="text-danger" /><span class="font-semibold">{t('tools.flash.sos')}</span><span class="text-xs text-muted">{t('tools.flash.sos_desc')}</span>
        </button>
        <button class="card flex flex-col items-center gap-2 px-5 py-8 hover:border-accent" onclick={() => (st.tools.tool = 'morse')}>
          <AudioWaveform size={34} class="text-accent-text" /><span class="font-semibold">{t('tools.flash.morse')}</span><span class="text-xs text-muted">{t('tools.flash.morse_desc')}</span>
        </button>
      </div>
      <p class="mt-4 text-xs text-muted">{t('tools.flash.note')}</p>
    {:else if cur.c}
      {#key cur.id}<cur.c />{/key}
    {/if}
  </section>
</div>
