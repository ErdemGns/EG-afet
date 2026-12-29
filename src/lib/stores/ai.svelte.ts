// Yerleşik yapay zekâ: motor/model durumu ve sohbetler. Sohbetler veri klasöründe (kv) saklanır;
// akış olayları burada dinlenir, böylece sayfadan çıkılsa da yanıt yazılmaya devam eder.

import { call, on, tryCall } from '$lib/api';
import { app, kvGet, kvSet, refreshInfo, uid, type Source } from '$lib/stores/app.svelte';
import { t, i18n } from '$lib/i18n/index.svelte';
import { toast } from '$lib/stores/toast.svelte';

export type AiMode = 'general' | 'sources';
export type Stage = 'sources' | 'loading' | 'waiting' | 'thinking' | 'writing' | 'done';

export interface AiStats {
  prompt_tokens: number;
  tokens: number;
  tokens_per_sec: number;
  load_secs: number;
  total_secs: number;
}

export interface AiMsg {
  id: string;
  q: string;
  a: string;
  reasoning: string;
  sources: Source[];
  model: string;
  mode: AiMode;
  pending: boolean;
  stage?: Stage;
  loadSecs?: number;
  startedAt: number;
  stats?: AiStats;
  stopped?: boolean;
  error?: string;
}

export interface Conversation {
  id: string;
  title: string;
  mode: AiMode;
  updated: number;
  messages: AiMsg[];
}

export interface LocalModel {
  file: string;
  title: string;
  size: number;
  repo: string | null;
  source: string;
  license: string | null;
}

export interface LlmStatus {
  engine: boolean;
  engine_version: string | null;
  running: boolean;
  model: string | null;
  device: { gpu: string | null; layers_gpu: string | null };
  models: LocalModel[];
}

export const ai = $state({
  status: null as LlmStatus | null,
  hw: null as any,
  chats: [] as Conversation[],
  active: '',
  model: '',
  mode: 'general' as AiMode,
  think: false,
  busyId: ''
});

let saveTimer: ReturnType<typeof setTimeout> | null = null;
function save() {
  if (saveTimer) clearTimeout(saveTimer);
  saveTimer = setTimeout(() => {
    // Yalnızca son 50 sohbet saklanır
    kvSet('ai_chats', ai.chats.slice(0, 50));
    kvSet('ai_prefs', { mode: ai.mode, think: ai.think, active: ai.active });
  }, 600);
}

function findMsg(id: string): AiMsg | undefined {
  for (const c of ai.chats) {
    const m = c.messages.find((x) => x.id === id);
    if (m) return m;
  }
  return undefined;
}

export async function refreshAi() {
  ai.status = await tryCall<LlmStatus | null>('llm_status', undefined, null);
  const files = ai.status?.models.map((m) => m.file) ?? [];
  const pref = app.info?.config.ai_model ?? '';
  if (!ai.model || !files.includes(ai.model)) ai.model = files.includes(pref) ? pref : (files[0] ?? '');
}

let hwJob: Promise<void> | null = null;
/** Donanım taraması birkaç saniye sürebilir; sayfalar beklemez, sonuç gelince görünür. */
export function loadHw() {
  if (ai.hw) return;
  hwJob ??= tryCall<any>('hw_scan', undefined, null).then((v) => {
    ai.hw = v;
    hwJob = null;
  });
}

let initJob: Promise<void> | null = null;
export function initAi(): Promise<void> {
  return (initJob ??= init());
}

/** Kayıtlı sohbetleri okur (açılışta ve veri klasörü değişince). */
async function loadChats() {
  const chats = await kvGet<Conversation[]>('ai_chats', []);
  // Uygulama yanıt yazılırken kapandıysa yarım kalan mesajlar işaretlenir
  for (const c of chats) for (const m of c.messages) if (m.pending) Object.assign(m, { pending: false, stopped: true, stage: 'done' });
  ai.chats = chats;
  const prefs = await kvGet<{ mode?: AiMode; think?: boolean; active?: string }>('ai_prefs', {});
  ai.mode = prefs.mode ?? 'general';
  ai.think = prefs.think ?? false;
  ai.active = chats.some((c) => c.id === prefs.active) ? prefs.active! : (chats[0]?.id ?? '');
}

/** Başka bir veri klasörüne geçildi: oradaki sohbetler okunur, eldekiler üzerine yazılmaz. */
export async function reloadAi() {
  if (!initJob) return;
  await initJob;
  if (saveTimer) clearTimeout(saveTimer);
  await loadChats();
  await refreshAi();
}

