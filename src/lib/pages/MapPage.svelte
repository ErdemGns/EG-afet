<script module lang="ts">
  import * as maplibregl from 'maplibre-gl';
  import { Protocol } from 'pmtiles';
  // MapLibre 6 worker'ını kendi modül adresinden arar; paketlenmiş derlemede bu dosya
  // kopyalanmadığı için adresi Vite'a bırakıp açıkça bildiriyoruz (çevrimdışı, yerel dosya).
  import workerUrl from 'maplibre-gl/dist/maplibre-gl-worker.mjs?url';
  let protocolAdded = false;
  function ensureProtocol() {
    if (protocolAdded) return;
    maplibregl.setWorkerUrl(workerUrl);
    const p = new Protocol({ metadata: true });
    maplibregl.addProtocol('pmtiles', p.tile);
    protocolAdded = true;
  }
</script>

<script lang="ts">
  import 'maplibre-gl/dist/maplibre-gl.css';
  import type * as GeoJSON from 'geojson';
  import { onMount, onDestroy, untrack } from 'svelte';
  import { layers as pmLayers, namedFlavor } from '@protomaps/basemaps';
  import { Search, Crosshair, Home, Briefcase, School, MapPin, Layers, Trash2, Download, X, Navigation, Pencil, Plus, Save, LocateFixed, PanelLeftClose, PanelLeftOpen } from 'lucide-svelte';
  import { call, tryCall, egmapBase } from '$lib/api';
  import { app, ss, kvGet, kvSet } from '$lib/stores/app.svelte';
  import { auto } from '$lib/stores/autoupdate.svelte';
  import { foldTr } from '$lib/text';
  import { effectiveMode, prefs, ui } from '$lib/stores/settings.svelte';
  import { t, i18n, fmtNum, fmtDate } from '$lib/i18n/index.svelte';
  import { haversine, bearing, compassKey, parseCoords, type Loc } from '$lib/geo';
  import DownloadPanel from '$lib/components/DownloadPanel.svelte';
  import ProvinceMapDownloader from '$lib/components/ProvinceMapDownloader.svelte';
  import { catalogOf } from '$lib/stores/packages.svelte';
  import { toast } from '$lib/stores/toast.svelte';
  import PrintActions from '$lib/components/PrintActions.svelte';

  const st = ss();
  const section = app.section;
  let el: HTMLDivElement;
  let map: maplibregl.Map | null = null;
  let gone = false; // sayfa, harita kurulmadan kapatıldıysa
  let mapError = $state('');
  let maps = $state<any[]>([]);
  /** "Tüm haritalar": kurulu bütün haritalar geniş kapsamlıdan ayrıntılıya üst üste çizilir. */
  const ALL = '*';
  let activeMap = $state<string>(ALL);
  let showGet = $state(false);
  const mapPkgIds = $derived((catalogOf(section).catalog?.packages ?? []).filter((p) => p.kind === 'map').map((p) => p.id));

  let restored = false;
  /** Kurulu haritaları yükler; ilk yüklemede kayıtlı seçimi geri getirir. Seçili harita artık yoksa hepsi gösterilir. */
  async function loadMaps() {
    // Bölüm ayrımı yapılmaz: Dünya haritası Türkiye bölümünde de taban harita olarak işe yarar.
    const list = await tryCall<any[]>('maps_list', undefined, maps);
    const want = restored ? activeMap : await kvGet<string>('map_active_' + section, ALL);
    restored = true;
    maps = list;
    activeMap = list.some((m) => m.file === want) ? want : ALL;
  }
  // Yeni harita ya da veri indirildiğinde veya kaldırıldığında liste ve katmanlar kendiliğinden yenilenir
  let mapsVersion = -1;
  $effect(() => {
    const v = app.installedVersion;
    if (mapsVersion !== -1 && v !== mapsVersion) {
      untrack(() => {
        loadMaps();
        loadStatic();
        loadDynamic();
      });
    }
    mapsVersion = v;
  });
  let quakesSeen = auto.quakesVersion;
  $effect(() => {
    if (auto.quakesVersion !== quakesSeen) {
      quakesSeen = auto.quakesVersion;
      loadQuakes();
    }
  });
  let me = $state<Loc | null>(null);
  let markers = $state<any[]>([]);
  /** Haritaya tıklanınca ne olacak: konumumu belirle ya da düzenlenen noktanın yerini seç */
  let pick = $state<null | 'me' | 'edit'>(null);
  let panelOpen = $state(true);
  type Kind = 'home' | 'work' | 'school' | 'custom';
  /** Ekleme/düzenleme formu (id null ise yeni nokta) */
  let editing = $state<null | { id: number | null; kind: Kind; name: string; note: string; coords: string }>(null);
  let query = $state(st.map.query);
  let results = $state<any[]>([]);
  /** Sonucu gösterilen arama; yazarken "bulunamadı" iletisi çıkmasın */
  let searched = $state('');
  let target = $state<null | { lat: number; lon: number; name: string; detail?: string; markerId?: number }>(null);
  let showLayers = $state(false);
  let coordInput = $state('');
  let coordErr = $state(false);

  const LAYER_DEFS = [
    { id: 'assembly', color: '#22A35A', tr: true },
    { id: 'hospital', color: '#E5484D', tr: true },
    { id: 'pharmacy', color: '#3B82F6', tr: true },
    { id: 'blood', color: '#B91C1C', tr: true },
    { id: 'shelters', color: '#A855F7', tr: true },
    { id: 'faults', color: '#F97316', tr: true },
    { id: 'quakes', color: '#F5B800', tr: false },
    { id: 'markers', color: '#14B8A6', tr: false }
  ] as const;
  const layerDefs = LAYER_DEFS.filter((l) => section === 'turkiye' || !l.tr);
  const MKICON: Record<string, any> = { home: Home, work: Briefcase, school: School, custom: MapPin };

  const mode = $derived(effectiveMode(prefs, ui.systemDark));
  const fileUrl = (file: string) => 'pmtiles://' + egmapBase() + file.split('/').map(encodeURIComponent).join('/');

  function buildStyle(): maplibregl.StyleSpecification {
    const origin = location.origin;
    const base: maplibregl.StyleSpecification = {
      version: 8,
      glyphs: origin + '/map/fonts/{fontstack}/{range}.pbf',
      sprite: origin + '/map/sprites/' + (mode === 'dark' ? 'dark' : 'light'),
      sources: {},
      layers: [{ id: 'eg-bg', type: 'background', paint: { 'background-color': mode === 'dark' ? '#0b1422' : '#e7ebef' } }]
    };
    const flavor = namedFlavor(mode === 'dark' ? 'dark' : 'light');
    shown().forEach((m, i) => {
      const src = 'pm' + i;
      const h = m.header ?? {};
      base.sources[src] = {
        type: 'vector',
        url: fileUrl(m.file),
        attribution: '© OpenStreetMap · Protomaps',
        ...(Array.isArray(h.bounds) && h.bounds[2] > h.bounds[0] ? { bounds: h.bounds } : {})
      } as any;
      const ls = (pmLayers(src, flavor, { lang: i18n.lang }) as any[])
        // yalnızca en alttaki harita arka planı çizer; üsttekiler kapsamadıkları yerde alttakini gösterir
        .filter((l) => i === 0 || l.type !== 'background')
        .map((l) => ({ ...l, id: `m${i}-${l.id}` }));
      if (i === 0) base.layers = ls;
      else base.layers.push(...ls);
    });
    return base;
  }

  const empty = (): GeoJSON.FeatureCollection => ({ type: 'FeatureCollection', features: [] });
  const pt = (lon: number, lat: number, props: Record<string, unknown>): GeoJSON.Feature => ({ type: 'Feature', geometry: { type: 'Point', coordinates: [lon, lat] }, properties: props });

  function addOverlays() {
    if (!map) return;
    for (const id of ['assembly', 'poi', 'quakes', 'faults', 'markers', 'me', 'line']) {
      if (!map.getSource('eg-' + id)) map.addSource('eg-' + id, { type: 'geojson', data: empty() });
    }
    const vis = (k: string) => (st.map.layers[k] ? 'visible' : 'none') as 'visible' | 'none';
    map.addLayer({ id: 'eg-faults', type: 'line', source: 'eg-faults', layout: { visibility: vis('faults') }, paint: { 'line-color': '#F97316', 'line-width': ['interpolate', ['linear'], ['zoom'], 4, 1, 10, 2.5], 'line-opacity': 0.85 } });
    map.addLayer({
      id: 'eg-quakes',
      type: 'circle',
      source: 'eg-quakes',
      layout: { visibility: vis('quakes') },
      paint: {
        'circle-color': ['interpolate', ['linear'], ['get', 'mag'], 2, '#F5B800', 4, '#F97316', 6, '#DC2626'],
        'circle-radius': ['interpolate', ['linear'], ['get', 'mag'], 1, 3, 4, 7, 7, 18],
        'circle-opacity': 0.75,
        'circle-stroke-width': 1,
        'circle-stroke-color': '#000'
      }
    });
    const poiColor = ['match', ['get', 'cat'], 'hospital', '#E5484D', 'clinic', '#E5484D', 'pharmacy', '#3B82F6', 'blood', '#B91C1C', '#A855F7'];
    map.addLayer({ id: 'eg-poi', type: 'circle', source: 'eg-poi', paint: { 'circle-color': poiColor as any, 'circle-radius': 6, 'circle-stroke-width': 1.5, 'circle-stroke-color': '#fff' } });
    map.addLayer({ id: 'eg-assembly', type: 'circle', source: 'eg-assembly', layout: { visibility: vis('assembly') }, paint: { 'circle-color': '#22A35A', 'circle-radius': ['interpolate', ['linear'], ['zoom'], 8, 3, 14, 7], 'circle-stroke-width': 1.5, 'circle-stroke-color': '#fff' } });
    map.addLayer({ id: 'eg-line', type: 'line', source: 'eg-line', paint: { 'line-color': '#F5B800', 'line-width': 2.5, 'line-dasharray': [2, 1.5] } });
    map.addLayer({ id: 'eg-markers', type: 'circle', source: 'eg-markers', layout: { visibility: vis('markers') }, paint: { 'circle-color': '#14B8A6', 'circle-radius': 8, 'circle-stroke-width': 2, 'circle-stroke-color': '#fff' } });
    map.addLayer({
      id: 'eg-markers-label',
      type: 'symbol',
      source: 'eg-markers',
      layout: { visibility: vis('markers'), 'text-field': ['get', 'name'], 'text-font': ['Noto Sans Medium'], 'text-size': 12, 'text-offset': [0, 1.3], 'text-anchor': 'top' },
      paint: { 'text-color': mode === 'dark' ? '#fff' : '#111', 'text-halo-color': mode === 'dark' ? '#000' : '#fff', 'text-halo-width': 1.4 }
    });
    map.addLayer({ id: 'eg-me-halo', type: 'circle', source: 'eg-me', paint: { 'circle-color': '#3B82F6', 'circle-radius': 16, 'circle-opacity': 0.25 } });
    map.addLayer({ id: 'eg-me', type: 'circle', source: 'eg-me', paint: { 'circle-color': '#3B82F6', 'circle-radius': 7, 'circle-stroke-width': 2.5, 'circle-stroke-color': '#fff' } });
    loadStatic();
    loadDynamic();
    drawMe();
    drawMarkers();
    drawLine();
  }

  function setData(id: string, fc: GeoJSON.FeatureCollection) {
    (map?.getSource('eg-' + id) as maplibregl.GeoJSONSource | undefined)?.setData(fc);
  }

  async function loadStatic() {
    if (section === 'turkiye') {
      const f = await tryCall<any>('faults_geojson', undefined, null);
      if (f) setData('faults', f);
    }
    await loadQuakes();
  }
  async function loadQuakes() {
    const q = await tryCall<any>('quakes_list', { source: null, minMag: 2.5, region: section === 'turkiye' ? [25.5, 35.8, 44.9, 42.2] : null, limit: 800 }, null);
    if (q) setData('quakes', { type: 'FeatureCollection', features: q.quakes.map((x: any) => pt(x.lon, x.lat, { kind: 'quake', mag: x.mag ?? 0, name: `M${x.mag ?? '?'} · ${x.place ?? ''}`, time: x.time, src: x.source })) });
  }

  let dynTimer: ReturnType<typeof setTimeout> | undefined;
  let dynSeq = 0; // yalnızca son görünümün yanıtı çizilir
  function scheduleDynamic() {
    clearTimeout(dynTimer);
    dynTimer = setTimeout(loadDynamic, 250);
  }
  async function loadDynamic() {
    if (!map || section !== 'turkiye') return;
    const n = ++dynSeq;
    const z = map.getZoom();
    const b = map.getBounds();
    const bbox = [b.getWest(), b.getSouth(), b.getEast(), b.getNorth()];
    if (st.map.layers.assembly && z >= 8) {
      const a = await tryCall<any[]>('assembly_bbox', { bbox, limit: 3000 }, []);
      if (n !== dynSeq) return;
      setData('assembly', { type: 'FeatureCollection', features: a.map((x) => pt(x.lon, x.lat, { kind: 'assembly', name: x.name, detail: [x.mahalle, x.ilce, x.il].filter(Boolean).join(', '), addr: x.address ?? '' })) });
    } else setData('assembly', empty());
    const cats: string[] = [];
    if (st.map.layers.hospital) cats.push('hospital', 'clinic');
    if (st.map.layers.pharmacy) cats.push('pharmacy');
    if (st.map.layers.blood) cats.push('blood');
    if (st.map.layers.shelters) cats.push('shelter_school', 'shelter_mosque', 'shelter_sports');
    if (cats.length && z >= 9) {
      const c = map.getCenter();
      const p = await tryCall<any[]>('poi_search', { categories: cats, il: null, q: null, near: [c.lat, c.lng], limit: 1500 }, []);
      if (n !== dynSeq) return;
      setData('poi', { type: 'FeatureCollection', features: p.map((x) => pt(x.lon, x.lat, { kind: 'poi', cat: x.category, name: x.name || t('health.cat.' + x.category), detail: x.address ?? '', phone: x.phone ?? '' })) });
    } else setData('poi', empty());
  }

  function drawMe() {
    setData('me', me ? { type: 'FeatureCollection', features: [pt(me.lon, me.lat, { kind: 'me', name: t('map.my_location') })] } : empty());
  }
  function drawMarkers() {
    setData('markers', { type: 'FeatureCollection', features: markers.map((m) => pt(m.lon, m.lat, { kind: 'marker', id: m.id, mk: m.kind, name: markerName(m) })) });
  }
  function drawLine() {
    setData(
      'line',
      me && target ? { type: 'FeatureCollection', features: [{ type: 'Feature', geometry: { type: 'LineString', coordinates: [[me.lon, me.lat], [target.lon, target.lat]] }, properties: {} }] } : empty()
    );
  }

  async function loadMarkers() {
    markers = await tryCall<any[]>('markers_list', { section }, []);
    drawMarkers();
  }

  function rel(lat: number, lon: number) {
    if (!me) return null;
    const d = haversine(me.lat, me.lon, lat, lon);
    const b = bearing(me.lat, me.lon, lat, lon);
    return { d, b, dir: t('compass.' + compassKey(b)) };
  }
  function fmtDist(km: number) {
    return km < 1 ? `${Math.round(km * 1000)} m` : `${fmtNum(km, km < 10 ? 2 : 1)} km`;
  }

  async function onClick(e: maplibregl.MapMouseEvent) {
    const { lat, lng } = e.lngLat;
    if (pick) {
      const k = pick;
      pick = null;
      if (k === 'me') {
        me = { lat, lon: lng };
        await kvSet('my_location', me);
        drawMe();
        drawLine();
        toast.ok(t('map.location_set'));
      } else if (editing) {
        editing.coords = `${lat.toFixed(6)}, ${lng.toFixed(6)}`;
        panelOpen = true;
      }
      return;
    }
    const feats = map!.queryRenderedFeatures(e.point, { layers: ['eg-markers', 'eg-markers-label', 'eg-assembly', 'eg-poi', 'eg-quakes', 'eg-faults'].filter((l) => map!.getLayer(l)) });
    if (feats.length) {
      const f = feats[0];
      const p = f.properties as any;
      const g = f.geometry.type === 'Point' ? (f.geometry as GeoJSON.Point).coordinates : [lng, lat];
      const detail = [p.detail, p.addr, p.phone, p.time ? fmtDate(p.time, true) : '', p.src, f.layer.id === 'eg-faults' ? t('map.layer.faults') : ''].filter(Boolean).join(' · ');
      target = { lat: g[1], lon: g[0], name: p.name ?? t('map.point'), detail, markerId: f.layer.id.startsWith('eg-markers') ? Number(p.id) : undefined };
    } else {
      target = { lat, lon: lng, name: t('map.point'), detail: `${lat.toFixed(5)}, ${lng.toFixed(5)}` };
    }
    drawLine();
  }

  async function search() {
    st.map.query = query;
    const q = query.trim();
    searched = '';
    if (!q) {
      results = [];
      return;
    }
    const c = parseCoords(q);
    if (c) {
      results = [{ name: `${c.lat.toFixed(5)}, ${c.lon.toFixed(5)}`, kind: 'coord', lat: c.lat, lon: c.lon }];
      return;
    }
    const pl = await tryCall<any[]>('places_search', { query: q, country: section === 'turkiye' ? 'TR' : null, limit: 15 }, []);
    let extra: any[] = [];
    if (section === 'turkiye') {
      const a = await tryCall<any[]>('assembly_search', { il: null, ilce: null, mahalle: null, q, limit: 10 }, []);
      extra = a.map((x) => ({ name: x.name, kind: 'assembly', admin: [x.mahalle, x.ilce, x.il].filter(Boolean).join(', '), lat: x.lat, lon: x.lon }));
    }
    if (query.trim() !== q) return; // bu arada yeni bir arama yazıldı
    const fq = foldTr(q);
    const mk = markers.filter((m) => foldTr(`${markerName(m)} ${m.note ?? ''}`).includes(fq)).map((m) => ({ name: markerName(m), kind: 'marker', lat: m.lat, lon: m.lon }));
    results = [...mk, ...pl, ...extra];
    searched = q;
  }

  function flyTo(lat: number, lon: number, zoom = 13, name?: string) {
    map?.flyTo({ center: [lon, lat], zoom: Math.max(map.getZoom(), zoom) });
    if (name) {
      target = { lat, lon, name };
      drawLine();
    }
  }

  async function setCoords() {
    const c = parseCoords(coordInput);
    coordErr = !c;
    if (!c) {
      toast.warn(t('map.coords_invalid'));
      return;
    }
    me = c;
    await kvSet('my_location', me);
    drawMe();
    drawLine();
    flyTo(c.lat, c.lon, 12);
    coordInput = '';
    toast.ok(t('map.location_set'));
  }

  function toggleLayer(id: string) {
    st.map.layers[id] = !st.map.layers[id];
    if (!map) return;
    const v = st.map.layers[id] ? 'visible' : 'none';
    for (const l of id === 'markers' ? ['eg-markers', 'eg-markers-label'] : ['eg-' + id]) {
      // stil henüz yükleniyorsa katman yoktur; addOverlays güncel seçimi kullanır
      if (map.getLayer(l)) map.setLayoutProperty(l, 'visibility', v);
    }
    if (!['faults', 'quakes', 'markers'].includes(id)) loadDynamic();
  }

  const kindName = (k: string) => t('map.kind.' + k);
  function markerName(m: any) {
    return m.kind === 'custom' ? m.name : m.name && m.name !== kindName(m.kind) ? `${kindName(m.kind)} · ${m.name}` : kindName(m.kind);
  }

  /** Yeni nokta formunu açar; koordinat verilirse doldurulur, verilmezse haritadan seçim başlar. */
  function startNew(kind: Kind = 'custom', at?: { lat: number; lon: number; name?: string }) {
    const suggested = at?.name && at.name !== t('map.point') ? at.name : '';
    editing = { id: null, kind, name: kind === 'custom' ? suggested : kindName(kind), note: '', coords: at ? `${at.lat.toFixed(6)}, ${at.lon.toFixed(6)}` : '' };
    panelOpen = true;
    pick = at ? null : 'edit';
  }
  function startEdit(m: any) {
    editing = { id: m.id, kind: m.kind, name: m.name ?? '', note: m.note ?? '', coords: `${Number(m.lat).toFixed(6)}, ${Number(m.lon).toFixed(6)}` };
    panelOpen = true;
    pick = null;
  }
  function cancelEdit() {
    editing = null;
    if (pick === 'edit') pick = null;
  }
  function useCoords(src: 'me' | 'center') {
    if (!editing) return;
    const c = src === 'me' ? me : map ? { lat: map.getCenter().lat, lon: map.getCenter().lng } : null;
    if (c) editing.coords = `${c.lat.toFixed(6)}, ${c.lon.toFixed(6)}`;
  }
  async function saveEdit() {
    if (!editing) return;
    const c = parseCoords(editing.coords);
    if (!c) {
      toast.warn(t('map.coords_invalid'));
      return;
    }
    const name = editing.name.trim() || (editing.kind !== 'custom' ? kindName(editing.kind) : '');
    if (!name) {
      toast.warn(t('map.name_required'));
      return;
    }
    const isNew = editing.id == null;
    try {
      await call('marker_save', { marker: { id: editing.id, section, kind: editing.kind, name, note: editing.note.trim() || null, lat: c.lat, lon: c.lon, created_at: null } });
      toast.ok(isNew ? t('map.marker_added', { name }) : t('map.marker_updated', { name }));
      editing = null;
      await loadMarkers();
      if (target?.markerId != null) {
        target = null;
        drawLine();
      }
    } catch (e) {
      toast.error(e);
    }
  }
  async function removeMarker(id: number) {
    const m = markers.find((x) => x.id === id);
    try {
      await call('marker_remove', { id });
    } catch (e) {
      toast.error(e);
      return;
    }
    if (editing?.id === id) editing = null;
    if (target?.markerId === id) {
      target = null;
      drawLine();
    }
    await loadMarkers();
    if (m)
      toast.info(t('map.marker_removed', { name: markerName(m) }), {
        label: t('common.undo'),
        run: async () => {
          await call('marker_save', { marker: { ...m, id: null } }).catch(toast.error);
          loadMarkers();
        }
      });
  }

  /** Görünen alan seçili haritanın dışındaysa (ya da force) haritanın sınırlarına yaklaşır. */
  function fitActive(force = false) {
    const list = shown().filter((m) => Array.isArray(m.header?.bounds) && m.header.bounds[2] > m.header.bounds[0]);
    if (!map || !list.length) return;
    const c = map.getCenter();
    const covers = (b: number[]) => c.lng >= b[0] && c.lng <= b[2] && c.lat >= b[1] && c.lat <= b[3];
    // Görünen yer herhangi bir haritanın kapsamındaysa kullanıcının görünümüne dokunma
    if (!force && list.some((m) => covers(m.header.bounds))) return;
    const b = list[list.length - 1].header.bounds; // en ayrıntılı harita
    map.fitBounds([[b[0], b[1]], [b[2], b[3]]], { padding: 40, duration: force ? 800 : 0, maxZoom: 13 });
  }

  /** Gösterilecek haritalar: en geniş kapsamlı (dünya) altta, ayrıntılı (il) üstte. */
  function shown(): any[] {
    const list = activeMap === ALL ? [...maps] : maps.filter((m) => m.file === activeMap);
    const area = (m: any) => {
      const b = m.header?.bounds;
      return Array.isArray(b) ? Math.max(0, b[2] - b[0]) * Math.max(0, b[3] - b[1]) : 1e9;
    };
    return list.sort((a, b) => area(b) - area(a) || (a.header?.max_zoom ?? 0) - (b.header?.max_zoom ?? 0));
  }

  function rebuildStyle() {
    if (!map) return;
    map.setStyle(buildStyle());
  }

  onMount(async () => {
    ensureProtocol();
    await loadMaps();
    me = await kvGet<Loc | null>('my_location', null);
    if (gone) return;
    loadMarkers();
    try {
      map = new maplibregl.Map({
        container: el,
        style: buildStyle(),
        center: st.map.center,
        zoom: st.map.zoom,
        attributionControl: { compact: true },
        maxPitch: 0,
        // yazdırma / PDF için çizim tamponu korunur
        canvasContextAttributes: { preserveDrawingBuffer: true }
      });
    } catch {
      mapError = t('map.webgl_failed');
      return;
    }
    map.addControl(new maplibregl.NavigationControl({ showCompass: true }), 'bottom-right');
    map.addControl(new maplibregl.ScaleControl({ unit: 'metric' }), 'bottom-left');
    map.on('style.load', addOverlays);
    // Başka bir sayfadan belirli bir noktaya gelindiyse (deprem, hastane…) görünüme dokunma
    const focused = st.map.focus;
    st.map.focus = false;
    if (!focused) map.once('load', () => fitActive());
    map.on('click', onClick);
    map.on('moveend', () => {
      const c = map!.getCenter();
      st.map.center = [c.lng, c.lat];
      st.map.zoom = map!.getZoom();
      scheduleDynamic();
    });
    for (const l of ['eg-markers', 'eg-assembly', 'eg-poi', 'eg-quakes']) {
      map.on('mouseenter', l, () => (map!.getCanvas().style.cursor = pick ? 'crosshair' : 'pointer'));
      map.on('mouseleave', l, () => (map!.getCanvas().style.cursor = pick ? 'crosshair' : ''));
    }
  });
  onDestroy(() => {
    gone = true;
    dynSeq++;
    clearTimeout(dynTimer);
    map?.remove();
    map = null;
  });

  // tema veya dil değişince stil yeniden kurulur
  let lastKey = '';
  let lastMap = '';
  $effect(() => {
    const key = mode + i18n.lang + activeMap + maps.map((m) => m.file).join('|');
    if (map && lastKey && key !== lastKey) {
      rebuildStyle();
      if (activeMap !== lastMap) fitActive(true);
    }
    lastKey = key;
    lastMap = activeMap;
  });
  $effect(() => {
    const cursor = pick ? 'crosshair' : '';
    if (map) map.getCanvas().style.cursor = cursor;
  });

  const tr = $derived(target ? rel(target.lat, target.lon) : null);
  const FIXED: Kind[] = ['home', 'work', 'school'];
  const sortedMarkers = $derived([...markers].sort((a, b) => (FIXED.indexOf(a.kind) + 1 || 9) - (FIXED.indexOf(b.kind) + 1 || 9) || String(a.name).localeCompare(String(b.name), i18n.lang)));
  const targetMarker = $derived(target?.markerId != null ? markers.find((m) => m.id === target!.markerId) : null);
