import { describe, it, expect } from 'vitest';
import { render, fireEvent } from '@testing-library/svelte';
import Segmented from '../src/lib/components/Segmented.svelte';

describe('Segmented bileşeni', () => {
  it('seçili öğeyi işaretler ve tıklamada değiştirir', async () => {
    let got = '';
    const r = render(Segmented, {
      props: { label: 'Tema', value: 'system', options: [{ value: 'system', label: 'Sistem' }, { value: 'light', label: 'Açık' }, { value: 'dark', label: 'Koyu' }], onchange: (v: string) => (got = v) }
    });
    const radios = r.getAllByRole('radio');
    expect(radios).toHaveLength(3);
    expect(radios[0].getAttribute('aria-checked')).toBe('true');
    await fireEvent.click(radios[2]);
    expect(got).toBe('dark');
    expect(r.getAllByRole('radio')[2].getAttribute('aria-checked')).toBe('true');
    expect(r.getByRole('radiogroup').getAttribute('aria-label')).toBe('Tema');
  });
  it('ok tuşlarıyla gezinilir', async () => {
    let got = '';
    const r = render(Segmented, { props: { label: 'Dil', value: 'tr', options: [{ value: 'tr', label: 'Türkçe' }, { value: 'en', label: 'English' }], onchange: (v: string) => (got = v) } });
    await fireEvent.keyDown(r.getAllByRole('radio')[0], { key: 'ArrowRight' });
    expect(got).toBe('en');
  });
});