async function init() {
  await loadChats();
  await on<{ id: string; stage: Stage; secs?: number }>('ai-stage', (p) => {
    const m = findMsg(p.id);
    if (!m) return;
    m.stage = p.stage;
    if (p.stage === 'loading') m.loadSecs = p.secs ?? 0;
  });
  await on<{ id: string; token: string }>('ai-token', (p) => {
    const m = findMsg(p.id);
    if (m) m.a += p.token;
  });
  await on<{ id: string; token: string }>('ai-reasoning', (p) => {
    const m = findMsg(p.id);
    if (m) m.reasoning += p.token;
  });
  await on<{ id: string; sources: Source[] }>('ai-sources', (p) => {
    const m = findMsg(p.id);
    if (m) m.sources = p.sources;
  });
  await on('ai-unloaded', () => refreshAi());
  await refreshAi();
}

export function activeChat(): Conversation | undefined {
  return ai.chats.find((c) => c.id === ai.active);
}

export function newChat() {
  const cur = activeChat();
  if (cur && !cur.messages.length) return;
  const c: Conversation = { id: uid(), title: '', mode: ai.mode, updated: Date.now(), messages: [] };
  ai.chats.unshift(c);
  ai.active = c.id;
  save();
}

export function deleteChat(id: string) {
  ai.chats = ai.chats.filter((c) => c.id !== id);
  if (ai.active === id) ai.active = ai.chats[0]?.id ?? '';
  save();
}

export function setMode(m: AiMode) {
  ai.mode = m;
  save();
}
export function setThink(v: boolean) {
  ai.think = v;
  save();
}

export async function setModel(file: string) {
  ai.model = file;
  await call('config_set', { patch: { ai_model: file } }).catch(toast.error);
  refreshInfo();
}

export async function send(question: string, mode: AiMode = ai.mode) {
  const q = question.trim();
  if (!q || ai.busyId || !ai.model) return;
  let chat = activeChat();
  if (!chat) {
    newChat();
    chat = activeChat()!;
  }
  if (!chat.title) chat.title = q.length > 48 ? q.slice(0, 46) + '…' : q;
  const id = uid();
  const history: [string, string][] = chat.messages.filter((m) => !m.error && m.a).map((m) => [m.q, m.a]);
  chat.messages.push({ id, q, a: '', reasoning: '', sources: [], model: ai.model, mode, pending: true, stage: mode === 'sources' ? 'sources' : 'loading', startedAt: Date.now() });
  chat.updated = Date.now();
  // en son kullanılan sohbet üstte
  ai.chats = [chat, ...ai.chats.filter((c) => c.id !== chat!.id)];
  ai.busyId = id;
  save();
  const cfg = app.info?.config;
  try {
    const r = await call<any>('ai_chat', {
      args: {
        id,
        question: q,
        model: ai.model,
        mode,
        section: app.section,
        lang: i18n.lang,
        include_zim: cfg?.ai_include_zim ?? true,
        include_vault: cfg?.ai_include_vault ?? false,
        think: ai.think,
        history
      }
    });
    const m = findMsg(id);
    if (m) Object.assign(m, { a: r.answer || m.a, reasoning: r.reasoning || m.reasoning, sources: r.sources, stats: r.stats, stopped: r.stopped, pending: false, stage: 'done' });
  } catch (e) {
    const m = findMsg(id);
    if (m) Object.assign(m, { pending: false, stage: 'done', error: (e as Error).message || String(e) });
  }
  ai.busyId = '';
  save();
  refreshAi();
}

export async function stopAnswer() {
  if (ai.busyId) await call('ai_stop', { id: ai.busyId }).catch(() => {});
}

export async function retry(m: AiMsg, mode: AiMode = m.mode) {
  const chat = activeChat();
  if (!chat || ai.busyId) return;
  chat.messages = chat.messages.filter((x) => x.id !== m.id);
  await send(m.q, mode);
}

/** Modelin bu bilgisayarda nasıl çalışacağı (Rust tarafındaki hardware::fit ile aynı). */
export function fitOf(sizeBytes: number): 'gpu' | 'ram' | 'tight' | 'no' | '' {
  const h = ai.hw?.hardware;
  if (!h) return '';
  const size = sizeBytes / 1048576;
  const need = (size * 12) / 10 + 300;
  const vram = Math.max(0, ...h.gpus.filter((g: any) => ['nvidia', 'amd', 'intel'].includes(g.vendor)).map((g: any) => g.vram_mb ?? 0));
  const gpu = h.apple_silicon ? (h.ram_mb * 7) / 10 : vram;
  if (gpu >= need) return 'gpu';
  if (h.ram_mb >= need + 4000) return 'ram';
  if (h.ram_mb + gpu >= need + 1500) return 'tight';
  return 'no';
}

export function stageText(m: AiMsg): string {
  switch (m.stage) {
    case 'sources':
      return t('ai.stage.sources');
    case 'loading':
      return t('ai.stage.loading', { s: m.loadSecs ?? 0 });
    case 'thinking':
      return t('ai.stage.thinking');
    case 'writing':
      return t('ai.stage.writing');
    default:
      return t('ai.stage.waiting');
  }
}
