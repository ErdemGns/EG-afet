<script lang="ts">
  import { t, fmtNum } from '$lib/i18n/index.svelte';

  // Varsayımlar: içme + temel hijyen için kişi başı günde 4 L (AFAD önerisi; FEMA ~3,8 L).
  // Sıcak iklim, emziren anne, hasta için +%50. Enerji: yetişkin ~2000 kcal, çocuk ~1400 kcal.
  let adults = $state(2);
  let children = $state(1);
  let infants = $state(0);
  let pets = $state(0);
  let petKg = $state(10);
  let days = $state(3);
  let hot = $state(false);
  let stored = $state(0);

  // Boş ya da eksi girişler 0 sayılır
  const num = (v: unknown) => Math.max(0, Number(v) || 0);
  const perAdult = $derived(hot ? 6 : 4);
  const daily = $derived((num(adults) + num(children)) * perAdult + num(infants) * (hot ? 1.5 : 1) + num(pets) * num(petKg) * 0.06);
  const water = $derived(daily * num(days));
  const kcal = $derived((num(adults) * 2000 + num(children) * 1400 + num(infants) * 800) * num(days));
  const lastDays = $derived(daily > 0 ? num(stored) / daily : 0);
</script>

<div class="grid gap-4 lg:grid-cols-2">
  <form class="card grid grid-cols-2 gap-3 px-5 py-4" onsubmit={(e) => e.preventDefault()}>
    <label class="label">{t('tools.water.adults')}<input class="input mt-1" type="number" min="0" bind:value={adults} /></label>
    <label class="label">{t('tools.water.children')}<input class="input mt-1" type="number" min="0" bind:value={children} /></label>
    <label class="label">{t('tools.water.infants')}<input class="input mt-1" type="number" min="0" bind:value={infants} /></label>
    <label class="label">{t('tools.water.days')}<input class="input mt-1" type="number" min="1" bind:value={days} /></label>
    <label class="label">{t('tools.water.pets')}<input class="input mt-1" type="number" min="0" bind:value={pets} /></label>
    <label class="label">{t('tools.water.pet_kg')}<input class="input mt-1" type="number" min="1" bind:value={petKg} /></label>
    <label class="col-span-2 flex items-center gap-2 text-sm"><input type="checkbox" class="h-4 w-4 accent-[var(--accent)]" bind:checked={hot} />{t('tools.water.hot')}</label>
    <label class="label col-span-2">{t('tools.water.stored')}<input class="input mt-1" type="number" min="0" bind:value={stored} /></label>
  </form>
  <div class="card px-5 py-4" aria-live="polite">
    <div class="text-sm text-muted">{t('tools.water.need_water')}</div>
    <div class="text-3xl font-bold text-accent-text">{fmtNum(water, 1)} L</div>
    <div class="mt-1 text-xs text-muted">{t('tools.water.bottles', { n: Math.ceil(water / 5) })}</div>
    <div class="mt-4 text-sm text-muted">{t('tools.water.need_food')}</div>
    <div class="text-3xl font-bold">{fmtNum(kcal, 0)} kcal</div>
    <div class="mt-1 text-xs text-muted">{t('tools.water.food_eg', { cans: Math.ceil(kcal / 300), kg: fmtNum(kcal / 3700, 1) })}</div>
    {#if stored > 0}
      <div class="mt-4 rounded-md bg-accent-soft px-3 py-2 text-sm text-accent-text">{t('tools.water.lasts', { d: fmtNum(lastDays, 1) })}</div>
    {/if}
    <p class="mt-4 text-xs leading-relaxed text-muted">{t('tools.water.assumptions')}</p>
  </div>
</div>
