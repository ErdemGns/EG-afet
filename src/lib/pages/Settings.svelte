<script lang="ts">
  import { ArrowLeft, Palette, HardDrive, Bot, LifeBuoy, MessageSquare, Info, ShieldAlert } from 'lucide-svelte';
  import { back } from '$lib/stores/app.svelte';
  import { t } from '$lib/i18n/index.svelte';
  import Appearance from './settings/Appearance.svelte';
  import DataStorage from './settings/DataStorage.svelte';
  import AiSettings from './settings/AiSettings.svelte';
  import Help from './settings/Help.svelte';
  import Feedback from './settings/Feedback.svelte';
  import About from './settings/About.svelte';
  import Disclaimer from './settings/Disclaimer.svelte';

  type Sub = 'appearance' | 'data' | 'ai' | 'help' | 'feedback' | 'about' | 'disclaimer';
  let sub = $state<Sub>('appearance');
  const items: { id: Sub; icon: any; key: string }[] = [
    { id: 'appearance', icon: Palette, key: 'settings.menu.appearance' },
    { id: 'data', icon: HardDrive, key: 'settings.menu.data' },
    { id: 'ai', icon: Bot, key: 'settings.menu.ai' },
    { id: 'help', icon: LifeBuoy, key: 'settings.menu.help' },
    { id: 'feedback', icon: MessageSquare, key: 'settings.menu.feedback' },
    { id: 'about', icon: Info, key: 'settings.menu.about' },
    { id: 'disclaimer', icon: ShieldAlert, key: 'settings.menu.disclaimer' }
  ];
</script>

<div class="mx-auto max-w-[72rem] px-6 py-6">
  <button type="button" class="btn btn-sm btn-ghost mb-3 -ml-3" onclick={back}>
    <ArrowLeft size={16} />{t('settings.back')}
  </button>
  <h1 class="mb-6 text-2xl font-bold tracking-tight">{t('settings.title')}</h1>
  <div class="flex flex-col gap-6 md:flex-row">
    <nav class="w-full shrink-0 md:w-[13.5rem]" aria-label={t('settings.title')}>
      <ul class="space-y-1">
        {#each items as it (it.id)}
          {@const on = sub === it.id}
          <li>
            <button
              type="button"
              onclick={() => (sub = it.id)}
              aria-current={on ? 'page' : undefined}
              class="flex min-h-[2.75rem] w-full items-center gap-3 rounded-[10px] border px-3 py-2.5 text-left text-sm font-medium transition-colors {on
                ? 'border-accent bg-accent-soft text-accent-text'
                : 'border-transparent text-muted hover:bg-surface-2 hover:text-fg'}"
            >
              <it.icon size={17} aria-hidden="true" />{t(it.key)}
            </button>
          </li>
        {/each}
      </ul>
    </nav>
    <section class="min-w-0 flex-1">
      {#if sub === 'appearance'}<Appearance />
      {:else if sub === 'data'}<DataStorage />
      {:else if sub === 'ai'}<AiSettings />
      {:else if sub === 'help'}<Help />
      {:else if sub === 'feedback'}<Feedback />
      {:else if sub === 'about'}<About />
      {:else}<Disclaimer />{/if}
    </section>
  </div>
</div>
