<script lang="ts">
  import { onMount, onDestroy, untrack } from 'svelte';
  import { Search, BookOpen, Bookmark, BookmarkPlus, BookmarkCheck, Printer, X, FileUp, FolderUp, Link2, Trash2, Download, Library as LibIcon, ArrowLeft, RotateCcw } from 'lucide-svelte';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import Notice from '$lib/components/Notice.svelte';
  import Empty from '$lib/components/Empty.svelte';
  import DownloadPanel from '$lib/components/DownloadPanel.svelte';
  import TaskInline from '$lib/components/TaskInline.svelte';
  import { catalogOf, taskFor } from '$lib/stores/packages.svelte';
  import { toast } from '$lib/stores/toast.svelte';
  import { call, tryCall, pickFiles, pickFolder } from '$lib/api';
  import { app, ss, addReaderTab } from '$lib/stores/app.svelte';
  import { t, bt, fmtBytes, fmtDate, fmtNum } from '$lib/i18n/index.svelte';

  type Tab = 'tr' | 'zim' | 'catalog' | 'bookmarks';
  const st = ss();
  const section = app.section;
  // İndirilen içerikler (ZIM) her zaman ilk sekmededir
  const initialTab: Tab = (st.library.tab as Tab) || 'zim';
  let tab = $state<Tab>(initialTab);
  let lastTab: Tab = initialTab;
  $effect(() => {
    st.library.tab = tab;
    // Başka bir sekmeye geçince okuyucu kapanır ve o sekmenin içeriği görünür
    if (tab !== lastTab) {
      lastTab = tab;
      if (reader) newTab();
      // yapılmış arama yeni sekmenin içeriğinde de yinelenir
      if (st.library.query && (tab === 'tr' || tab === 'zim')) untrack(() => doSearch());
    }
  });
  let query = $state(st.library.query);
  const zimPkgIds = $derived((catalogOf(section).catalog?.packages ?? []).filter((p) => p.kind === 'zim').map((p) => p.id));

  // ---------- Türkçe afet kütüphanesi (yerel FTS)
  let hits = $state<any[]>([]);
  let docs = $state<any[]>([]);
  let searching = $state(false);
  /** Sonuçları gösterilen arama (sekme + metin); yazarken "sonuç yok" çıkmasın */
  let searched = $state('');
  const isSearched = $derived(searched === tab + ':' + query.trim());
  let waitingReader = false; // okuyucu açılınca yapılacak ZIM araması var
  let langFilter = $state<string>('all');
  let urlInput = $state('');
  let showUrl = $state(false);
  // ---------- ZIM
  let kstatus = $state<any>(null);
  let zhits = $state<any[]>([]);
  let bookmarks = $state<any[]>([]);
  // ---------- Katalog
  let cat = $state<any[]>([]);
  let catTotal = $state(0);
  let catQ = $state('');
  let catLang = $state(section === 'turkiye' ? 'tur' : 'eng');
  let catNext = $state(0);
  let catLoading = $state(false);
  // ---------- Okuyucu
  let reader = $state<null | { kind: 'zim' | 'doc'; title: string; html?: string; base?: string; path?: string; book?: string; doc?: any; js?: boolean }>(null);
  let iframe = $state<HTMLIFrameElement | null>(null);

  async function loadDocs() {
    docs = await tryCall<any[]>('library_docs', undefined, []);
  }
  let kloaded = $state(false);
  let restarting = $state(false);
  let pollT: ReturnType<typeof setTimeout> | undefined;
  let gone = false;
  onDestroy(() => {
    gone = true;
    clearTimeout(pollT);
  });
  async function loadZim(restart = false) {
    clearTimeout(pollT);
    kstatus = await tryCall<any>('kiwix_status', { restart }, null);
    kloaded = true;
    bookmarks = await tryCall<any[]>('bookmarks_list', undefined, []);
    // başka bir istek sunucuyu başlatıyorsa kısa süre sonra yeniden sor
    if (gone) return;
    clearTimeout(pollT);
    if (kstatus?.starting) pollT = setTimeout(() => loadZim(), 2000);
    else if (waitingReader && kstatus?.running && tab === 'zim') doSearch();
  }
  async function restartReader() {
    restarting = true;
    await loadZim(true);
    restarting = false;
    if (kstatus?.error) toast.error(kstatus.error);
    else if (kstatus?.running) toast.ok(t('lib.reader_ok'));
  }
  onMount(() => {
    // belgeler ve ZIM durumu aşağıdaki $effect ile (ilk açılışta da) yüklenir
    if (query && tab === 'tr') doSearch();
    else waitingReader = !!query; // ZIM araması okuyucunun durumu öğrenilince yapılır
    const a = st.library.readerTabs.find((r) => r.id === st.library.activeTab);
    if (a) openTab(a);
  });
  $effect(() => {
    void app.installedVersion;
    loadDocs();
    loadZim();
  });

  async function doSearch() {
    st.library.query = query;
    const q = query.trim();
    if (!q) {
      hits = [];
      zhits = [];
      searched = '';
      return;
    }
    waitingReader = false;
    if (tab === 'zim' && !kstatus?.running) {
      waitingReader = true;
      return;
    }
    const key = tab + ':' + q;
    searching = true;
    try {
      if (tab === 'tr') {
        const langs = langFilter === 'all' ? [] : [langFilter];
        hits = await call<any[]>('library_search', { query: q, langs, sources: [], any: false, limit: 40 });
        if (!hits.length) hits = await call<any[]>('library_search', { query: q, langs, sources: [], any: true, limit: 40 });
      } else if (tab === 'zim') {
        zhits = await call<any[]>('kiwix_search', { query: q, books: [], limit: 30 });
      }
      searched = key;
    } catch (e) {
      toast.error(e);
    }
    searching = false;
  }

  // ---------- Okuyucu sekmeleri
  async function openZim(book: string, path: string, title = '') {
    try {
      const a = await call<any>('kiwix_article', { path });
      const tabInfo = { book, path: a.path, title: a.title || title || path };
      pushTab(tabInfo);
      reader = { kind: 'zim', title: tabInfo.title, html: a.html, base: a.url, path: a.path, book, js: a.needs_js };
    } catch (e) {
      toast.error(e);
    }
  }
  async function openDoc(docId: number, page: number, title = '') {
    try {
      const p = await call<any>('library_page', { docId, page });
      const tabInfo = { book: 'lib', path: `${docId}:${p.page}`, title: p.title || title };
      pushTab(tabInfo);
      reader = { kind: 'doc', title: p.title, doc: p, book: 'lib', path: tabInfo.path };
    } catch (e) {
      toast.error(e);
    }
  }
  function pushTab(tb: { book: string; path: string; title: string }) {
    const tabs = st.library.readerTabs;
    const cur = tabs.find((x) => x.id === st.library.activeTab);
    // aynı sekmede gezinme: etkin sekme aynı kaynaktaysa güncelle
    if (cur && cur.book === tb.book && reader) {
      cur.path = tb.path;
      cur.title = tb.title;
      return;
    }
    addReaderTab(tb.book, tb.path, tb.title);
  }
  async function openTab(tb: { id: string; book: string; path: string; title: string }) {
    st.library.activeTab = tb.id;
    let next: typeof reader;
    try {
      if (tb.book === 'lib') {
        const [d, p] = tb.path.split(':').map(Number);
        const pg = await call<any>('library_page', { docId: d, page: p });
        next = { kind: 'doc', title: pg.title, doc: pg, book: 'lib', path: `${d}:${pg.page}` };
      } else {
        const a = await call<any>('kiwix_article', { path: tb.path });
        next = { kind: 'zim', title: a.title || tb.title, html: a.html, base: a.url, path: a.path, book: tb.book, js: a.needs_js };
      }
    } catch (e) {
      if (st.library.activeTab === tb.id) newTab();
      toast.error(e);
      return;
    }
    // bu arada başka bir sekme açıldıysa onun üzerine yazma
    if (st.library.activeTab === tb.id) reader = next;
  }
  function newTab() {
    st.library.activeTab = null;
    reader = null;
  }
  function closeTab(id: string) {
    const tabs = st.library.readerTabs;
    const i = tabs.findIndex((x) => x.id === id);
    if (i >= 0) tabs.splice(i, 1);
    if (st.library.activeTab === id) {
      const n = tabs[Math.max(0, i - 1)];
      if (n) openTab(n);
      else newTab();
    }
  }

  const srcdoc = $derived.by(() => {
    if (!reader || reader.kind !== 'zim' || !reader.html) return '';
    const base = `<base href="${reader.base?.replace(/"/g, '')}">`;
    const style = `<style>html{color-scheme:light}body{max-width:52rem;margin:0 auto;padding:1rem 1.25rem;font:16px/1.6 system-ui,sans-serif}img{max-width:100%;height:auto}@media print{body{max-width:none}}</style>`;
    const h = reader.html;
    return /<head[^>]*>/i.test(h) ? h.replace(/<head[^>]*>/i, (m) => m + base + style) : base + style + h;
  });

  function hookFrame() {
    const doc = iframe?.contentDocument;
    if (!doc || !reader) return;
    doc.addEventListener('click', (e) => {
      const a = (e.target as HTMLElement)?.closest?.('a') as HTMLAnchorElement | null;
      if (!a) return;
      const href = a.getAttribute('href') ?? '';
      if (href.startsWith('#')) return;
      e.preventDefault();
      let u: URL;
      try {
        u = new URL(href, reader!.base);
      } catch {
        return;
      }
      const b = new URL(reader!.base!);
      if (u.origin !== b.origin) {
        toast.info(t('lib.external_link_blocked'));
        return;
      }
      openZim(reader!.book ?? '', u.pathname + u.search, a.textContent ?? '');
    });
  }

  function printReader() {
    if (reader?.kind === 'zim' && reader.js) toast.info(t('lib.print_interactive'));
    else if (reader?.kind === 'zim') iframe?.contentWindow?.print();
    else window.print();
  }

  // Açık sayfanın yer imi (varsa): buton ekle/kaldır arasında geçiş yapar
  const currentBm = $derived(reader ? bookmarks.find((b) => b.book === (reader!.book ?? '') && b.path === (reader!.path ?? '')) : undefined);
  async function toggleBookmark() {
    if (!reader) return;
    try {
      if (currentBm) {
        await call('bookmark_remove', { id: currentBm.id });
        toast.ok(t('lib.bookmark_removed'));
      } else {
        await call('bookmark_add', { book: reader.book ?? '', path: reader.path ?? '', title: reader.title });
        toast.ok(t('lib.bookmarked'));
      }
    } catch (e) {
      toast.error(e);
    }
    bookmarks = await tryCall<any[]>('bookmarks_list', undefined, []);
  }
  async function removeBookmark(id: number) {
    try {
      await call('bookmark_remove', { id });
      toast.ok(t('lib.bookmark_removed'));
    } catch (e) {
      toast.error(e);
    }
    bookmarks = await tryCall<any[]>('bookmarks_list', undefined, []);
  }
  function openBookmark(b: any) {
    if (b.book === 'lib') {
      const [d, p] = String(b.path).split(':').map(Number);
      openDoc(d, p, b.title);
    } else openZim(b.book, b.path, b.title);
  }

  // ---------- İçe aktarma
  let importLang = $state(section === 'turkiye' ? 'tr' : 'en');
  async function importFiles() {
    const f = await pickFiles([{ name: 'PDF / TXT / MD', extensions: ['pdf', 'txt', 'md'] }]);
    if (f.length) await runImport(f);
  }
  async function importFolder() {
    const d = await pickFolder(t('lib.import_folder'));
    if (d) await runImport([d]);
  }
  let importing = $state(false);
  async function runImport(paths: string[]) {
    importing = true;
    toast.info(t('lib.importing'));
    try {
      const r = await call<any>('library_import', { paths, lang: importLang, publisher: null });
      toast.ok(t('lib.imported', { n: r.imported }));
      if (r.errors.length) toast.error(r.errors.map(bt).join('\n'));
      loadDocs();
    } catch (e) {
      toast.error(e);
    }
    importing = false;
  }
  async function importUrl() {
    try {
      await call('library_import_url', { url: urlInput.trim(), lang: importLang, title: null, publisher: null });
      toast.ok(t('lib.url_queued'));
      urlInput = '';
      showUrl = false;
    } catch (e) {
      toast.error(e);
    }
  }
  async function removeDoc(id: number) {
    if (!confirm(t('lib.confirm_remove'))) return;
    try {
      await call('library_remove', { docId: id });
      toast.ok(t('lib.doc_removed'));
      // silinen belgenin açık sekmeleri kapanır
      const mine = (x: { book: string; path: string }) => x.book === 'lib' && x.path.startsWith(id + ':');
      st.library.readerTabs = st.library.readerTabs.filter((x) => !mine(x));
      hits = hits.filter((h) => h.doc_id !== id);
    } catch (e) {
      toast.error(e);
    }
    loadDocs();
  }

  // ---------- Kiwix kataloğu (çevrim içi, kullanıcı başlatır)
  async function loadCatalog(reset = true) {
    if (!app.online) {
      toast.warn(t('common.needs_internet'));
      return;
    }
    const start = reset ? 0 : catNext;
    catLoading = true;
    try {
      const r = await call<any>('kiwix_catalog', { lang: catLang || null, query: catQ.trim() || null, category: null, count: 30, start });
      // sunucu sayfalar arasında aynı kaydı yineleyebilir
      const old = reset ? [] : cat;
      const ids = new Set(old.map((x) => x.id));
      cat = [...old, ...r.entries.filter((x: any) => !ids.has(x.id) && ids.add(x.id))];
      catNext = start + 30;
      catTotal = r.total;
    } catch (e) {
      toast.error(e);
    }
    catLoading = false;
  }
  async function installZim(e: any) {
    try {
      await call('kiwix_install', { entry: e, section });
      toast.ok(t('pkg.started', { n: 1 }));
    } catch (err) {
      toast.error(err);
    }
  }
  const installedNames = $derived(new Set((kstatus?.books ?? []).map((b: any) => b.id.replace(/_\d{4}-\d{2}$/, ''))));
  const isCatInstalled = (e: any) => installedNames.has(e.name + (e.flavour ? '_' + e.flavour : ''));
  /** Bu içeriğin süren indirmesi (arka uçtaki paket kimliğiyle aynı kural: dosya adı) */
  const catTask = (e: any) => taskFor('zim-' + String(e.url).split('/').pop()!.replace(/\.meta4$/, '').replace(/\.zim$/, ''));
  // Katalogda kurulu olanlar üstte
  const catSorted = $derived([...cat].sort((a, b) => Number(isCatInstalled(b)) - Number(isCatInstalled(a))));
  const docsShown = $derived(docs.filter((d) => d.source !== 'guide' && (langFilter === 'all' || d.lang === langFilter)));
