import React from 'react';
import { AnimatePresence, motion } from 'framer-motion';
import { X, Loader2, CheckCircle2, AlertCircle } from 'lucide-react';
import { RollingNumber } from './RollingNumber';

interface ExportModalProps {
  open: boolean;
  percent: number;
  stage: string;
  logs: string[];
  error: string | null;
  done: boolean;
  onCancel: () => void;
  onClose: () => void;
}

export const ExportModal: React.FC<ExportModalProps> = ({
  open,
  percent,
  stage,
  logs,
  error,
  done,
  onCancel,
  onClose,
}) => {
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
            className="w-full max-w-lg glass-strong rounded-2xl p-6 space-y-5 shadow-2xl"
          >
            <div className="flex items-start justify-between gap-3">
              <div className="flex items-center gap-3">
                {error ? (
                  <AlertCircle className="text-rose-500" size={22} />
                ) : done ? (
                  <CheckCircle2 className="text-emerald-500" size={22} />
                ) : (
                  <Loader2 className="animate-spin text-ink-primary" size={22} />
                )}
                <div>
                  <h3 className="font-display font-semibold text-[16px] text-ink-primary">
                    {error
                      ? 'Ошибка генерации'
                      : done
                      ? 'Мир успешно создан'
                      : 'Генерация Minecraft-мира'}
                  </h3>
                  <p className="font-mono text-[11px] uppercase tracking-wider text-ink-muted">
                    {stage}
                  </p>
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

            <div className="h-40 rounded-xl bg-primary/80 border border-[var(--color-border-primary)] p-3 overflow-y-auto font-mono text-[11px] text-ink-secondary space-y-1">
              {logs.map((line, i) => (
                <div key={i} className="leading-snug break-words">
                  {line}
                </div>
              ))}
              {error && <div className="text-rose-500 pt-1">{error}</div>}
            </div>

            <div className="flex justify-end gap-2.5">
              {!done && !error ? (
                <button
                  type="button"
                  onClick={onCancel}
                  className="h-10 px-4 rounded-xl glass text-[13px] font-medium text-ink-primary hover:border-[var(--glass-border-hover)]"
                >
                  Отмена
                </button>
              ) : (
                <button
                  type="button"
                  onClick={onClose}
                  className="btn-primary h-10 px-5 rounded-xl text-[13px] font-medium flex items-center gap-1.5"
                >
                  <X size={14} />
                  <span>{done ? 'Смотреть превью' : 'Закрыть'}</span>
                </button>
              )}
            </div>
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>
  );
};
