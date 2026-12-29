<script lang="ts">
  import { Monitor, Sun, Moon, Check } from 'lucide-svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import { prefs, save, effectiveMode, type ThemePref, type LangPref } from '$lib/stores/settings.svelte';
  import { TEMPLATES, type SizeId, type TemplateId } from '$lib/themes/themes';
  import { t } from '$lib/i18n/index.svelte';

  const mode = $derived(effectiveMode());
</script>

<h2 class="text-xl font-bold">{t('settings.appearance.title')}</h2>
<p class="mt-1 mb-5 text-sm text-muted">{t('settings.appearance.subtitle')}</p>

<div class="card divide-y divide-line">
  <div class="flex flex-wrap items-center justify-between gap-4 px-5 py-4">
    <div>
      <div class="text-sm font-semibold">{t('settings.appearance.theme')}</div>
      <div class="text-xs text-muted">{t('settings.appearance.theme_desc')}</div>
    </div>
    <Segmented
      label={t('settings.appearance.theme')}
      bind:value={prefs.theme}
      onchange={save}
      options={[
        { value: 'system' as ThemePref, label: t('settings.appearance.system'), icon: Monitor },
        { value: 'light' as ThemePref, label: t('settings.appearance.light'), icon: Sun },
        { value: 'dark' as ThemePref, label: t('settings.appearance.dark'), icon: Moon }
      ]}
    />
  </div>
  <div class="flex flex-wrap items-center justify-between gap-4 px-5 py-4">
    <div>
      <div class="text-sm font-semibold">{t('settings.appearance.lang')}</div>
      <div class="text-xs text-muted">{t('settings.appearance.lang_desc')}</div>
    </div>
    <Segmented
      label={t('settings.appearance.lang')}
      bind:value={prefs.lang}
      onchange={save}
      options={[
        { value: 'system' as LangPref, label: t('settings.appearance.system') },
        { value: 'tr' as LangPref, label: 'Türkçe' },
        { value: 'en' as LangPref, label: 'English' }
      ]}
    />
  </div>
  <div class="flex flex-wrap items-center justify-between gap-4 px-5 py-4">
    <div>
      <div class="text-sm font-semibold">{t('settings.appearance.size')}</div>
      <div class="text-xs text-muted">{t('settings.appearance.size_desc')}</div>
    </div>
    <Segmented
      label={t('settings.appearance.size')}
      bind:value={prefs.size}
      onchange={save}
      options={[
        { value: 'small' as SizeId, label: t('settings.appearance.small') },
        { value: 'medium' as SizeId, label: t('settings.appearance.medium') },
        { value: 'large' as SizeId, label: t('settings.appearance.large') },
        { value: 'xlarge' as SizeId, label: t('settings.appearance.xlarge') }
      ]}
    />
  </div>
  <div class="px-5 py-4">
    <div class="text-sm font-semibold">{t('settings.appearance.template')}</div>
    <div class="mb-3 text-xs text-muted">{t('settings.appearance.template_desc')}</div>
    <div class="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-4" role="radiogroup" aria-label={t('settings.appearance.template')}>
      {#each TEMPLATES as tp (tp.id)}
        {@const on = prefs.template === tp.id}
        {@const p = tp[mode]}
        <button
          type="button"
          role="radio"
          aria-checked={on}
          onclick={() => {
            prefs.template = tp.id as TemplateId;
            save();
          }}
          class="relative flex items-stretch gap-3 rounded-[10px] border p-3 text-left transition-colors {on ? 'border-accent ring-1 ring-accent' : 'border-line hover:border-muted'}"
          style="background:{p.surface}"
        >
          <span class="flex w-9 shrink-0 overflow-hidden rounded-md border border-black/10" aria-hidden="true">
            <span class="flex-1" style="background:{p.bg}"></span>
            <span class="flex-1" style="background:{p.surface2}"></span>
            <span class="flex-1" style="background:{p.accent}"></span>
          </span>
          <span class="min-w-0 pr-5">
            <span class="block text-sm font-semibold" style="color:{p.text}">{t(tp.nameKey)}</span>
            <span class="mt-0.5 block text-xs leading-snug" style="color:{p.muted}">{t(tp.descKey)}</span>
          </span>
          {#if on}
            <span class="absolute top-2 right-2 rounded-full p-0.5" style="background:{p.accent};color:{p.accentContrast}"><Check size={13} strokeWidth={3} /></span>
          {/if}
        </button>
      {/each}
    </div>
  </div>
</div>
