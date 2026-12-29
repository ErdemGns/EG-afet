import { describe, it, expect } from 'vitest';
import { haversine, bearing, compassKey, sunTimes, parseCoords, inTurkey } from '../src/lib/geo';

describe('coğrafi hesaplar', () => {
  it('Ankara–İstanbul mesafesi ≈ 350 km', () => {
    const d = haversine(39.9334, 32.8597, 41.0082, 28.9784);
    expect(d).toBeGreaterThan(345);
    expect(d).toBeLessThan(355);
  });
  it('yön ve pusula', () => {
    expect(Math.round(bearing(0, 0, 1, 0))).toBe(0);
    expect(Math.round(bearing(0, 0, 0, 1))).toBe(90);
    expect(compassKey(300)).toBe('WNW');
    expect(compassKey(359)).toBe('N');
  });
  it('Ankara 21 Haziran 2024 gün doğumu/batımı (TSİ 05:20 / 20:21, ±3 dk)', () => {
    const s = sunTimes(new Date('2024-06-21T12:00:00Z'), 39.9334, 32.8597);
    const rise = Date.UTC(2024, 5, 21, 2, 20);
    const set = Date.UTC(2024, 5, 21, 17, 21);
    expect(Math.abs(s.sunrise!.getTime() - rise) / 60000).toBeLessThan(3);
    expect(Math.abs(s.sunset!.getTime() - set) / 60000).toBeLessThan(3);
    expect(s.kind).toBe('normal');
  });
  it('kutup gecesi / günü', () => {
    expect(sunTimes(new Date('2024-12-21T12:00:00Z'), 78.2, 15.6).kind).toBe('polar-night');
    expect(sunTimes(new Date('2024-06-21T12:00:00Z'), 78.2, 15.6).kind).toBe('polar-day');
  });
  it('koordinat ayrıştırma', () => {
    expect(parseCoords('39.92, 32.85')).toEqual({ lat: 39.92, lon: 32.85 });
    expect(parseCoords('39,92; 32,85')).toEqual({ lat: 39.92, lon: 32.85 });
    const d = parseCoords("39°55'N 32°51'E")!;
    expect(d.lat).toBeCloseTo(39.9167, 3);
    expect(d.lon).toBeCloseTo(32.85, 3);
    expect(parseCoords("33°52'G 151°12'D")!.lat).toBeLessThan(0);
    expect(parseCoords('Ankara')).toBeNull();
    expect(parseCoords('120, 30')).toBeNull();
  });
  it('Türkiye sınır kutusu', () => {
    expect(inTurkey(39.9, 32.8)).toBe(true);
    expect(inTurkey(48.8, 2.3)).toBe(false);
  });
});
