<script lang="ts">
  // Yapay zekâ sayfası: "Sohbet" ve "Modeller" sekmeleri. Motor ya da model yoksa önce Modeller açılır.
  import { onMount } from 'svelte';
  import { TriangleAlert, MessageSquare, Boxes, Plus } from 'lucide-svelte';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import Notice from '$lib/components/Notice.svelte';
  import AiChat from './ai/AiChat.svelte';
  import AiModels from './ai/AiModels.svelte';
  import { ai, initAi, loadHw, newChat } from '$lib/stores/ai.svelte';
  import { t } from '$lib/i18n/index.svelte';

  let tab = $state<'chat' | 'models'>('chat');
  let ready = $state(false);

  onMount(async () => {
    await initAi();
    loadHw();
    if (!ai.status?.engine || !ai.status.models.length) tab = 'models';
    ready = true;
  });
  const usable = $derived(!!ai.status?.engine && !!ai.status?.models.length);
</script>

<PageHeader title={t('ai.title')} subtitle={t('ai.subtitle')}>
  {#snippet actions()}
    {#if tab === 'chat' && usable}<button class="btn md:hidden" disabled={!!ai.busyId} onclick={newChat}><Plus size={15} />{t('ai.new_chat')}</button>{/if}
    <Segmented
      options={[
        { value: 'chat', label: t('ai.tab.chat'), icon: MessageSquare },
        { value: 'models', label: t('ai.tab.models'), icon: Boxes }
      ]}
      bind:value={tab}
      label={t('ai.title')}
    />
  {/snippet}
</PageHeader>

<div class="mb-4 flex items-start gap-3 rounded-[10px] border border-warn/50 bg-warn/10 px-4 py-2.5 text-sm" role="note">
  <TriangleAlert size={18} class="mt-0.5 shrink-0 text-warn" />
  <span class="font-medium">{t('ai.warning')}</span>
</div>

{#if ready}
  {#if tab === 'chat'}
    {#if usable}
      <AiChat />
    {:else}
      <Notice kind="info">{!ai.status?.engine ? t('ai.setup_needed') : t('ai.no_models')}</Notice>
      <button class="btn btn-primary mt-3" onclick={() => (tab = 'models')}><Boxes size={15} />{t('ai.tab.models')}</button>
    {/if}
  {:else}
    {#if usable}<div class="mb-4"><Notice kind="ok">{t('ai.ready_hint')}</Notice></div>{/if}
    <AiModels />
  {/if}
{:else}
  <p class="text-sm text-muted">{t('common.loading')}</p>
{/if}
