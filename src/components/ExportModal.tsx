import React, { useEffect, useState } from 'react';
import { AnimatePresence, motion } from 'framer-motion';
import {
  Loader2,
  CheckCircle2,
  AlertCircle,
  FolderOpen,
  Eye,
  Check,
  Clock,
} from 'lucide-react';
import { RollingNumber } from './RollingNumber';

interface ExportModalProps {
  open: boolean;
  percent: number;
  stage: string;
  logs: string[];
  error: string | null;
  done: boolean;
  worldDir?: string | null;
  onCancel: () => void;
  onClose: () => void;
}

const PIPELINE_STEPS: { id: string; label: string; minPct: number }[] = [
  { id: 'dem', label: 'Рельеф DEM', minPct: 12 },
  { id: 'satellite', label: 'Спутник RGB', minPct: 30 },
  { id: 'osm', label: 'OSM Вектор', minPct: 44 },
  { id: 'terrain', label: 'Геология и вода', minPct: 62 },
  { id: 'roads', label: 'Дороги и ж/д', minPct: 74 },
  { id: 'buildings', label: 'Архитектура', minPct: 78 },
  { id: 'vegetation', label: 'Флора и детали', minPct: 86 },
  { id: 'anvil', label: 'Anvil .mca', minPct: 95 },
];

export const ExportModal: React.FC<ExportModalProps> = ({
  open,
  percent,
  stage,
  logs,
  error,
  done,
  worldDir,
  onCancel,
  onClose,
}) => {
  const [elapsedSec, setElapsedSec] = useState(0);

  useEffect(() => {
    if (!open) {
      setElapsedSec(0);
      return;
    }
    if (done || error) return;
    const t0 = performance.now();
    const id = window.setInterval(() => {
      setElapsedSec((performance.now() - t0) / 1000);
    }, 120);
    return () => window.clearInterval(id);
  }, [open, done, error]);

  return (
    <AnimatePresence>
      {open && (
        <motion.div
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0 }}
          className="fixed inset-0 z-50 flex items-center justify-center bg-black/55 backdrop-blur-md p-6"
        >
          <motion.div
            initial={{ scale: 0.95, opacity: 0, y: 8 }}
            animate={{ scale: 1, opacity: 1, y: 0 }}
            exit={{ scale: 0.95, opacity: 0, y: 8 }}
            transition={{ duration: 0.18 }}
            className="w-full max-w-xl glass-strong rounded-2xl p-6 space-y-4 shadow-2xl"
          >
            <div className="flex items-start justify-between gap-3">
              <div className="flex items-center gap-3">
                {error ? (
                  <AlertCircle className="text-rose-500 shrink-0" size={22} />
                ) : done ? (
                  <CheckCircle2 className="text-emerald-500 shrink-0" size={22} />
                ) : (
                  <Loader2 className="animate-spin text-ink-primary shrink-0" size={22} />
                )}
                <div>
                  <h3 className="font-display font-semibold text-[16px] text-ink-primary">
                    {error
                      ? 'Ошибка генерации'
                      : done
                      ? 'Мир успешно создан'
                      : 'Генерация Minecraft-мира'}
                  </h3>
                  <div className="flex items-center gap-2 font-mono text-[11px] uppercase tracking-wider text-ink-muted">
                    <span>{stage}</span>
                    <span>·</span>
                    <span className="flex items-center gap-1 tabular-nums">
                      <Clock size={11} />
                      {elapsedSec.toFixed(1)}s
                    </span>
                  </div>
                </div>
              </div>
              <div className="text-right">
                <RollingNumber
                  value={error ? percent : done ? 100 : percent}
                  decimals={0}
                  suffix="%"
                  className="text-2xl font-semibold text-ink-primary"
                />
              </div>
            </div>

            <div className="w-full h-2 rounded-full bg-tertiary overflow-hidden border border-[var(--color-border-primary)]">
              <motion.div
                animate={{ width: `${done ? 100 : Math.max(2, percent)}%` }}
                transition={{ ease: 'easeOut', duration: 0.2 }}
                className={`h-full rounded-full ${error ? 'bg-rose-500' : 'bg-accent'}`}
              />
            </div>

            {/* 8-Stage visual pipeline stepper */}
            <div className="grid grid-cols-2 sm:grid-cols-4 gap-1.5">
              {PIPELINE_STEPS.map((st, idx) => {
                const nextMin = PIPELINE_STEPS[idx + 1]?.minPct ?? 100;
                const isDone = done || percent >= nextMin;
                const isActive = !done && !error && (stage === st.id || (percent >= st.minPct && percent < nextMin));
                return (
                  <div
                    key={st.id}
                    className={`px-2.5 py-1.5 rounded-lg border text-[10.5px] font-mono flex items-center gap-1.5 transition-colors ${
                      isActive
                        ? 'bg-accent text-ink-inverse border-accent'
                        : isDone
                        ? 'bg-tertiary/75 border-[var(--color-border-secondary)] text-ink-primary'
                        : 'bg-tertiary/30 border-[var(--color-border-primary)] text-ink-muted opacity-70'
                    }`}
                  >
                    {isDone ? (
                      <Check size={11} className="shrink-0" />
                    ) : isActive ? (
                      <Loader2 size={11} className="animate-spin shrink-0" />
                    ) : (
                      <span className="w-2.5 h-2.5 rounded-full border border-current opacity-40 shrink-0" />
                    )}
                    <span className="truncate">{st.label}</span>
                  </div>
                );
              })}
            </div>

            <div className="h-36 rounded-xl bg-primary/80 border border-[var(--color-border-primary)] p-3 overflow-y-auto font-mono text-[11px] text-ink-secondary space-y-1">
              {logs.map((line, i) => (
                <div key={i} className="leading-snug break-words">
                  {line}
                </div>
              ))}
              {error && <div className="text-rose-500 pt-1">{error}</div>}
            </div>

            <div className="flex flex-wrap items-center justify-end gap-2.5">
              {!done && !error ? (
                <button
                  type="button"
                  onClick={onCancel}
                  className="h-10 px-4 rounded-xl glass text-[13px] font-medium text-ink-primary hover:border-[var(--glass-border-hover)]"
                >
                  Отмена
                </button>
              ) : (
                <>
                  {done && worldDir && (
                    <button
                      type="button"
                      onClick={() => window.terraforge?.openPath(worldDir)}
                      className="h-10 px-4 rounded-xl glass text-[13px] font-medium text-ink-primary hover:border-[var(--glass-border-hover)] flex items-center gap-1.5"
                    >
                      <FolderOpen size={14} />
                      <span>Открыть папку мира</span>
                    </button>
                  )}
                  <button
                    type="button"
                    onClick={onClose}
                    className="btn-primary h-10 px-5 rounded-xl text-[13px] font-medium flex items-center gap-1.5"
                  >
                    <Eye size={14} />
                    <span>{done ? 'Инспектор превью' : 'Закрыть'}</span>
                  </button>
                </>
              )}
            </div>
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>
  );
};
