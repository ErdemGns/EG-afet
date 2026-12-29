<script lang="ts">
  // Yapay zekâ motoru ve model kitaplığı: önerilen modeller, Hugging Face'te arama (LM Studio benzeri),
  // kurulu modeller ve Ollama'dan aktarma.
  import { onMount, untrack } from 'svelte';
  import { Cpu, Download, MemoryStick, Sparkles, Trash2, Search, ChevronDown, ChevronUp, CheckCircle2, Power, HardDrive, Import, ExternalLink } from 'lucide-svelte';
  import Notice from '$lib/components/Notice.svelte';
  import TaskInline from '$lib/components/TaskInline.svelte';
  import { call, tryCall, openExternal } from '$lib/api';
  import { app } from '$lib/stores/app.svelte';
  import { taskFor } from '$lib/stores/packages.svelte';
  import { toast } from '$lib/stores/toast.svelte';
  import { ai, loadHw, refreshAi, setModel, fitOf } from '$lib/stores/ai.svelte';
  import { t, fmtBytes, fmtNum } from '$lib/i18n/index.svelte';

  let query = $state('');
  let searching = $state(false);
  let results = $state<{ id: string; downloads: number; likes: number }[] | null>(null);
  let openRepo = $state('');
  let repoFiles = $state<Record<string, any>>({});
  let ollama = $state<any[]>([]);

  onMount(loadHw);

  // indirme ya da motor kurulumu bitince durumu yenile
  // (sayı türetilir: her ilerleme olayında değil, yalnızca biten görev sayısı değişince çalışır)
  const finished = $derived(app.tasks.filter((x) => (x.package_id?.startsWith('llm-') || x.package_id === 'tool-llama') && x.state === 'done').length);
  $effect(() => {
    void finished;
    untrack(refreshAi);
    tryCall<any[]>('llm_ollama_scan', undefined, []).then((v) => (ollama = v));
  });

  const engineTask = $derived(taskFor('tool-llama'));
  const installed = $derived(ai.status?.models ?? []);
  const has = (file: string) => installed.some((m) => m.file === file);
  const rec = $derived(ai.hw?.recommendation);
  const catalog = $derived<any[]>(ai.hw?.models ?? []);

  async function installEngine() {
    try {
      await call('llm_engine_install');
      toast.info(t('ai.engine_downloading'));
    } catch (e) {
      toast.error(e);
    }
  }
  async function download(repo: string, file: string, title?: string) {
    try {
      await call('llm_model_download', { repo, file, title: title ?? null });
      if (!ai.status?.engine && !engineTask) await call('llm_engine_install').catch(() => {});
      toast.info(t('ai.model_downloading', { m: title ?? file }));
    } catch (e) {
      toast.error(e);
    }
  }
  async function remove(file: string, title: string) {
    if (!confirm(t('ai.confirm_delete_model', { m: title }))) return;
    try {
      await call('llm_model_delete', { file });
      toast.ok(t('ai.model_deleted', { m: title }));
    } catch (e) {
      toast.error(e);
    }
    refreshAi();
  }
  async function unload() {
    await call('llm_stop_server').catch(toast.error);
    refreshAi();
  }
  async function search() {
    if (!query.trim()) return;
    searching = true;
    try {
      results = await call<any[]>('llm_hf_search', { query: query.trim() });
    } catch (e) {
      toast.error(e);
    }
    searching = false;
  }
  async function toggleRepo(id: string) {
    openRepo = openRepo === id ? '' : id;
    if (openRepo && !repoFiles[id]) {
      try {
        repoFiles[id] = await call<any>('llm_hf_files', { repo: id });
      } catch (e) {
        toast.error(e);
        if (openRepo === id) openRepo = '';
      }
    }
  }
  async function importOllama(o: any) {
    try {
      await call('llm_ollama_import', { name: o.name, blob: o.blob, sha256: o.sha256 });
      toast.info(t('ai.importing', { m: o.name }));
    } catch (e) {
      toast.error(e);
    }
  }
  const fitClass: Record<string, string> = { gpu: '!border-ok/50 !text-ok', ram: '!border-accent/50 !text-accent-text', tight: '!border-warn/50 !text-warn', no: '!border-danger/50 !text-danger' };
</script>

