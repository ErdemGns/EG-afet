<script lang="ts">
  import { onMount } from 'svelte';
  import TopBar from '$lib/components/TopBar.svelte';
  import Sidebar from '$lib/components/Sidebar.svelte';
  import Flash from '$lib/components/tools/Flash.svelte';
  import Toaster from '$lib/components/Toaster.svelte';
  import Wizard from '$lib/pages/Wizard.svelte';
  import DunyaDashboard from './routes/dunya/Dashboard.svelte';
  import TurkiyeDashboard from './routes/turkiye/Dashboard.svelte';
  import Assembly from './routes/turkiye/Assembly.svelte';
  import Health from './routes/turkiye/Health.svelte';
  import Quakes from './routes/turkiye/Quakes.svelte';
  import Guide from '$lib/pages/Guide.svelte';
  import Library from '$lib/pages/Library.svelte';
  // Harita (MapLibre) büyük bir modüldür; açılışı hızlandırmak için ilk kullanımda yüklenir.
  const loadMap = () => import('$lib/pages/MapPage.svelte');
  import Assistant from '$lib/pages/Assistant.svelte';
  import Tools from '$lib/pages/Tools.svelte';
  import Vault from '$lib/pages/Vault.svelte';
  import Packages from '$lib/pages/Packages.svelte';
  import Settings from '$lib/pages/Settings.svelte';
  import { app, initApp, refreshInfo, go, ss } from '$lib/stores/app.svelte';
  import { call, isTauri } from '$lib/api';
  import { bt, fmtDate, t } from '$lib/i18n/index.svelte';
  import { toast } from '$lib/stores/toast.svelte';
  import { loadAutoPref, startAutoUpdate } from '$lib/stores/autoupdate.svelte';
  import { importFromFolder } from '$lib/stores/dataimport.svelte';

  let ready = $state(false);
  onMount(async () => {
    await initApp();
    ready = true;
  });
  // Veri klasörü hazır olunca (sihirbazdan sonra da) güncel verileri arka planda yenile
  let autoStarted = false;
  $effect(() => {
    if (isTauri && ready && app.info?.data_dir && app.info.db_ready && !autoStarted) {
      autoStarted = true;
      loadAutoPref().then(startAutoUpdate);
      // Veri klasörüne elle konmuş dosyalar (harita, ZIM, veri paketi, belge) açılışta kaydedilir
      importFromFolder(undefined, true);
    }
  });
  // Çıktı başlığındaki tarih yazdırma anında yenilenir (uygulama günlerce açık kalabilir)
  let today = $state(new Date().toISOString());
  // Veri klasörü ayarlı ama açılamadı (ör. USB bellek takılı değil)
  const dataMissing = $derived(isTauri && ready && !!app.info?.data_dir && !app.info.db_ready);
  let retrying = $state(false);
  async function retryData() {
    retrying = true;
    try {
      await call('datadir_choose', { path: app.info!.data_dir });
      await refreshInfo();
      app.installedVersion++;
    } catch (e) {
      toast.error(e);
    }
    retrying = false;
  }
  const needsWizard = $derived(isTauri && ready && app.info != null && !app.info.data_dir);
  const page = $derived(ss().page);
</script>

<svelte:window onbeforeprint={() => (today = new Date().toISOString())} />

<a href="#app-main" class="sr-only focus:not-sr-only focus:absolute focus:top-2 focus:left-2 focus:z-50 focus:rounded focus:bg-accent focus:px-3 focus:py-2 focus:text-on-accent">{t('a11y.skip')}</a>

{#if needsWizard}
  <Wizard />
{:else}
  <div id="app-shell" class="flex h-full flex-col">
    <TopBar />
    <div class="flex min-h-0 flex-1">
      <Sidebar />
      <main id="app-main" class="min-w-0 flex-1 overflow-y-auto" tabindex="-1">
        <!-- Yalnızca çıktıda görünen başlık -->
        <div class="print-header hidden">
          <strong>EG AFET</strong> · {t('nav.' + page)} · {app.section === 'turkiye' ? t('section.turkey') : t('section.world')} · {fmtDate(today)}
        </div>
        {#if dataMissing}
          <div class="card m-4 flex flex-wrap items-center gap-3 border-warn px-5 py-3 text-sm" role="alert">
            <span class="min-w-0 flex-1">{t('app.data_missing', { path: app.info!.data_dir! })}</span>
            <button class="btn btn-primary" disabled={retrying} onclick={retryData}>{t('common.retry')}</button>
            <button class="btn" onclick={() => go('settings')}>{t('nav.settings')}</button>
          </div>
        {/if}
        {#key app.section}
          {#if page === 'settings'}
            <Settings />
          {:else}
            <div class={page === 'map' ? 'h-full' : 'mx-auto max-w-[78rem] px-6 py-6'}>
              {#if page === 'dashboard'}
                {#if app.section === 'turkiye'}<TurkiyeDashboard />{:else}<DunyaDashboard />{/if}
              {:else if page === 'library'}<Library />
              {:else if page === 'map'}{#await loadMap()}<p class="p-6 text-sm text-muted">{t('common.loading')}</p>{:then M}<M.default />{:catch e}<p class="p-6 text-sm text-danger" role="alert">{bt(String(e?.message ?? e))}</p>{/await}
              {:else if page === 'assistant'}<Assistant />
              {:else if page === 'tools'}<Tools />
              {:else if page === 'assembly'}<Assembly />
              {:else if page === 'health'}<Health />
              {:else if page === 'quakes'}<Quakes />
              {:else if page === 'guide'}<Guide />
              {:else if page === 'vault'}<Vault />
              {:else if page === 'packages'}<Packages />
              {/if}
            </div>
          {/if}
        {/key}
      </main>
    </div>
  </div>
{/if}

{#if app.flash}<Flash />{/if}
<Toaster />
