<script lang="ts">
  // Sohbet: solda kayıtlı sohbetler, sağda mesajlar. İki kip: genel sohbet (modelin kendi bilgisi)
  // ve "verilerimle" (indirilen kütüphane, rehber, ZIM ve kasadan kaynak göstererek).
  import { tick } from 'svelte';
  import { Send, Square, Plus, Trash2, ChevronDown, ChevronUp, Sparkles, BookOpen, MessageSquare, Database, Brain, RotateCcw, Loader2, Copy } from 'lucide-svelte';
  import Markdown from '$lib/components/Markdown.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import { call } from '$lib/api';
  import { app, go, addReaderTab, refreshInfo, type Source } from '$lib/stores/app.svelte';
  import { toast } from '$lib/stores/toast.svelte';
  import { ai, activeChat, newChat, deleteChat, send, stopAnswer, retry, setMode, setThink, setModel, stageText, type AiMode } from '$lib/stores/ai.svelte';
  import { t, fmtNum, bt } from '$lib/i18n/index.svelte';

  let input = $state('');
  let listEl = $state<HTMLDivElement | null>(null);
  let open = $state<Record<string, boolean>>({});
  let now = $state(Date.now());

  const chat = $derived(activeChat());
  const busy = $derived(!!ai.busyId);
  const includeZim = $derived(app.info?.config.ai_include_zim ?? true);
  const includeVault = $derived(app.info?.config.ai_include_vault ?? false);
  const SUGGEST = $derived(
    ai.mode === 'sources'
      ? app.section === 'turkiye'
        ? ['ai.suggest_tr.0', 'ai.suggest_tr.1', 'ai.suggest_tr.2']
        : ['ai.suggest_world.0', 'ai.suggest_world.1', 'ai.suggest_world.2']
      : ['ai.suggest_general.0', 'ai.suggest_general.1', 'ai.suggest_general.2']
  );

  // Yanıt sürerken geçen süreyi her saniye güncelle
  $effect(() => {
    if (!busy) return;
    const h = setInterval(() => (now = Date.now()), 500);
    return () => clearInterval(h);
  });

  // Yeni içerik geldikçe alta kaydır (kullanıcı yukarı kaydırmadıysa)
  let stick = true;
  $effect(() => {
    const last = chat?.messages.at(-1);
    void last?.a.length;
    void last?.reasoning.length;
    void chat?.messages.length;
    if (stick) tick().then(() => listEl?.scrollTo({ top: listEl.scrollHeight }));
  });
  function onScroll() {
    if (!listEl) return;
    stick = listEl.scrollHeight - listEl.scrollTop - listEl.clientHeight < 80;
  }

  async function submit(text = input) {
    if (!text.trim() || busy) return;
    if (!ai.model) {
      toast.warn(t('ai.need_model'));
      return;
    }
    input = '';
    stick = true;
    await send(text);
  }
  async function toggleOpt(k: 'ai_include_zim' | 'ai_include_vault', v: boolean) {
    try {
      await call('config_set', { patch: { [k]: v } });
    } catch (e) {
      toast.error(e);
    }
    refreshInfo();
  }
  function openSource(s: Source) {
    const r = s.reference as any;
    if (s.kind === 'guide' || s.kind === 'library') {
      addReaderTab('lib', `${r.doc_id}:${r.page}`, s.title);
      go('library');
    } else if (s.kind === 'zim') {
      addReaderTab(r.book, r.path, s.title);
      go('library');
    } else if (s.kind === 'vault') go('vault');
  }
  async function copy(text: string) {
    try {
      await navigator.clipboard.writeText(text);
      toast.ok(t('common.copied'));
    } catch {
      toast.error(t('common.copy_failed'));
    }
  }
  const secs = (m: { startedAt: number }) => Math.max(0, Math.round((now - m.startedAt) / 1000));
  const modeOpts = $derived([
    { value: 'general' as AiMode, label: t('ai.mode.general'), icon: MessageSquare },
    { value: 'sources' as AiMode, label: t('ai.mode.sources'), icon: Database }
  ]);
</script>

