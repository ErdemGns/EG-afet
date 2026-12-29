<script lang="ts">
  import { Users, Phone, BookOpen, Activity, HeartPulse, Flashlight } from 'lucide-svelte';
  import DashboardCore from '$lib/components/DashboardCore.svelte';
  import QuickCard from '$lib/components/QuickCard.svelte';
  import { tryCall } from '$lib/api';
  import { app, go } from '$lib/stores/app.svelte';
  import { t, fmtNum } from '$lib/i18n/index.svelte';

  let nearest = $state<any>(null);
  let home = $state<any>(null);
  // toplanma alanı verisi indirilince de yenilenir
  $effect(() => {
    void app.installedVersion;
    (async () => {
      const marks = await tryCall<any[]>('markers_list', { section: 'turkiye' }, []);
      home = marks.find((m) => m.kind === 'home') ?? marks.find((m) => m.kind === 'work') ?? null;
      if (home) {
        const r = await tryCall<any[]>('assembly_nearest', { lat: home.lat, lon: home.lon, limit: 1 }, []);
        nearest = r[0] ?? null;
      }
    })();
  });
</script>

<DashboardCore title={t('dash.tr_title')} subtitle={t('dash.tr_subtitle')}>
  {#snippet quick()}
    <QuickCard icon={Users} title={t('dash.q_nearest')} accent onclick={() => go('assembly')}>
      {#if nearest}
        <div class="font-semibold">{nearest.area.name}</div>
        <div class="text-xs text-muted">{[nearest.area.mahalle, nearest.area.ilce].filter(Boolean).join(', ') || nearest.area.il} · {fmtNum(nearest.distance_km)} km</div>
      {:else if home}
        <div class="text-xs text-muted">{t('dash.q_nearest_nodata')}</div>
      {:else}
        <div class="text-xs text-muted">{t('dash.q_nearest_nohome')}</div>
      {/if}
    </QuickCard>
    <QuickCard icon={Phone} title={t('dash.q_112')} onclick={() => { app.sections.turkiye.tools.tool = 'numbers'; go('tools'); }}>
      <div class="text-3xl font-extrabold text-accent-text">112</div>
      <div class="text-xs text-muted">{t('dash.q_112_text')}</div>
    </QuickCard>
    <QuickCard icon={BookOpen} title={t('dash.q_guide')} text={t('dash.q_guide_text')} onclick={() => go('guide')} />
    <QuickCard icon={Activity} title={t('dash.q_quakes')} text={t('dash.q_quakes_text')} onclick={() => go('quakes')} />
    <QuickCard icon={HeartPulse} title={t('dash.q_health')} text={t('dash.q_health_text')} onclick={() => go('health')} />
    <QuickCard icon={Flashlight} title={t('dash.q_flash')} text={t('dash.q_flash_text')} onclick={() => (app.flash = { mode: 'light' })} />
  {/snippet}
</DashboardCore>
