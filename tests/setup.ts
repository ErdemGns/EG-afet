// Vitest ortamı: jsdom'da bulunmayan tarayıcı API'leri için küçük yedekler.
Element.prototype.scrollIntoView ??= () => {};
if (!window.matchMedia) {
  Object.defineProperty(window, 'matchMedia', {
    value: (q: string) => ({ matches: q.includes('dark'), media: q, addEventListener() {}, removeEventListener() {}, addListener() {}, removeListener() {}, onchange: null, dispatchEvent: () => false })
  });
}
