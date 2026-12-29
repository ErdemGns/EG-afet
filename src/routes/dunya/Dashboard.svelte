<script lang="ts">
  import { BookOpen, Phone, Map, Bot, Library, Flashlight } from 'lucide-svelte';
  import DashboardCore from '$lib/components/DashboardCore.svelte';
  import QuickCard from '$lib/components/QuickCard.svelte';
  import { app, go } from '$lib/stores/app.svelte';
  import { t } from '$lib/i18n/index.svelte';
  function tool(id: string) {
    app.sections.dunya.tools.tool = id;
    go('tools');
  }
</script>

<DashboardCore title={t('dash.world_title')} subtitle={t('dash.world_subtitle')}>
  {#snippet quick()}
    <QuickCard icon={BookOpen} title={t('dash.q_firstaid')} text={t('dash.q_firstaid_text')} onclick={() => tool('firstaid')} />
    <QuickCard icon={Phone} title={t('dash.q_numbers_world')} text={t('dash.q_numbers_world_text')} onclick={() => tool('numbers')} />
    <QuickCard icon={Map} title={t('dash.q_map')} text={t('dash.q_map_text')} onclick={() => go('map')} />
    <QuickCard icon={Library} title={t('dash.q_library')} text={t('dash.q_library_text')} onclick={() => go('library')} />
    <QuickCard icon={Bot} title={t('dash.q_ai')} text={t('dash.q_ai_text')} onclick={() => go('assistant')} />
    <QuickCard icon={Flashlight} title={t('dash.q_flash')} text={t('dash.q_flash_text')} onclick={() => (app.flash = { mode: 'light' })} />
  {/snippet}
</DashboardCore>
