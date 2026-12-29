// Uygulama genelinde kısa bildirimler. Sayfanın neresinde olunursa olunsun
// ekranın alt köşesinde görünür; böylece hiçbir işlem "sessizce" kalmaz.

import { bt } from '$lib/i18n/index.svelte';

export type ToastKind = 'ok' | 'error' | 'info' | 'warn';
export interface Toast {
  id: number;
  kind: ToastKind;
  text: string;
  /** İsteğe bağlı eylem düğmesi (ör. "Göster"). */
  action?: { label: string; run: () => void };
}

export const toasts = $state<Toast[]>([]);
let seq = 0;

export function dismiss(id: number) {
  const i = toasts.findIndex((t) => t.id === id);
  if (i >= 0) toasts.splice(i, 1);
}

function push(kind: ToastKind, text: string, ms: number, action?: Toast['action']) {
  const msg = String(text ?? '').trim();
  if (!msg) return;
  // Aynı metin zaten görünüyorsa yineleme
  if (toasts.some((t) => t.text === msg && t.kind === kind)) return;
  const id = ++seq;
  toasts.push({ id, kind, text: msg, action });
  if (toasts.length > 5) toasts.shift();
  if (ms > 0) setTimeout(() => dismiss(id), ms);
}

export const toast = {
  ok: (text: string) => push('ok', text, 4000),
  info: (text: string, action?: Toast['action']) => push('info', text, action ? 12000 : 5000, action),
  warn: (text: string, action?: Toast['action']) => push('warn', text, action ? 20000 : 8000, action),
  /** Hatalar kullanıcı kapatana kadar (en fazla 20 sn) kalır. */
  error: (e: unknown) => push('error', bt(e instanceof Error ? e.message : String(e)), 20000)
};
