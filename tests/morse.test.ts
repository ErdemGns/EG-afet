import { describe, it, expect } from 'vitest';
import { encode, decode, timeline, SOS } from '../src/lib/morse';
import { foldTr } from '../src/lib/text';

describe('Mors', () => {
  it('SOS', () => {
    expect(encode('sos')).toBe('... --- ...');
    expect(decode(SOS.replace(/ /g, ' '))).toBe('SOS');
  });
  it('gidiş-dönüş', () => {
    expect(decode(encode('YARDIM 112'))).toBe('YARDIM 112');
  });
  it('Türkçe harfler ve sadeleştirme', () => {
    expect(encode('Ş')).toBe('.--..');
    expect(encode('Şişli', true)).toBe(encode('SISLI'));
    expect(encode('ı')).toBe('..');
  });
  it('zamanlama birimleri', () => {
    // E (.) T (-) arası harf boşluğu 3 birim
    expect(timeline('. -')).toEqual([[true, 1], [false, 3], [true, 3]]);
    expect(timeline('. / .')).toEqual([[true, 1], [false, 7], [true, 1]]);
  });
});

describe('Türkçe katlama', () => {
  it('ı/i/İ ve aksanlar', () => {
    expect(foldTr('IŞIK İĞNE çöp Üzüm')).toBe('isik igne cop uzum');
    expect(foldTr('Café')).toBe('cafe');
  });
});
