// Renk şablonları: her şablonun açık ve koyu varyantı vardır.

export type TemplateId = 'eg' | 'grafit' | 'gece' | 'celik';
export type Mode = 'light' | 'dark';

export interface Palette {
  bg: string;
  surface: string;
  surface2: string;
  border: string;
  text: string;
  muted: string;
  accent: string;
  accentText: string;
  accentContrast: string;
}

export interface Template {
  id: TemplateId;
  nameKey: string;
  descKey: string;
  dark: Palette;
  light: Palette;
}

const DB = 'rgba(255,255,255,0.08)';
const LB = 'rgba(15,26,46,0.12)';

export const TEMPLATES: Template[] = [
  {
    id: 'eg',
    nameKey: 'theme.eg.name',
    descKey: 'theme.eg.desc',
    dark: { bg: '#0A0A0A', surface: '#141414', surface2: '#1F1F1F', border: DB, text: '#F5F5F5', muted: '#A8A8A8', accent: '#F5B800', accentText: '#F5B800', accentContrast: '#0A0A0A' },
    light: { bg: '#FAF9F4', surface: '#FFFFFF', surface2: '#F1EFE6', border: LB, text: '#111111', muted: '#55524A', accent: '#F5B800', accentText: '#7A5C00', accentContrast: '#0A0A0A' }
  },
  {
    id: 'grafit',
    nameKey: 'theme.grafit.name',
    descKey: 'theme.grafit.desc',
    dark: { bg: '#1B1E21', surface: '#24282C', surface2: '#2E3338', border: DB, text: '#ECEFF1', muted: '#A2AAB1', accent: '#14B8A6', accentText: '#2DD4BF', accentContrast: '#04201D' },
    light: { bg: '#F2F4F5', surface: '#FFFFFF', surface2: '#E7EBEE', border: LB, text: '#1B1E21', muted: '#4D565E', accent: '#14B8A6', accentText: '#0B6B61', accentContrast: '#04201D' }
  },
  {
    id: 'gece',
    nameKey: 'theme.gece.name',
    descKey: 'theme.gece.desc',
    dark: { bg: '#0F1A2E', surface: '#15233A', surface2: '#1C2D49', border: DB, text: '#E8EDF5', muted: '#98A7BF', accent: '#E8901C', accentText: '#F0A23E', accentContrast: '#0F1A2E' },
    light: { bg: '#F3F5F9', surface: '#FFFFFF', surface2: '#E6ECF5', border: LB, text: '#0F1A2E', muted: '#46536B', accent: '#E8901C', accentText: '#935400', accentContrast: '#0F1A2E' }
  },
  {
    id: 'celik',
    nameKey: 'theme.celik.name',
    descKey: 'theme.celik.desc',
    dark: { bg: '#1A222D', surface: '#222C39', surface2: '#2C3847', border: DB, text: '#E9EEF3', muted: '#9DABBA', accent: '#22A35A', accentText: '#34C470', accentContrast: '#04140A' },
    light: { bg: '#EDF1F5', surface: '#FFFFFF', surface2: '#E1E7EE', border: LB, text: '#16202B', muted: '#495768', accent: '#22A35A', accentText: '#126B37', accentContrast: '#04140A' }
  }
];

function hexToRgba(hex: string, a: number): string {
  const h = hex.replace('#', '');
  const n = parseInt(h.length === 3 ? h.split('').map((c) => c + c).join('') : h, 16);
  return `rgba(${(n >> 16) & 255},${(n >> 8) & 255},${n & 255},${a})`;
}

export function palette(id: TemplateId, mode: Mode): Palette {
  const t = TEMPLATES.find((x) => x.id === id) ?? TEMPLATES[2];
  return t[mode];
}

const SIZES = { small: 14, medium: 16, large: 18, xlarge: 20 } as const;
export type SizeId = keyof typeof SIZES;

export function applyTheme(id: TemplateId, mode: Mode, size: SizeId, root: HTMLElement = document.documentElement) {
  const p = palette(id, mode);
  const s = root.style;
  s.setProperty('--bg', p.bg);
  s.setProperty('--surface', p.surface);
  s.setProperty('--surface-2', p.surface2);
  s.setProperty('--border', p.border);
  s.setProperty('--text', p.text);
  s.setProperty('--muted', p.muted);
  s.setProperty('--accent', p.accent);
  s.setProperty('--accent-text', p.accentText);
  s.setProperty('--accent-contrast', p.accentContrast);
  s.setProperty('--accent-soft', hexToRgba(p.accent, mode === 'dark' ? 0.14 : 0.16));
  s.setProperty('--danger', mode === 'dark' ? '#F87171' : '#B91C1C');
  s.setProperty('--ok', mode === 'dark' ? '#4ADE80' : '#15803D');
  s.setProperty('--warn', mode === 'dark' ? '#FBBF24' : '#A16207');
  s.colorScheme = mode;
  s.fontSize = SIZES[size] + 'px';
  root.dataset.mode = mode;
  root.dataset.template = id;
}

/** WCAG göreli parlaklık ve kontrast oranı */
export function contrast(a: string, b: string): number {
  const lum = (hex: string) => {
    const n = parseInt(hex.replace('#', ''), 16);
    const ch = [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((v) => {
      const c = v / 255;
      return c <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
    });
    return 0.2126 * ch[0] + 0.7152 * ch[1] + 0.0722 * ch[2];
  };
  const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p);
  return (x + 0.05) / (y + 0.05);
}
