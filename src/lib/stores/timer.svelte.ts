// Geri sayım sayacı. Sayfadan bağımsızdır: başka sayfaya geçilse de sürer, bitince
// sesli uyarı ve bildirim verir.

import { t } from '$lib/i18n/index.svelte';
import { toast } from '$lib/stores/toast.svelte';

export const timer = $state({ minutes: 15 as number | null, left: 15 * 60, running: false });

let endAt = 0;
let iv: ReturnType<typeof setInterval> | undefined;

/** Seçilen süre (sn); boş ya da geçersiz giriş 1 dakika sayılır. */
function chosen(): number {
  return Math.round(Math.min(1440, Math.max(1, Number(timer.minutes) || 1)) * 60);
}

export function timerStart() {
  if (timer.running) return;
  if (timer.left <= 0) timer.left = chosen();
  endAt = Date.now() + timer.left * 1000;
  timer.running = true;
  iv = setInterval(() => {
    timer.left = Math.max(0, Math.round((endAt - Date.now()) / 1000));
    if (timer.left > 0) return;
    timerPause();
    beep();
    toast.warn(t('tools.timer.done'));
  }, 250);
}

export function timerPause() {
  clearInterval(iv);
  timer.running = false;
}

export function timerReset() {
  timerPause();
  timer.left = chosen();
}

export function timerPreset(m: number) {
  timer.minutes = m;
  timerReset();
}

function beep() {
  try {
    const a = new AudioContext();
    [0, 0.5, 1].forEach((d) => {
      const o = a.createOscillator();
      const g = a.createGain();
      o.frequency.value = 880;
      o.connect(g).connect(a.destination);
      g.gain.setValueAtTime(0.3, a.currentTime + d);
      g.gain.setValueAtTime(0, a.currentTime + d + 0.3);
      o.start(a.currentTime + d);
      o.stop(a.currentTime + d + 0.35);
    });
    setTimeout(() => a.close().catch(() => {}), 2000);
  } catch {
    /* ses yok */
  }
}
