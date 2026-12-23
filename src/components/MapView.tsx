import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import L from 'leaflet';
import { AnimatePresence, motion } from 'framer-motion';
import { Search, Crosshair, Layers, Maximize2, LocateFixed, MapPin, Loader2, X } from 'lucide-react';
import { BoundingBox } from '../types';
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
}

interface MapViewProps {
  bbox: BoundingBox;
  onBboxChange: (bbox: BoundingBox) => void;
  scaleMetersPerBlock: number;
  worldName: string;
  onWorldNameChange: (name: string) => void;
}

type TileLayerId = 'osm' | '2gis' | 'google-hybrid' | 'google-road' | 'satellite' | 'dark' | 'topo';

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
  onBboxChange,
  scaleMetersPerBlock,
  worldName,
  onWorldNameChange,
}) => {
  const mapContainerRef = useRef<HTMLDivElement | null>(null);
  const mapRef = useRef<L.Map | null>(null);
  const tileRef = useRef<L.TileLayer | null>(null);
  const rectRef = useRef<L.Rectangle | null>(null);
  const drawingRef = useRef<{ active: boolean; start: L.LatLng | null }>({
    active: false,
    start: null,
  });

  const [layer, setLayer] = useState<TileLayerId>('osm');
  const [drawMode, setDrawMode] = useState(false);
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

  // Initialize Leaflet map
  useEffect(() => {
    if (!mapContainerRef.current || mapRef.current) return;

    const map = L.map(mapContainerRef.current, {
      center: [(bbox.south + bbox.north) * 0.5, (bbox.west + bbox.east) * 0.5],
      zoom: 15,
      zoomControl: false,
    });
    L.control.zoom({ position: 'bottomright' }).addTo(map);

    const tile = L.tileLayer(TILE_URLS[layer].url, {
      attribution: TILE_URLS[layer].attribution,
      maxZoom: TILE_URLS[layer].maxZoom,
    }).addTo(map);
    tileRef.current = tile;

    const bounds = L.latLngBounds([bbox.south, bbox.west], [bbox.north, bbox.east]);
    const rect = L.rectangle(bounds, {
      color: TILE_URLS[layer].rectColor,
      weight: 2.2,
      fillColor: TILE_URLS[layer].rectFill,
      fillOpacity: 0.14,
      dashArray: '6 4',
    }).addTo(map);
    rectRef.current = rect;

    map.on('mousemove', (e: L.LeafletMouseEvent) => {
      setCursorCoords({ lat: e.latlng.lat, lon: e.latlng.lng });
      if (drawingRef.current.active && drawingRef.current.start) {
        const b = L.latLngBounds(drawingRef.current.start, e.latlng);
        rectRef.current?.setBounds(b);
      }
    });

    map.on('mousedown', (e: L.LeafletMouseEvent) => {
      if (!drawingRef.current.active) return;
      drawingRef.current.start = e.latlng;
      map.dragging.disable();
    });

    map.on('mouseup', (e: L.LeafletMouseEvent) => {
      if (!drawingRef.current.active || !drawingRef.current.start) return;
      const start = drawingRef.current.start;
      const b = L.latLngBounds(start, e.latlng);
      drawingRef.current.start = null;
      drawingRef.current.active = false;
      setDrawMode(false);
      map.dragging.enable();
      if (Math.abs(b.getNorth() - b.getSouth()) > 0.0004 && Math.abs(b.getEast() - b.getWest()) > 0.0004) {
        onBboxChange({
          south: Number(b.getSouth().toFixed(5)),
          west: Number(b.getWest().toFixed(5)),
          north: Number(b.getNorth().toFixed(5)),
          east: Number(b.getEast().toFixed(5)),
        });
      }
    });

    mapRef.current = map;
    return () => {
      map.remove();
      mapRef.current = null;
    };
  }, []);

  // Sync rectangle when bbox changes externally (e.g. preset selected)
  useEffect(() => {
    const map = mapRef.current;
    const rect = rectRef.current;
    if (!map || !rect) return;
    const b = L.latLngBounds([bbox.south, bbox.west], [bbox.north, bbox.east]);
    rect.setBounds(b);
  }, [bbox]);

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
    rectRef.current?.setStyle({
      color: spec.rectColor,
      fillColor: spec.rectFill,
    });
  }, [layer]);

  useEffect(() => {
    drawingRef.current.active = drawMode;
    if (mapContainerRef.current) {
      mapContainerRef.current.style.cursor = drawMode ? 'crosshair' : '';
    }
  }, [drawMode]);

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

    onBboxChange(next);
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
    if (showSuggestions && suggestions.length > 0) {
      const idx = activeIndex >= 0 ? activeIndex : 0;
      selectSuggestion(suggestions[idx]);
      return;
    }
    const q = searchQuery.trim();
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
    onBboxChange({
      south: Number((c.lat - hLat).toFixed(5)),
      west: Number((c.lng - hLon).toFixed(5)),
      north: Number((c.lat + hLat).toFixed(5)),
      east: Number((c.lng + hLon).toFixed(5)),
    });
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
            placeholder="Поиск города, улицы или места..."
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
          onChange={setLayer}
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
          onClick={() => setDrawMode((d) => !d)}
          className={`h-10 px-3.5 rounded-xl flex items-center gap-2 text-[13px] font-medium transition-all active:scale-[0.98] ${
            drawMode ? 'btn-primary' : 'glass text-ink-primary hover:border-[var(--glass-border-hover)]'
          }`}
        >
          <Crosshair size={15} />
          <span>{drawMode ? 'Тяните рамку...' : 'Выделить зону'}</span>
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

        {/* Floating telemetry overlay */}
        <div className="absolute top-3 left-3 z-[400] glass-strong rounded-xl px-3.5 py-2.5 space-y-1.5 pointer-events-none">
          <div className="flex items-center gap-2 text-[10px] font-mono uppercase tracking-wider text-ink-muted">
            <Layers size={11} /> Выбранная область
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
      </div>
    </div>
  );
};