<div class="card flex h-[calc(100vh-15.5rem)] min-h-[460px] overflow-hidden">
  <!-- Sohbet listesi -->
  <aside class="hidden w-60 shrink-0 flex-col border-r border-line md:flex" aria-label={t('ai.chats')}>
    <div class="p-3"><button class="btn w-full" onclick={newChat} disabled={busy}><Plus size={15} />{t('ai.new_chat')}</button></div>
    <ul class="flex-1 space-y-0.5 overflow-y-auto px-2 pb-3">
      {#each ai.chats as c (c.id)}
        <li class="group flex items-center gap-1 rounded-[8px] {c.id === ai.active ? 'bg-accent-soft text-accent-text' : 'hover:bg-surface-2'}">
          <button class="min-w-0 flex-1 truncate px-2.5 py-2 text-left text-sm" disabled={busy && c.id !== ai.active} onclick={() => (ai.active = c.id)} title={c.title || t('ai.untitled')}>
            {c.title || t('ai.untitled')}
          </button>
          <button class="btn-icon !h-8 !w-8 opacity-0 group-hover:opacity-100 focus:opacity-100" disabled={busy} title={t('common.remove')} aria-label={t('common.remove')} onclick={() => deleteChat(c.id)}><Trash2 size={14} /></button>
        </li>
      {/each}
      {#if !ai.chats.length}<li class="px-2.5 py-2 text-xs text-muted">{t('ai.no_chats')}</li>{/if}
    </ul>
  </aside>

  <div class="flex min-w-0 flex-1 flex-col">
    <!-- Mesajlar -->
    <div bind:this={listEl} onscroll={onScroll} class="flex-1 space-y-6 overflow-y-auto px-5 py-5" aria-live="polite">
      {#if !chat?.messages.length}
        <div class="mx-auto max-w-xl py-10 text-center">
          <Sparkles size={30} class="mx-auto mb-3 text-accent-text" />
          <p class="text-sm leading-relaxed text-muted">{ai.mode === 'sources' ? t('ai.empty_sources') : t('ai.empty_general')}</p>
          <div class="mt-4 flex flex-wrap justify-center gap-2">
            {#each SUGGEST as k (k)}<button class="chip hover:border-accent" disabled={busy || !ai.model} onclick={() => submit(t(k))}>{t(k)}</button>{/each}
          </div>
        </div>
      {/if}
      {#each chat?.messages ?? [] as m (m.id)}
        <div>
          <div class="ml-auto w-fit max-w-[85%] rounded-[12px] rounded-br-[4px] bg-accent-soft px-4 py-2.5 text-sm whitespace-pre-wrap text-fg">{m.q}</div>
          <div class="mt-3 max-w-[92%]">
            <!-- Durum satırı: ne yapıldığı ve geçen süre -->
            {#if m.pending && m.stage !== 'writing'}
              <div class="flex items-center gap-2.5 rounded-[10px] border border-line bg-surface-2/50 px-3.5 py-2.5 text-sm" role="status">
                <Loader2 size={16} class="shrink-0 animate-spin text-accent-text" />
                <span class="font-medium">{stageText(m)}</span>
                <span class="ml-auto text-xs text-muted tabular-nums">{secs(m)} {t('ai.sec')}</span>
              </div>
              {#if m.stage === 'loading' && (m.loadSecs ?? 0) >= 3}<p class="mt-1.5 text-xs text-muted">{t('ai.loading_hint')}</p>{/if}
            {/if}
            {#if m.reasoning}
              {@const k = m.id + ':think'}
              {@const isOpen = open[k] ?? (m.pending && m.stage === 'thinking')}
              <div class="mt-2 rounded-[10px] border border-line">
                <button class="flex w-full items-center gap-2 px-3 py-1.5 text-left text-xs text-muted hover:text-fg" aria-expanded={isOpen} onclick={() => (open[k] = !isOpen)}>
                  <Brain size={14} />{t('ai.reasoning')} ({fmtNum(m.reasoning.length, 0)} {t('ai.chars')})
                  <span class="ml-auto">{#if isOpen}<ChevronUp size={14} />{:else}<ChevronDown size={14} />{/if}</span>
                </button>
                {#if isOpen}<div class="max-h-60 overflow-y-auto border-t border-line px-3 py-2 text-xs leading-relaxed whitespace-pre-wrap text-muted">{m.reasoning}</div>{/if}
              </div>
            {/if}
            {#if m.a}
              <div class="prose-eg mt-2 text-sm"><Markdown source={m.a + (m.pending ? ' ▍' : '')} /></div>
            {/if}
            {#if m.error}
              <div class="mt-2 rounded-[10px] border border-danger/50 bg-danger/10 px-3.5 py-2.5 text-sm whitespace-pre-line text-danger">{bt(m.error)}</div>
              <button class="btn btn-sm mt-2" disabled={busy} onclick={() => retry(m)}><RotateCcw size={14} />{t('pkg.retry')}</button>
            {/if}
            {#if m.sources.length}
              <div class="mt-3 rounded-[10px] border border-line">
                <div class="border-b border-line px-3 py-1.5 text-xs font-semibold text-muted">{t('ai.sources')} ({m.sources.length})</div>
                {#each m.sources as s (s.n)}
                  {@const k = m.id + ':' + s.n}
                  <div class="border-b border-line px-3 py-2 last:border-0">
                    <div class="flex items-center gap-2 text-xs">
                      <span class="font-semibold text-accent-text">[{s.n}]</span>
                      <button class="min-w-0 flex-1 truncate text-left font-medium hover:underline" onclick={() => openSource(s)}>{s.title}{s.location ? ' — ' + s.location : ''}</button>
                      <span class="chip !text-[0.6rem]">{t('ai.src.' + s.kind)}</span>
                      <button class="btn-icon !h-7 !w-7" aria-expanded={!!open[k]} aria-label={t('ai.show_passage')} title={t('ai.show_passage')} onclick={() => (open[k] = !open[k])}>
                        {#if open[k]}<ChevronUp size={14} />{:else}<ChevronDown size={14} />{/if}
                      </button>
                    </div>
                    {#if open[k]}<blockquote class="mt-1.5 border-l-2 border-accent pl-3 text-xs leading-relaxed whitespace-pre-line text-muted">{s.passage}</blockquote>{/if}
                  </div>
                {/each}
              </div>
            {:else if m.mode === 'sources' && !m.pending && !m.error}
              <div class="mt-2 flex flex-wrap items-center gap-2 text-xs text-muted">
                <span>{t('ai.no_sources')}</span>
                <button class="btn btn-sm" disabled={busy} onclick={() => retry(m, 'general')}><MessageSquare size={14} />{t('ai.ask_general')}</button>
              </div>
            {/if}
            {#if !m.pending}
              <div class="mt-1.5 flex flex-wrap items-center gap-x-2 text-[0.68rem] text-muted">
                <span>{ai.status?.models.find((x) => x.file === m.model)?.title ?? m.model}</span>
                <span>· {m.mode === 'sources' ? t('ai.mode.sources') : t('ai.mode.general')}</span>
                {#if m.stats?.tokens}<span>· {t('ai.stats', { n: m.stats.tokens, tps: fmtNum(m.stats.tokens_per_sec, 1), s: fmtNum(m.stats.total_secs, 1) })}</span>{/if}
                {#if m.stopped}<span class="text-warn">· {t('ai.stopped')}</span>{/if}
                {#if m.a}<button class="ml-1 inline-flex items-center gap-1 hover:text-fg" onclick={() => copy(m.a)}><Copy size={12} />{t('common.copy')}</button>{/if}
              </div>
            {/if}
          </div>
        </div>
      {/each}
    </div>

    <!-- Yazma alanı -->
    <div class="border-t border-line px-4 py-3">
      <div class="mb-2.5 flex flex-wrap items-center gap-x-4 gap-y-2 text-xs text-muted">
        <Segmented options={modeOpts} value={ai.mode} label={t('ai.mode.label')} size="sm" onchange={(v) => setMode(v)} />
        <label class="flex items-center gap-1.5" title={t('ai.think_desc')}><input type="checkbox" class="accent-[var(--accent)]" checked={ai.think} onchange={(e) => setThink(e.currentTarget.checked)} /><Brain size={13} />{t('ai.think')}</label>
        {#if ai.mode === 'sources'}
          <label class="flex items-center gap-1.5"><input type="checkbox" class="accent-[var(--accent)]" checked={includeZim} onchange={(e) => toggleOpt('ai_include_zim', e.currentTarget.checked)} />{t('ai.use_zim')}</label>
          <label class="flex items-center gap-1.5"><input type="checkbox" class="accent-[var(--accent)]" checked={includeVault} onchange={(e) => toggleOpt('ai_include_vault', e.currentTarget.checked)} />{t('ai.use_vault')}</label>
          <span class="flex items-center gap-1"><BookOpen size={12} />{t('ai.always_guide')}</span>
        {/if}
        <label class="ml-auto flex items-center gap-1.5">
          <span class="sr-only">{t('ai.model')}</span>
          <select class="input !w-auto" value={ai.model} disabled={busy} onchange={(e) => setModel(e.currentTarget.value)}>
            {#each ai.status?.models ?? [] as mm (mm.file)}<option value={mm.file}>{mm.title}</option>{/each}
          </select>
        </label>
      </div>
      <p class="mb-2 text-[0.72rem] text-muted">{ai.mode === 'sources' ? t('ai.mode.sources_desc') : t('ai.mode.general_desc')}</p>
      <form
        class="flex items-end gap-2"
        onsubmit={(e) => {
          e.preventDefault();
          submit();
        }}
      >
        <textarea
          class="input max-h-48 min-h-[2.75rem] flex-1 resize-y"
          rows="1"
          placeholder={t('ai.input_ph')}
          aria-label={t('ai.input_ph')}
          bind:value={input}
          onkeydown={(e) => {
            if (e.key === 'Enter' && !e.shiftKey) {
              e.preventDefault();
              submit();
            }
          }}
        ></textarea>
        {#if busy}
          <button type="button" class="btn btn-danger" onclick={stopAnswer}><Square size={15} />{t('ai.stop')}</button>
        {:else}
          <button class="btn btn-primary" disabled={!input.trim() || !ai.model}><Send size={15} />{t('ai.send')}</button>
        {/if}
      </form>
    </div>
  </div>
</div>
