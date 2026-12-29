import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import L from 'leaflet';
import { AnimatePresence, motion } from 'framer-motion';
import {
  Search,
  Square,
  Circle,
  PenTool,
  Map as MapIcon,
  Layers,
  Maximize2,
  LocateFixed,
  MapPin,
  Loader2,
  X,
  Check,
  Trash2,
  BookmarkPlus,
  Undo2,
  Flame,
} from 'lucide-react';
import { BoundingBox, MapViewState, SelectionMode, TileLayerId } from '../types';
import { GlassDropdown } from './GlassDropdown';
import { RollingNumber } from './RollingNumber';
import { estimateAreaBlocks } from '../lib/presets';

interface NominatimResult {
  place_id: number;
  lat: string;
  lon: string;
  display_name: string;
  type?: string;
  class?: string;
  name?: string;
  boundingbox?: [string, string, string, string];
  address?: Record<string, string>;
  geojson?: {
    type: string;
    coordinates: unknown;
  };
}

interface MapViewProps {
  bbox: BoundingBox;
  clipPolygon: [number, number][] | null;
  onSelectionChange: (bbox: BoundingBox, clipPolygon: [number, number][] | null) => void;
  scaleMetersPerBlock: number;
  onScaleChange: (scale: number) => void;
  generationMode: 'standard' | 'full';
  onGenerationModeChange: (mode: 'standard' | 'full') => void;
  postWarEnabled: boolean;
  onTogglePostWar: () => void;
  worldName: string;
  onWorldNameChange: (name: string) => void;
  layer: TileLayerId;
  onLayerChange: (layer: TileLayerId) => void;
  mapView: MapViewState | null;
  onMapViewChange: (view: MapViewState) => void;
  selectionMode: SelectionMode;
  onSelectionModeChange: (mode: SelectionMode) => void;
  onQuickSaveLocation: () => void;
}

function bboxFromPolygon(poly: [number, number][]): BoundingBox {
  let south = 90;
  let north = -90;
  let west = 180;
  let east = -180;
  for (const [lat, lon] of poly) {
    if (lat < south) south = lat;
    if (lat > north) north = lat;
    if (lon < west) west = lon;
    if (lon > east) east = lon;
  }
  return {
    south: Number(south.toFixed(5)),
    west: Number(west.toFixed(5)),
    north: Number(north.toFixed(5)),
    east: Number(east.toFixed(5)),
  };
}

function makeCirclePolygon(center: L.LatLng, edge: L.LatLng, segments = 48): [number, number][] {
  const dLat = edge.lat - center.lat;
  const cosLat = Math.max(0.1, Math.cos((center.lat * Math.PI) / 180));
  const dLonM = (edge.lng - center.lng) * cosLat;
  const radiusLat = Math.hypot(dLat, dLonM);
  const pts: [number, number][] = [];
  for (let i = 0; i < segments; i++) {
    const a = (i / segments) * Math.PI * 2;
    const lat = center.lat + Math.sin(a) * radiusLat;
    const lon = center.lng + (Math.cos(a) * radiusLat) / cosLat;
    pts.push([Number(lat.toFixed(6)), Number(lon.toFixed(6))]);
  }
  return pts;
}

function extractGeoJsonOuterRing(geojson?: { type: string; coordinates: unknown }): [number, number][] | null {
  if (!geojson || !geojson.coordinates) return null;
  let ring: number[][] | null = null;
  if (geojson.type === 'Polygon') {
    const coords = geojson.coordinates as number[][][];
    if (coords[0] && coords[0].length >= 3) ring = coords[0];
  } else if (geojson.type === 'MultiPolygon') {
    const polys = geojson.coordinates as number[][][][];
    let bestLen = 0;
    for (const poly of polys) {
      if (poly[0] && poly[0].length > bestLen) {
        bestLen = poly[0].length;
        ring = poly[0];
      }
    }
  }
  if (!ring || ring.length < 3) return null;
  // Convert GeoJSON [lon, lat] -> [lat, lon] and downsample very dense rings
  const step = Math.max(1, Math.floor(ring.length / 180));
  const pts: [number, number][] = [];
  for (let i = 0; i < ring.length; i += step) {
    pts.push([Number(ring[i][1].toFixed(6)), Number(ring[i][0].toFixed(6))]);
  }
  return pts.length >= 3 ? pts : null;
}

const TILE_URLS: Record<
  TileLayerId,
  { url: string; attribution: string; maxZoom: number; rectColor: string; rectFill: string }
> = {
  osm: {
    url: 'https://tile.openstreetmap.org/{z}/{x}/{y}.png',
    attribution: '&copy; OpenStreetMap contributors',
    maxZoom: 19,
    rectColor: '#09090b',
    rectFill: '#09090b',
  },
  '2gis': {
    url: 'https://tile2.maps.2gis.com/tiles?x={x}&y={y}&z={z}&v=1',
    attribution: '&copy; 2GIS',
    maxZoom: 18,
    rectColor: '#09090b',
    rectFill: '#09090b',
  },
  'google-hybrid': {
    url: 'https://mt1.google.com/vt/lyrs=y&x={x}&y={y}&z={z}&hl=ru',
    attribution: '&copy; Google Maps',
    maxZoom: 20,
    rectColor: '#ffffff',
    rectFill: '#ffffff',
  },
  'google-road': {
    url: 'https://mt1.google.com/vt/lyrs=m&x={x}&y={y}&z={z}&hl=ru',
    attribution: '&copy; Google Maps',
    maxZoom: 20,
    rectColor: '#09090b',
    rectFill: '#09090b',
  },
  satellite: {
    url: 'https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/{z}/{y}/{x}',
    attribution: '&copy; Esri World Imagery',
    maxZoom: 19,
    rectColor: '#ffffff',
    rectFill: '#ffffff',
  },
  dark: {
    url: 'https://{s}.basemaps.cartocdn.com/dark_all/{z}/{x}/{y}{r}.png',
    attribution: '&copy; OSM &copy; CARTO',
    maxZoom: 19,
    rectColor: '#ffffff',
    rectFill: '#ffffff',
  },
  topo: {
    url: 'https://{s}.tile.opentopomap.org/{z}/{x}/{y}.png',
    attribution: '&copy; OpenTopoMap',
    maxZoom: 17,
    rectColor: '#09090b',
    rectFill: '#09090b',
  },
};

