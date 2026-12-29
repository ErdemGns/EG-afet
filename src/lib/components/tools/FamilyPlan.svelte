<script lang="ts">
  import { onMount } from 'svelte';
  import { Plus, Trash2, Printer } from 'lucide-svelte';
  import { kvGet, kvSet } from '$lib/stores/app.svelte';
  import { t } from '$lib/i18n/index.svelte';

  interface Member { name: string; phone: string; blood: string; health: string }
  interface Plan {
    family: string;
    members: Member[];
    meetNear: string;
    meetFar: string;
    assembly: string;
    outContact: string;
    outPhone: string;
    doctor: string;
    notes: string;
  }
  const blank: Plan = { family: '', members: [{ name: '', phone: '', blood: '', health: '' }], meetNear: '', meetFar: '', assembly: '', outContact: '', outPhone: '', doctor: '', notes: '' };
  let p = $state<Plan>(structuredClone(blank));
  let loaded = false;
  onMount(async () => {
    p = { ...blank, ...(await kvGet<Plan>('family_plan', blank)) };
    loaded = true;
  });
  $effect(() => {
    const snap = $state.snapshot(p);
    if (loaded) kvSet('family_plan', snap);
  });
  const BLOOD = ['', '0 Rh+', '0 Rh-', 'A Rh+', 'A Rh-', 'B Rh+', 'B Rh-', 'AB Rh+', 'AB Rh-'];
</script>

<div class="no-print">
  <div class="mb-3 flex justify-end"><button class="btn btn-primary" onclick={() => window.print()}><Printer size={15} />{t('tools.family.print')}</button></div>
  <div class="grid gap-4 lg:grid-cols-2">
    <div class="card px-5 py-4">
      <label class="label">{t('tools.family.family')}<input class="input mt-1" bind:value={p.family} /></label>
      <div class="mt-4 mb-2 text-sm font-semibold">{t('tools.family.members')}</div>
      {#each p.members as m, i (i)}
        <div class="mb-3 grid grid-cols-2 gap-2 rounded-md border border-line p-3">
          <input class="input" placeholder={t('common.name')} aria-label={t('common.name')} bind:value={m.name} />
          <input class="input" placeholder={t('common.phone')} aria-label={t('common.phone')} bind:value={m.phone} />
          <select class="input" bind:value={m.blood} aria-label={t('tools.family.blood')}>
            {#each BLOOD as b (b)}<option value={b}>{b || t('tools.family.blood')}</option>{/each}
          </select>
          <div class="flex gap-2">
            <input class="input" placeholder={t('tools.family.health')} aria-label={t('tools.family.health')} bind:value={m.health} />
            <button class="btn-icon danger" aria-label={t('common.remove')} title={t('common.remove')} onclick={() => p.members.splice(i, 1)}><Trash2 size={15} /></button>
          </div>
        </div>
      {/each}
      <button class="btn" onclick={() => p.members.push({ name: '', phone: '', blood: '', health: '' })}><Plus size={15} />{t('tools.family.add_member')}</button>
    </div>
    <div class="card grid gap-3 px-5 py-4">
      <label class="label">{t('tools.family.meet_near')}<input class="input mt-1" bind:value={p.meetNear} placeholder={t('tools.family.meet_near_ph')} /></label>
      <label class="label">{t('tools.family.meet_far')}<input class="input mt-1" bind:value={p.meetFar} placeholder={t('tools.family.meet_far_ph')} /></label>
      <label class="label">{t('tools.family.assembly')}<input class="input mt-1" bind:value={p.assembly} /></label>
      <div class="grid grid-cols-2 gap-2">
        <label class="label">{t('tools.family.out_contact')}<input class="input mt-1" bind:value={p.outContact} /></label>
        <label class="label">{t('common.phone')}<input class="input mt-1" bind:value={p.outPhone} /></label>
      </div>
      <label class="label">{t('tools.family.doctor')}<input class="input mt-1" bind:value={p.doctor} /></label>
      <label class="label">{t('tools.family.notes')}<textarea class="input mt-1 min-h-20" bind:value={p.notes}></textarea></label>
      <p class="text-xs text-muted">{t('tools.family.privacy')}</p>
    </div>
  </div>
</div>

<!-- Yazdırılabilir cüzdan kartı (iki kopya) -->
<div class="print-area hidden print:block">
  {#each [0, 1] as copy (copy)}
    <div style="width:9cm;border:1.5px solid #000;border-radius:8px;padding:8px 10px;margin:0 0 10px 0;font:9pt/1.35 Inter,sans-serif;color:#000;page-break-inside:avoid">
      <div style="display:flex;justify-content:space-between;font-weight:700;font-size:10.5pt;border-bottom:1px solid #000;padding-bottom:3px;margin-bottom:4px">
        <span>{t('tools.family.card_title')}</span><span>EG AFET</span>
      </div>
      {#if p.family}<div><b>{p.family}</b></div>{/if}
      {#each p.members.filter((m) => m.name) as m, i (i)}
        <div>{m.name}{m.phone ? ' · ' + m.phone : ''}{m.blood ? ' · ' + m.blood : ''}{m.health ? ' · ' + m.health : ''}</div>
      {/each}
      <div style="margin-top:4px"><b>{t('tools.family.meet_near')}:</b> {p.meetNear || '—'}</div>
      <div><b>{t('tools.family.meet_far')}:</b> {p.meetFar || '—'}</div>
      {#if p.assembly}<div><b>{t('tools.family.assembly')}:</b> {p.assembly}</div>{/if}
      <div><b>{t('tools.family.out_contact')}:</b> {p.outContact || '—'} {p.outPhone}</div>
      {#if p.doctor}<div><b>{t('tools.family.doctor')}:</b> {p.doctor}</div>{/if}
      {#if p.notes}<div style="margin-top:3px">{p.notes}</div>{/if}
      <div style="margin-top:4px;font-weight:700">112 · AFAD 122</div>
    </div>
  {/each}
</div>
