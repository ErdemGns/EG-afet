import { describe, it, expect } from 'vitest';
import { TEMPLATES, contrast, applyTheme, palette } from '../src/lib/themes/themes';

describe('renk şablonları', () => {
  it('şartnamedeki vurgu renkleri', () => {
    expect(palette('eg', 'dark').accent.toUpperCase()).toBe('#F5B800');
    expect(palette('grafit', 'dark').accent.toUpperCase()).toBe('#14B8A6');
    expect(palette('gece', 'dark').accent.toUpperCase()).toBe('#E8901C');
    expect(palette('gece', 'dark').bg.toUpperCase()).toBe('#0F1A2E');
    expect(palette('gece', 'dark').surface.toUpperCase()).toBe('#15233A');
    expect(palette('celik', 'dark').accent.toUpperCase()).toBe('#22A35A');
  });

  for (const tp of TEMPLATES)
    for (const mode of ['dark', 'light'] as const) {
      it(`${tp.id}/${mode} WCAG AA karşıtlık`, () => {
        const p = tp[mode];
        expect(contrast(p.text, p.bg)).toBeGreaterThanOrEqual(4.5);
        expect(contrast(p.text, p.surface)).toBeGreaterThanOrEqual(4.5);
        expect(contrast(p.muted, p.surface)).toBeGreaterThanOrEqual(4.5);
        expect(contrast(p.accentText, p.surface)).toBeGreaterThanOrEqual(4.5);
        expect(contrast(p.accentContrast, p.accent)).toBeGreaterThanOrEqual(4.5);
      });
    }

  it('applyTheme CSS değişkenlerini ve yazı boyutunu ayarlar', () => {
    const el = document.createElement('div');
    applyTheme('celik', 'light', 'xlarge', el);
    expect(el.style.getPropertyValue('--accent').toUpperCase()).toBe(palette('celik', 'light').accent.toUpperCase());
    expect(el.style.fontSize).toBe('20px');
  });
});
