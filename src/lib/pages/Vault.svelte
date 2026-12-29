<script lang="ts">
  import { toast } from '$lib/stores/toast.svelte';
  import { onMount, onDestroy, untrack } from 'svelte';
  import { Lock, LockOpen, FileUp, FilePlus, Download, Trash2, Eye, KeyRound, ShieldCheck, X, Sparkles } from 'lucide-svelte';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import Notice from '$lib/components/Notice.svelte';
  import Empty from '$lib/components/Empty.svelte';
  import { call, tryCall, pickFiles, pickSave } from '$lib/api';
  import { t, bt, fmtBytes, fmtDate } from '$lib/i18n/index.svelte';
  import { vaultState, vaultTouch as touch, vaultClosed } from '$lib/stores/vault.svelte';

  let status = $state<{ exists: boolean; unlocked: boolean } | null>(null);
  let pw = $state('');
  let pw2 = $state('');
  let busy = $state(false);
  let error = $state('');
  let items = $state<any[]>([]);
  let viewing = $state<null | { item: any; url?: string; text?: string }>(null);
  let noteName = $state('');
  let noteText = $state('');
  let showNote = $state(false);
  let showPw = $state(false);

  async function refresh() {
    try {
      status = await call<{ exists: boolean; unlocked: boolean }>('vault_status');
    } catch (e) {
      status = null;
      error = bt((e as Error).message);
    }
    items = status?.unlocked ? await tryCall<any[]>('vault_list', undefined, []) : [];
  }
  onMount(async () => {
    await refresh();
    if (status?.unlocked) touch();
  });
  onDestroy(closeView);
  // 15 dakika işlem yapılmayınca kendiliğinden kilitlendi: açık belge ekranda kalmasın
  $effect(() => {
    if (vaultState.autoLocks) untrack(() => (resetForms(), refresh()));
  });

  /** Kilitlenince ya da form kapanınca parola, not ve açık belge bellekte/ekranda kalmaz. */
  function resetForms() {
    closeView();
    pw = pw2 = noteName = noteText = error = '';
    showPw = showNote = false;
  }

  const strength = $derived.by(() => {
    let s = 0;
    if (pw.length >= 10) s++;
    if (pw.length >= 14) s++;
    if (/[A-ZÇĞİÖŞÜ]/.test(pw) && /[a-zçğıöşü]/.test(pw)) s++;
    if (/\d/.test(pw)) s++;
    if (/[^\p{L}\p{N}]/u.test(pw)) s++;
    return s;
  });

  async function create() {
    error = '';
    if (pw.length < 8) return (error = t('vault.pw_short'));
    if (pw !== pw2) return (error = t('vault.pw_mismatch'));
    busy = true;
    try {
      await call('vault_create', { password: pw });
      pw = pw2 = '';
      touch();
      await refresh();
    } catch (e) {
      toast.error(e);
    }
    busy = false;
  }
  async function unlock() {
    error = '';
    busy = true;
    try {
      await call('vault_unlock', { password: pw });
      pw = '';
      touch();
      await refresh();
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e);
      error = msg === 'Parola yanlış' ? t('vault.wrong_pw') : bt(msg);
    }
    busy = false;
  }
  async function lock() {
    try {
      await call('vault_lock');
      vaultClosed();
      resetForms();
    } catch (e) {
      toast.error(e);
    }
    await refresh();
  }
  async function addFiles() {
    touch();
    const f = await pickFiles();
    if (!f.length) return;
    busy = true;
    try {
      const r = await call<{ added: number; errors: string[] }>('vault_add', { paths: f });
      if (r.added) toast.ok(t('vault.added', { n: r.added }));
      if (r.errors.length) toast.error(r.errors.map(bt).join('\n'));
    } catch (e) {
      toast.error(e);
    }
    await refresh();
    busy = false;
  }
  async function addNote() {
    touch();
    if (!noteName.trim() || !noteText.trim()) return toast.warn(t('vault.note_required'));
    busy = true;
    try {
      await call('vault_add_text', { name: noteName.trim(), text: noteText });
      toast.ok(t('vault.note_saved'));
      noteName = noteText = '';
      showNote = false;
    } catch (e) {
      toast.error(e); // yazılan metin formda kalır
    }
    await refresh();
    busy = false;
  }
  async function view(it: any) {
    touch();
    closeView();
    try {
      const r = await call<any>('vault_read', { id: it.id });
      const bin = Uint8Array.from(atob(r.data), (c) => c.charCodeAt(0));
      if (it.mime.startsWith('text/')) viewing = { item: it, text: new TextDecoder().decode(bin) };
      else viewing = { item: it, url: URL.createObjectURL(new Blob([bin], { type: it.mime })) };
    } catch (e) {
      toast.error(e);
    }
  }
  function closeView() {
    if (viewing?.url) URL.revokeObjectURL(viewing.url);
    viewing = null;
  }
  async function exportItem(it: any) {
    touch();
    const dest = await pickSave(it.name);
    if (!dest) return;
    await call('vault_export', { id: it.id, dest }).then(() => toast.ok(t('vault.exported'))).catch(toast.error);
  }
  async function remove(it: any) {
    touch();
    if (!confirm(t('vault.confirm_remove', { name: it.name }))) return;
    try {
      await call('vault_remove', { id: it.id });
      if (viewing?.item.id === it.id) closeView();
      toast.ok(t('vault.removed', { name: it.name }));
    } catch (e) {
      toast.error(e);
    }
    refresh();
  }
  async function setAi(it: any, on: boolean) {
    touch();
    await call('vault_set_ai', { id: it.id, on }).catch(toast.error);
    refresh();
  }
  async function changePw() {
    error = '';
    if (pw.length < 8) return (error = t('vault.pw_short'));
    if (pw !== pw2) return (error = t('vault.pw_mismatch'));
    busy = true;
    try {
      await call('vault_change_password', { password: pw });
      toast.ok(t('vault.pw_changed'));
      pw = pw2 = '';
      showPw = false;
    } catch (e) {
      toast.error(e);
    }
    busy = false;
  }
