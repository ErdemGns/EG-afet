<script lang="ts">
  import { call } from '$lib/api';
  import { app, refreshInfo } from '$lib/stores/app.svelte';
  import { toast } from '$lib/stores/toast.svelte';
  import { t, fmtNum } from '$lib/i18n/index.svelte';
  import Notice from '$lib/components/Notice.svelte';

  let ctx = $state(app.info?.config.ai_ctx ?? 8192);
  let gpu = $state(app.info?.config.ai_gpu ?? true);
  let zim = $state(app.info?.config.ai_include_zim ?? true);
  let vault = $state(app.info?.config.ai_include_vault ?? false);
  /** `engine`: motoru ilgilendiren ayar; açık model bir sonraki soruda yeni ayarla yeniden yüklenir. */
  async function save(patch: Record<string, unknown>, engine = false) {
    try {
      await call('config_set', { patch });
      if (engine) await call('llm_stop_server').catch(() => {});
      toast.ok(t('common.saved'));
    } catch (e) {
      toast.error(e);
    }
    await refreshInfo();
  }
</script>

<h2 class="text-xl font-bold">{t('settings.ai.title')}</h2>
<p class="mt-1 mb-5 text-sm text-muted">{t('settings.ai.subtitle')}</p>
<div class="card divide-y divide-line">
  <label class="flex cursor-pointer items-center justify-between gap-4 px-5 py-4">
    <span><span class="block text-sm font-semibold">{t('settings.ai.gpu')}</span><span class="text-xs text-muted">{t('settings.ai.gpu_desc')}</span></span>
    <input type="checkbox" class="h-5 w-5 accent-[var(--accent)]" bind:checked={gpu} onchange={() => save({ ai_gpu: gpu }, true)} />
  </label>
  <div class="flex flex-wrap items-center justify-between gap-4 px-5 py-4">
    <span><label class="block text-sm font-semibold" for="ai-ctx">{t('settings.ai.ctx')}</label><span class="text-xs text-muted">{t('settings.ai.ctx_desc')}</span></span>
    <select id="ai-ctx" class="input w-44" bind:value={ctx} onchange={() => save({ ai_ctx: Number(ctx) }, true)}>
      {#each [4096, 8192, 16384, 32768] as n (n)}<option value={n}>{fmtNum(n, 0)} token</option>{/each}
    </select>
  </div>
  <label class="flex cursor-pointer items-center justify-between gap-4 px-5 py-4">
    <span><span class="block text-sm font-semibold">{t('settings.ai.zim')}</span><span class="text-xs text-muted">{t('settings.ai.zim_desc')}</span></span>
    <input type="checkbox" class="h-5 w-5 accent-[var(--accent)]" bind:checked={zim} onchange={() => save({ ai_include_zim: zim })} />
  </label>
  <label class="flex cursor-pointer items-center justify-between gap-4 px-5 py-4">
    <span><span class="block text-sm font-semibold">{t('settings.ai.vault')}</span><span class="text-xs text-muted">{t('settings.ai.vault_desc')}</span></span>
    <input type="checkbox" class="h-5 w-5 accent-[var(--accent)]" bind:checked={vault} onchange={() => save({ ai_include_vault: vault })} />
  </label>
</div>
<div class="mt-5"><Notice kind="warn">{t('ai.warning')}</Notice></div>
