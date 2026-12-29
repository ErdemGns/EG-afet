<script lang="ts">
  import { onMount } from 'svelte';
  import { Sunrise, Sunset, Sun } from 'lucide-svelte';
  import { sunTimes, type Loc } from '$lib/geo';
  import { kvGet } from '$lib/stores/app.svelte';
  import { localDate } from '$lib/text';
  import { t, i18n, fmtNum } from '$lib/i18n/index.svelte';
  import provinces from '$catalog/provinces.json';
  import Combobox from '$lib/components/Combobox.svelte';
  const provOpts = provinces.provinces.map((p) => ({ value: p.code, label: p.name, hint: p.code }));

  let lat = $state<number | null>(39.92);
  let lon = $state<number | null>(32.85);
  let date = $state(localDate());
  let prov = $state('');
  onMount(async () => {
    const me = await kvGet<Loc | null>('my_location', null);
    if (me) {
      lat = +me.lat.toFixed(4);
      lon = +me.lon.toFixed(4);
    }
  });
  $effect(() => {
    const p = provinces.provinces.find((x) => x.code === prov);
    if (p) {
      lat = p.lat;
      lon = p.lon;
    }
  });
  const d = $derived(new Date(date + 'T12:00:00Z'));
  const valid = $derived(!isNaN(d.getTime()) && lat != null && lon != null && Math.abs(lat) <= 90 && Math.abs(lon) <= 180);
  const s = $derived(sunTimes(d, Number(lat), Number(lon)));
  const civil = $derived(sunTimes(d, Number(lat), Number(lon), 96));
  const fmt = (x: Date | null) => (x ? x.toLocaleTimeString(i18n.lang === 'tr' ? 'tr-TR' : 'en-GB', { hour: '2-digit', minute: '2-digit' }) : '—');
  const tz = Intl.DateTimeFormat().resolvedOptions().timeZone;
</script>

<div class="grid gap-4 lg:grid-cols-2">
  <div class="card grid grid-cols-2 gap-3 px-5 py-4">
    <div class="col-span-2">
      <span class="label">{t('common.province')}</span>
      <Combobox options={provOpts} bind:value={prov} placeholder={t('tools.sun.custom')} label={t('common.province')} />
    </div>
    <label class="label">{t('tools.sun.lat')}<input class="input mt-1" type="number" step="0.0001" min="-90" max="90" bind:value={lat} /></label>
    <label class="label">{t('tools.sun.lon')}<input class="input mt-1" type="number" step="0.0001" min="-180" max="180" bind:value={lon} /></label>
    <label class="label col-span-2">{t('tools.sun.date')}<input class="input mt-1" type="date" bind:value={date} /></label>
  </div>
  <div class="card px-5 py-4" aria-live="polite">
    {#if !valid}
      <p class="text-sm text-muted">{t('tools.sun.incomplete')}</p>
    {:else if s.kind === 'normal'}
      {@const len = Math.round(s.dayLengthMin)}
      <div class="grid grid-cols-3 gap-3 text-center">
        <div><Sunrise class="mx-auto text-accent-text" size={26} /><div class="mt-1 text-xs text-muted">{t('tools.sun.sunrise')}</div><div class="text-xl font-bold">{fmt(s.sunrise)}</div></div>
        <div><Sun class="mx-auto text-accent-text" size={26} /><div class="mt-1 text-xs text-muted">{t('tools.sun.noon')}</div><div class="text-xl font-bold">{fmt(s.noon)}</div></div>
        <div><Sunset class="mx-auto text-accent-text" size={26} /><div class="mt-1 text-xs text-muted">{t('tools.sun.sunset')}</div><div class="text-xl font-bold">{fmt(s.sunset)}</div></div>
      </div>
      <div class="mt-4 text-sm">{t('tools.sun.daylength', { h: Math.floor(len / 60), m: len % 60 })}</div>
      <div class="mt-1 text-sm text-muted">{t('tools.sun.civil', { a: fmt(civil.sunrise), b: fmt(civil.sunset) })}</div>
    {:else}
      <div class="text-lg font-semibold">{t('tools.sun.' + s.kind)}</div>
    {/if}
    <p class="mt-4 text-xs text-muted">{t('tools.sun.note', { tz, lat: fmtNum(Number(lat), 4), lon: fmtNum(Number(lon), 4) })}</p>
  </div>
</div>
