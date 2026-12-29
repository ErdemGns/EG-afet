<script lang="ts">
  import { t, fmtNum } from '$lib/i18n/index.svelte';

  type Cat = { id: string; units: Record<string, number> };
  // Her birimin temel birime oranı (uzunluk: m, kütle: kg, hacim: L, hız: m/s, alan: m², enerji: J, basınç: Pa)
  const CATS: Cat[] = [
    { id: 'length', units: { mm: 0.001, cm: 0.01, m: 1, km: 1000, in: 0.0254, ft: 0.3048, yd: 0.9144, mi: 1609.344, nmi: 1852 } },
    { id: 'mass', units: { g: 0.001, kg: 1, t: 1000, oz: 0.028349523125, lb: 0.45359237 } },
    { id: 'volume', units: { mL: 0.001, L: 1, 'm³': 1000, 'US gal': 3.785411784, 'UK gal': 4.54609, 'US cup': 0.2365882365, 'fl oz': 0.0295735295625 } },
    { id: 'speed', units: { 'm/s': 1, 'km/h': 1 / 3.6, mph: 0.44704, kn: 0.514444 } },
    { id: 'area', units: { 'm²': 1, 'da (dönüm)': 1000, ha: 10000, 'km²': 1e6, acre: 4046.8564224, 'ft²': 0.09290304 } },
    { id: 'energy', units: { J: 1, kJ: 1000, cal: 4.184, kcal: 4184, Wh: 3600, kWh: 3.6e6, BTU: 1055.05585 } },
    { id: 'pressure', units: { Pa: 1, kPa: 1000, bar: 1e5, atm: 101325, psi: 6894.757293, mmHg: 133.322387 } }
  ];
  let cat = $state('length');
  let val = $state(1);
  let from = $state('km');
  // sıcaklık ayrı (doğrusal değil)
  let tVal = $state<number | null>(20); // boş kutu null verir
  let tFrom = $state<'C' | 'F' | 'K'>('C');
  const c = $derived(CATS.find((x) => x.id === cat)!);
  $effect(() => {
    if (!(from in c.units)) from = Object.keys(c.units)[0];
  });
  const base = $derived((Number(val) || 0) * (c.units[from] ?? 1));
  const tc = $derived(tVal == null ? null : tFrom === 'C' ? tVal : tFrom === 'F' ? ((tVal - 32) * 5) / 9 : tVal - 273.15);
</script>

<div class="grid gap-4 lg:grid-cols-2">
  <div class="card px-5 py-4">
    <div class="mb-3 flex flex-wrap gap-1.5" role="tablist">
      {#each CATS as x (x.id)}
        <button role="tab" aria-selected={cat === x.id} class="chip {cat === x.id ? '!border-accent !text-accent-text' : ''}" onclick={() => (cat = x.id)}>{t('tools.units.' + x.id)}</button>
      {/each}
    </div>
    <div class="flex gap-2">
      <input class="input" type="number" step="any" bind:value={val} aria-label={t('tools.units.value')} />
      <select class="input !w-40" bind:value={from} aria-label={t('tools.units.from')}>
        {#each Object.keys(c.units) as u (u)}<option value={u}>{u}</option>{/each}
      </select>
    </div>
    <ul class="mt-3 divide-y divide-line text-sm" aria-live="polite">
      {#each Object.entries(c.units) as [u, f] (u)}
        <li class="flex justify-between py-1.5"><span class="text-muted">{u}</span><span class="font-medium tabular-nums">{fmtNum(base / f, 6)}</span></li>
      {/each}
    </ul>
  </div>
  <div class="card px-5 py-4">
    <div class="mb-3 text-sm font-semibold">{t('tools.units.temperature')}</div>
    <div class="flex gap-2">
      <input class="input" type="number" step="any" bind:value={tVal} aria-label={t('tools.units.value')} />
      <select class="input !w-28" bind:value={tFrom} aria-label={t('tools.units.from')}>
        <option value="C">°C</option><option value="F">°F</option><option value="K">K</option>
      </select>
    </div>
    <ul class="mt-3 divide-y divide-line text-sm">
      <li class="flex justify-between py-1.5"><span class="text-muted">°C</span><span class="font-medium">{tc == null ? '—' : fmtNum(tc, 2)}</span></li>
      <li class="flex justify-between py-1.5"><span class="text-muted">°F</span><span class="font-medium">{tc == null ? '—' : fmtNum((tc * 9) / 5 + 32, 2)}</span></li>
      <li class="flex justify-between py-1.5"><span class="text-muted">K</span><span class="font-medium">{tc == null ? '—' : fmtNum(tc + 273.15, 2)}</span></li>
    </ul>
  </div>
</div>