</script>

<PageHeader title={t('vault.title')} subtitle={t('vault.subtitle')}>
  {#snippet actions()}
    {#if status?.unlocked}
      <button class="btn" aria-expanded={showPw} onclick={() => ((showPw = !showPw), (pw = pw2 = error = ''))}><KeyRound size={15} />{t('vault.change_pw')}</button>
      <button class="btn" onclick={lock}><Lock size={15} />{t('vault.lock')}</button>
    {/if}
  {/snippet}
</PageHeader>

{#if error}<div class="mb-3"><Notice kind="error">{error}</Notice></div>{/if}

{#if !status && error}
  <button class="btn" onclick={() => ((error = ''), refresh())}>{t('common.retry')}</button>
{:else if !status}
  <Notice>{t('common.loading')}</Notice>
{:else if !status.exists || !status.unlocked}
  <div class="mx-auto max-w-md">
    <form
      class="card px-6 py-6"
      onsubmit={(e) => {
        e.preventDefault();
        status!.exists ? unlock() : create();
      }}
    >
      <div class="mb-4 flex items-center gap-3">
        <span class="rounded-full bg-accent-soft p-3 text-accent-text">{#if status.exists}<Lock size={22} />{:else}<ShieldCheck size={22} />{/if}</span>
        <div>
          <div class="font-semibold">{status.exists ? t('vault.locked') : t('vault.create')}</div>
          <div class="text-xs text-muted">{t('vault.crypto')}</div>
        </div>
      </div>
      <label class="label" for="vpw">{t('vault.password')}</label>
      <input id="vpw" class="input" type="password" autocomplete={status.exists ? 'current-password' : 'new-password'} bind:value={pw} required />
      {#if !status.exists}
        <div class="mt-2 flex gap-1" aria-label={t('vault.strength')}>
          {#each [0, 1, 2, 3, 4] as i (i)}<span class="h-1.5 flex-1 rounded-full {i < strength ? (strength >= 4 ? 'bg-ok' : strength >= 2 ? 'bg-warn' : 'bg-danger') : 'bg-surface-2'}"></span>{/each}
        </div>
        <label class="label mt-3" for="vpw2">{t('vault.password_again')}</label>
        <input id="vpw2" class="input" type="password" autocomplete="new-password" bind:value={pw2} required />
        <div class="mt-3"><Notice kind="warn">{t('vault.no_recovery')}</Notice></div>
      {/if}
      <button class="btn btn-primary mt-4 w-full justify-center" disabled={busy}>
        {#if status.exists}<LockOpen size={16} />{t('vault.unlock')}{:else}<ShieldCheck size={16} />{t('vault.create_btn')}{/if}
      </button>
    </form>
  </div>
{:else}
  {#if showPw}
    <form
      class="card mb-4 grid gap-3 px-5 py-4 sm:grid-cols-[1fr_1fr_auto]"
      onsubmit={(e) => {
        e.preventDefault();
        changePw();
      }}
    >
      <input class="input" type="password" autocomplete="new-password" placeholder={t('vault.new_password')} aria-label={t('vault.new_password')} bind:value={pw} />
      <input class="input" type="password" autocomplete="new-password" placeholder={t('vault.password_again')} aria-label={t('vault.password_again')} bind:value={pw2} />
      <button class="btn btn-primary" disabled={busy}>{t('common.save')}</button>
    </form>
  {/if}
  <div class="mb-3 flex flex-wrap gap-2">
    <button class="btn btn-primary" disabled={busy} onclick={addFiles}><FileUp size={15} />{t('vault.add_files')}</button>
    <button class="btn" aria-expanded={showNote} onclick={() => (showNote = !showNote)}><FilePlus size={15} />{t('vault.add_note')}</button>
  </div>
  {#if showNote}
    <div class="card mb-4 grid gap-2 px-5 py-4">
      <input class="input" placeholder={t('vault.note_title')} aria-label={t('vault.note_title')} bind:value={noteName} />
      <textarea class="input min-h-28" placeholder={t('vault.note_text')} aria-label={t('vault.note_text')} bind:value={noteText}></textarea>
      <div><button class="btn btn-primary" disabled={busy} onclick={addNote}>{t('common.save')}</button></div>
    </div>
  {/if}

  {#if viewing}
    <div class="card mb-4 overflow-hidden">
      <div class="flex items-center gap-2 border-b border-line px-4 py-2">
        <span class="flex-1 truncate text-sm font-semibold">{viewing.item.name}</span>
        <button class="btn btn-ghost btn-icon" aria-label={t('common.close')} title={t('common.close')} onclick={closeView}><X size={16} /></button>
      </div>
      {#if viewing.text != null}
        <pre class="max-h-[60vh] overflow-auto px-5 py-4 text-sm whitespace-pre-wrap">{viewing.text}</pre>
      {:else if viewing.item.mime.startsWith('image/')}
        <img src={viewing.url} alt={viewing.item.name} class="mx-auto max-h-[70vh]" />
      {:else if viewing.item.mime === 'application/pdf'}
        <iframe src={viewing.url} title={viewing.item.name} class="h-[70vh] w-full"></iframe>
      {:else}
        <p class="px-5 py-4 text-sm text-muted">{t('vault.no_preview')}</p>
      {/if}
    </div>
  {/if}

  {#if items.length}
    <div class="card divide-y divide-line">
      {#each items as it (it.id)}
        <div class="flex flex-wrap items-center gap-3 px-5 py-2.5 text-sm">
          <span class="min-w-0 flex-1 truncate font-medium">{it.name}</span>
          <span class="text-xs text-muted">{fmtBytes(it.size)} · {fmtDate(it.added_at)}</span>
          <label class="flex items-center gap-1.5 text-xs text-muted" title={t('vault.ai_hint')}>
            <input type="checkbox" class="accent-[var(--accent)]" checked={it.include_ai} onchange={(e) => setAi(it, e.currentTarget.checked)} /><Sparkles size={13} />{t('vault.ai')}
          </label>
          <button class="btn btn-ghost btn-icon" aria-label={t('vault.view')} title={t('vault.view')} onclick={() => view(it)}><Eye size={15} /></button>
          <button class="btn btn-ghost btn-icon" aria-label={t('vault.export')} title={t('vault.export')} onclick={() => exportItem(it)}><Download size={15} /></button>
          <button class="btn btn-ghost btn-icon hover:text-danger" aria-label={t('common.remove')} title={t('common.remove')} onclick={() => remove(it)}><Trash2 size={15} /></button>
        </div>
      {/each}
    </div>
  {:else}
    <Empty icon={ShieldCheck} title={t('vault.empty')} text={t('vault.empty_desc')} />
  {/if}
  <p class="mt-4 text-xs text-muted">{t('vault.footer')}</p>
{/if}
