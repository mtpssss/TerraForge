import React, { useEffect, useRef, useState } from 'react';
import {
  FolderOpen,
  Box,
  Clock,
  Building2,
  Route,
  Droplets,
  Trees,
  AlertTriangle,
  ZoomIn,
  ZoomOut,
  RotateCcw,
  Copy,
  Check,
  MapPin,
  Navigation,
  History,
  Mountain,
} from 'lucide-react';
import { GenerationResult, WorldLandmark } from '../types';
import { InteractiveGlassCard } from './InteractiveGlassCard';
import { RollingNumber } from './RollingNumber';

interface PreviewViewProps {
  result: GenerationResult | null;
  recentWorlds: GenerationResult[];
  onSelectRecent: (world: GenerationResult) => void;
  onGenerate: () => void;
}

export const PreviewView: React.FC<PreviewViewProps> = ({
  result,
  recentWorlds,
  onSelectRecent,
  onGenerate,
}) => {
  const [imgSrc, setImgSrc] = useState<string | null>(null);
  const [zoom, setZoom] = useState(1);
  const [pan, setPan] = useState({ x: 0, y: 0 });
  const [dragging, setDragging] = useState(false);
  const dragOriginRef = useRef<{ mx: number; my: number; px: number; py: number } | null>(null);
  const movedDuringDragRef = useRef(false);
  const imgRef = useRef<HTMLImageElement | null>(null);

  const [hoverBlock, setHoverBlock] = useState<{ x: number; z: number } | null>(null);
  const [copiedCmd, setCopiedCmd] = useState<string | null>(null);
  const [activeLandmark, setActiveLandmark] = useState<WorldLandmark | null>(null);

  useEffect(() => {
    setZoom(1);
    setPan({ x: 0, y: 0 });
    setActiveLandmark(null);
    if (!result?.preview_path) {
      setImgSrc(null);
      return;
    }
    window.terraforge?.readImageDataUrl(result.preview_path).then((url) => {
      setImgSrc(url);
    });
  }, [result]);

  const copyTeleport = (x: number, y: number | string, z: number, label?: string) => {
    const cmd = `/tp @s ${x} ${y} ${z}`;
    navigator.clipboard?.writeText(cmd).catch(() => {});
    setCopiedCmd(label ? `${label}: ${cmd}` : cmd);
    window.setTimeout(() => setCopiedCmd(null), 1800);
  };

  if (!result) {
    return (
      <div className="h-full flex flex-col items-center justify-center gap-4">
        <InteractiveGlassCard className="p-10 max-w-md text-center space-y-4">
          <div className="w-12 h-12 rounded-2xl bg-tertiary/80 border border-[var(--color-border-primary)] flex items-center justify-center mx-auto text-ink-secondary">
            <Box size={22} />
          </div>
          <div className="space-y-1">
            <h3 className="font-display font-semibold text-lg text-ink-primary">
              Пока нет сгенерированного мира
            </h3>
            <p className="text-[13px] text-ink-muted">
              Выберите участок на карте и нажмите «Создать мир» (Ctrl+G), чтобы открыть интерактивный инспектор карты, координаты /tp и статистику.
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

        {recentWorlds.length > 0 && (
          <InteractiveGlassCard className="p-4 max-w-md w-full space-y-2.5">
            <div className="text-[11px] font-mono uppercase tracking-wider text-ink-muted flex items-center gap-1.5">
              <History size={12} /> Недавние миры
            </div>
            <div className="space-y-1.5">
              {recentWorlds.slice(0, 4).map((rw, idx) => (
                <button
                  key={`${rw.world_dir}-${idx}`}
                  type="button"
                  onClick={() => onSelectRecent(rw)}
                  className="w-full px-3 py-2 rounded-xl bg-tertiary/55 hover:bg-tertiary border border-[var(--color-border-primary)] flex items-center justify-between text-left transition-colors"
                >
                  <div className="min-w-0">
                    <div className="text-[12px] font-medium text-ink-primary truncate">
                      {rw.world_name || rw.world_dir.split(/[\\/]/).pop() || 'Мир Minecraft'}
                    </div>
                    <div className="font-mono text-[10px] text-ink-muted tabular-nums">
                      {rw.width}×{rw.length} бл. · {rw.buildings} зд.
                    </div>
                  </div>
                  <span className="font-mono text-[10px] text-ink-secondary shrink-0">Открыть →</span>
                </button>
              ))}
            </div>
          </InteractiveGlassCard>
        )}
      </div>
    );
  }

  const computeBlockFromPointer = (clientX: number, clientY: number) => {
    const el = imgRef.current;
    if (!el) return null;
    const rect = el.getBoundingClientRect();
    if (rect.width <= 1 || rect.height <= 1) return null;
    const u = (clientX - rect.left) / rect.width;
    const v = (clientY - rect.top) / rect.height;
    if (u < 0 || u > 1 || v < 0 || v > 1) return null;
    const bx = Math.min(result.width - 1, Math.max(0, Math.floor(u * result.width)));
    const bz = Math.min(result.length - 1, Math.max(0, Math.floor(v * result.length)));
    return { x: bx, z: bz };
  };

  const spawn = result.spawn ?? [Math.floor(result.width / 2), 70, Math.floor(result.length / 2)];
  const landmarks = result.landmarks ?? [];

  return (
    <div className="h-full flex flex-col gap-3.5 overflow-y-auto pr-1 pb-4">
      {/* Header + Folder CTA */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="min-w-0">
          <div className="flex items-center gap-2">
            <h2 className="font-display text-xl font-semibold text-ink-primary truncate">
              {result.world_name || result.world_dir.split(/[\\/]/).pop() || 'Готовый мир Minecraft'}
            </h2>
            {result.mc_version && (
              <span className="px-2 py-0.5 rounded-md bg-tertiary font-mono text-[10px] text-ink-secondary">
                MC {result.mc_version}
              </span>
            )}
          </div>
          <p className="font-mono text-[11px] text-ink-muted mt-0.5 truncate max-w-2xl">
            {result.world_dir}
          </p>
        </div>

        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={() => copyTeleport(spawn[0], spawn[1], spawn[2], 'Спавн')}
            className="h-10 px-3.5 rounded-xl glass flex items-center gap-2 text-[12px] font-mono text-ink-primary hover:border-[var(--glass-border-hover)] active:scale-[0.98]"
            title="Скопировать команду телепортации на точку спавна"
          >
            <Navigation size={13} />
            <span className="tabular-nums">
              /tp {spawn[0]} {spawn[1]} {spawn[2]}
            </span>
          </button>
          <button
            type="button"
            onClick={() => window.terraforge?.openPath(result.world_dir)}
            className="btn-primary h-10 px-4 rounded-xl flex items-center gap-2 text-[13px] font-medium"
          >
            <FolderOpen size={15} />
            <span>Открыть папку мира</span>
          </button>
        </div>
      </div>

      {/* KPI counters with RollingNumber */}
      <div className="grid grid-cols-2 sm:grid-cols-4 gap-3">
        <InteractiveGlassCard className="p-3.5">
          <div className="text-[11px] text-ink-muted mb-1 flex items-center gap-1.5">
            <Box size={12} /> Блоков поставлено
          </div>
          <RollingNumber
            value={result.blocks}
            groupThousands
            className="text-xl font-semibold text-ink-primary"
          />
        </InteractiveGlassCard>
        <InteractiveGlassCard className="p-3.5">
          <div className="text-[11px] text-ink-muted mb-1 flex items-center gap-1.5">
            <Building2 size={12} /> Зданий и адресов
          </div>
          <div className="flex items-baseline gap-2">
            <RollingNumber
              value={result.buildings}
              groupThousands
              className="text-xl font-semibold text-ink-primary"
            />
            {Boolean(result.signs_placed) && (
              <span className="font-mono text-[11px] text-ink-muted tabular-nums">
                · {result.signs_placed} табл.
              </span>
            )}
          </div>
        </InteractiveGlassCard>
        <InteractiveGlassCard className="p-3.5">
          <div className="text-[11px] text-ink-muted mb-1 flex items-center gap-1.5">
            <Route size={12} /> Дорог и ж/д путей
          </div>
          <div className="flex items-baseline gap-2">
            <RollingNumber
              value={result.roads + result.railways}
              groupThousands
              className="text-xl font-semibold text-ink-primary"
            />
            {result.elevation_range && (
              <span className="font-mono text-[11px] text-ink-muted tabular-nums flex items-center gap-0.5">
                <Mountain size={10} /> {result.elevation_range[0]}..{result.elevation_range[1]}Y
              </span>
            )}
          </div>
        </InteractiveGlassCard>
        <InteractiveGlassCard className="p-3.5">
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

      {/* Main Split: Interactive Zoom/Pan Hillshade Inspector + Real-World Teleport Landmarks */}
      <div className="grid grid-cols-1 xl:grid-cols-12 gap-3.5 flex-1 min-h-[380px]">
        <InteractiveGlassCard className="xl:col-span-8 p-3 flex flex-col min-h-[360px]">
          <div className="flex flex-wrap items-center justify-between gap-2 px-2 pb-2 text-[11px] font-mono text-ink-muted">
            <span>
              ИНСПЕКТОР КАРТЫ · {result.width}×{result.length} бл. · {result.chunks} чанков (клик = копировать /tp)
            </span>
            <div className="flex items-center gap-2">
              <span className="flex items-center gap-1">
                <Droplets size={11} /> {result.water_bodies}
              </span>
              <span className="flex items-center gap-1">
                <Trees size={11} /> {result.trees_nodes}
              </span>
              <div className="flex items-center gap-1 pl-2 border-l border-[var(--color-border-primary)]">
                <button
                  type="button"
                  onClick={() => setZoom((z) => Math.max(1, Number((z - 0.5).toFixed(2))))}
                  className="w-6 h-6 rounded-md bg-tertiary/70 hover:bg-tertiary flex items-center justify-center text-ink-primary"
                  title="Отдалить"
                >
                  <ZoomOut size={12} />
                </button>
                <span className="px-1.5 tabular-nums text-ink-primary">{zoom.toFixed(1)}×</span>
                <button
                  type="button"
                  onClick={() => setZoom((z) => Math.min(8, Number((z + 0.5).toFixed(2))))}
                  className="w-6 h-6 rounded-md bg-tertiary/70 hover:bg-tertiary flex items-center justify-center text-ink-primary"
                  title="Приблизить"
                >
                  <ZoomIn size={12} />
                </button>
                {(zoom !== 1 || pan.x !== 0 || pan.y !== 0) && (
                  <button
                    type="button"
                    onClick={() => {
                      setZoom(1);
                      setPan({ x: 0, y: 0 });
                    }}
                    className="w-6 h-6 rounded-md bg-tertiary/70 hover:bg-tertiary flex items-center justify-center text-ink-primary"
                    title="Сбросить вид"
                  >
                    <RotateCcw size={11} />
                  </button>
                )}
              </div>
            </div>
          </div>

          <div
            className={`relative flex-1 rounded-xl overflow-hidden bg-tertiary/60 flex items-center justify-center select-none ${
              dragging ? 'cursor-grabbing' : 'cursor-crosshair'
            }`}
            onWheel={(e) => {
              e.preventDefault();
              const delta = e.deltaY < 0 ? 0.35 : -0.35;
              setZoom((z) => Math.min(8, Math.max(1, Number((z + delta).toFixed(2)))));
            }}
            onPointerDown={(e) => {
              e.currentTarget.setPointerCapture(e.pointerId);
              setDragging(true);
              movedDuringDragRef.current = false;
              dragOriginRef.current = { mx: e.clientX, my: e.clientY, px: pan.x, py: pan.y };
            }}
            onPointerMove={(e) => {
              const pt = computeBlockFromPointer(e.clientX, e.clientY);
              setHoverBlock(pt);
              if (dragging && dragOriginRef.current) {
                const dx = e.clientX - dragOriginRef.current.mx;
                const dy = e.clientY - dragOriginRef.current.my;
                if (Math.abs(dx) > 3 || Math.abs(dy) > 3) {
                  movedDuringDragRef.current = true;
                }
                setPan({ x: dragOriginRef.current.px + dx, y: dragOriginRef.current.py + dy });
              }
            }}
            onPointerUp={(e) => {
              setDragging(false);
              const wasDrag = movedDuringDragRef.current;
              dragOriginRef.current = null;
              if (!wasDrag) {
                const pt = computeBlockFromPointer(e.clientX, e.clientY);
                if (pt) {
                  copyTeleport(pt.x, spawn[1], pt.z);
                }
              }
            }}
            onPointerLeave={() => setHoverBlock(null)}
          >
            {imgSrc ? (
              <div
                className="relative inline-block"
                style={{
                  transform: `translate3d(${pan.x}px, ${pan.y}px, 0) scale(${zoom})`,
                  transformOrigin: 'center center',
                }}
              >
                <img
                  ref={imgRef}
                  src={imgSrc}
                  alt="Minecraft World Preview"
                  draggable={false}
                  className="max-h-[480px] max-w-full object-contain block"
                  style={{ imageRendering: 'pixelated' }}
                />
                {/* Spawn marker pin */}
                <div
                  title={`Спавн (${spawn[0]}, ${spawn[1]}, ${spawn[2]})`}
                  style={{
                    left: `${(spawn[0] / Math.max(1, result.width)) * 100}%`,
                    top: `${(spawn[2] / Math.max(1, result.length)) * 100}%`,
                  }}
                  className="absolute -translate-x-1/2 -translate-y-1/2 w-3 h-3 rounded-full bg-white border-2 border-black shadow-md pointer-events-none"
                />
                {/* Selected landmark marker pin */}
                {activeLandmark && (
                  <div
                    style={{
                      left: `${(activeLandmark.x / Math.max(1, result.width)) * 100}%`,
                      top: `${(activeLandmark.z / Math.max(1, result.length)) * 100}%`,
                    }}
                    className="absolute -translate-x-1/2 -translate-y-1/2 w-4 h-4 rounded-full border-2 border-white bg-black/80 shadow-lg animate-pulse pointer-events-none"
                  />
                )}
              </div>
            ) : (
              <div className="text-[12px] font-mono text-ink-muted">Загрузка превью...</div>
            )}

            {/* Live Minecraft X/Z hover coordinates pill */}
            {hoverBlock && (
              <div className="absolute bottom-2.5 left-2.5 px-2.5 py-1 rounded-lg glass-strong font-mono text-[11px] text-ink-primary tabular-nums pointer-events-none">
                MC X: {hoverBlock.x} · Z: {hoverBlock.z} (клик = /tp)
              </div>
            )}

            {/* Copied /tp command toast */}
            {copiedCmd && (
              <div className="absolute top-2.5 right-2.5 px-3 py-1.5 rounded-xl bg-accent text-ink-inverse font-mono text-[11px] shadow-lg flex items-center gap-1.5 pointer-events-none">
                <Check size={12} />
                <span>Скопировано: {copiedCmd}</span>
              </div>
            )}
          </div>
        </InteractiveGlassCard>

        {/* Right column: Real-world landmarks /tp list + Recent generated worlds */}
        <div className="xl:col-span-4 flex flex-col gap-3.5">
          <InteractiveGlassCard className="p-4 flex-1 flex flex-col gap-2.5 min-h-[200px]">
            <div className="flex items-center justify-between">
              <div className="text-[12px] font-semibold text-ink-primary flex items-center gap-1.5">
                <MapPin size={14} /> Объекты на карте (/tp)
              </div>
              <span className="font-mono text-[10px] text-ink-muted tabular-nums">
                {landmarks.length + 1} точек
              </span>
            </div>

            <div className="flex-1 overflow-y-auto space-y-1.5 pr-0.5 max-h-[280px]">
              <button
                type="button"
                onClick={() => {
                  setActiveLandmark(null);
                  copyTeleport(spawn[0], spawn[1], spawn[2], 'Спавн');
                }}
                className="w-full px-3 py-2 rounded-xl bg-tertiary/65 hover:bg-tertiary border border-[var(--color-border-primary)] flex items-center justify-between gap-2 text-left transition-colors"
              >
                <div className="min-w-0">
                  <div className="text-[12px] font-medium text-ink-primary truncate">
                    Точка спавна игрока
                  </div>
                  <div className="font-mono text-[10px] text-ink-muted tabular-nums">
                    X {spawn[0]} · Y {spawn[1]} · Z {spawn[2]}
                  </div>
                </div>
                <Copy size={12} className="text-ink-muted shrink-0" />
              </button>

              {landmarks.map((lm, i) => {
                const isSelected =
                  activeLandmark?.x === lm.x &&
                  activeLandmark?.z === lm.z &&
                  activeLandmark?.name === lm.name;
                return (
                  <button
                    key={`${lm.name}-${i}`}
                    type="button"
                    onMouseEnter={() => setActiveLandmark(lm)}
                    onClick={() => {
                      setActiveLandmark(lm);
                      copyTeleport(lm.x, lm.y, lm.z, lm.name);
                    }}
                    className={`w-full px-3 py-2 rounded-xl border flex items-center justify-between gap-2 text-left transition-colors ${
                      isSelected
                        ? 'bg-accent text-ink-inverse border-accent'
                        : 'bg-tertiary/45 hover:bg-tertiary/80 border-[var(--color-border-primary)] text-ink-primary'
                    }`}
                  >
                    <div className="min-w-0">
                      <div className="text-[12px] font-medium truncate">{lm.name}</div>
                      <div
                        className={`font-mono text-[10px] tabular-nums truncate ${
                          isSelected ? 'opacity-80' : 'text-ink-muted'
                        }`}
                      >
                        {lm.kind} · {lm.x} {lm.y} {lm.z}
                      </div>
                    </div>
                    <Copy size={12} className="shrink-0 opacity-70" />
                  </button>
                );
              })}

              {landmarks.length === 0 && (
                <div className="text-[11px] text-ink-muted py-4 text-center">
                  Кликните в любое место на превью слева, чтобы скопировать команду /tp к нужному кварталу.
                </div>
              )}
            </div>
          </InteractiveGlassCard>

          {recentWorlds.length > 1 && (
            <InteractiveGlassCard className="p-3.5 space-y-2">
              <div className="text-[11px] font-mono uppercase tracking-wider text-ink-muted flex items-center gap-1.5">
                <History size={12} /> История генераций ({recentWorlds.length})
              </div>
              <div className="space-y-1 max-h-[140px] overflow-y-auto pr-0.5">
                {recentWorlds.map((rw, idx) => {
                  const active = rw.world_dir === result.world_dir && rw.elapsed_ms === result.elapsed_ms;
                  return (
                    <button
                      key={`${rw.world_dir}-${idx}`}
                      type="button"
                      onClick={() => onSelectRecent(rw)}
                      className={`w-full px-2.5 py-1.5 rounded-lg text-left flex items-center justify-between gap-2 text-[11px] transition-colors ${
                        active
                          ? 'bg-accent text-ink-inverse font-medium'
                          : 'hover:bg-tertiary/70 text-ink-secondary'
                      }`}
                    >
                      <span className="truncate">
                        {rw.world_name || rw.world_dir.split(/[\\/]/).pop() || 'World'}
                      </span>
                      <span className="font-mono text-[10px] tabular-nums shrink-0 opacity-75">
                        {rw.width}×{rw.length}
                      </span>
                    </button>
                  );
                })}
              </div>
            </InteractiveGlassCard>
          )}
        </div>
      </div>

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
