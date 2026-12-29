import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import Markdown from '../src/lib/components/Markdown.svelte';
import Combobox from '../src/lib/components/Combobox.svelte';
import Units from '../src/lib/components/tools/Units.svelte';
import Power from '../src/lib/components/tools/Power.svelte';
import Bag from '../src/lib/components/tools/Bag.svelte';
import { timer, timerPreset, timerStart, timerPause } from '../src/lib/stores/timer.svelte';
import { backendText } from '../src/lib/i18n/backend';
import { foldTr, localDate } from '../src/lib/text';
import { kvGet, kvSet } from '../src/lib/stores/app.svelte';

beforeEach(() => localStorage.clear());
afterEach(cleanup);

describe('Markdown', () => {
  it('ham HTML ve uzak görselleri göstermez, bağlantıda pencereyi gezdirmez', async () => {
    const open = vi.spyOn(window, 'open').mockReturnValue(null);
    const { container } = render(Markdown, { source: '<script>x</script>\n\n![resim](https://a.b/c.png) [git](https://a.b) [kötü](javascript:alert(1))' });
    expect(container.querySelector('script, img')).toBeNull();
    const [good, bad] = [...container.querySelectorAll('a')];
    expect(await fireEvent.click(good)).toBe(false); // varsayılan gezinme engellendi
    expect(open).toHaveBeenCalledWith('https://a.b', '_blank', 'noopener');
    open.mockClear();
    expect(await fireEvent.click(bad)).toBe(false);
    expect(open).not.toHaveBeenCalled();
  });
  it('vurgulama Türkçe harfleri tanır ve HTML varlıklarını bozmaz', () => {
    const { container } = render(Markdown, { source: 'IŞIK & amper için ışıklı çubuk', highlight: 'isik amp' });
    expect([...container.querySelectorAll('mark')].map((m) => m.textContent)).toEqual(['IŞIK', 'amp', 'ışık']);
    expect(container.textContent).toContain('IŞIK & amper için ışıklı çubuk');
  });
});

describe('Combobox', () => {
  it('eşleşme yokken ok tuşu ve Enter hata vermez, sonraki aramada ilk öğe seçilir', async () => {
    const onchange = vi.fn();
    render(Combobox, { options: [{ value: '46', label: 'Kahramanmaraş' }, { value: '34', label: 'İstanbul' }], label: 'İl', onchange });
    const box = screen.getByRole('combobox');
    await fireEvent.focus(box);
    await fireEvent.input(box, { target: { value: 'zzz' } });
    await fireEvent.keyDown(box, { key: 'ArrowDown' });
    await fireEvent.keyDown(box, { key: 'Enter' });
    expect(onchange).not.toHaveBeenCalled();
    await fireEvent.input(box, { target: { value: 'istan' } });
    await fireEvent.keyDown(box, { key: 'Enter' });
    expect(onchange).toHaveBeenCalledWith('34');
  });
});

describe('araçlar', () => {
  it('birim çevirici boş sıcaklıkta çökmez', async () => {
    const { container } = render(Units);
    const temp = container.querySelectorAll('input[type=number]')[1];
    await fireEvent.input(temp, { target: { value: '' } });
    expect(container.textContent).toContain('—');
  });
  it('güç hesabı kayıtlı cihaz listesini açılışta silmez', async () => {
    await kvSet('power_devices', [{ name: 'Telsiz', watts: 5, hours: 2 }]);
    render(Power);
    expect(await screen.findByDisplayValue('Telsiz')).toBeTruthy();
    expect(await kvGet('power_devices', [])).toEqual([{ name: 'Telsiz', watts: 5, hours: 2 }]);
  });
  it('çanta işaretleri panelin okuduğu anahtara yazılır', async () => {
    render(Bag);
    await fireEvent.click(screen.getAllByRole('checkbox')[0]);
    expect(Object.values(await kvGet<Record<string, boolean>>('bag_checked', {}))).toEqual([true]);
  });
  it('sayaç sayfadan bağımsız sürer ve boş süreyi 1 dakika sayar', () => {
    vi.useFakeTimers();
    timer.minutes = null;
    timerPreset(1);
    timerStart();
    vi.advanceTimersByTime(30_000);
    expect(timer.left).toBe(30);
    vi.advanceTimersByTime(31_000);
    expect(timer).toMatchObject({ left: 0, running: false });
    timerPause();
    vi.useRealTimers();
  });
});

describe('ortak yardımcılar', () => {
  it('art arda yapılan kayıtlarda son değer kalır', async () => {
    const value = { n: 1 };
    const first = kvSet('sira', value);
    value.n = 2;
    await Promise.all([first, kvSet('sira', value)]);
    expect(await kvGet('sira', null)).toEqual({ n: 2 });
  });
  it('yerel tarih UTC kaymasından etkilenmez', () => {
    expect(localDate(new Date(2026, 0, 5, 0, 30))).toBe('2026-01-05');
  });
  it('arama katlaması aksan ve büyük/küçük harfi yok sayar', () => {
    expect(foldTr('ÇİĞLİ Işık')).toBe('cigli isik');
  });
  it('arka uç iletileri İngilizceye çevrilir, Türkçede değişmez', () => {
    expect(backendText('Parola yanlış', 'en')).toBe('Wrong password');
    expect(backendText('Parola yanlış', 'tr')).toBe('Parola yanlış');
    expect(backendText('Van il haritası', 'en')).toBe('Van province map');
    expect(backendText('Bağlantı sorunu, yeniden deneniyor (2/5): zaman aşımı', 'en')).toBe('Connection problem, retrying (2/5): timed out');
    expect(backendText("Bu kaynağa bağlantıya izin verilmiyor: a.b.c. Ayarlar → Veri ve Depolama'dan ayna ekleyebilirsiniz.", 'en')).toContain('not allowed: a.b.c. You can');
  });
});
