import {
  GenerationConfig,
  GenerationResult,
  MapViewState,
  NavTab,
  SavedLocation,
  SelectionMode,
  ThemeMode,
  TileLayerId,
} from '../types';
import { DEFAULT_CONFIG } from './presets';

const STATE_KEY = 'terraforge.app_state.v1';
const LOCATIONS_KEY = 'terraforge.saved_locations.v1';
const RECENT_WORLDS_KEY = 'terraforge.recent_worlds.v1';

export interface PersistedAppState {
  theme: ThemeMode;
  activeTab: NavTab;
  sidebarCollapsed: boolean;
  mapLayer: TileLayerId;
  mapView: MapViewState | null;
  selectionMode: SelectionMode;
  config: GenerationConfig;
}

/**
 * Safely merges a saved partial config with DEFAULT_CONFIG so newly added settings
 * never crash older persisted sessions.
 */
function mergeConfig(saved?: Partial<GenerationConfig>): GenerationConfig {
  if (!saved || typeof saved !== 'object') return DEFAULT_CONFIG;
  return {
    ...DEFAULT_CONFIG,
    ...saved,
    bbox: { ...DEFAULT_CONFIG.bbox, ...(saved.bbox || {}) },
    elevation: { ...DEFAULT_CONFIG.elevation, ...(saved.elevation || {}) },
    buildings: { ...DEFAULT_CONFIG.buildings, ...(saved.buildings || {}) },
    roads: { ...DEFAULT_CONFIG.roads, ...(saved.roads || {}) },
    water: { ...DEFAULT_CONFIG.water, ...(saved.water || {}) },
    vegetation: { ...DEFAULT_CONFIG.vegetation, ...(saved.vegetation || {}) },
    details: { ...DEFAULT_CONFIG.details, ...(saved.details || {}) },
    sources: { ...DEFAULT_CONFIG.sources, ...(saved.sources || {}) },
    export: { ...DEFAULT_CONFIG.export, ...(saved.export || {}) },
    palette: {
      ...DEFAULT_CONFIG.palette,
      ...(saved.palette || {}),
      excluded_blocks: Array.isArray(saved.palette?.excluded_blocks)
        ? saved.palette.excluded_blocks
        : DEFAULT_CONFIG.palette.excluded_blocks,
    },
    post_war: {
      ...DEFAULT_CONFIG.post_war,
      ...(saved.post_war || {}),
    },
    generation_mode: saved.generation_mode === 'standard' ? 'standard' : 'full',
  };
}

export function loadAppState(): PersistedAppState {
  const fallback: PersistedAppState = {
    theme: 'system',
    activeTab: 'map',
    sidebarCollapsed: false,
    mapLayer: 'osm',
    mapView: null,
    selectionMode: 'rect',
    config: DEFAULT_CONFIG,
  };
  try {
    const raw = localStorage.getItem(STATE_KEY);
    if (!raw) return fallback;
    const parsed = JSON.parse(raw) as Partial<PersistedAppState>;
    return {
      theme: parsed.theme === 'dark' || parsed.theme === 'light' || parsed.theme === 'system'
        ? parsed.theme
        : fallback.theme,
      activeTab:
        parsed.activeTab === 'map' ||
        parsed.activeTab === 'settings' ||
        parsed.activeTab === 'blocks' ||
        parsed.activeTab === 'presets' ||
        parsed.activeTab === 'preview'
          ? parsed.activeTab
          : fallback.activeTab,
      sidebarCollapsed: Boolean(parsed.sidebarCollapsed),
      mapLayer: parsed.mapLayer || fallback.mapLayer,
      mapView:
        parsed.mapView &&
        Number.isFinite(parsed.mapView.lat) &&
        Number.isFinite(parsed.mapView.lon) &&
        Number.isFinite(parsed.mapView.zoom)
          ? parsed.mapView
          : null,
      selectionMode:
        parsed.selectionMode === 'rect' ||
        parsed.selectionMode === 'circle' ||
        parsed.selectionMode === 'polygon' ||
        parsed.selectionMode === 'zone'
          ? parsed.selectionMode
          : 'rect',
      config: mergeConfig(parsed.config),
    };
  } catch {
    return fallback;
  }
}

export function saveAppState(state: PersistedAppState): void {
  try {
    localStorage.setItem(STATE_KEY, JSON.stringify(state));
  } catch {
    // Ignore quota / private mode errors
  }
}

export function loadSavedLocations(): SavedLocation[] {
  try {
    const raw = localStorage.getItem(LOCATIONS_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? parsed : [];
  } catch {
    return [];
  }
}

export function saveSavedLocations(locations: SavedLocation[]): void {
  try {
    localStorage.setItem(LOCATIONS_KEY, JSON.stringify(locations));
  } catch {
    // Ignore quota errors
  }
}

export function loadRecentWorlds(): GenerationResult[] {
  try {
    const raw = localStorage.getItem(RECENT_WORLDS_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? parsed.slice(0, 8) : [];
  } catch {
    return [];
  }
}

export function saveRecentWorlds(worlds: GenerationResult[]): void {
  try {
    localStorage.setItem(RECENT_WORLDS_KEY, JSON.stringify(worlds.slice(0, 8)));
  } catch {
    // Ignore quota errors
  }
}
