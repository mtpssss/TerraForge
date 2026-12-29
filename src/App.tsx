import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  GenerationConfig,
  GenerationResult,
  MapViewState,
  NavTab,
  SavedLocation,
  SelectionMode,
  ThemeMode,
  TileLayerId,
  UpdaterEvent,
} from './types';
import { LandmarkPreset, estimateAreaBlocks } from './lib/presets';
import {
  loadAppState,
  loadRecentWorlds,
  loadSavedLocations,
  saveAppState,
  saveRecentWorlds,
  saveSavedLocations,
} from './lib/storage';
import { applyTheme, subscribeSystemTheme } from './lib/themes';
import { AmbientCanvas } from './components/AmbientCanvas';
import { TitleBar } from './components/TitleBar';
import { Sidebar } from './components/Sidebar';
import { MapView } from './components/MapView';
import { SettingsView } from './components/SettingsView';
import { BlocksView } from './components/BlocksView';
import { PresetsView } from './components/PresetsView';
import { PreviewView } from './components/PreviewView';
import { ExportModal } from './components/ExportModal';

export const App: React.FC = () => {
  const initialRef = useRef(loadAppState());
  const initial = initialRef.current;

  const [theme, setTheme] = useState<ThemeMode>(initial.theme);
  const [activeTab, setActiveTab] = useState<NavTab>(initial.activeTab);
  const [sidebarCollapsed, setSidebarCollapsed] = useState(initial.sidebarCollapsed);
  const [mapLayer, setMapLayer] = useState<TileLayerId>(initial.mapLayer);
  const [mapView, setMapView] = useState<MapViewState | null>(initial.mapView);
  const [selectionMode, setSelectionMode] = useState<SelectionMode>(initial.selectionMode);
  const [config, setConfig] = useState<GenerationConfig>(initial.config);
  const [savedLocations, setSavedLocations] = useState<SavedLocation[]>(() => loadSavedLocations());
  const [recentWorlds, setRecentWorlds] = useState<GenerationResult[]>(() => loadRecentWorlds());
  const [rustReady, setRustReady] = useState(false);
  const [appVersion, setAppVersion] = useState('1.9.0');

  const [generating, setGenerating] = useState(false);
  const [modalOpen, setModalOpen] = useState(false);
  const [progressPct, setProgressPct] = useState(0);
  const [progressStage, setProgressStage] = useState('init');
  const [logs, setLogs] = useState<string[]>([]);
  const [genError, setGenError] = useState<string | null>(null);
  const [result, setResult] = useState<GenerationResult | null>(() => loadRecentWorlds()[0] ?? null);
  const [updater, setUpdater] = useState<UpdaterEvent>({ status: 'idle' });

  useEffect(() => {
    applyTheme(theme);
    return subscribeSystemTheme(theme);
  }, [theme]);

  // Debounced auto-save of ALL app settings, selected map area, layer, zoom & view
  useEffect(() => {
    const timer = window.setTimeout(() => {
      saveAppState({
        theme,
        activeTab,
        sidebarCollapsed,
        mapLayer,
        mapView,
        selectionMode,
        config,
      });
    }, 280);
    return () => window.clearTimeout(timer);
  }, [theme, activeTab, sidebarCollapsed, mapLayer, mapView, selectionMode, config]);

  // Persist user-saved custom locations & recent generated worlds
  useEffect(() => {
    saveSavedLocations(savedLocations);
  }, [savedLocations]);

  useEffect(() => {
    saveRecentWorlds(recentWorlds);
  }, [recentWorlds]);

  useEffect(() => {
    window.terraforge?.getAppInfo().then((info) => {
      setRustReady(info.rustBinaryExists);
      if (info.version) setAppVersion(info.version);
      setConfig((prev) => ({
        ...prev,
        output_dir: prev.output_dir || info.defaultOutputDir,
      }));
    });

    const unsub = window.terraforge?.onEngineEvent((ev) => {
      if (ev.type === 'progress') {
        setProgressPct(ev.percent ?? 0);
        setProgressStage(ev.stage ?? 'working');
        if (ev.message) {
          setLogs((prev) => [...prev.slice(-100), `[${ev.stage}] ${ev.message}`]);
        }
      } else if (ev.type === 'log' && ev.message) {
        setLogs((prev) => [...prev.slice(-100), ev.message!]);
      } else if (ev.type === 'error' && ev.message) {
        setGenError(ev.message);
      }
    });
    const unsubUpdater = window.terraforge?.onUpdaterEvent((ev) => {
      setUpdater(ev);
    });
    return () => {
      unsub?.();
      unsubUpdater?.();
    };
  }, []);

  const est = useMemo(
    () => estimateAreaBlocks(config.bbox, config.scale_meters_per_block),
    [config.bbox, config.scale_meters_per_block],
  );

  const handleApplyBuiltIn = (preset: LandmarkPreset) => {
    const midLat = (preset.bbox.south + preset.bbox.north) * 0.5;
    const midLon = (preset.bbox.west + preset.bbox.east) * 0.5;
    setConfig((prev) => ({
      ...prev,
      world_name: preset.name.split('—')[0].trim(),
      bbox: preset.bbox,
      clip_polygon: null,
      scale_meters_per_block: preset.scale,
      elevation: preset.overrides?.elevation ?? prev.elevation,
      buildings: preset.overrides?.buildings ?? prev.buildings,
      vegetation: preset.overrides?.vegetation ?? prev.vegetation,
      water: preset.overrides?.water ?? prev.water,
    }));
    setMapView({ lat: midLat, lon: midLon, zoom: 15 });
    setActiveTab('map');
  };

  const handleApplySaved = (loc: SavedLocation) => {
    const midLat = (loc.bbox.south + loc.bbox.north) * 0.5;
    const midLon = (loc.bbox.west + loc.bbox.east) * 0.5;
    setConfig((prev) => ({
      ...prev,
      world_name: loc.name,
      bbox: loc.bbox,
      clip_polygon: loc.clipPolygon ?? null,
      scale_meters_per_block: loc.scale,
      mc_version: loc.mcVersion,
      buildings: {
        ...prev.buildings,
        preset: loc.preset,
        color_scheme: loc.colorScheme,
      },
    }));
    setMapView({ lat: midLat, lon: midLon, zoom: 15 });
    setActiveTab('map');
  };

  const handleSaveLocation = (name: string, note: string, tag: string) => {
    const newLoc: SavedLocation = {
      id: `loc-${Date.now()}-${Math.floor(Math.random() * 1000)}`,
      name: name.trim() || config.world_name.trim() || 'Сохранённая область',
      note: note.trim(),
      tag: tag || 'CUSTOM',
      createdAt: Date.now(),
      bbox: { ...config.bbox },
      clipPolygon: config.clip_polygon ? [...config.clip_polygon] : null,
      scale: config.scale_meters_per_block,
      preset: config.buildings.preset,
      colorScheme: config.buildings.color_scheme,
      mcVersion: config.mc_version,
    };
    setSavedLocations((prev) => [newLoc, ...prev]);
  };

  const handleDeleteSaved = (id: string) => {
    setSavedLocations((prev) => prev.filter((l) => l.id !== id));
  };

  const handlePickFolder = async () => {
    const picked = await window.terraforge?.pickFolder(config.output_dir);
    if (picked) {
      setConfig((prev) => ({ ...prev, output_dir: picked }));
    }
  };

  const handleGenerate = useCallback(async () => {
    if (generating) return;
    if (!window.terraforge) {
      setLogs(['Запустите приложение в Electron для доступа к движку Rust geo-core.']);
      setGenError('Electron IPC недоступен в браузерном режиме.');
      setModalOpen(true);
      return;
    }
    setGenerating(true);
    setModalOpen(true);
    setGenError(null);
    setProgressPct(2);
    setProgressStage('init');
    setLogs(['Запуск движка Rust geo-core...']);
    try {
      const res = await window.terraforge.generateWorld(config);
      const enriched: GenerationResult = {
        ...res,
        world_name: config.world_name,
        mc_version: config.mc_version,
        created_at: Date.now(),
      };
      setResult(enriched);
      setRecentWorlds((prev) => {
        const filtered = prev.filter((item) => item.world_dir !== enriched.world_dir);
        return [enriched, ...filtered].slice(0, 8);
      });
      setProgressPct(100);
      setProgressStage('done');
      setLogs((prev) => [
        ...prev,
        `Готово за ${(res.elapsed_ms / 1000).toFixed(2)}s — ${res.blocks.toLocaleString()} блоков, ${res.chunks} чанков.`,
      ]);
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      setGenError(msg);
      setLogs((prev) => [...prev, `ERROR: ${msg}`]);
    } finally {
      setGenerating(false);
    }
  }, [config, generating]);

  // Global keyboard shortcuts: Ctrl+G (Generate), Ctrl+1..5 (Switch Tabs)
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (!(e.ctrlKey || e.metaKey)) return;
      const k = e.key.toLowerCase();
      if (k === 'g') {
        e.preventDefault();
        handleGenerate();
      } else if (k === '1') {
        e.preventDefault();
        setActiveTab('map');
      } else if (k === '2') {
        e.preventDefault();
        setActiveTab('settings');
      } else if (k === '3') {
        e.preventDefault();
        setActiveTab('blocks');
      } else if (k === '4') {
        e.preventDefault();
        setActiveTab('presets');
      } else if (k === '5') {
        e.preventDefault();
        setActiveTab('preview');
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [handleGenerate]);

  const handleCancel = async () => {
    await window.terraforge?.cancelGeneration();
    setGenerating(false);
    setModalOpen(false);
  };

  return (
    <div className="relative h-screen w-screen overflow-hidden flex flex-col bg-primary text-ink-primary">
      <AmbientCanvas />

      <TitleBar
        theme={theme}
        onThemeChange={setTheme}
        rustReady={rustReady}
        appVersion={appVersion}
        updater={updater}
        onCheckUpdate={() => window.terraforge?.checkForUpdates()}
        onDownloadUpdate={() => window.terraforge?.downloadUpdate()}
        onInstallUpdate={() => window.terraforge?.installUpdate()}
      />

      <div className="relative z-10 flex-1 min-h-0 flex overflow-hidden">
        <Sidebar
          activeTab={activeTab}
          onSelectTab={setActiveTab}
          collapsed={sidebarCollapsed}
          onToggleCollapse={() => setSidebarCollapsed((c) => !c)}
          estimatedWidth={est.width}
          estimatedLength={est.length}
          estimatedChunks={est.chunks}
          areaKm2={est.areaKm2}
          scaleMetersPerBlock={config.scale_meters_per_block}
          mcVersion={config.mc_version}
          generationMode={config.generation_mode ?? 'full'}
          postWarEnabled={config.post_war.enabled}
          excludedBlocksCount={config.palette.excluded_blocks.length}
          hasPreview={Boolean(result)}
          onGenerate={handleGenerate}
          generating={generating}
        />

        <main className="flex-1 min-w-0 min-h-0 p-4 overflow-hidden">
          {activeTab === 'map' && (
            <MapView
              bbox={config.bbox}
              clipPolygon={config.clip_polygon ?? null}
              onSelectionChange={(bbox, clip_polygon) =>
                setConfig((prev) => ({ ...prev, bbox, clip_polygon }))
              }
              scaleMetersPerBlock={config.scale_meters_per_block}
              onScaleChange={(scale_meters_per_block) =>
                setConfig((prev) => ({ ...prev, scale_meters_per_block }))
              }
              generationMode={config.generation_mode ?? 'full'}
              onGenerationModeChange={(generation_mode) =>
                setConfig((prev) => ({ ...prev, generation_mode }))
              }
              postWarEnabled={config.post_war.enabled}
              onTogglePostWar={() =>
                setConfig((prev) => ({
                  ...prev,
                  post_war: { ...prev.post_war, enabled: !prev.post_war.enabled },
                }))
              }
              worldName={config.world_name}
              onWorldNameChange={(world_name) => setConfig((prev) => ({ ...prev, world_name }))}
              layer={mapLayer}
              onLayerChange={setMapLayer}
              mapView={mapView}
              onMapViewChange={setMapView}
              selectionMode={selectionMode}
              onSelectionModeChange={setSelectionMode}
              onQuickSaveLocation={() =>
                handleSaveLocation(
                  config.world_name || 'Сохранённая локация',
                  config.clip_polygon ? 'Вырез по фигуре / району' : 'Прямоугольная область',
                  config.clip_polygon ? 'DISTRICT' : 'CUSTOM',
                )
              }
            />
          )}
          {activeTab === 'settings' && (
            <SettingsView
              config={config}
              onChange={setConfig}
              onPickFolder={handlePickFolder}
            />
          )}
          {activeTab === 'blocks' && (
            <BlocksView
              excludedBlocks={config.palette.excluded_blocks}
              onChange={(excluded_blocks) =>
                setConfig((prev) => ({
                  ...prev,
                  palette: { ...prev.palette, excluded_blocks },
                }))
              }
            />
          )}
          {activeTab === 'presets' && (
            <PresetsView
              currentConfig={config}
              savedLocations={savedLocations}
              onApplyBuiltIn={handleApplyBuiltIn}
              onApplySaved={handleApplySaved}
              onSaveCurrent={handleSaveLocation}
              onDeleteSaved={handleDeleteSaved}
            />
          )}
          {activeTab === 'preview' && (
            <PreviewView
              result={result}
              recentWorlds={recentWorlds}
              onSelectRecent={(w) => setResult(w)}
              onGenerate={handleGenerate}
            />
          )}
        </main>
      </div>

      <ExportModal
        open={modalOpen}
        percent={progressPct}
        stage={progressStage}
        logs={logs}
        error={genError}
        done={!generating && !genError && Boolean(result)}
        worldDir={result?.world_dir ?? null}
        onCancel={handleCancel}
        onClose={() => {
          setModalOpen(false);
          if (result && !genError) setActiveTab('preview');
        }}
      />
    </div>
  );
};

export default App;
