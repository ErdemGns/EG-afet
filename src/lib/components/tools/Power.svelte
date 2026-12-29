<script lang="ts">
  import { onMount } from 'svelte';
  import { Plus, Trash2 } from 'lucide-svelte';
  import { kvGet, kvSet } from '$lib/stores/app.svelte';
  import { t, fmtNum } from '$lib/i18n/index.svelte';

  interface Dev { name: string; watts: number; hours: number }
  // Kapasite: Wh doğrudan ya da mAh × V / 1000. Verim: invertör/dönüştürücü kaybı.
  let mode = $state<'wh' | 'mah'>('mah');
  let wh = $state(500);
  let mah = $state(20000);
  let volts = $state(3.7);
  let eff = $state(85);
  let solarW = $state(0);
  let sunH = $state(4);
  let devices = $state<Dev[]>([]);
  let loaded = $state(false);
  const num = (v: unknown) => Math.max(0, Number(v) || 0);
  onMount(async () => {
    devices = await kvGet<Dev[]>('power_devices', [
      { name: t('tools.power.dev_phone'), watts: 5, hours: 2 },
      { name: t('tools.power.dev_led'), watts: 3, hours: 5 },
      { name: t('tools.power.dev_radio'), watts: 2, hours: 3 }
    ]);
    loaded = true;
  });
  // Kayıtlı liste okunmadan boş liste yazılmasın
  $effect(() => {
    const list = $state.snapshot(devices);
    if (loaded) kvSet('power_devices', list);
  });
  const cap = $derived(mode === 'wh' ? num(wh) : (num(mah) * num(volts)) / 1000);
  const usable = $derived(cap * (Math.min(100, num(eff)) / 100));
  const daily = $derived(devices.reduce((s, d) => s + num(d.watts) * num(d.hours), 0));
  // güneş paneli: tepe güç × eşdeğer tam güneş saati × ~%70 sistem verimi
  const solar = $derived(num(solarW) * num(sunH) * 0.7);
  const net = $derived(daily - solar);
  const days = $derived(net <= 0 ? Infinity : usable / net);
</script>

<div class="grid gap-4 lg:grid-cols-2">
  <div class="card px-5 py-4">
    <div class="mb-3 text-sm font-semibold">{t('tools.power.battery')}</div>
    <div class="mb-3 flex gap-2 text-sm">
      <label class="flex items-center gap-1.5"><input type="radio" bind:group={mode} value="mah" class="accent-[var(--accent)]" />mAh</label>
      <label class="flex items-center gap-1.5"><input type="radio" bind:group={mode} value="wh" class="accent-[var(--accent)]" />Wh</label>
    </div>
    <div class="grid grid-cols-2 gap-3">
      {#if mode === 'mah'}
        <label class="label">mAh<input class="input mt-1" type="number" min="0" bind:value={mah} /></label>
        <label class="label">{t('tools.power.volts')}<input class="input mt-1" type="number" step="0.1" min="0.1" bind:value={volts} /></label>
      {:else}
        <label class="label col-span-2">Wh<input class="input mt-1" type="number" min="0" bind:value={wh} /></label>
      {/if}
      <label class="label">{t('tools.power.eff')} (%)<input class="input mt-1" type="number" min="10" max="100" bind:value={eff} /></label>
      <span></span>
      <label class="label">{t('tools.power.solar_w')}<input class="input mt-1" type="number" min="0" bind:value={solarW} /></label>
      <label class="label">{t('tools.power.sun_h')}<input class="input mt-1" type="number" min="0" max="12" step="0.5" bind:value={sunH} /></label>
    </div>
    <p class="mt-3 text-xs text-muted">{t('tools.power.volts_hint')}</p>
  </div>
  <div class="card px-5 py-4" aria-live="polite">
    <div class="text-sm text-muted">{t('tools.power.usable')}</div>
    <div class="text-2xl font-bold">{fmtNum(usable, 1)} Wh</div>
    <div class="mt-3 text-sm text-muted">{t('tools.power.daily')}</div>
    <div class="text-2xl font-bold">{fmtNum(daily, 1)} Wh</div>
    {#if solar > 0}<div class="mt-1 text-sm text-ok">+ {fmtNum(solar, 1)} Wh {t('tools.power.solar_gain')}</div>{/if}
    <div class="mt-4 rounded-md bg-accent-soft px-3 py-2 text-lg font-semibold text-accent-text">
      {#if days === Infinity}{t('tools.power.sustainable')}{:else}{t('tools.power.lasts', { d: fmtNum(days, 1), h: fmtNum(days * 24, 0) })}{/if}
    </div>
  </div>
</div>
<div class="card mt-4 px-5 py-4">
  <div class="mb-2 text-sm font-semibold">{t('tools.power.devices')}</div>
  <div class="grid grid-cols-[1fr_6rem_6rem_2.25rem] gap-2 text-xs text-muted"><span>{t('common.name')}</span><span>W</span><span>{t('tools.power.hours')}</span><span></span></div>
  {#each devices as d, i (i)}
    <div class="mt-1.5 grid grid-cols-[1fr_6rem_6rem_2.25rem] items-center gap-2">
      <input class="input" bind:value={d.name} aria-label={t('common.name')} />
      <input class="input" type="number" min="0" step="0.1" bind:value={d.watts} aria-label="W" />
      <input class="input" type="number" min="0" max="24" step="0.5" bind:value={d.hours} aria-label={t('tools.power.hours')} />
      <button class="btn-icon danger" aria-label={t('common.remove')} title={t('common.remove')} onclick={() => devices.splice(i, 1)}><Trash2 size={15} /></button>
    </div>
  {/each}
  <button class="btn mt-3" onclick={() => devices.push({ name: '', watts: 1, hours: 1 })}><Plus size={15} />{t('common.add')}</button>
  <p class="mt-3 text-xs text-muted">{t('tools.power.watts_hint')}</p>
</div>