</script>

<PageHeader title={t('lib.title')} subtitle={section === 'turkiye' ? t('lib.subtitle_tr') : t('lib.subtitle_world')}>
  {#snippet actions()}
    <Segmented
      label={t('lib.title')}
      bind:value={tab}
      options={[
        { value: 'zim' as Tab, label: t('lib.tab.zim') + (kstatus?.books?.length ? ` (${kstatus.books.length})` : '') },
        { value: 'tr' as Tab, label: t('lib.tab.tr') },
        { value: 'bookmarks' as Tab, label: t('lib.tab.bookmarks') + (bookmarks.length ? ` (${bookmarks.length})` : '') },
        { value: 'catalog' as Tab, label: t('lib.tab.catalog') }
      ]}
    />
  {/snippet}
</PageHeader>


<!-- Okuyucu sekmeleri -->
{#if st.library.readerTabs.length}
  <div class="no-print mb-3 flex flex-wrap items-center gap-1.5" role="tablist" aria-label={t('lib.reader_tabs')}>
    {#each st.library.readerTabs as rt (rt.id)}
      <div class="flex items-center rounded-md border {rt.id === st.library.activeTab ? 'border-accent bg-accent-soft text-accent-text' : 'border-line bg-surface'}">
        <button role="tab" aria-selected={rt.id === st.library.activeTab} class="max-w-56 truncate py-2 pr-1 pl-3 text-sm" onclick={() => openTab(rt)}>{rt.title}</button>
        <button class="btn-icon !h-8 !w-8" aria-label={t('common.close')} title={t('common.close')} onclick={() => closeTab(rt.id)}><X size={14} /></button>
      </div>
    {/each}
    <button class="btn btn-sm" onclick={newTab}><Search size={13} />{t('lib.new_search')}</button>
  </div>
{/if}

{#if reader}
  <div class="card print-area overflow-hidden">
    <div class="no-print flex items-center gap-2 border-b border-line px-4 py-2">
      <button class="btn-icon" aria-label={t('common.back')} title={t('common.back')} onclick={newTab}><ArrowLeft size={16} /></button>
      <span class="min-w-0 flex-1 truncate text-sm font-semibold">{reader.title}</span>
      <button class="btn btn-sm {currentBm ? '!border-accent bg-accent-soft !text-accent-text' : ''}" aria-pressed={!!currentBm} onclick={toggleBookmark}>
        {#if currentBm}<BookmarkCheck size={15} />{t('lib.bookmark_remove')}{:else}<BookmarkPlus size={15} />{t('lib.bookmark')}{/if}
      </button>
      <button class="btn btn-sm" onclick={printReader}><Printer size={14} />{t('lib.print_pdf')}</button>
    </div>
    {#if reader.kind === 'zim' && reader.js}
      <!-- Etkileşimli içerik: yerel kiwix-serve'den, uygulamadan ayrı kaynakta (127.0.0.1) açılır;
           uygulama verilerine ve komutlarına erişemez, üst pencereyi yönlendiremez. -->
      <iframe title={reader.title} src={reader.base} sandbox="allow-scripts allow-same-origin allow-modals allow-forms" referrerpolicy="no-referrer" class="h-[calc(100vh-15rem)] min-h-[420px] w-full bg-white"></iframe>
    {:else if reader.kind === 'zim'}
      <iframe bind:this={iframe} title={reader.title} sandbox="allow-same-origin allow-modals" class="h-[calc(100vh-15rem)] min-h-[420px] w-full bg-white" {srcdoc} onload={hookFrame}></iframe>
    {:else if reader.doc}
      {@const d = reader.doc}
      <!-- boş sayfalar listede yoktur: önceki/sonraki, listedeki sıraya göre -->
      {@const at = d.pages.findIndex(([n]: [number]) => n === d.page)}
      <div class="flex">
        {#if d.pages.length > 1}
          <nav class="no-print hidden max-h-[calc(100vh-15rem)] w-56 shrink-0 overflow-y-auto border-r border-line py-2 text-xs md:block" aria-label={t('lib.pages')}>
            {#each d.pages as [n, h] (n)}
              <button class="block w-full truncate px-3 py-1 text-left {n === d.page ? 'text-accent-text font-semibold' : 'text-muted hover:text-fg'}" onclick={() => openDoc(d.doc_id, n)}>{n}. {h || t('lib.page_n', { n })}</button>
            {/each}
          </nav>
        {/if}
        <article class="prose-eg min-w-0 flex-1 px-6 py-5">
          <h2>{d.heading || d.title}</h2>
          {#each d.body.split(/\n{2,}/) as para, i (i)}<p class="whitespace-pre-line">{para}</p>{/each}
          <div class="no-print mt-6 flex justify-between">
            <button class="btn" disabled={at <= 0} onclick={() => openDoc(d.doc_id, d.pages[at - 1][0])}>{t('common.prev')}</button>
            <span class="text-xs text-muted">{t('lib.page_of', { n: at + 1, total: d.pages.length })}</span>
            <button class="btn" disabled={at < 0 || at >= d.pages.length - 1} onclick={() => openDoc(d.doc_id, d.pages[at + 1][0])}>{t('common.next')}</button>
          </div>
        </article>
      </div>
    {/if}
  </div>
{:else if tab === 'tr'}
  <form
    class="card mb-4 flex flex-wrap items-center gap-3 px-4 py-3"
    role="search"
    onsubmit={(e) => {
      e.preventDefault();
      doSearch();
    }}
  >
    <Search size={18} class="text-muted" aria-hidden="true" />
    <input class="min-w-0 flex-1 bg-transparent py-1 outline-none" placeholder={t('lib.search_ph')} aria-label={t('lib.search_ph')} bind:value={query} />
    <select class="input !w-auto" bind:value={langFilter} aria-label={t('common.language')} onchange={doSearch}>
      <option value="all">{t('lib.lang_all')}</option>
      <option value="tr">Türkçe</option>
      <option value="en">English</option>
    </select>
    <button class="btn btn-primary" disabled={searching}>{t('common.search')}</button>
  </form>

  {#if hits.length}
    <div class="card mb-6 divide-y divide-line">
      {#each hits as h (h.page_id)}
        <button class="block w-full px-5 py-3 text-left hover:bg-surface-2/60" onclick={() => openDoc(h.doc_id, h.page, h.title)}>
          <div class="flex items-center gap-2 text-sm font-semibold">
            {h.title}
            <span class="chip !text-[0.65rem]">{h.source === 'guide' ? t('lib.src.guide') : h.kind.toUpperCase()}</span>
            {#if h.kind === 'pdf'}<span class="text-xs font-normal text-muted">{t('lib.page_n', { n: h.page })}</span>{:else if h.heading}<span class="text-xs font-normal text-muted">· {h.heading}</span>{/if}
          </div>
          <!-- snippet arka uçta HTML kaçışlıdır; yalnızca <mark> içerir -->
          <p class="mt-1 text-xs leading-relaxed text-muted [&_mark]:rounded [&_mark]:bg-accent-soft [&_mark]:px-0.5 [&_mark]:text-accent-text">{@html h.snippet}</p>
        </button>
      {/each}
    </div>
  {:else if isSearched && !searching}
    <div class="mb-6"><Notice>{t('lib.no_results')}</Notice></div>
  {/if}

  <div class="mb-2 flex flex-wrap items-center justify-between gap-2">
    <h2 class="text-sm font-semibold text-muted uppercase">{t('lib.my_docs')} ({docsShown.length})</h2>
    <div class="flex flex-wrap items-center gap-2">
      <select class="input !w-auto" bind:value={importLang} aria-label={t('lib.import_lang')}>
        <option value="tr">TR</option>
        <option value="en">EN</option>
      </select>
      <button class="btn" disabled={importing} onclick={importFiles}><FileUp size={15} />{t('lib.import_files')}</button>
      <button class="btn" disabled={importing} onclick={importFolder}><FolderUp size={15} />{t('lib.import_folder')}</button>
      <button class="btn" aria-expanded={showUrl} onclick={() => (showUrl = !showUrl)}><Link2 size={15} />{t('lib.import_url')}</button>
    </div>
  </div>
  {#if showUrl}
    <form
      class="card mb-3 px-4 py-3"
      onsubmit={(e) => {
        e.preventDefault();
        importUrl();
      }}
    >
      <p class="mb-2 text-xs text-muted">{t('lib.url_note')}</p>
      <div class="flex gap-2">
        <input class="input" type="url" required placeholder="https://www.afad.gov.tr/....pdf" bind:value={urlInput} aria-label={t('lib.import_url')} />
        <button class="btn btn-primary" disabled={!app.online}><Download size={15} />{t('common.download')}</button>
      </div>
    </form>
  {/if}
  {#if docsShown.length}
    <div class="card divide-y divide-line">
      {#each docsShown as d (d.id)}
        <div class="flex items-center gap-3 px-5 py-2.5 text-sm">
          <BookOpen size={16} class="shrink-0 text-muted" />
          <button class="min-w-0 flex-1 truncate text-left hover:text-accent-text" onclick={() => openDoc(d.id, 1, d.title)}>{d.title}</button>
          <span class="hidden text-xs text-muted sm:inline">{d.kind.toUpperCase()} · {t('lib.pages_n', { n: d.pages })} · {d.lang.toUpperCase()} · {fmtDate(d.added_at)}</span>
          <button class="btn-icon danger" aria-label={t('common.remove')} title={t('common.remove')} onclick={() => removeDoc(d.id)}><Trash2 size={15} /></button>
        </div>
      {/each}
    </div>
  {:else}
    <Empty icon={LibIcon} title={t('lib.no_docs')} text={t('lib.no_docs_desc')} />
  {/if}
{:else if tab === 'zim'}
  {#if kstatus?.error}
    <div class="mb-4 whitespace-pre-line">
      <Notice kind="error">
        <div class="font-semibold">{t('lib.reader_failed')}</div>
        <div class="mt-1 text-xs">{bt(kstatus.error)}</div>
        <button class="btn btn-sm mt-2" disabled={restarting} onclick={restartReader}><RotateCcw size={15} />{t('pkg.retry')}</button>
      </Notice>
    </div>
  {:else if kstatus?.starting}
    <div class="mb-4"><Notice>{t('lib.reader_starting')}</Notice></div>
  {/if}
  {#if !kloaded}
    <p class="text-sm text-muted">{t('common.loading')}</p>
  {:else if !kstatus?.tools_installed || !kstatus.books.length}
    <Empty icon={BookOpen} title={kstatus?.tools_installed ? t('lib.no_zim') : t('lib.kiwix_missing')} text={t('lib.zim_inline_desc')}>
      <button class="btn" onclick={() => (tab = 'catalog')}><Search size={16} />{t('lib.browse_catalog')}</button>
    </Empty>
    <div class="mt-4"><DownloadPanel ids={['tool-kiwix', ...zimPkgIds]} {section} title={t('lib.recommended_zims')} /></div>
  {:else}
    <form
      class="card mb-4 flex items-center gap-3 px-4 py-3"
      role="search"
      onsubmit={(e) => {
        e.preventDefault();
        doSearch();
      }}
    >
      <Search size={18} class="text-muted" aria-hidden="true" />
      <input class="min-w-0 flex-1 bg-transparent py-1 outline-none" placeholder={t('lib.zim_search_ph')} aria-label={t('lib.zim_search_ph')} bind:value={query} />
      <button class="btn btn-primary" disabled={searching}>{t('common.search')}</button>
    </form>
    {#if zhits.length}
      <div class="card mb-6 divide-y divide-line">
        {#each zhits as h, i (i)}
          <button class="block w-full px-5 py-3 text-left hover:bg-surface-2/60" onclick={() => openZim(h.book, h.path, h.title)}>
            <div class="text-sm font-semibold">{h.title} <span class="text-xs font-normal text-muted">· {h.book_title}</span></div>
            <p class="mt-1 line-clamp-2 text-xs text-muted">{h.snippet.replace(/<[^>]+>/g, '')}</p>
          </button>
        {/each}
      </div>
    {:else if isSearched && !searching}
      <div class="mb-6"><Notice>{t('lib.no_results')}</Notice></div>
    {/if}
    <h2 class="mb-2 text-sm font-semibold text-muted uppercase">{t('lib.installed_zims')}</h2>
    <div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
      {#each kstatus.books as b (b.id)}
        <button class="card px-4 py-3 text-left hover:border-accent" onclick={() => openZim(b.id, `/content/${b.id}/`, b.title)}>
          <div class="text-sm font-semibold">{b.title}</div>
          <div class="mt-0.5 text-xs text-muted">{fmtBytes(b.size)}{b.lang ? ' · ' + b.lang : ''}</div>
        </button>
      {/each}
    </div>
  {/if}
{:else if tab === 'catalog'}
  <form
    class="card mb-4 flex flex-wrap items-center gap-3 px-4 py-3"
    onsubmit={(e) => {
      e.preventDefault();
      loadCatalog(true);
    }}
  >
    <Search size={18} class="text-muted" aria-hidden="true" />
    <input class="min-w-0 flex-1 bg-transparent py-1 outline-none" placeholder={t('lib.catalog_ph')} aria-label={t('lib.catalog_ph')} bind:value={catQ} />
    <select class="input !w-auto" bind:value={catLang} aria-label={t('common.language')}>
      <option value="tur">Türkçe</option>
      <option value="eng">English</option>
      <option value="">{t('lib.lang_all')}</option>
    </select>
    <button class="btn btn-primary" disabled={catLoading || !app.online}>{t('lib.catalog_load')}</button>
  </form>
  <p class="mb-3 text-xs text-muted">{t('lib.catalog_note')}</p>
  {#if cat.length}
    <div class="card divide-y divide-line">
      {#each catSorted as e (e.id)}
        <div class="flex flex-wrap items-start gap-3 px-5 py-3">
          <div class="min-w-0 flex-1">
            <div class="text-sm font-semibold">{e.title} <span class="chip !text-[0.65rem]">{e.flavour || 'full'}</span></div>
            <p class="mt-0.5 text-xs text-muted">{e.summary}</p>
            <div class="mt-1 text-[0.7rem] text-muted">{fmtBytes(e.size)} · {e.language} · {fmtNum(e.article_count, 0)} {t('lib.articles')} · {fmtDate(e.issued)} · {e.name}</div>
          </div>
          {#if isCatInstalled(e)}
            <span class="chip !text-ok">{t('pkg.installed')}</span>
          {:else if catTask(e)}
            <div class="w-full"><TaskInline task={catTask(e)!} label={e.title} /></div>
          {:else}
            <button class="btn" disabled={!app.online} onclick={() => installZim(e)}><Download size={14} />{t('common.download')}</button>
          {/if}
        </div>
      {/each}
    </div>
    {#if catNext < catTotal}
      <div class="mt-3 text-center">
        <button
          class="btn"
          disabled={catLoading}
          onclick={() => loadCatalog(false)}>{t('lib.more')} ({cat.length}/{catTotal})</button
        >
      </div>
    {/if}
  {/if}
{:else if tab === 'bookmarks'}
  {#if bookmarks.length}
    <div class="card divide-y divide-line">
      {#each bookmarks as b (b.id)}
        <div class="flex items-center gap-3 px-5 py-2.5 text-sm">
          <Bookmark size={15} class="shrink-0 text-accent-text" />
          <button class="min-w-0 flex-1 truncate py-1 text-left hover:text-accent-text" onclick={() => openBookmark(b)}>{b.title}</button>
          <span class="chip">{b.book === 'lib' ? t('lib.tab.tr') : 'ZIM'}</span>
          <span class="text-xs text-muted">{fmtDate(b.created_at)}</span>
          <button class="btn btn-sm btn-ghost btn-danger" onclick={() => removeBookmark(b.id)}><Trash2 size={15} />{t('common.remove')}</button>
        </div>
      {/each}
    </div>
  {:else}
    <Empty icon={Bookmark} title={t('lib.no_bookmarks')} text={t('lib.no_bookmarks_desc')} />
  {/if}
{/if}
