import React, { useEffect, useMemo, useState } from 'react';
import {
  GenerationConfig,
  GenerationResult,
  NavTab,
  ThemeMode,
  UpdaterEvent,
} from './types';
import { DEFAULT_CONFIG, LandmarkPreset, estimateAreaBlocks } from './lib/presets';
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
  const [theme, setTheme] = useState<ThemeMode>('system');
  const [activeTab, setActiveTab] = useState<NavTab>('map');
  const [sidebarCollapsed, setSidebarCollapsed] = useState(false);
  const [config, setConfig] = useState<GenerationConfig>(DEFAULT_CONFIG);
  const [rustReady, setRustReady] = useState(false);

  const [generating, setGenerating] = useState(false);
  const [modalOpen, setModalOpen] = useState(false);
  const [progressPct, setProgressPct] = useState(0);
  const [progressStage, setProgressStage] = useState('init');
  const [logs, setLogs] = useState<string[]>([]);
  const [genError, setGenError] = useState<string | null>(null);
  const [result, setResult] = useState<GenerationResult | null>(null);
  const [updater, setUpdater] = useState<UpdaterEvent>({ status: 'idle' });

  useEffect(() => {
    applyTheme(theme);
    return subscribeSystemTheme(theme);
  }, [theme]);

  useEffect(() => {
    window.terraforge?.getAppInfo().then((info) => {
      setRustReady(info.rustBinaryExists);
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
          setLogs((prev) => [...prev.slice(-80), `[${ev.stage}] ${ev.message}`]);
        }
      } else if (ev.type === 'log' && ev.message) {
        setLogs((prev) => [...prev.slice(-80), ev.message!]);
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

  const handleApplyPreset = (preset: LandmarkPreset) => {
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
    setActiveTab('map');
  };

  const handlePickFolder = async () => {
    const picked = await window.terraforge?.pickFolder(config.output_dir);
    if (picked) {
      setConfig((prev) => ({ ...prev, output_dir: picked }));
    }
  };

  const handleGenerate = async () => {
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
      setResult(res);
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
  };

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
              worldName={config.world_name}
              onWorldNameChange={(world_name) => setConfig((prev) => ({ ...prev, world_name }))}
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
          {activeTab === 'presets' && <PresetsView onApply={handleApplyPreset} />}
          {activeTab === 'preview' && (
            <PreviewView result={result} onGenerate={handleGenerate} />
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
