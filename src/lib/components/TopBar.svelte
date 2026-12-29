<script lang="ts">
  import { Wifi, WifiOff, Minus, Square, Copy, X } from 'lucide-svelte';
  import { onMount, tick } from 'svelte';
  import { isTauri } from '$lib/api';
  import Logo from './Logo.svelte';
  import { app, setSection, type Section } from '$lib/stores/app.svelte';
  import { t } from '$lib/i18n/index.svelte';

  const opts: { value: Section; flag: string; key: string }[] = [
    { value: 'dunya', flag: '🌍', key: 'section.world' },
    { value: 'turkiye', flag: '🇹🇷', key: 'section.turkey' }
  ];
  // Sistem başlık çubuğu kapalı (decorations: false): şerit sürüklenebilir, pencere düğmeleri burada.
  let maximized = $state(true);
  let win: any = null;
  onMount(() => {
    if (!isTauri) return;
    let un: (() => void) | undefined;
    import('@tauri-apps/api/window').then(async ({ getCurrentWindow }) => {
      win = getCurrentWindow();
      maximized = await win.isMaximized();
      un = await win.onResized(async () => (maximized = await win.isMaximized()));
    });
    return () => un?.();
  });
  function keynav(e: KeyboardEvent) {
    if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
      e.preventDefault();
      const group = e.currentTarget as HTMLElement;
      setSection(app.section === 'dunya' ? 'turkiye' : 'dunya');
      tick().then(() => group.querySelector<HTMLElement>('[aria-checked="true"]')?.focus());
    }
  }
</script>

<header class="no-print flex h-14 shrink-0 items-center gap-4 border-b border-line bg-surface pl-4 select-none" data-tauri-drag-region>
  <div class="pointer-events-none flex w-[14rem] items-center gap-2.5">
    <Logo size={30} />
    <span class="text-[1.05rem] font-extrabold tracking-wide">EG <span class="text-accent-text">AFET</span></span>
  </div>
  <div role="radiogroup" aria-label={t('section.label')} class="inline-flex rounded-[10px] border border-line bg-surface-2/60 p-1" tabindex="-1" onkeydown={keynav}>
    {#each opts as o (o.value)}
      {@const on = app.section === o.value}
      <button
        type="button"
        role="radio"
        aria-checked={on}
        tabindex={on ? 0 : -1}
        onclick={() => setSection(o.value)}
        class="flex items-center gap-2 rounded-[7px] px-3.5 py-1.5 text-sm font-semibold transition-colors {on ? 'bg-accent text-on-accent' : 'text-muted hover:text-fg'}"
      >
        <span aria-hidden="true">{o.flag}</span>{t(o.key)}
      </button>
    {/each}
  </div>
  <div class="h-full flex-1" data-tauri-drag-region></div>
  <div class="pointer-events-none flex items-center gap-2 text-xs font-medium {app.online ? 'text-ok' : 'text-warn'} {isTauri ? '' : 'pr-4'}" role="status" aria-live="polite">
    {#if app.online}<Wifi size={16} />{t('net.online')}{:else}<WifiOff size={16} />{t('net.offline')}{/if}
  </div>
  {#if isTauri}
    <div class="ml-2 flex h-full items-stretch">
      <button class="winbtn" title={t('win.minimize')} aria-label={t('win.minimize')} onclick={() => win?.minimize()}><Minus size={16} /></button>
      <button class="winbtn" title={maximized ? t('win.restore') : t('win.maximize')} aria-label={maximized ? t('win.restore') : t('win.maximize')} onclick={() => win?.toggleMaximize()}>
        {#if maximized}<Copy size={14} class="-scale-x-100" />{:else}<Square size={13} />{/if}
      </button>
      <button class="winbtn close" title={t('win.close')} aria-label={t('win.close')} onclick={() => win?.close()}><X size={17} /></button>
    </div>
  {/if}
</header>

<style>
  .winbtn {
    display: inline-flex;
    width: 3.25rem;
    align-items: center;
    justify-content: center;
    color: var(--muted);
    transition: background-color 0.12s, color 0.12s;
  }
  .winbtn:hover {
    background: var(--surface-2);
    color: var(--text);
  }
  .winbtn.close:hover {
    background: #c42b1c;
    color: #fff;
  }
</style>
