<script lang="ts">
  import { LayoutDashboard, Library, Map, Bot, Siren, Users, HeartPulse, Activity, BookOpen, Lock, Download, Settings } from 'lucide-svelte';
  import { app, go, ss, activeTasks, type Page } from '$lib/stores/app.svelte';
  import { t } from '$lib/i18n/index.svelte';

  const common: { id: Page; icon: any; key: string }[] = [
    { id: 'dashboard', icon: LayoutDashboard, key: 'nav.dashboard' },
    { id: 'library', icon: Library, key: 'nav.library' },
    { id: 'map', icon: Map, key: 'nav.map' },
    { id: 'assistant', icon: Bot, key: 'nav.assistant' },
    { id: 'tools', icon: Siren, key: 'nav.tools' }
  ];
  const turkey: { id: Page; icon: any; key: string }[] = [
    { id: 'assembly', icon: Users, key: 'nav.assembly' },
    { id: 'health', icon: HeartPulse, key: 'nav.health' },
    { id: 'quakes', icon: Activity, key: 'nav.quakes' },
    { id: 'guide', icon: BookOpen, key: 'nav.guide' }
  ];
  const tail: { id: Page; icon: any; key: string }[] = [
    { id: 'vault', icon: Lock, key: 'nav.vault' },
    { id: 'packages', icon: Download, key: 'nav.packages' },
    { id: 'settings', icon: Settings, key: 'nav.settings' }
  ];
  const running = $derived(activeTasks().filter((x) => x.state !== 'paused').length);
</script>

{#snippet item(it: { id: Page; icon: any; key: string })}
  {@const on = ss().page === it.id}
  <li>
    <button
      type="button"
      onclick={() => go(it.id)}
      aria-current={on ? 'page' : undefined}
      title={t(it.key)}
      class="flex min-h-[2.75rem] w-full items-center gap-3 rounded-[10px] px-3 py-2.5 text-left text-sm font-medium transition-colors {on ? 'bg-accent text-on-accent shadow-sm' : 'text-muted hover:bg-surface-2 hover:text-fg active:bg-surface-2'}"
    >
      <it.icon size={18} aria-hidden="true" />
      <span class="flex-1 truncate">{t(it.key)}</span>
      {#if it.id === 'packages' && running > 0}
        <span class="rounded-full px-1.5 text-[0.65rem] font-bold {on ? 'bg-on-accent text-accent' : 'bg-accent text-on-accent'}" aria-label={t('nav.running', { n: running })}>{running}</span>
      {/if}
    </button>
  </li>
{/snippet}

<nav class="no-print flex w-[15.5rem] shrink-0 flex-col overflow-y-auto border-r border-line bg-surface px-3 py-4" aria-label={t('nav.label')}>
  <ul class="space-y-0.5">
    {#each common as it (it.id)}{@render item(it)}{/each}
  </ul>
  {#if app.section === 'turkiye'}
    <p class="mt-5 mb-1.5 px-3 text-[0.68rem] font-semibold tracking-wider text-muted uppercase">{t('nav.turkey_group')}</p>
    <ul class="space-y-0.5">
      {#each turkey as it (it.id)}{@render item(it)}{/each}
    </ul>
  {/if}
  <div class="my-4 border-t border-line"></div>
  <ul class="space-y-0.5">
    {#each tail as it (it.id)}{@render item(it)}{/each}
  </ul>
</nav>