export const MapView: React.FC<MapViewProps> = ({
  bbox,
  clipPolygon,
  onSelectionChange,
  scaleMetersPerBlock,
  onScaleChange,
  generationMode,
  onGenerationModeChange,
  postWarEnabled,
  onTogglePostWar,
  worldName,
  onWorldNameChange,
  layer,
  onLayerChange,
  mapView,
  onMapViewChange,
  selectionMode,
  onSelectionModeChange,
  onQuickSaveLocation,
}) => {
  const mapContainerRef = useRef<HTMLDivElement | null>(null);
  const mapRef = useRef<L.Map | null>(null);
  const tileRef = useRef<L.TileLayer | null>(null);
  const shapeGroupRef = useRef<L.LayerGroup | null>(null);
  const modeRef = useRef<SelectionMode>(selectionMode);
  const activeToolRef = useRef(false);
  const dragStartRef = useRef<L.LatLng | null>(null);
  const draftPolyRef = useRef<[number, number][]>([]);
  const layerRef = useRef<TileLayerId>(layer);
  const onSelectionChangeRef = useRef(onSelectionChange);
  onSelectionChangeRef.current = onSelectionChange;
  const onWorldNameChangeRef = useRef(onWorldNameChange);
  onWorldNameChangeRef.current = onWorldNameChange;
  const onMapViewChangeRef = useRef(onMapViewChange);
  onMapViewChangeRef.current = onMapViewChange;

  const [drawActive, setDrawActive] = useState(false);
  const [savedToast, setSavedToast] = useState(false);
  const [draftCount, setDraftCount] = useState(0);
  const [zoneLoading, setZoneLoading] = useState(false);
  const [zoneHint, setZoneHint] = useState<string | null>(null);
  const [searchQuery, setSearchQuery] = useState('');
  const [searching, setSearching] = useState(false);
  const [suggestions, setSuggestions] = useState<NominatimResult[]>([]);
  const [showSuggestions, setShowSuggestions] = useState(false);
  const [activeIndex, setActiveIndex] = useState(-1);
  const [dropdownPos, setDropdownPos] = useState({ top: 0, left: 0, width: 320 });
  const searchFormRef = useRef<HTMLFormElement | null>(null);
  const searchMenuRef = useRef<HTMLDivElement | null>(null);
  const skipNextFetchRef = useRef(false);
  const [cursorCoords, setCursorCoords] = useState({
    lat: (bbox.south + bbox.north) * 0.5,
    lon: (bbox.west + bbox.east) * 0.5,
  });

  const est = estimateAreaBlocks(bbox, scaleMetersPerBlock);

  const redrawSelection = (
    curBbox: BoundingBox,
    curPoly: [number, number][] | null,
    draft: [number, number][],
    curLayer: TileLayerId,
  ) => {
    const group = shapeGroupRef.current;
    if (!group) return;
    group.clearLayers();
    const spec = TILE_URLS[curLayer];
    const style: L.PathOptions = {
      color: spec.rectColor,
      weight: 2.2,
      fillColor: spec.rectFill,
      fillOpacity: 0.16,
      dashArray: '6 4',
    };

    if (draft.length >= 2) {
      L.polygon(draft, {
        ...style,
        fillOpacity: 0.12,
        dashArray: '4 4',
      }).addTo(group);
      draft.forEach(([lat, lon]) => {
        L.circleMarker([lat, lon], {
          radius: 4.5,
          color: spec.rectColor,
          fillColor: '#ffffff',
          fillOpacity: 1,
          weight: 2,
        }).addTo(group);
      });
      return;
    }

    if (curPoly && curPoly.length >= 3) {
      L.polygon(curPoly, {
        ...style,
        dashArray: undefined,
      }).addTo(group);
      return;
    }

    const bounds = L.latLngBounds([curBbox.south, curBbox.west], [curBbox.north, curBbox.east]);
    L.rectangle(bounds, style).addTo(group);
    const corners: [number, number][] = [
      [curBbox.south, curBbox.west],
      [curBbox.south, curBbox.east],
      [curBbox.north, curBbox.east],
      [curBbox.north, curBbox.west],
    ];
    corners.forEach(([clat, clon]) => {
      L.circleMarker([clat, clon], {
        radius: 3.5,
        color: spec.rectColor,
        fillColor: '#ffffff',
        fillOpacity: 1,
        weight: 1.8,
      }).addTo(group);
    });
  };

  const fetchOsmZoneAt = async (lat: number, lon: number) => {
    setZoneLoading(true);
    setZoneHint('Загрузка границ района из OpenStreetMap...');

    const applyPolygon = (ring: [number, number][], label?: string) => {
      const nb = bboxFromPolygon(ring);
      onSelectionChangeRef.current(nb, ring);
      const cleanLabel = label?.split(',')[0]?.trim();
      if (cleanLabel && cleanLabel.length <= 32) {
        onWorldNameChangeRef.current(cleanLabel);
      }
      setZoneHint(`Выбрано: ${cleanLabel || 'район'} (${ring.length} точек)`);
      mapRef.current?.fitBounds(
        [
          [nb.south, nb.west],
          [nb.north, nb.east],
        ],
        { padding: [60, 60] },
      );
      setDrawActive(false);
    };

    try {
      // 1. Primary: Overpass API is_in() returns exact enclosing district / park / quarter / island polygons!
      const query = `[out:json][timeout:18];is_in(${lat.toFixed(6)},${lon.toFixed(6)})->.a;way(pivot.a)["landuse"~"residential|commercial|industrial|retail|forest"];way(pivot.a)["leisure"~"park|garden|nature_reserve"];relation(pivot.a)["boundary"="administrative"]["admin_level"~"^(6|7|8|9|10)$"];relation(pivot.a)["place"~"suburb|neighbourhood|quarter|district"];out geom;`;
      const endpoints = [
        'https://z.overpass-api.de/api/interpreter',
        'https://overpass.openstreetmap.fr/api/interpreter',
        'https://overpass-api.de/api/interpreter',
        'https://lz4.overpass-api.de/api/interpreter',
        'https://overpass.private.coffee/api/interpreter',
        'https://overpass.kumi.systems/api/interpreter',
      ];

      interface Candidate {
        ring: [number, number][];
        area: number;
        name: string;
        priority: number;
      }
      const candidates: Candidate[] = [];

      const stitchOverpass = (segs: [number, number][][]): [number, number][] | null => {
        const rem = segs.filter((s) => s.length >= 2).map((s) => [...s]);
        if (rem.length === 0) return null;
        let cur = rem.pop()!;
        const d2 = (a: [number, number], b: [number, number]) =>
          (a[0] - b[0]) ** 2 + (a[1] - b[1]) ** 2;
        let moved = true;
        while (moved) {
          moved = false;
          if (cur.length >= 4 && d2(cur[0], cur[cur.length - 1]) < 1e-7) break;
          const end = cur[cur.length - 1];
          for (let i = 0; i < rem.length; i++) {
            const s = rem[i];
            if (d2(end, s[0]) < 1e-6) {
              cur = cur.concat(s.slice(1));
              rem.splice(i, 1);
              moved = true;
              break;
            } else if (d2(end, s[s.length - 1]) < 1e-6) {
              cur = cur.concat(s.reverse().slice(1));
              rem.splice(i, 1);
              moved = true;
              break;
            }
          }
        }
        return cur.length >= 3 ? cur : null;
      };

      const downsample = (pts: [number, number][], maxPts = 180): [number, number][] => {
        if (pts.length <= maxPts) return pts;
        const step = Math.ceil(pts.length / maxPts);
        return pts.filter((_, idx) => idx % step === 0);
      };

      for (const ep of endpoints) {
        const ctrl = new AbortController();
        const timer = setTimeout(() => ctrl.abort(), 12000);
        try {
          const resp = await fetch(ep, {
            method: 'POST',
            headers: { 'Content-Type': 'application/x-www-form-urlencoded;charset=UTF-8' },
            body: `data=${encodeURIComponent(query)}`,
            signal: ctrl.signal,
          });
          if (!resp.ok) continue;
          const json = await resp.json();
          const elements: Array<{
            type: string;
            tags?: Record<string, string>;
            geometry?: Array<{ lat: number; lon: number }>;
            members?: Array<{ type: string; role: string; geometry?: Array<{ lat: number; lon: number }> }>;
          }> = json?.elements || [];

          for (const el of elements) {
            let ring: [number, number][] | null = null;
            if (el.type === 'way' && el.geometry && el.geometry.length >= 3) {
              ring = el.geometry.map((g) => [Number(g.lat.toFixed(6)), Number(g.lon.toFixed(6))]);
            } else if (el.type === 'relation' && el.members) {
              const outers = el.members
                .filter((m) => m.type === 'way' && (m.role === 'outer' || m.role === '') && m.geometry)
                .map((m) => m.geometry!.map((g): [number, number] => [Number(g.lat.toFixed(6)), Number(g.lon.toFixed(6))]));
              ring = stitchOverpass(outers);
            }
            if (!ring || ring.length < 3) continue;
            const nb = bboxFromPolygon(ring);
            const spanLat = Math.abs(nb.north - nb.south);
            const spanLon = Math.abs(nb.east - nb.west);
            // Skip country/huge-region polygons and tiny 10m specks
            if (spanLat > 0.25 || spanLon > 0.35 || (spanLat < 0.0005 && spanLon < 0.0005)) continue;
            const area = spanLat * spanLon;
            const tags = el.tags || {};
            const isAdmin = tags.boundary === 'administrative' || Boolean(tags.place);
            const name = tags['name:ru'] || tags.name || tags.leisure || tags.landuse || 'Район';
            candidates.push({
              ring: downsample(ring),
              area,
              name,
              priority: isAdmin ? 0 : 1,
            });
          }
          if (candidates.length > 0) break;
        } catch {
          // try next Overpass mirror
        } finally {
          clearTimeout(timer);
        }
      }

      if (candidates.length > 0) {
        // Prefer compact administrative district/suburb first, then parks/quarters
        candidates.sort((a, b) => a.priority - b.priority || a.area - b.area);
        applyPolygon(candidates[0].ring, candidates[0].name);
        return;
      }

      // 2. Fallback: Nominatim reverse geocode (zoom=12/10 for administrative district polygon)
      const resp = await fetch(
        `https://nominatim.openstreetmap.org/reverse?format=jsonv2&polygon_geojson=1&accept-language=ru&zoom=12&lat=${lat}&lon=${lon}`,
      );
      if (resp.ok) {
        const data: NominatimResult = await resp.json();
        const ring = extractGeoJsonOuterRing(data.geojson);
        if (ring && ring.length >= 3) {
          applyPolygon(ring, data.name || data.display_name);
          return;
        }
      }

      setZoneHint('Не найден полигон района — кликните ближе к центру квартала или используйте «Обводку».');
    } catch {
      setZoneHint('Не удалось загрузить границы района (проверьте интернет).');
    } finally {
      setZoneLoading(false);
    }
  };

  // Initialize Leaflet map
  useEffect(() => {
    if (!mapContainerRef.current || mapRef.current) return;

    const map = L.map(mapContainerRef.current, {
      center: mapView
        ? [mapView.lat, mapView.lon]
        : [(bbox.south + bbox.north) * 0.5, (bbox.west + bbox.east) * 0.5],
      zoom: mapView ? mapView.zoom : 15,
      zoomControl: false,
      doubleClickZoom: true,
    });
    L.control.zoom({ position: 'bottomright' }).addTo(map);

    map.on('moveend', () => {
      const c = map.getCenter();
      onMapViewChangeRef.current({
        lat: Number(c.lat.toFixed(6)),
        lon: Number(c.lng.toFixed(6)),
        zoom: map.getZoom(),
      });
    });

    const tile = L.tileLayer(TILE_URLS[layer].url, {
      attribution: TILE_URLS[layer].attribution,
      maxZoom: TILE_URLS[layer].maxZoom,
    }).addTo(map);
    tileRef.current = tile;

    const group = L.layerGroup().addTo(map);
    shapeGroupRef.current = group;
    redrawSelection(bbox, clipPolygon, [], layer);

    map.on('click', (e: L.LeafletMouseEvent) => {
      if (!activeToolRef.current) return;
      if (modeRef.current === 'zone') {
        fetchOsmZoneAt(e.latlng.lat, e.latlng.lng);
        return;
      }
      if (modeRef.current === 'polygon') {
        const pt: [number, number] = [Number(e.latlng.lat.toFixed(6)), Number(e.latlng.lng.toFixed(6))];
        draftPolyRef.current = [...draftPolyRef.current, pt];
        setDraftCount(draftPolyRef.current.length);
        redrawSelection(bbox, null, draftPolyRef.current, layerRef.current);
      }
    });

    map.on('dblclick', (e: L.LeafletMouseEvent) => {
      if (activeToolRef.current && modeRef.current === 'polygon' && draftPolyRef.current.length >= 3) {
        L.DomEvent.stopPropagation(e);
        const poly = [...draftPolyRef.current];
        draftPolyRef.current = [];
        setDraftCount(0);
        setDrawActive(false);
        const nb = bboxFromPolygon(poly);
        onSelectionChangeRef.current(nb, poly);
      }
    });

    map.on('mousemove', (e: L.LeafletMouseEvent) => {
      setCursorCoords({ lat: e.latlng.lat, lon: e.latlng.lng });
      if (!activeToolRef.current || !dragStartRef.current) return;
      if (modeRef.current === 'rect') {
        const b = L.latLngBounds(dragStartRef.current, e.latlng);
        redrawSelection(
          {
            south: b.getSouth(),
            west: b.getWest(),
            north: b.getNorth(),
            east: b.getEast(),
          },
          null,
          [],
          layerRef.current,
        );
      } else if (modeRef.current === 'circle') {
        const circlePoly = makeCirclePolygon(dragStartRef.current, e.latlng);
        redrawSelection(bboxFromPolygon(circlePoly), circlePoly, [], layerRef.current);
      }
    });

    map.on('mousedown', (e: L.LeafletMouseEvent) => {
      if (!activeToolRef.current) return;
      if (modeRef.current === 'rect' || modeRef.current === 'circle') {
        dragStartRef.current = e.latlng;
        map.dragging.disable();
      }
    });

    map.on('mouseup', (e: L.LeafletMouseEvent) => {
      if (!activeToolRef.current || !dragStartRef.current) return;
      const start = dragStartRef.current;
      dragStartRef.current = null;
      map.dragging.enable();

      if (modeRef.current === 'rect') {
        const b = L.latLngBounds(start, e.latlng);
        setDrawActive(false);
        if (Math.abs(b.getNorth() - b.getSouth()) > 0.00035 && Math.abs(b.getEast() - b.getWest()) > 0.00035) {
          onSelectionChangeRef.current(
            {
              south: Number(b.getSouth().toFixed(5)),
              west: Number(b.getWest().toFixed(5)),
              north: Number(b.getNorth().toFixed(5)),
              east: Number(b.getEast().toFixed(5)),
            },
            null,
          );
        }
      } else if (modeRef.current === 'circle') {
        const poly = makeCirclePolygon(start, e.latlng);
        const nb = bboxFromPolygon(poly);
        setDrawActive(false);
        if (Math.abs(nb.north - nb.south) > 0.0004) {
          onSelectionChangeRef.current(nb, poly);
        }
      }
    });

    mapRef.current = map;
    return () => {
      map.remove();
      mapRef.current = null;
    };
  }, []);

  // Sync shape when bbox / clipPolygon / layer changes externally
  useEffect(() => {
    layerRef.current = layer;
    redrawSelection(bbox, clipPolygon, draftPolyRef.current, layer);
  }, [bbox, clipPolygon, layer]);

  // Switch tile layer + adaptive selection border contrast
  useEffect(() => {
    const map = mapRef.current;
    if (!map) return;
    if (tileRef.current) map.removeLayer(tileRef.current);
    const spec = TILE_URLS[layer];
    tileRef.current = L.tileLayer(spec.url, {
      attribution: spec.attribution,
      maxZoom: spec.maxZoom,
    }).addTo(map);
  }, [layer]);

  useEffect(() => {
    modeRef.current = selectionMode;
    activeToolRef.current = drawActive;
    const map = mapRef.current;
    if (map) {
      if (drawActive && selectionMode === 'polygon') {
        map.doubleClickZoom.disable();
      } else {
        map.doubleClickZoom.enable();
      }
    }
    if (mapContainerRef.current) {
      mapContainerRef.current.style.cursor = drawActive
        ? selectionMode === 'zone'
          ? 'pointer'
          : 'crosshair'
        : '';
    }
    const onKeyDown = (ev: KeyboardEvent) => {
      if (!drawActive) return;
      const tag = (ev.target as HTMLElement | null)?.tagName;
      if (tag === 'INPUT' || tag === 'TEXTAREA') return;
      if (ev.key === 'Escape') {
        ev.preventDefault();
        draftPolyRef.current = [];
        setDraftCount(0);
        setDrawActive(false);
        setZoneHint(null);
        redrawSelection(bbox, clipPolygon, [], layerRef.current);
      } else if (
        (ev.key === 'Backspace' || ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === 'z')) &&
        selectionMode === 'polygon' &&
        draftPolyRef.current.length > 0
      ) {
        ev.preventDefault();
        draftPolyRef.current = draftPolyRef.current.slice(0, -1);
        setDraftCount(draftPolyRef.current.length);
        redrawSelection(bbox, null, draftPolyRef.current, layerRef.current);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [selectionMode, drawActive, bbox, clipPolygon]);

  // Live debounced autocomplete suggestions (Nominatim, RU locale)
  useEffect(() => {
    if (skipNextFetchRef.current) {
      skipNextFetchRef.current = false;
      return;
    }
    const q = searchQuery.trim();
    if (q.length < 2) {
      setSuggestions([]);
      setShowSuggestions(false);
      setActiveIndex(-1);
      return;
    }

    const controller = new AbortController();
    const timer = window.setTimeout(async () => {
      setSearching(true);
      try {
        const resp = await fetch(
          `https://nominatim.openstreetmap.org/search?format=json&addressdetails=1&limit=6&accept-language=ru&q=${encodeURIComponent(q)}`,
          { signal: controller.signal },
        );
        const data = await resp.json();
        if (Array.isArray(data)) {
          setSuggestions(data);
          setShowSuggestions(true);
          setActiveIndex(data.length > 0 ? 0 : -1);
        }
      } catch {
        // Ignore aborted or transient errors
      } finally {
        setSearching(false);
      }
    }, 280);

    return () => {
      window.clearTimeout(timer);
      controller.abort();
    };
  }, [searchQuery]);

  // Track dropdown anchor position & close on outside click
  useEffect(() => {
    if (!showSuggestions) return;
    const updatePos = () => {
      const r = searchFormRef.current?.getBoundingClientRect();
      if (!r) return;
      setDropdownPos({ top: r.bottom + 6, left: r.left, width: Math.max(r.width, 320) });
    };
    updatePos();
    const onDown = (e: MouseEvent) => {
      if (
        !searchFormRef.current?.contains(e.target as Node) &&
        !searchMenuRef.current?.contains(e.target as Node)
      ) {
        setShowSuggestions(false);
      }
    };
    window.addEventListener('mousedown', onDown);
    window.addEventListener('resize', updatePos);
    return () => {
      window.removeEventListener('mousedown', onDown);
      window.removeEventListener('resize', updatePos);
    };
  }, [showSuggestions]);

  const formatSuggestion = (item: NominatimResult) => {
    const parts = item.display_name.split(',').map((s) => s.trim());
    const primary = item.name || parts[0] || item.display_name;
    const secondary = parts.slice(1, 5).join(', ');
    return { primary, secondary, kind: item.type || item.class || 'place' };
  };

  const selectSuggestion = (item: NominatimResult) => {
    const map = mapRef.current;
    if (!map) return;

    const { primary } = formatSuggestion(item);
    skipNextFetchRef.current = true;
    setSearchQuery(primary);
    setShowSuggestions(false);
    setSuggestions([]);
    setActiveIndex(-1);

    const lat = Number(item.lat);
    const lon = Number(item.lon);
    let next: BoundingBox;

    // Use real Nominatim bbox when it's a compact district/building, otherwise sensible ~850m window
    if (item.boundingbox) {
      const [bs, bn, bw, be] = item.boundingbox.map(Number);
      const spanLat = Math.abs(bn - bs);
      const spanLon = Math.abs(be - bw);
      if (spanLat > 0.001 && spanLat < 0.018 && spanLon > 0.001 && spanLon < 0.025) {
        next = {
          south: Number(bs.toFixed(5)),
          west: Number(bw.toFixed(5)),
          north: Number(bn.toFixed(5)),
          east: Number(be.toFixed(5)),
        };
      } else {
        const padLat = 0.004;
        const padLon = 0.0065;
        next = {
          south: Number((lat - padLat).toFixed(5)),
          west: Number((lon - padLon).toFixed(5)),
          north: Number((lat + padLat).toFixed(5)),
          east: Number((lon + padLon).toFixed(5)),
        };
      }
    } else {
      const padLat = 0.004;
      const padLon = 0.0065;
      next = {
        south: Number((lat - padLat).toFixed(5)),
        west: Number((lon - padLon).toFixed(5)),
        north: Number((lat + padLat).toFixed(5)),
        east: Number((lon + padLon).toFixed(5)),
      };
    }

    onSelectionChange(next, null);
    if (primary.length <= 28) {
      onWorldNameChange(primary);
    }
    map.fitBounds(
      [
        [next.south, next.west],
        [next.north, next.east],
      ],
      { padding: [80, 80] },
    );
  };

  const handleSearch = async (e: React.FormEvent) => {
    e.preventDefault();
    const q = searchQuery.trim();
    // Direct Lat, Lon coordinate jump (e.g. "51.1905, 35.2710" or "55.7539 37.6208")
    const coordMatch = q.match(/^(-?\d+(?:\.\d+)?)\s*[,;\s]\s*(-?\d+(?:\.\d+)?)$/);
    if (coordMatch && mapRef.current) {
      const lat = Number(coordMatch[1]);
      const lon = Number(coordMatch[2]);
      if (Number.isFinite(lat) && Number.isFinite(lon) && Math.abs(lat) <= 85 && Math.abs(lon) <= 180) {
        const cosLat = Math.max(0.15, Math.cos((lat * Math.PI) / 180));
        const padLat = 450 / 111320;
        const padLon = 450 / (111320 * cosLat);
        const next: BoundingBox = {
          south: Number((lat - padLat).toFixed(5)),
          west: Number((lon - padLon).toFixed(5)),
          north: Number((lat + padLat).toFixed(5)),
          east: Number((lon + padLon).toFixed(5)),
        };
        setShowSuggestions(false);
        onSelectionChange(next, null);
        mapRef.current.fitBounds(
          [
            [next.south, next.west],
            [next.north, next.east],
          ],
          { padding: [80, 80] },
        );
        return;
      }
    }
    if (showSuggestions && suggestions.length > 0) {
      const idx = activeIndex >= 0 ? activeIndex : 0;
      selectSuggestion(suggestions[idx]);
      return;
    }
    if (!q || !mapRef.current) return;
    setSearching(true);
    try {
      const resp = await fetch(
        `https://nominatim.openstreetmap.org/search?format=json&addressdetails=1&limit=6&accept-language=ru&q=${encodeURIComponent(q)}`,
      );
      const data = await resp.json();
      if (Array.isArray(data) && data.length > 0) {
        selectSuggestion(data[0]);
      }
    } catch {
      // ignore network errors silently
    } finally {
      setSearching(false);
    }
  };

  const handleSearchKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    if (!showSuggestions || suggestions.length === 0) return;
    if (e.key === 'ArrowDown') {
      e.preventDefault();
      setActiveIndex((prev) => (prev + 1) % suggestions.length);
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      setActiveIndex((prev) => (prev <= 0 ? suggestions.length - 1 : prev - 1));
    } else if (e.key === 'Escape') {
      setShowSuggestions(false);
    }
  };

  const fitSelection = () => {
    mapRef.current?.fitBounds(
      [
        [bbox.south, bbox.west],
        [bbox.north, bbox.east],
      ],
      { padding: [80, 80] },
    );
  };

  const centerHere = () => {
    const map = mapRef.current;
    if (!map) return;
    const c = map.getCenter();
    const hLat = Math.abs(bbox.north - bbox.south) * 0.5;
    const hLon = Math.abs(bbox.east - bbox.west) * 0.5;
    onSelectionChange(
      {
        south: Number((c.lat - hLat).toFixed(5)),
        west: Number((c.lng - hLon).toFixed(5)),
        north: Number((c.lat + hLat).toFixed(5)),
        east: Number((c.lng + hLon).toFixed(5)),
      },
      null,
    );
  };

  const activateMode = (m: SelectionMode) => {
    onSelectionModeChange(m);
    setZoneHint(
      m === 'zone'
        ? 'Кликните на район, парк, остров или квартал на карте'
        : m === 'polygon'
        ? 'Ставьте точки по контуру (двойной клик — готово)'
        : m === 'circle'
        ? 'Зажмите центр и протяните радиус'
        : null,
    );
    if (m !== 'polygon') {
      draftPolyRef.current = [];
      setDraftCount(0);
    }
    setDrawActive(true);
  };

  const finishPolygon = () => {
    if (draftPolyRef.current.length < 3) return;
    const poly = [...draftPolyRef.current];
    draftPolyRef.current = [];
    setDraftCount(0);
    setDrawActive(false);
    setZoneHint(`Контур сохранён (${poly.length} точек)`);
    onSelectionChange(bboxFromPolygon(poly), poly);
  };

  const undoLastVertex = () => {
    if (draftPolyRef.current.length === 0) return;
    draftPolyRef.current = draftPolyRef.current.slice(0, -1);
    setDraftCount(draftPolyRef.current.length);
    redrawSelection(bbox, null, draftPolyRef.current, layerRef.current);
  };

  const applyBoxSizeMeters = (meters: number) => {
    const map = mapRef.current;
    const cLat = map ? map.getCenter().lat : (bbox.south + bbox.north) * 0.5;
    const cLon = map ? map.getCenter().lng : (bbox.west + bbox.east) * 0.5;
    const cosLat = Math.max(0.15, Math.cos((cLat * Math.PI) / 180));
    const hLat = (meters * 0.5) / 111320;
    const hLon = (meters * 0.5) / (111320 * cosLat);
    const next: BoundingBox = {
      south: Number((cLat - hLat).toFixed(5)),
      west: Number((cLon - hLon).toFixed(5)),
      north: Number((cLat + hLat).toFixed(5)),
      east: Number((cLon + hLon).toFixed(5)),
    };
    onSelectionChange(next, null);
    map?.fitBounds(
      [
        [next.south, next.west],
        [next.north, next.east],
      ],
      { padding: [70, 70] },
    );
  };

  const clearPolygon = () => {
    draftPolyRef.current = [];
    setDraftCount(0);
    setDrawActive(false);
    setZoneHint(null);
    onSelectionChange(bbox, null);
  };

  return (
    <div className="relative h-full w-full flex flex-col gap-3">
      {/* Aligned h-10 toolbar */}
      <div className="flex flex-wrap items-center gap-2.5">
        <form ref={searchFormRef} onSubmit={handleSearch} className="relative flex-1 min-w-[220px]">
          <Search
            size={15}
            className="absolute left-3 top-1/2 -translate-y-1/2 text-ink-muted pointer-events-none"
          />
          <input
            type="text"
            value={searchQuery}
            onFocus={() => {
              if (suggestions.length > 0) setShowSuggestions(true);
            }}
            onChange={(e) => setSearchQuery(e.target.value)}
            onKeyDown={handleSearchKeyDown}
            placeholder="Поиск города, улицы или координаты (51.1905, 35.2710)..."
            className="w-full h-10 pl-9 pr-9 rounded-xl glass text-[13px] text-ink-primary placeholder:text-ink-muted focus:outline-none focus:border-[var(--glass-border-hover)]"
          />
          {searching ? (
            <Loader2
              size={14}
              className="absolute right-3 top-1/2 -translate-y-1/2 text-ink-muted animate-spin pointer-events-none"
            />
          ) : searchQuery ? (
            <button
              type="button"
              onClick={() => {
                setSearchQuery('');
                setSuggestions([]);
                setShowSuggestions(false);
              }}
              className="absolute right-2.5 top-1/2 -translate-y-1/2 w-5 h-5 rounded-md flex items-center justify-center text-ink-muted hover:text-ink-primary hover:bg-tertiary/70 transition-colors"
              aria-label="Очистить поиск"
            >
              <X size={13} />
            </button>
          ) : null}
        </form>

        {createPortal(
          <AnimatePresence>
            {showSuggestions && (
              <motion.div
                ref={searchMenuRef}
                initial={{ opacity: 0, y: -6, scale: 0.98 }}
                animate={{ opacity: 1, y: 0, scale: 1 }}
                exit={{ opacity: 0, y: -6, scale: 0.98 }}
                transition={{ duration: 0.14 }}
                style={{
                  position: 'fixed',
                  top: dropdownPos.top,
                  left: dropdownPos.left,
                  width: dropdownPos.width,
                  zIndex: 9999,
                }}
                className="glass-strong rounded-2xl p-1.5 shadow-2xl max-h-[340px] overflow-y-auto"
              >
                {suggestions.length === 0 ? (
                  <div className="px-3 py-3 text-[12px] text-ink-muted text-center font-mono">
                    {searching ? 'Поиск...' : 'Ничего не найдено'}
                  </div>
                ) : (
                  suggestions.map((item, idx) => {
                    const { primary, secondary, kind } = formatSuggestion(item);
                    const active = idx === activeIndex;
                    return (
                      <button
                        key={item.place_id}
                        type="button"
                        onMouseEnter={() => setActiveIndex(idx)}
                        onClick={() => selectSuggestion(item)}
                        className={`w-full px-3 py-2.5 rounded-xl flex items-start gap-2.5 text-left transition-colors ${
                          active
                            ? 'bg-accent text-ink-inverse'
                            : 'text-ink-primary hover:bg-tertiary/70'
                        }`}
                      >
                        <MapPin
                          size={14}
                          className={`mt-0.5 shrink-0 ${active ? 'opacity-90' : 'text-ink-muted'}`}
                        />
                        <div className="min-w-0 flex-1">
                          <div className="flex items-center justify-between gap-2">
                            <span className="text-[13px] font-medium truncate">{primary}</span>
                            <span
                              className={`px-1.5 py-0.5 rounded font-mono text-[9px] uppercase tracking-wider shrink-0 ${
                                active
                                  ? 'bg-black/15 text-ink-inverse'
                                  : 'bg-tertiary text-ink-muted'
                              }`}
                            >
                              {kind}
                            </span>
                          </div>
                          {secondary && (
                            <div
                              className={`text-[11px] truncate mt-0.5 ${
                                active ? 'opacity-75' : 'text-ink-muted'
                              }`}
                            >
                              {secondary}
                            </div>
                          )}
                        </div>
                      </button>
                    );
                  })
                )}
              </motion.div>
            )}
          </AnimatePresence>,
          document.body,
        )}

        <input
          type="text"
          value={worldName}
          onChange={(e) => onWorldNameChange(e.target.value)}
          placeholder="Название мира"
          className="h-10 w-44 px-3 rounded-xl glass text-[13px] font-medium text-ink-primary focus:outline-none focus:border-[var(--glass-border-hover)]"
        />

        <GlassDropdown
          value={layer}
          onChange={onLayerChange}
          options={[
            { value: 'osm', label: 'OSM Live', sub: 'OpenStreetMap (обновляется)' },
            { value: '2gis', label: '2GIS Карта', sub: 'Детальные здания и адреса' },
            { value: 'google-hybrid', label: 'Google Гибрид', sub: 'Спутник + улицы (RU)' },
            { value: 'google-road', label: 'Google Схема', sub: 'Актуальная дорожная сеть' },
            { value: 'satellite', label: 'ESRI Спутник', sub: 'Высокое разрешение' },
            { value: 'dark', label: 'Obsidian Dark', sub: 'CARTO Dark Matter' },
            { value: 'topo', label: 'Топокарта', sub: 'Рельеф и высоты' },
          ]}
          className="w-44"
        />

        <button
          type="button"
          onClick={() => (drawActive ? setDrawActive(false) : activateMode(selectionMode))}
          className={`h-10 px-3.5 rounded-xl flex items-center gap-2 text-[13px] font-medium transition-all active:scale-[0.98] ${
            drawActive ? 'btn-primary' : 'glass text-ink-primary hover:border-[var(--glass-border-hover)]'
          }`}
        >
          {selectionMode === 'circle' ? (
            <Circle size={14} />
          ) : selectionMode === 'polygon' ? (
            <PenTool size={14} />
          ) : selectionMode === 'zone' ? (
            <MapIcon size={14} />
          ) : (
            <Square size={14} />
          )}
          <span>{drawActive ? 'Активно (Esc)' : 'Выделить'}</span>
        </button>

        <button
          type="button"
          onClick={centerHere}
          title="Перенести рамку в центр карты"
          className="h-10 w-10 rounded-xl glass flex items-center justify-center text-ink-secondary hover:text-ink-primary hover:border-[var(--glass-border-hover)] transition-colors active:scale-[0.98]"
        >
          <LocateFixed size={16} />
        </button>

        <button
          type="button"
          onClick={() => {
            onQuickSaveLocation();
            setSavedToast(true);
            window.setTimeout(() => setSavedToast(false), 1400);
          }}
          title="Сохранить текущее место в «Локации»"
          className={`h-10 w-10 rounded-xl flex items-center justify-center transition-colors active:scale-[0.98] ${
            savedToast
              ? 'btn-primary'
              : 'glass text-ink-secondary hover:text-ink-primary hover:border-[var(--glass-border-hover)]'
          }`}
        >
          {savedToast ? <Check size={15} /> : <BookmarkPlus size={16} />}
        </button>

        <button
          type="button"
          onClick={fitSelection}
          title="Показать выбранную зону"
          className="h-10 w-10 rounded-xl glass flex items-center justify-center text-ink-secondary hover:text-ink-primary hover:border-[var(--glass-border-hover)] transition-colors active:scale-[0.98]"
        >
          <Maximize2 size={15} />
        </button>
      </div>

      {/* Interactive map canvas */}
      <div className="relative flex-1 min-h-0 rounded-2xl overflow-hidden border border-[var(--color-border-primary)] shadow-[var(--shadow-glass)]">
        <div ref={mapContainerRef} className="h-full w-full" />

        {/* Floating selection mode switcher (Rectangle / Circle / Freehand / OSM District) */}
        <div className="absolute top-3 right-3 z-[400] flex flex-col items-end gap-2">
          <div className="glass-strong rounded-xl p-1 flex items-center gap-1">
            {(
              [
                { id: 'rect', label: 'Рамка', icon: Square },
                { id: 'circle', label: 'Круг', icon: Circle },
                { id: 'polygon', label: 'Обводка', icon: PenTool },
                { id: 'zone', label: 'Район', icon: MapIcon },
              ] as { id: SelectionMode; label: string; icon: React.ElementType }[]
            ).map((m) => {
              const Icon = m.icon;
              const isSelected = selectionMode === m.id && (drawActive || (m.id === 'zone' && clipPolygon));
              return (
                <button
                  key={m.id}
                  type="button"
                  onClick={() => activateMode(m.id)}
                  className={`h-8 px-2.5 rounded-lg flex items-center gap-1.5 text-[11px] font-medium transition-colors ${
                    isSelected
                      ? 'bg-accent text-ink-inverse shadow-sm'
                      : 'text-ink-secondary hover:text-ink-primary hover:bg-tertiary/60'
                  }`}
                >
                  <Icon size={12} />
                  <span>{m.label}</span>
                </button>
              );
            })}
          </div>

          {(draftCount > 0 || clipPolygon || zoneHint || zoneLoading) && (
            <div className="glass-strong rounded-xl px-3 py-1.5 flex items-center gap-2 text-[11px] text-ink-primary">
              {zoneLoading && <Loader2 size={12} className="animate-spin text-ink-muted" />}
              {zoneHint && <span className="max-w-[260px] truncate">{zoneHint}</span>}
              {draftCount > 0 && (
                <>
                  <button
                    type="button"
                    onClick={undoLastVertex}
                    title="Удалить последнюю точку (Backspace)"
                    className="h-6 px-2 rounded-md bg-tertiary/75 hover:bg-tertiary text-[10px] font-medium flex items-center gap-1 text-ink-primary"
                  >
                    <Undo2 size={11} /> Назад
                  </button>
                  <button
                    type="button"
                    onClick={finishPolygon}
                    disabled={draftCount < 3}
                    className="btn-primary h-6 px-2 rounded-md text-[10px] font-medium flex items-center gap-1 disabled:opacity-40"
                  >
                    <Check size={11} /> Готово ({draftCount})
                  </button>
                </>
              )}
              {(clipPolygon || draftCount > 0) && (
                <button
                  type="button"
                  onClick={clearPolygon}
                  title="Сбросить форму к обычной рамке"
                  className="h-6 w-6 rounded-md flex items-center justify-center text-ink-muted hover:text-rose-500 hover:bg-tertiary/70 transition-colors"
                >
                  <Trash2 size={12} />
                </button>
              )}
            </div>
          )}
        </div>

        {/* Floating telemetry overlay */}
        <div className="absolute top-3 left-3 z-[400] glass-strong rounded-xl px-3.5 py-2.5 space-y-1.5 pointer-events-none">
          <div className="flex items-center gap-2 text-[10px] font-mono uppercase tracking-wider text-ink-muted">
            <Layers size={11} />{' '}
            {clipPolygon ? `Вырез по фигуре (${clipPolygon.length} т.)` : 'Выбранная область'}
          </div>
          <div className="flex items-center gap-4">
            <div>
              <div className="text-[10px] text-ink-muted">Размер в метрах</div>
              <div className="text-[12px] font-mono text-ink-primary tabular-nums">
                {est.metersW} × {est.metersH} м
              </div>
            </div>
            <div className="w-px h-6 bg-[var(--color-border-primary)]" />
            <div>
              <div className="text-[10px] text-ink-muted">В Minecraft</div>
              <div className="text-[12px] font-semibold text-ink-primary">
                <RollingNumber value={est.width} /> × <RollingNumber value={est.length} />
              </div>
            </div>
          </div>
        </div>

        {/* Cursor coordinates pill */}
        <div className="absolute bottom-3 left-3 z-[400] glass-strong rounded-lg px-2.5 py-1 text-[11px] font-mono text-ink-secondary tabular-nums pointer-events-none">
          {cursorCoords.lat.toFixed(5)}°, {cursorCoords.lon.toFixed(5)}° · Масштаб 1:{scaleMetersPerBlock.toFixed(1)}
        </div>

        {/* Floating Quick Scale, Area Size & Mode Deck */}
        <div className="hidden lg:flex absolute bottom-3 left-1/2 -translate-x-1/2 z-[400] glass-strong rounded-xl p-1 items-center gap-1.5 shadow-lg">
          <div className="flex items-center gap-0.5 px-1">
            <span className="text-[10px] font-mono text-ink-muted mr-1">МАСШТАБ</span>
            {[1, 1.5, 2, 3, 5].map((sc) => {
              const active = Math.abs(scaleMetersPerBlock - sc) < 0.06;
              return (
                <button
                  key={sc}
                  type="button"
                  onClick={() => onScaleChange(sc)}
                  className={`h-6 px-2 rounded-md font-mono text-[10.5px] tabular-nums transition-colors ${
                    active
                      ? 'bg-accent text-ink-inverse font-semibold'
                      : 'text-ink-secondary hover:text-ink-primary hover:bg-tertiary/65'
                  }`}
                >
                  1:{sc}
                </button>
              );
            })}
          </div>

          <div className="w-px h-4 bg-[var(--color-border-primary)]" />

          <div className="flex items-center gap-0.5 px-1">
            <span className="text-[10px] font-mono text-ink-muted mr-1">ЗОНА</span>
            {[
              { label: '500м', m: 500 },
              { label: '1км', m: 1000 },
              { label: '2км', m: 2000 },
              { label: '4км', m: 4000 },
            ].map((sz) => (
              <button
                key={sz.label}
                type="button"
                onClick={() => applyBoxSizeMeters(sz.m)}
                className="h-6 px-2 rounded-md font-mono text-[10.5px] text-ink-secondary hover:text-ink-primary hover:bg-tertiary/65 transition-colors"
              >
                {sz.label}
              </button>
            ))}
          </div>

          <div className="w-px h-4 bg-[var(--color-border-primary)]" />

          <button
            type="button"
            onClick={() => onGenerationModeChange(generationMode === 'full' ? 'standard' : 'full')}
            title="Переключить режим генерации (Полная / Обычная)"
            className="h-6 px-2.5 rounded-md font-mono text-[10.5px] bg-tertiary/75 hover:bg-tertiary text-ink-primary transition-colors"
          >
            {generationMode === 'full' ? 'ПОЛНАЯ' : 'ОБЫЧНАЯ'}
          </button>

          <button
            type="button"
            onClick={onTogglePostWar}
            title="Переключить режим «После войны»"
            className={`h-6 px-2 rounded-md font-mono text-[10.5px] flex items-center gap-1 transition-colors ${
              postWarEnabled
                ? 'bg-accent text-ink-inverse font-semibold'
                : 'text-ink-secondary hover:text-ink-primary hover:bg-tertiary/65'
            }`}
          >
            <Flame size={11} />
            <span>РУИНЫ</span>
          </button>
        </div>
      </div>
    </div>
  );
};
