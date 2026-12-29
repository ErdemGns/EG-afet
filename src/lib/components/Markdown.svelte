<script lang="ts">
  import { marked } from 'marked';
  import { openExternal } from '$lib/api';
  import { foldTr } from '$lib/text';
  let { source, highlight = '' }: { source: string; highlight?: string } = $props();
  // Gömülü rehberlerin yanında yapay zekâ yanıtları da burada gösterilir: ham HTML ve görseller
  // devre dışıdır, bağlantılar yalnızca sistem tarayıcısında açılır (uygulama penceresi gezinmez).
  const renderer = new marked.Renderer();
  renderer.html = () => '';
  renderer.image = ({ text }) => escapeHtml(text);

  function escapeHtml(s: string): string {
    return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
  }

  function onLink(e: MouseEvent) {
    const a = (e.target as Element | null)?.closest('a');
    if (!a) return;
    e.preventDefault();
    const href = a.getAttribute('href') ?? '';
    if (/^(https?:|mailto:|tel:)/i.test(href)) openExternal(href);
  }

  /** Metindeki eşleşen sözcük başlarını <mark> ile sarar; HTML varlıkları (&amp;) bölünmez. */
  function mark(text: string, terms: string[]): string {
    const units = text.match(/&(?:#\w+|\w+);|[\s\S]/gu) ?? [];
    const folded = units.map((u) => (u.length > 1 && u[0] === '&' ? '\u0000' : foldTr(u)));
    let out = '';
    let i = 0;
    while (i < units.length) {
      let n = 0;
      if (i === 0 || !/[\p{L}\p{N}]/u.test(units[i - 1])) {
        for (const term of terms) {
          let acc = '';
          let j = i;
          while (j < units.length && acc.length < term.length) acc += folded[j++];
          if (acc.startsWith(term)) n = Math.max(n, j - i);
        }
      }
      if (n) {
        out += '<mark>' + units.slice(i, i + n).join('') + '</mark>';
        i += n;
      } else out += units[i++];
    }
    return out;
  }
  const html = $derived.by(() => {
    let h = marked.parse(source, { renderer, async: false }) as string;
    if (highlight.trim().length > 1) {
      const terms = highlight.split(/\s+/).map(foldTr).filter((x) => x.length > 1);
      h = h.replace(/>([^<]+)</g, (_, text: string) => '>' + mark(text, terms) + '<');
    }
    return h;
  });
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions (Enter, bağlantıda tıklama olayı üretir) -->
<div class="prose-eg" onclick={onLink}>{@html html}</div>
