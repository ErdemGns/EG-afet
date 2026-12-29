<script lang="ts">
  import { Globe, ExternalLink, UserRound, Mail, Info, TriangleAlert, Heart } from 'lucide-svelte';
  import { openExternal } from '$lib/api';
  import { app } from '$lib/stores/app.svelte';
  import { t } from '$lib/i18n/index.svelte';
  import Markdown from '$lib/components/Markdown.svelte';
  import notices from '../../../../THIRD_PARTY_NOTICES.md?raw';

  const people = [
    { roleKey: 'about.role_map', name: 'Erdem GÜNEŞ', email: 'erdem.gunes@muhendis.me' },
    { roleKey: 'about.role_cs', name: 'Ersin GÜNEŞ', email: 'ersin.gunes@muhendis.me' }
  ];
  const projects = [
    { name: 'Project N.O.M.A.D.', url: 'https://github.com/Crosstalk-Solutions/project-nomad' },
    { name: 'Lastbook', url: 'https://github.com/Immortal-Protocols/lastbook' },
    { name: 'Internet-in-a-Box (IIAB)', url: 'https://github.com/iiab/iiab' },
    { name: 'HAS_Disk', url: 'https://github.com/schematrix/HAS_Disk' },
    { name: 'AFAD Toplanma Alanı Açık Veri', url: 'https://github.com/RKursatV/afad-toplanma-alani-acik-veri' },
    { name: 'PrepTurk', url: 'https://github.com/MonarchCastleTech/prepturk' },
    { name: 'Kiwix Desktop', url: 'https://github.com/kiwix/kiwix-desktop' },
    { name: 'İmece', url: 'https://github.com/vesso-go/imece' },
    { name: 'Hayatta Kalma Rehberi', url: 'https://github.com/hayattakal/hayatta-kalma-rehberi' }
  ];
  let showNotices = $state(false);
</script>

<h2 class="text-xl font-bold">{t('about.title')}</h2>
<p class="mt-1 mb-6 text-sm text-muted">{t('about.subtitle')}</p>

<h3 class="mb-2 text-sm font-semibold">{t('about.website')}</h3>
<div class="card mb-6">
  <button type="button" class="flex w-full items-center gap-4 px-5 py-4 text-left" onclick={() => openExternal('https://muhendis.me')}>
    <span class="flex h-10 w-10 items-center justify-center rounded-full bg-accent-soft text-accent-text" aria-hidden="true"><Globe size={20} /></span>
    <span class="flex-1 text-base font-semibold text-accent-text">muhendis.me</span>
    <ExternalLink size={17} class="text-muted" aria-label={t('about.open_external')} />
  </button>
</div>

<h3 class="mb-2 text-sm font-semibold">{t('about.contributors')}</h3>
<div class="card mb-6 divide-y divide-line">
  {#each people as p (p.email)}
    <div class="flex flex-wrap items-center gap-4 px-5 py-4">
      <span class="flex h-10 w-10 items-center justify-center rounded-full bg-surface-2 text-muted" aria-hidden="true"><UserRound size={20} /></span>
      <div class="min-w-0 flex-1">
        <div class="text-xs text-muted">{t(p.roleKey)}</div>
        <div class="text-sm font-bold">{p.name}</div>
      </div>
      <div class="flex items-center gap-1.5 text-sm">
        <Mail size={15} class="text-muted" aria-hidden="true" />
        <span class="text-muted">{t('about.email')}</span>
        <button type="button" class="font-medium text-accent-text hover:underline" onclick={() => openExternal('mailto:' + p.email)}>{p.email}</button>
      </div>
    </div>
  {/each}
</div>

<div class="card mb-4 flex gap-4 px-5 py-4">
  <Info size={20} class="mt-0.5 shrink-0 text-accent-text" aria-hidden="true" />
  <div>
    <div class="mb-1 text-sm font-semibold">{t('about.note_title')}</div>
    <p class="text-sm leading-relaxed text-muted">{t('about.note_text')}</p>
  </div>
</div>

<div class="card mb-6 flex gap-4 px-5 py-4">
  <TriangleAlert size={20} class="mt-0.5 shrink-0 text-warn" aria-hidden="true" />
  <div>
    <div class="mb-1 text-sm font-semibold">{t('about.caution_title')}</div>
    <p class="text-sm leading-relaxed text-muted">{t('about.caution_text')}</p>
  </div>
</div>

<div class="card mb-6 px-5 py-4">
  <div class="mb-3 flex items-center gap-2 text-sm font-semibold"><Heart size={17} class="text-accent-text" aria-hidden="true" />{t('about.thanks')}</div>
  <p class="mb-3 text-xs text-muted">{t('about.thanks_text')}</p>
  <ul class="grid gap-x-6 gap-y-2 sm:grid-cols-2">
    {#each projects as p (p.url)}
      <li class="min-w-0">
        <button type="button" class="block w-full text-left" onclick={() => openExternal(p.url)}>
          <span class="block text-sm font-medium">{p.name}</span>
          <span class="block truncate text-xs text-accent-text">{p.url.replace('https://', '')}</span>
        </button>
      </li>
    {/each}
  </ul>
</div>

<div class="flex flex-wrap items-center gap-x-6 gap-y-2 text-sm text-muted">
  <span>{t('about.version')}: <strong class="text-fg">{app.info?.version ?? '—'}</strong></span>
  <span>{t('about.license')}: <strong class="text-fg">MIT</strong></span>
  <button type="button" class="text-accent-text hover:underline" onclick={() => (showNotices = !showNotices)}>{t('about.third_party')}</button>
</div>

{#if showNotices}
  <div class="card mt-4 max-h-[28rem] overflow-y-auto px-5 py-4 text-sm">
    <Markdown source={notices} />
  </div>
{/if}

<div class="mt-8 border-t border-line pt-4 text-center text-sm text-muted">{@html t('about.footer')}</div>
