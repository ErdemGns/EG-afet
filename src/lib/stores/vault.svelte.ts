// Belge Kasası'nın kendiliğinden kilitlenmesi. Sayaç sayfadan bağımsızdır: kasa açık bırakılıp
// başka bir sayfaya geçilse de 15 dakika işlem yapılmazsa kilitlenir.

import { call } from '$lib/api';
import { t } from '$lib/i18n/index.svelte';
import { toast } from '$lib/stores/toast.svelte';

const VAULT_IDLE_MS = 15 * 60_000;

/** Kasa kendiliğinden kilitlenince artar; açık Kasa sayfası bunu izleyip yenilenir. */
export const vaultState = $state({ autoLocks: 0 });

let last = 0;
let timer: ReturnType<typeof setInterval> | null = null;

/** Kasada işlem yapıldı: süreyi baştan başlatır. */
export function vaultTouch() {
  last = Date.now();
  timer ??= setInterval(check, 30_000);
}

/** Kasa elle kilitlendi: sayaç durur. */
export function vaultClosed() {
  if (timer) clearInterval(timer);
  timer = null;
}

async function check() {
  if (Date.now() - last < VAULT_IDLE_MS) return;
  try {
    await call('vault_lock');
    vaultClosed();
    vaultState.autoLocks++;
    toast.info(t('vault.auto_locked'));
  } catch {
    /* kilitlenemedi: sayaç sürer, 30 sn sonra yeniden denenir */
  }
}
