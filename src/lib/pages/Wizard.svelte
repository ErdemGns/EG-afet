<script lang="ts">
  import { onMount } from 'svelte';
  import { FolderOpen, HardDrive, Usb, ArrowRight, Check } from 'lucide-svelte';
  import Logo from '$lib/components/Logo.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import Notice from '$lib/components/Notice.svelte';
  import { call, pickFolder } from '$lib/api';
  import { refreshInfo, setSection, type Section } from '$lib/stores/app.svelte';
  import { prefs, save, type LangPref } from '$lib/stores/settings.svelte';
  import { t, bt, fmtBytes } from '$lib/i18n/index.svelte';
  import { reportSummary, type ImportSummary } from '$lib/stores/dataimport.svelte';

  interface Disk { mount: string; name: string; total: number; free: number; removable: boolean }
  let disks = $state<Disk[]>([]);
  let chosen = $state<string>('');
  let chosenDisk = $state<Disk | null>(null);
  let section = $state<Section>('turkiye');
  let error = $state('');
  let busy = $state(false);

  onMount(async () => {
    disks = (await call<Disk[]>('disks_list').catch(() => [])).filter((d) => d.total > 0).sort((a, b) => b.free - a.free);
  });
  async function choose(path?: string) {
    const p = path ?? (await pickFolder(t('wizard.pick')).catch((e) => ((error = bt(String(e?.message ?? e))), null)));
    if (!p) return;
    chosen = p;
    chosenDisk = await call<Disk | null>('disk_info', { path: p }).catch(() => null);
  }
  /** Oluşturulacak/kullanılacak klasör: zaten EG_AFET_Veri seçildiyse içine yenisi açılmaz. */
  function targetPath(p: string): string {
    const clean = p.replace(/[\\/]+$/, '');
    const last = clean.split(/[\\/]/).pop() ?? '';
    if (last === 'EG_AFET_Veri' || last === 'EG_ACIL_Veri') return clean;
    return clean + (clean.includes('\\') ? '\\' : '/') + 'EG_AFET_Veri';
  }
  async function finish() {
    busy = true;
    error = '';
    try {
      const r = await call<{ imported: ImportSummary }>('datadir_choose', { path: chosen });
      setSection(section);
      await refreshInfo();
      // klasörde önceden bulunan haritalar, ZIM'ler ve veri paketleri kendiliğinden eklenir
      reportSummary(r.imported, true);
    } catch (e) {
      error = bt((e as Error).message);
    }
    busy = false;
  }
</script>

<div class="flex h-full items-center justify-center overflow-y-auto p-6">
  <div class="w-full max-w-2xl">
    <div class="mb-6 flex items-center gap-3">
      <Logo size={48} />
      <div>
        <h1 class="text-2xl font-extrabold">{t('wizard.title')}</h1>
        <p class="text-sm text-muted">{t('wizard.subtitle')}</p>
      </div>
    </div>

    <div class="card mb-4 px-5 py-4">
      <div class="mb-2 text-sm font-semibold">{t('settings.appearance.lang')}</div>
      <Segmented label={t('settings.appearance.lang')} bind:value={prefs.lang} onchange={save}
        options={[{ value: 'system' as LangPref, label: t('settings.appearance.system') }, { value: 'tr' as LangPref, label: 'Türkçe' }, { value: 'en' as LangPref, label: 'English' }]} />
      <div class="mt-4 mb-2 text-sm font-semibold">{t('wizard.section')}</div>
      <Segmented label={t('wizard.section')} bind:value={section}
        options={[{ value: 'dunya' as Section, label: '🌍 ' + t('section.world') }, { value: 'turkiye' as Section, label: '🇹🇷 ' + t('section.turkey') }]} />
    </div>

    <div class="card px-5 py-4">
      <div class="text-sm font-semibold">{t('wizard.folder')}</div>
      <p class="mt-1 mb-3 text-xs leading-relaxed text-muted">{t('wizard.folder_desc')}</p>
      <ul class="mb-3 grid gap-2 sm:grid-cols-2">
        {#each disks as d (d.mount)}
          <li>
            <button type="button" class="flex w-full items-center gap-3 rounded-[10px] border px-3 py-2.5 text-left {chosen.startsWith(d.mount) ? 'border-accent bg-accent-soft' : 'border-line hover:border-muted'}" onclick={() => choose(d.mount)}>
              {#if d.removable}<Usb size={18} class="text-accent-text" />{:else}<HardDrive size={18} class="text-muted" />{/if}
              <span class="min-w-0 flex-1">
                <span class="block truncate text-sm font-medium">{d.mount} {d.name ? '· ' + d.name : ''}</span>
                <span class="block text-xs text-muted">{t('wizard.free', { free: fmtBytes(d.free), total: fmtBytes(d.total) })}{d.removable ? ' · ' + t('wizard.removable') : ''}</span>
              </span>
            </button>
          </li>
        {/each}
      </ul>
      <button class="btn" onclick={() => choose()}><FolderOpen size={16} />{t('wizard.browse')}</button>
      {#if chosen}
        <div class="mt-4 rounded-[10px] bg-surface-2/60 px-4 py-3 text-sm">
          <div class="flex items-center gap-2"><Check size={16} class="text-ok" />{t('wizard.will_create')}</div>
          <div class="mt-1 font-mono text-xs break-all">{targetPath(chosen)}</div>
          <div class="mt-1 text-xs text-muted">{t('wizard.existing_note')}</div>
          {#if chosenDisk}<div class="mt-1 text-xs text-muted">{t('wizard.free', { free: fmtBytes(chosenDisk.free), total: fmtBytes(chosenDisk.total) })}</div>{/if}
          {#if chosenDisk && chosenDisk.free < 6 * 1024 ** 3}<div class="mt-2"><Notice kind="warn">{t('wizard.low_space')}</Notice></div>{/if}
        </div>
      {/if}
      {#if error}<div class="mt-3"><Notice kind="error">{error}</Notice></div>{/if}
      <div class="mt-5 flex justify-end">
        <button class="btn btn-primary" disabled={!chosen || busy} onclick={finish}>{t('wizard.start')}<ArrowRight size={16} /></button>
      </div>
    </div>
    <p class="mt-4 text-center text-xs text-muted">{t('wizard.privacy')}</p>
  </div>
</div>