<div class="grid gap-4 xl:grid-cols-[1fr_1fr]">
  <!-- Motor -->
  <section class="card px-5 py-4" aria-labelledby="eng-h">
    <h2 id="eng-h" class="mb-3 flex items-center gap-2 text-sm font-semibold"><Cpu size={17} class="text-accent-text" />{t('ai.engine')}</h2>
    {#if ai.status?.engine}
      <div class="flex flex-wrap items-center gap-2 text-sm">
        <span class="chip !border-ok/40 !text-ok"><CheckCircle2 size={12} />{t('ai.engine_ready')}</span>
        <span class="text-xs text-muted">llama.cpp {ai.status.engine_version ?? ''}</span>
      </div>
      {#if ai.status.running}
        <p class="mt-3 text-sm">
          {t('ai.loaded_model', { m: installed.find((x) => x.file === ai.status?.model)?.title ?? ai.status.model ?? '' })}
        </p>
        <p class="mt-1 text-xs text-muted">
          {#if ai.status.device.gpu}{t('ai.on_gpu', { g: ai.status.device.gpu })}{#if ai.status.device.layers_gpu} · {t('ai.layers_gpu', { n: ai.status.device.layers_gpu })}{/if}{:else}{t('ai.on_cpu')}{/if}
        </p>
        <button class="btn btn-sm mt-3" onclick={unload}><Power size={15} />{t('ai.unload')}</button>
      {:else}
        <p class="mt-3 text-xs leading-relaxed text-muted">{t('ai.idle_note')}</p>
      {/if}
    {:else if engineTask}
      <p class="mb-2 text-sm">{t('ai.engine_downloading')}</p>
      <TaskInline task={engineTask} label={t('ai.engine')} />
    {:else}
      <p class="text-sm leading-relaxed">{t('ai.engine_missing')}</p>
      <button class="btn btn-primary mt-3" disabled={!app.online} onclick={installEngine}><Download size={15} />{t('ai.engine_install')}</button>
      {#if !app.online}<p class="mt-2 text-xs text-muted">{t('common.needs_internet')}</p>{/if}
    {/if}
    <p class="mt-4 text-[0.72rem] leading-snug text-muted">{t('ai.local_note')}</p>
  </section>

  <!-- Donanım ve öneri -->
  <section class="card px-5 py-4" aria-labelledby="hw-h">
    <h2 id="hw-h" class="mb-3 flex items-center gap-2 text-sm font-semibold"><MemoryStick size={17} class="text-accent-text" />{t('ai.hardware')}</h2>
    {#if ai.hw}
      {@const h = ai.hw.hardware}
      <dl class="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-sm">
        <dt class="text-muted">{t('ai.cpu')}</dt>
        <dd>{h.cpu} ({h.cores}/{h.threads})</dd>
        <dt class="text-muted">RAM</dt>
        <dd>{fmtBytes(h.ram_mb * 1048576)}</dd>
        <dt class="text-muted">GPU</dt>
        <dd>{h.gpus.length ? h.gpus.map((g: any) => g.name + (g.vram_mb ? ` (${fmtBytes(g.vram_mb * 1048576)})` : '')).join(', ') : t('ai.no_gpu')}{h.apple_silicon ? ' · Apple Silicon' : ''}</dd>
        <dt class="text-muted">{t('ai.disk_free')}</dt>
        <dd>{h.disk_free_mb != null ? fmtBytes(h.disk_free_mb * 1048576) : '—'}</dd>
      </dl>
      {#if rec}
        {@const m = rec.model}
        {@const tk = taskFor('llm-' + m.file)}
        <div class="mt-4 rounded-[10px] border border-accent/50 bg-accent-soft px-4 py-3">
          <div class="flex items-center gap-2 text-sm font-semibold text-accent-text"><Sparkles size={16} />{t('ai.recommended')}: {m.title} (≈{fmtBytes(m.size_mb * 1048576)})</div>
          <p class="mt-1 text-xs leading-relaxed">{t('ai.' + rec.reason_key, rec.reason_vars)}</p>
          <div class="mt-2.5">
            {#if has(m.file)}
              <span class="chip !text-ok"><CheckCircle2 size={12} />{t('pkg.installed')}</span>
            {:else if tk}
              <TaskInline task={tk} label={m.title} />
            {:else}
              <button class="btn btn-primary" disabled={!app.online} onclick={() => download(m.repo, m.file, m.title)}><Download size={15} />{t('ai.pull')}</button>
            {/if}
          </div>
        </div>
      {/if}
    {:else}
      <p class="text-sm text-muted">{t('ai.scanning')}</p>
    {/if}
  </section>
</div>

<!-- Kurulu modeller -->
<section class="card mt-4 px-5 py-4" aria-labelledby="inst-h">
  <h2 id="inst-h" class="mb-3 flex items-center gap-2 text-sm font-semibold"><HardDrive size={17} class="text-accent-text" />{t('ai.installed_models')} ({installed.length})</h2>
  {#if installed.length}
    <ul class="divide-y divide-line">
      {#each installed as m (m.file)}
        <li class="flex flex-wrap items-center gap-3 py-2.5">
          <label class="flex min-w-0 flex-1 cursor-pointer items-center gap-2.5">
            <input type="radio" name="ai-model" class="h-4 w-4 accent-[var(--accent)]" checked={m.file === ai.model} onchange={() => setModel(m.file)} />
            <span class="min-w-0">
              <span class="block truncate text-sm font-medium">{m.title}</span>
              <span class="block truncate text-xs text-muted">{m.file} · {fmtBytes(m.size)}{m.repo ? ' · ' + m.repo : ''}{m.license ? ' · ' + m.license : ''}</span>
            </span>
          </label>
          {#if fitOf(m.size)}<span class="chip {fitClass[fitOf(m.size)]}">{t('ai.fit.' + fitOf(m.size))}</span>{/if}
          {#if m.file === ai.model}<span class="chip !border-accent/50 !text-accent-text">{t('ai.default_model')}</span>{/if}
          <button class="btn-icon danger" title={t('common.remove')} aria-label={t('common.remove')} onclick={() => remove(m.file, m.title)}><Trash2 size={15} /></button>
        </li>
      {/each}
    </ul>
  {:else}
    <p class="text-sm text-muted">{t('ai.no_models')}</p>
  {/if}
</section>

{#if ollama.length}
  <section class="card mt-4 px-5 py-4" aria-labelledby="oll-h">
    <h2 id="oll-h" class="mb-1 flex items-center gap-2 text-sm font-semibold"><Import size={17} class="text-accent-text" />{t('ai.ollama_found')}</h2>
    <p class="mb-3 text-xs leading-relaxed text-muted">{t('ai.ollama_found_desc')}</p>
    <ul class="divide-y divide-line">
      {#each ollama as o (o.sha256)}
        {@const tk = taskFor('llm-' + o.file)}
        <li class="flex flex-wrap items-center gap-3 py-2.5">
          <span class="min-w-0 flex-1 text-sm font-medium">{o.name} <span class="text-xs font-normal text-muted">· {fmtBytes(o.size)}</span></span>
          {#if tk}<div class="w-full max-w-md"><TaskInline task={tk} label={o.name} /></div>
          {:else}<button class="btn btn-sm" onclick={() => importOllama(o)}><Import size={15} />{t('ai.import')}</button>{/if}
        </li>
      {/each}
    </ul>
  </section>
{/if}

<!-- Önerilen modeller -->
<section class="card mt-4 px-5 py-4" aria-labelledby="cat-h">
  <h2 id="cat-h" class="mb-1 flex items-center gap-2 text-sm font-semibold"><Sparkles size={17} class="text-accent-text" />{t('ai.catalog')}</h2>
  <p class="mb-3 text-xs leading-relaxed text-muted">{t('ai.catalog_desc')}</p>
  <ul class="divide-y divide-line">
    {#each catalog as m (m.file)}
      {@const tk = taskFor('llm-' + m.file)}
      <li class="flex flex-wrap items-center gap-3 py-2.5">
        <div class="min-w-0 flex-1">
          <div class="flex flex-wrap items-center gap-2 text-sm font-medium">
            {m.title}
            <span class="chip {fitClass[m.fit]}">{t('ai.fit.' + m.fit)}</span>
          </div>
          <div class="text-xs text-muted">{m.params} · ≈{fmtBytes(m.size_mb * 1048576)} · {t('ai.' + m.note_key)} · {m.license}</div>
          {#if tk}<div class="mt-2 max-w-xl"><TaskInline task={tk} label={m.title} /></div>{/if}
        </div>
        {#if has(m.file)}<span class="chip !text-ok"><CheckCircle2 size={12} />{t('pkg.installed')}</span>
        {:else if !tk}<button class="btn btn-sm" disabled={!app.online || m.fit === 'no'} onclick={() => download(m.repo, m.file, m.title)}><Download size={15} />{t('common.download')}</button>{/if}
      </li>
    {/each}
  </ul>
</section>

<!-- Hugging Face'te ara -->
<section class="card mt-4 px-5 py-4" aria-labelledby="hf-h">
  <h2 id="hf-h" class="mb-1 flex items-center gap-2 text-sm font-semibold"><Search size={17} class="text-accent-text" />{t('ai.hf_title')}</h2>
  <p class="mb-3 text-xs leading-relaxed text-muted">{t('ai.hf_desc')}</p>
  <form
    class="flex flex-wrap gap-2"
    onsubmit={(e) => {
      e.preventDefault();
      search();
    }}
  >
    <input class="input max-w-md flex-1" placeholder={t('ai.hf_ph')} aria-label={t('ai.hf_ph')} bind:value={query} />
    <button class="btn btn-primary" disabled={searching || !query.trim() || !app.online}><Search size={15} />{searching ? t('common.loading') : t('common.search')}</button>
  </form>
  {#if !app.online}<p class="mt-2 text-xs text-muted">{t('common.needs_internet')}</p>{/if}
  {#if results}
    {#if !results.length}
      <p class="mt-3 text-sm text-muted">{t('ai.hf_none')}</p>
    {:else}
      <ul class="mt-3 divide-y divide-line rounded-[10px] border border-line">
        {#each results as r (r.id)}
          <li class="px-3 py-2">
            <button class="flex w-full items-center gap-2 text-left" aria-expanded={openRepo === r.id} onclick={() => toggleRepo(r.id)}>
              <span class="min-w-0 flex-1 truncate text-sm font-medium">{r.id}</span>
              <span class="text-xs text-muted">↓ {fmtNum(r.downloads, 0)} · ♥ {fmtNum(r.likes, 0)}</span>
              {#if openRepo === r.id}<ChevronUp size={15} />{:else}<ChevronDown size={15} />{/if}
            </button>
            {#if openRepo === r.id}
              {@const rf = repoFiles[r.id]}
              {#if !rf}
                <p class="py-2 text-xs text-muted">{t('common.loading')}</p>
              {:else}
                <div class="mt-1 mb-1 flex flex-wrap items-center gap-3 text-xs text-muted">
                  {#if rf.license}<span>{t('pkg.license')}: {rf.license}</span>{/if}
                  <button class="inline-flex items-center gap-1 hover:text-fg" onclick={() => openExternal('https://huggingface.co/' + r.id)}><ExternalLink size={12} />huggingface.co</button>
                </div>
                {#if rf.gated}<Notice kind="warn">{t('ai.hf_gated')}</Notice>{/if}
                <ul class="mt-1 space-y-1">
                  {#each rf.files as f (f.file)}
                    {@const tk = taskFor('llm-' + f.file)}
                    {@const fit = fitOf(f.size)}
                    <li class="flex flex-wrap items-center gap-2 rounded-[8px] bg-surface-2/50 px-2.5 py-1.5 text-xs">
                      <span class="min-w-0 flex-1 truncate font-mono">{f.file}</span>
                      {#if f.quant}<span class="chip">{f.quant}</span>{/if}
                      <span class="text-muted">{fmtBytes(f.size)}</span>
                      {#if fit}<span class="chip {fitClass[fit]}">{t('ai.fit.' + fit)}</span>{/if}
                      {#if has(f.file)}<span class="chip !text-ok">✓</span>
                      {:else if f.split}<span class="text-muted" title={t('ai.hf_split')}>{t('ai.hf_split_short')}</span>
                      {:else if tk}<div class="w-full"><TaskInline task={tk} label={f.file} /></div>
                      {:else}<button class="btn btn-sm" disabled={rf.gated || !f.sha256 || fit === 'no'} onclick={() => download(r.id, f.file)}><Download size={14} />{t('common.download')}</button>{/if}
                    </li>
                  {/each}
                  {#if !rf.files.length}<li class="text-xs text-muted">{t('ai.hf_no_files')}</li>{/if}
                </ul>
              {/if}
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
  {/if}
</section>
