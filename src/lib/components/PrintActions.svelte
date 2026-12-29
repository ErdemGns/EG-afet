<script lang="ts">
  // Her sayfada aynı çıktı düğmeleri: "Yazdır" (yazıcı penceresi) ve "PDF olarak kaydet"
  // (Windows'ta doğrudan dosyaya; diğer sistemlerde yazdırma penceresinden "PDF olarak kaydet").
  import { Printer, FileDown, RectangleVertical, RectangleHorizontal } from 'lucide-svelte';
  import { call, isTauri, pickSave } from '$lib/api';
  import { toast } from '$lib/stores/toast.svelte';
  import { printOrientation } from '$lib/stores/print.svelte';
  import { foldTr, localDate } from '$lib/text';
  import { t } from '$lib/i18n/index.svelte';

  let { name = 'sayfa', small = false }: { name?: string; small?: boolean } = $props();
  let busy = $state(false);

  function slug(s: string) {
    return foldTr(s).replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '').slice(0, 48) || 'sayfa';
  }

  function print() {
    window.print();
  }

  async function pdf() {
    if (!isTauri) {
      window.print();
      return;
    }
    busy = true;
    try {
      const path = await pickSave(`EG-AFET-${slug(name)}-${localDate()}.pdf`, [{ name: 'PDF', extensions: ['pdf'] }]);
      if (!path) return;
      await call('print_pdf', { path, landscape: printOrientation.value === 'landscape' });
      const file = path.split(/[\\/]/).pop() ?? path;
      toast.info(t('print.saved', { file }), {
        label: t('print.show'),
        run: async () => {
          try {
            const { revealItemInDir } = await import('@tauri-apps/plugin-opener');
            await revealItemInDir(path);
          } catch (e) {
            toast.error(e);
          }
        }
      });
    } catch (e) {
      // Windows dışındaki sistemlerde sistem yazdırma penceresi kullanılır
      if ((e as Error).message === 'unsupported') {
        toast.info(t('print.use_dialog'));
        window.print();
      } else toast.error(e);
    } finally {
      busy = false;
    }
  }
</script>

<button
  class="btn {small ? 'btn-sm' : ''}"
  onclick={() => printOrientation.toggle()}
  aria-label={t('print.orientation')}
  title={t('print.orientation_hint')}
>
  {#if printOrientation.value === 'landscape'}<RectangleHorizontal size={16} />{t('print.landscape')}{:else}<RectangleVertical size={16} />{t('print.portrait')}{/if}
</button>
<button class="btn {small ? 'btn-sm' : ''}" onclick={print} title={t('print.print_hint')}><Printer size={16} />{t('print.print')}</button>
<button class="btn {small ? 'btn-sm' : ''}" onclick={pdf} disabled={busy} title={t('print.pdf_hint')}><FileDown size={16} />{busy ? t('print.creating') : t('print.pdf')}</button>