</script>

<div class="map-print relative h-full min-h-[480px] w-full" style="--map-ctrl-filter:{mode === 'dark' ? 'invert(1)' : 'none'}">
  <div bind:this={el} style="position:absolute;inset:0" role="application" aria-label={t('map.aria')}></div>

  <!-- Sol panel -->
  <div class="no-print absolute top-3 left-3 z-10 flex max-h-[calc(100%-1.5rem)] w-[22rem] max-w-[calc(100%-1.5rem)] flex-col gap-2">
    <form
      class="card flex items-center gap-2 px-3 py-2 shadow-lg"
      onsubmit={(e) => {
        e.preventDefault();
        search();
      }}
      role="search"
    >
      <button type="button" class="btn-icon -ml-1" aria-label={panelOpen ? t('map.panel_hide') : t('map.panel_show')} title={panelOpen ? t('map.panel_hide') : t('map.panel_show')} aria-expanded={panelOpen} onclick={() => (panelOpen = !panelOpen)}>
        {#if panelOpen}<PanelLeftClose size={17} />{:else}<PanelLeftOpen size={17} />{/if}
      </button>
      <Search size={17} class="shrink-0 text-muted" aria-hidden="true" />
      <input class="min-w-0 flex-1 bg-transparent py-1 text-sm outline-none" placeholder={t('map.search_ph')} aria-label={t('map.search_ph')} bind:value={query} />
      {#if query}<button type="button" class="btn-icon -my-1" aria-label={t('common.clear')} title={t('common.clear')} onclick={() => ((query = st.map.query = searched = ''), (results = []))}><X size={16} /></button>{/if}
    </form>

    {#if results.length}
      <div class="card max-h-72 overflow-y-auto shadow-lg">
        <ul class="divide-y divide-line text-sm">
          {#each results as r, i (i)}
            {@const rr = rel(r.lat, r.lon)}
            <li>
              <button class="w-full px-3 py-2 text-left hover:bg-surface-2" onclick={() => flyTo(r.lat, r.lon, r.kind === 'city' ? 11 : 15, r.name)}>
                <div class="font-medium">{r.name}</div>
                <div class="text-xs text-muted">{t('map.kind.' + (r.kind ?? 'place'))}{r.admin ? ' · ' + r.admin : ''}{r.country ? ' · ' + r.country : ''}{rr ? ' · ' + fmtDist(rr.d) : ''}</div>
              </button>
            </li>
          {/each}
        </ul>
      </div>
    {:else if searched && searched === query.trim()}
      <div class="card px-3 py-2 text-xs text-muted shadow-lg" role="status">{t('map.no_results')}</div>
    {:else if query.trim()}
      <div class="card px-3 py-2 text-xs text-muted shadow-lg">{t('map.search_hint')}</div>
    {/if}

    {#if panelOpen}
    <div class="card min-h-0 overflow-y-auto px-4 py-3 shadow-lg">
      <!-- Konumum -->
      <div class="mb-2 flex items-center justify-between gap-2">
        <span class="text-sm font-semibold">{t('map.my_location')}</span>
        <button class="btn btn-sm {pick === 'me' ? 'border-accent text-accent-text' : ''}" aria-pressed={pick === 'me'} onclick={() => (pick = pick === 'me' ? null : 'me')}><Crosshair size={15} />{t('map.pick_on_map')}</button>
      </div>
      {#if me}
        <button class="text-xs text-muted underline-offset-2 hover:text-fg hover:underline" onclick={() => flyTo(me!.lat, me!.lon, 13)}>{me.lat.toFixed(5)}, {me.lon.toFixed(5)}</button>
      {:else}
        <p class="text-xs text-muted">{t('map.no_location')}</p>
      {/if}
      <form
        class="mt-2 flex gap-2"
        onsubmit={(e) => {
          e.preventDefault();
          setCoords();
        }}
      >
        <input class="input {coordErr ? '!border-danger' : ''}" placeholder="39.92, 32.85" aria-label={t('map.coords')} bind:value={coordInput} />
        <button class="btn btn-sm">{t('common.set')}</button>
      </form>

      <!-- Kayıtlı yerler -->
      <div class="mt-4 mb-2 flex items-center justify-between gap-2">
        <span class="text-sm font-semibold">{t('map.saved_places')} {#if markers.length}<span class="text-xs font-normal text-muted">({markers.length})</span>{/if}</span>
        {#if !editing}<button class="btn btn-sm btn-primary" onclick={() => startNew()}><Plus size={15} />{t('map.new_point')}</button>{/if}
      </div>

      {#if editing}
        {@const ed = editing}
        <div class="rounded-[10px] border border-accent bg-accent-soft/40 p-3">
          <div class="mb-2 text-xs font-semibold text-accent-text">{ed.id == null ? t('map.new_point') : t('map.edit_point')}</div>
          <div class="mb-2 grid grid-cols-4 gap-1.5" role="radiogroup" aria-label={t('map.point_kind')}>
            {#each ['home', 'work', 'school', 'custom'] as k (k)}
              {@const I = MKICON[k]}
              <button
                type="button"
                role="radio"
                aria-checked={ed.kind === k}
                class="flex min-h-[3.25rem] flex-col items-center justify-center gap-1 rounded-[8px] border text-xs font-medium transition-colors {ed.kind === k ? 'border-accent bg-accent text-on-accent' : 'border-line bg-surface-2 hover:border-accent'}"
                onclick={() => {
                  const wasDefault = !ed.name.trim() || ['home', 'work', 'school'].some((x) => ed.name === kindName(x));
                  ed.kind = k as Kind;
                  if (wasDefault) ed.name = k === 'custom' ? '' : kindName(k);
                }}><I size={17} />{kindName(k)}</button
              >
            {/each}
          </div>
          {#if ed.kind !== 'custom' && markers.some((m) => m.kind === ed.kind && m.id !== ed.id)}
            <p class="mb-2 text-xs text-warn">{t('map.replaces_fixed', { kind: kindName(ed.kind) })}</p>
          {/if}
          <label class="label" for="mk-name">{t('map.point_name')}</label>
          <input id="mk-name" class="input mb-2" placeholder={t('map.custom_name')} bind:value={ed.name} />
          <label class="label" for="mk-note">{t('map.point_note')}</label>
          <input id="mk-note" class="input mb-2" placeholder={t('map.point_note_ph')} bind:value={ed.note} />
          <label class="label" for="mk-coords">{t('map.coords')}</label>
          <input id="mk-coords" class="input" placeholder="39.92, 32.85" bind:value={ed.coords} />
          <div class="mt-2 flex flex-wrap gap-1.5">
            <button type="button" class="btn btn-sm {pick === 'edit' ? 'border-accent text-accent-text' : ''}" aria-pressed={pick === 'edit'} onclick={() => (pick = pick === 'edit' ? null : 'edit')}><Crosshair size={15} />{t('map.pick_on_map')}</button>
            {#if me}<button type="button" class="btn btn-sm" onclick={() => useCoords('me')}><LocateFixed size={15} />{t('map.use_my_location')}</button>{/if}
            <button type="button" class="btn btn-sm" onclick={() => useCoords('center')}><MapPin size={15} />{t('map.use_center')}</button>
          </div>
          <div class="mt-3 flex flex-wrap gap-2">
            <button class="btn btn-primary btn-sm" onclick={saveEdit}><Save size={15} />{t('common.save')}</button>
            <button class="btn btn-sm btn-ghost" onclick={cancelEdit}>{t('common.cancel')}</button>
            {#if ed.id != null}
              <span class="flex-1"></span>
              <button class="btn btn-sm btn-ghost btn-danger" onclick={() => removeMarker(ed.id!)}><Trash2 size={15} />{t('common.remove')}</button>
            {/if}
          </div>
        </div>
      {:else}
        <!-- Ev / İş / Okul kısayolları -->
        <div class="grid grid-cols-3 gap-1.5">
          {#each FIXED as k (k)}
            {@const m = markers.find((x) => x.kind === k)}
            {@const I = MKICON[k]}
            {@const r = m ? rel(m.lat, m.lon) : null}
            <button
              class="flex min-h-[4rem] flex-col items-center justify-center gap-0.5 rounded-[9px] border px-1 py-2 text-xs font-medium transition-colors {m ? 'border-line bg-surface-2 hover:border-accent' : 'border-dashed border-line text-muted hover:border-accent hover:text-fg'}"
              onclick={() => (m ? flyTo(m.lat, m.lon, 15, markerName(m)) : startNew(k))}
              title={m ? t('map.go_to', { name: markerName(m) }) : t('map.set_hint')}
            >
              <I size={18} />
              <span>{kindName(k)}</span>
              <span class="text-[0.7rem] text-muted">{m ? (r ? fmtDist(r.d) : '✓') : '+ ' + t('map.not_set')}</span>
            </button>
          {/each}
        </div>
        {#if sortedMarkers.length}
          <ul class="mt-3 divide-y divide-line rounded-[10px] border border-line">
            {#each sortedMarkers as m (m.id)}
              {@const I = MKICON[m.kind] ?? MapPin}
              {@const r = rel(m.lat, m.lon)}
              <li class="flex items-center gap-1 py-1 pr-1 pl-2">
                <button class="flex min-h-[2.5rem] min-w-0 flex-1 items-center gap-2 rounded-[8px] px-1.5 text-left hover:bg-surface-2" onclick={() => flyTo(m.lat, m.lon, 15, markerName(m))} title={t('map.go_to', { name: markerName(m) })}>
                  <I size={16} class="shrink-0 text-accent-text" />
                  <span class="min-w-0 flex-1">
                    <span class="block truncate text-sm">{markerName(m)}</span>
                    {#if m.note}<span class="block truncate text-xs text-muted">{m.note}</span>{/if}
                  </span>
                  {#if r}<span class="shrink-0 text-xs text-muted">{fmtDist(r.d)}</span>{/if}
                </button>
                <button class="btn-icon" aria-label={t('map.edit_named', { name: markerName(m) })} title={t('common.edit')} onclick={() => startEdit(m)}><Pencil size={15} /></button>
                <button class="btn-icon danger" aria-label={t('map.remove_named', { name: markerName(m) })} title={t('common.remove')} onclick={() => removeMarker(m.id)}><Trash2 size={15} /></button>
              </li>
            {/each}
          </ul>
        {:else}
          <p class="mt-2 text-xs text-muted">{t('map.no_markers')}</p>
        {/if}
      {/if}
      {#if pick}
        <div class="mt-3 flex items-center gap-2 rounded-md bg-accent-soft px-3 py-2 text-xs text-accent-text" role="status">
          <span class="flex-1">{t('map.pick_now')}</span>
          <button class="btn btn-sm" onclick={() => (pick = null)}>{t('common.cancel')}</button>
        </div>
      {/if}
    </div>
    {/if}
  </div>

  <!-- Sağ üst: harita seçimi ve katmanlar -->
  <div class="no-print absolute top-3 right-3 z-10 flex max-w-[calc(100%-24.5rem)] flex-col items-end gap-2">
    <div class="card flex flex-wrap items-center justify-end gap-2 px-3 py-2 shadow-lg">
      {#if maps.length === 1}
        <span class="max-w-48 truncate text-sm" title={t('map.basemap')}>{maps[0].title}</span>
      {:else if maps.length}
        <label class="sr-only" for="mapsel">{t('map.basemap')}</label>
        <select id="mapsel" class="bg-transparent text-sm outline-none" bind:value={activeMap} onchange={(e) => kvSet('map_active_' + section, e.currentTarget.value)}>
          <option value={ALL}>{t('map.all_maps', { n: maps.length })}</option>
          {#each maps as m (m.file)}<option value={m.file}>{m.title}</option>{/each}
        </select>
      {/if}
      <button class="btn btn-sm" aria-expanded={showLayers} onclick={() => (showLayers = !showLayers)}><Layers size={15} />{t('map.layers')}</button>
      <button class="btn btn-sm" aria-expanded={showGet} onclick={() => (showGet = !showGet)} title={t('map.get_map')}><Download size={15} />{t('map.get_map_short')}</button>
      <PrintActions name={t('nav.map')} small />
    </div>
    {#if showLayers}
      <div class="card w-60 px-4 py-3 shadow-lg">
        {#each layerDefs as l (l.id)}
          <label class="flex cursor-pointer items-center gap-2.5 py-1 text-sm">
            <input type="checkbox" class="h-4 w-4 accent-[var(--accent)]" checked={st.map.layers[l.id]} onchange={() => toggleLayer(l.id)} />
            <span class="h-2.5 w-2.5 rounded-full" style="background:{l.color}"></span>
            {t('map.layer.' + l.id)}
          </label>
        {/each}
        {#if section === 'turkiye'}<p class="mt-2 text-[0.7rem] leading-snug text-muted">{t('map.layer_zoom_note')}</p>{/if}
      </div>
    {/if}
  </div>

  {#if mapError}
    <div class="pointer-events-none absolute inset-x-0 bottom-16 z-10 flex justify-center">
      <p class="card pointer-events-auto max-w-md px-5 py-4 text-sm text-danger shadow-lg" role="alert">{mapError}</p>
    </div>
  {:else if !maps.length && !showGet && !editing}
    <div class="pointer-events-none absolute inset-x-0 bottom-16 z-10 flex justify-center">
      <div class="card pointer-events-auto max-w-md px-5 py-4 text-center shadow-lg">
        <div class="text-sm font-semibold">{t('map.no_map')}</div>
        <p class="mt-1 text-xs text-muted">{t('map.no_map_desc')}</p>
        <button class="btn btn-primary mt-3" onclick={() => (showGet = true)}><Download size={16} />{t('map.get_map')}</button>
      </div>
    </div>
  {/if}

  {#if showGet}
    <!-- Sayfa içi harita indirme paneli -->
    <div class="absolute inset-y-3 right-3 z-20 flex w-[min(44rem,calc(100%-1.5rem))] flex-col">
      <div class="card flex max-h-full flex-col overflow-hidden shadow-2xl" role="dialog" aria-label={t('map.get_map')}>
        <div class="flex items-center gap-2 border-b border-line px-4 py-2.5">
          <Download size={17} class="text-accent-text" />
          <h2 class="flex-1 text-sm font-semibold">{t('map.get_map')}</h2>
          <button class="btn-icon" aria-label={t('common.close')} title={t('common.close')} onclick={() => (showGet = false)}><X size={18} /></button>
        </div>
        <div class="overflow-y-auto px-4 py-4">
          {#if section === 'turkiye'}<div class="mb-4"><ProvinceMapDownloader compact /></div>{/if}
          <DownloadPanel ids={mapPkgIds} {section} title={t('map.ready_maps')} text={t('map.ready_maps_desc')} />
        </div>
      </div>
    </div>
  {/if}

  {#if target}
    <div class="absolute bottom-10 left-1/2 z-10 w-[26rem] max-w-[calc(100%-2rem)] -translate-x-1/2">
      <div class="card flex items-start gap-3 px-4 py-3 shadow-lg" role="status">
        <Navigation size={18} class="mt-0.5 shrink-0 text-accent-text" style={tr ? `transform: rotate(${tr.b - 45}deg)` : ''} />
        <div class="min-w-0 flex-1">
          <div class="truncate text-sm font-semibold">{target.name}</div>
          {#if target.detail}<div class="text-xs text-muted">{target.detail}</div>{/if}
          {#if tr}
            <div class="mt-1 text-sm">{t('map.distance_line', { d: fmtDist(tr.d), b: Math.round(tr.b), dir: tr.dir })}</div>
          {:else}
            <div class="mt-1 text-xs text-muted">{t('map.set_location_for_distance')}</div>
          {/if}
          <div class="no-print mt-2 flex flex-wrap gap-1.5">
            {#if targetMarker}
              <button class="btn btn-sm" onclick={() => startEdit(targetMarker)}><Pencil size={15} />{t('common.edit')}</button>
              <button class="btn btn-sm btn-danger" onclick={() => removeMarker(targetMarker.id)}><Trash2 size={15} />{t('common.remove')}</button>
            {:else}
              <button class="btn btn-sm" onclick={() => startNew('custom', target!)}><Plus size={15} />{t('map.save_here')}</button>
            {/if}
          </div>
        </div>
        <button class="btn-icon -mt-1 -mr-2" aria-label={t('common.close')} title={t('common.close')} onclick={() => ((target = null), drawLine())}><X size={16} /></button>
      </div>
    </div>
  {/if}
</div>

<style>
  :global(.maplibregl-ctrl-group) {
    background: var(--surface) !important;
    border: 1px solid var(--border);
  }
  :global(.maplibregl-ctrl-group button .maplibregl-ctrl-icon) {
    filter: var(--map-ctrl-filter);
  }
  :global(.maplibregl-ctrl-group button + button) {
    border-top-color: var(--border) !important;
  }
  :global(.maplibregl-ctrl-scale) {
    background: color-mix(in srgb, var(--surface) 80%, transparent) !important;
    border-color: var(--muted) !important;
    color: var(--text) !important;
  }
  :global(.maplibregl-ctrl-attrib) {
    background: color-mix(in srgb, var(--surface) 80%, transparent) !important;
    color: var(--text) !important;
  }
  :global(.maplibregl-ctrl-attrib a) {
    color: var(--text) !important;
  }
  :global(.maplibregl-ctrl-attrib-button) {
    filter: var(--map-ctrl-filter);
  }
</style>
