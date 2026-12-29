// Coğrafi yardımcılar: haversine mesafe, başlangıç yönü (azimut), yön adı,
// NOAA yöntemiyle gün doğumu / gün batımı. Tamamen çevrimdışı çalışır.

const R = 6371.0088; // ortalama Dünya yarıçapı (km)
const rad = (d: number) => (d * Math.PI) / 180;
const deg = (r: number) => (r * 180) / Math.PI;

/** İki nokta arasındaki büyük daire mesafesi (km) */
export function haversine(lat1: number, lon1: number, lat2: number, lon2: number): number {
  const dLat = rad(lat2 - lat1);
  const dLon = rad(lon2 - lon1);
  const a = Math.sin(dLat / 2) ** 2 + Math.cos(rad(lat1)) * Math.cos(rad(lat2)) * Math.sin(dLon / 2) ** 2;
  return 2 * R * Math.asin(Math.min(1, Math.sqrt(a)));
}

/** Başlangıç yönü (0–360°, kuzeyden saat yönünde) */
export function bearing(lat1: number, lon1: number, lat2: number, lon2: number): number {
  const y = Math.sin(rad(lon2 - lon1)) * Math.cos(rad(lat2));
  const x = Math.cos(rad(lat1)) * Math.sin(rad(lat2)) - Math.sin(rad(lat1)) * Math.cos(rad(lat2)) * Math.cos(rad(lon2 - lon1));
  return (deg(Math.atan2(y, x)) + 360) % 360;
}

/** 16 yönlü pusula adı anahtarı (i18n: compass.N, compass.NNE ...) */
export function compassKey(b: number): string {
  const k = ['N', 'NNE', 'NE', 'ENE', 'E', 'ESE', 'SE', 'SSE', 'S', 'SSW', 'SW', 'WSW', 'W', 'WNW', 'NW', 'NNW'];
  return k[Math.round(b / 22.5) % 16];
}

export interface SunTimes {
  sunrise: Date | null;
  sunset: Date | null;
  noon: Date;
  /** 'normal' | 'polar-day' | 'polar-night' */
  kind: 'normal' | 'polar-day' | 'polar-night';
  dayLengthMin: number;
}

/**
 * NOAA güneş hesabı (zenit 90.833°). Doğruluk: orta enlemlerde ±1–2 dakika.
 * Dönen saatler gerçek UTC anlarıdır; gösterirken yerel saat dilimine çevrilir.
 */
export function sunTimes(date: Date, lat: number, lon: number, zenith = 90.833): SunTimes {
  const day0 = Date.UTC(date.getUTCFullYear(), date.getUTCMonth(), date.getUTCDate());
  const jd = day0 / 86400000 + 2440587.5;
  const t = (jd + 0.5 - 2451545.0) / 36525; // öğlen yaklaşık
  const L0 = (280.46646 + t * (36000.76983 + t * 0.0003032)) % 360;
  const M = 357.52911 + t * (35999.05029 - 0.0001537 * t);
  const e = 0.016708634 - t * (0.000042037 + 0.0000001267 * t);
  const C = Math.sin(rad(M)) * (1.914602 - t * (0.004817 + 0.000014 * t)) + Math.sin(rad(2 * M)) * (0.019993 - 0.000101 * t) + Math.sin(rad(3 * M)) * 0.000289;
  const trueLong = L0 + C;
  const omega = 125.04 - 1934.136 * t;
  const lambda = trueLong - 0.00569 - 0.00478 * Math.sin(rad(omega));
  const eps0 = 23 + (26 + (21.448 - t * (46.815 + t * (0.00059 - t * 0.001813))) / 60) / 60;
  const eps = eps0 + 0.00256 * Math.cos(rad(omega));
  const decl = deg(Math.asin(Math.sin(rad(eps)) * Math.sin(rad(lambda))));
  const y = Math.tan(rad(eps / 2)) ** 2;
  const eqTime =
    4 *
    deg(
      y * Math.sin(2 * rad(L0)) -
        2 * e * Math.sin(rad(M)) +
        4 * e * y * Math.sin(rad(M)) * Math.cos(2 * rad(L0)) -
        0.5 * y * y * Math.sin(4 * rad(L0)) -
        1.25 * e * e * Math.sin(2 * rad(M))
    );
  const noonMin = 720 - 4 * lon - eqTime;
  const noon = new Date(day0 + noonMin * 60000);
  const cosH = Math.cos(rad(zenith)) / (Math.cos(rad(lat)) * Math.cos(rad(decl))) - Math.tan(rad(lat)) * Math.tan(rad(decl));
  if (cosH > 1) return { sunrise: null, sunset: null, noon, kind: 'polar-night', dayLengthMin: 0 };
  if (cosH < -1) return { sunrise: null, sunset: null, noon, kind: 'polar-day', dayLengthMin: 1440 };
  const H = deg(Math.acos(cosH));
  const rise = new Date(day0 + (noonMin - 4 * H) * 60000);
  const set = new Date(day0 + (noonMin + 4 * H) * 60000);
  return { sunrise: rise, sunset: set, noon, kind: 'normal', dayLengthMin: 8 * H };
}

/** Bir sınır kutusu Türkiye'nin içinde mi? (25.5,35.8,44.9,42.2) */
const TURKEY_BBOX: [number, number, number, number] = [25.5, 35.8, 44.9, 42.2];
export function inTurkey(lat: number, lon: number): boolean {
  return lon >= TURKEY_BBOX[0] && lon <= TURKEY_BBOX[2] && lat >= TURKEY_BBOX[1] && lat <= TURKEY_BBOX[3];
}

/** Kullanıcının elle girdiği konum (kv: location) */
export interface Loc {
  lat: number;
  lon: number;
  label?: string;
}

/** "39.92, 32.85" veya "39°55'N 32°51'E" biçimlerini çözer */
export function parseCoords(s: string): Loc | null {
  const dms = /(\d+(?:[.,]\d+)?)\s*°\s*(?:(\d+(?:[.,]\d+)?)\s*['′])?\s*(?:(\d+(?:[.,]\d+)?)\s*["″])?\s*([NSEWKGDB])?/gi;
  const parts = [...s.matchAll(dms)];
  if (parts.length >= 2 && s.includes('°')) {
    const conv = (m: RegExpMatchArray) => {
      const n = (x?: string) => (x ? parseFloat(x.replace(',', '.')) : 0);
      let v = n(m[1]) + n(m[2]) / 60 + n(m[3]) / 3600;
      // Güney (S/G) ve Batı (W/B) negatiftir
      if (m[4] && /[SGWB]/i.test(m[4])) v = -v;
      return v;
    };
    const lat = conv(parts[0]);
    const lon = conv(parts[1]);
    if (Math.abs(lat) <= 90 && Math.abs(lon) <= 180) return { lat, lon };
  }
  const m = s.trim().match(/^(-?\d+(?:\.\d+)?)\s*[,;\s]\s*(-?\d+(?:\.\d+)?)$/) ?? s.trim().match(/^(-?\d+(?:,\d+)?)\s*[;\s]\s*(-?\d+(?:,\d+)?)$/);
  if (!m) return null;
  const lat = parseFloat(m[1].replace(',', '.'));
  const lon = parseFloat(m[2].replace(',', '.'));
  if (isNaN(lat) || isNaN(lon) || Math.abs(lat) > 90 || Math.abs(lon) > 180) return null;
  return { lat, lon };
}
