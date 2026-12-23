import React, { useEffect, useState } from 'react';
import { FolderOpen, Box, Clock, Building2, Route, Droplets, Trees, AlertTriangle } from 'lucide-react';
import { GenerationResult } from '../types';
import { InteractiveGlassCard } from './InteractiveGlassCard';
import { RollingNumber } from './RollingNumber';

interface PreviewViewProps {
  result: GenerationResult | null;
  onGenerate: () => void;
}

export const PreviewView: React.FC<PreviewViewProps> = ({ result, onGenerate }) => {
  const [imgSrc, setImgSrc] = useState<string | null>(null);

  useEffect(() => {
    if (!result?.preview_path) {
      setImgSrc(null);
      return;
    }
    window.terraforge?.readImageDataUrl(result.preview_path).then((url) => {
      setImgSrc(url);
    });
  }, [result]);

  if (!result) {
    return (
      <div className="h-full flex items-center justify-center">
        <InteractiveGlassCard className="p-10 max-w-md text-center space-y-4">
          <div className="w-12 h-12 rounded-2xl bg-tertiary/80 border border-[var(--color-border-primary)] flex items-center justify-center mx-auto text-ink-secondary">
            <Box size={22} />
          </div>
          <div className="space-y-1">
            <h3 className="font-display font-semibold text-lg text-ink-primary">
              Пока нет сгенерированного мира
            </h3>
            <p className="text-[13px] text-ink-muted">
              Выберите участок на карте и нажмите «Создать мир», чтобы увидеть затенённое превью Minecraft-карты и статистику.
            </p>
          </div>
          <button
            type="button"
            onClick={onGenerate}
            className="btn-primary h-10 px-5 rounded-xl text-[13px] font-medium"
          >
            Создать мир сейчас
          </button>
        </InteractiveGlassCard>
      </div>
    );
  }

  return (
    <div className="h-full flex flex-col gap-4 overflow-y-auto pr-1 pb-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="font-display text-xl font-semibold text-ink-primary">
            Готовый мир Minecraft
          </h2>
          <p className="font-mono text-[11px] text-ink-muted mt-0.5 truncate max-w-xl">
            {result.world_dir}
          </p>
        </div>
        <button
          type="button"
          onClick={() => window.terraforge?.openPath(result.world_dir)}
          className="btn-primary h-10 px-4 rounded-xl flex items-center gap-2 text-[13px] font-medium"
        >
          <FolderOpen size={15} />
          <span>Открыть папку мира</span>
        </button>
      </div>

      {/* KPI counters with RollingNumber */}
      <div className="grid grid-cols-2 sm:grid-cols-4 gap-3">
        <InteractiveGlassCard className="p-4">
          <div className="text-[11px] text-ink-muted mb-1 flex items-center gap-1.5">
            <Box size={12} /> Блоков поставлено
          </div>
          <RollingNumber
            value={result.blocks}
            groupThousands
            className="text-xl font-semibold text-ink-primary"
          />
        </InteractiveGlassCard>
        <InteractiveGlassCard className="p-4">
          <div className="text-[11px] text-ink-muted mb-1 flex items-center gap-1.5">
            <Building2 size={12} /> Зданий
          </div>
          <RollingNumber
            value={result.buildings}
            groupThousands
            className="text-xl font-semibold text-ink-primary"
          />
        </InteractiveGlassCard>
        <InteractiveGlassCard className="p-4">
          <div className="text-[11px] text-ink-muted mb-1 flex items-center gap-1.5">
            <Route size={12} /> Дорог / ж/д
          </div>
          <RollingNumber
            value={result.roads + result.railways}
            groupThousands
            className="text-xl font-semibold text-ink-primary"
          />
        </InteractiveGlassCard>
        <InteractiveGlassCard className="p-4">
          <div className="text-[11px] text-ink-muted mb-1 flex items-center gap-1.5">
            <Clock size={12} /> Время генерации
          </div>
          <RollingNumber
            value={result.elapsed_ms / 1000}
            decimals={2}
            suffix="s"
            className="text-xl font-semibold text-ink-primary"
          />
        </InteractiveGlassCard>
      </div>

      {/* Shaded preview image */}
      <InteractiveGlassCard className="p-3 flex-1 min-h-[320px] flex flex-col">
        <div className="flex items-center justify-between px-2 pb-2 text-[11px] font-mono text-ink-muted">
          <span>
            TOP-DOWN HILLSHADE PREVIEW · {result.width}×{result.length} blocks · {result.chunks} chunks
          </span>
          <span className="flex items-center gap-3">
            {Boolean(result.signs_placed) && (
              <span title="Табличек с названиями и номерами домов">
                🪧 {result.signs_placed}
              </span>
            )}
            <span className="flex items-center gap-1">
              <Droplets size={11} /> {result.water_bodies}
            </span>
            <span className="flex items-center gap-1">
              <Trees size={11} /> {result.trees_nodes}
            </span>
          </span>
        </div>
        <div className="flex-1 rounded-xl overflow-hidden bg-tertiary/60 flex items-center justify-center">
          {imgSrc ? (
            <img
              src={imgSrc}
              alt="Minecraft World Preview"
              className="max-h-[520px] w-full object-contain"
              style={{ imageRendering: 'pixelated' }}
            />
          ) : (
            <div className="text-[12px] font-mono text-ink-muted">Загрузка превью...</div>
          )}
        </div>
      </InteractiveGlassCard>

      {result.warnings && result.warnings.length > 0 && (
        <div className="rounded-xl p-3.5 border border-amber-500/25 bg-amber-500/10 text-[12px] text-amber-600 dark:text-amber-400 space-y-2">
          <div className="flex items-center justify-between gap-2">
            <div className="font-medium flex items-center gap-1.5">
              <AlertTriangle size={14} /> Замечания при загрузке данных
            </div>
            <button
              type="button"
              onClick={onGenerate}
              className="px-2.5 py-1 rounded-lg text-[11px] font-medium border border-amber-500/35 hover:bg-amber-500/20 transition-colors"
            >
              Повторить генерацию
            </button>
          </div>
          {result.warnings.map((w, i) => (
            <div key={i} className="font-mono text-[11px] opacity-90 break-words">
              • {w}
            </div>
          ))}
        </div>
      )}
    </div>
  );
};
