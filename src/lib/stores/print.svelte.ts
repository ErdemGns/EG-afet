// Yazdırma / PDF sayfa yönü (dikey/yatay). Seçim saklanır ve bir @page kuralıyla
// uygulanır; böylece sayfalardaki tüm "Yazdır" düğmeleri aynı yönü kullanır.
export type Orientation = 'portrait' | 'landscape';

const KEY = 'egacil.print.orientation';

function load(): Orientation {
  try {
    return localStorage.getItem(KEY) === 'landscape' ? 'landscape' : 'portrait';
  } catch {
    return 'portrait';
  }
}

const initial = load();
let current = $state<Orientation>(initial);

function apply(o: Orientation) {
  if (typeof document === 'undefined') return;
  let el = document.getElementById('eg-print-orientation') as HTMLStyleElement | null;
  if (!el) {
    el = document.createElement('style');
    el.id = 'eg-print-orientation';
    document.head.appendChild(el);
  }
  el.textContent = `@page { size: A4 ${o}; }`;
}

apply(initial);

export const printOrientation = {
  get value() {
    return current;
  },
  set(o: Orientation) {
    current = o;
    try {
      localStorage.setItem(KEY, o);
    } catch {
      /* depolama yoksa yalnızca bu oturumda geçerli */
    }
    apply(o);
  },
  toggle() {
    this.set(current === 'portrait' ? 'landscape' : 'portrait');
  }
};
