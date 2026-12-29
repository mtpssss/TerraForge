import React from 'react';
import { Minus, Square, X, Layers, RefreshCw, Download, RotateCw } from 'lucide-react';
import { ThemeMode, UpdaterEvent } from '../types';

interface TitleBarProps {
  theme: ThemeMode;
  onThemeChange: (mode: ThemeMode) => void;
  rustReady: boolean;
  appVersion: string;
  updater: UpdaterEvent;
  onCheckUpdate: () => void;
  onDownloadUpdate: () => void;
  onInstallUpdate: () => void;
}

export const TitleBar: React.FC<TitleBarProps> = ({
  theme,
  onThemeChange,
  rustReady,
  appVersion,
  updater,
  onCheckUpdate,
  onDownloadUpdate,
  onInstallUpdate,
}) => {
  return (
    <header className="relative z-30 h-11 px-4 flex items-center justify-between border-b border-[var(--color-border-primary)] glass-strong drag-region select-none">
      <div className="flex items-center gap-2.5">
        <div className="w-6 h-6 rounded-lg bg-accent text-ink-inverse flex items-center justify-center shadow-sm">
          <Layers size={14} strokeWidth={2.2} />
        </div>
        <div className="flex items-baseline gap-2">
          <span className="font-display font-semibold text-[13px] tracking-tight text-ink-primary">
            TerraForge
          </span>
          <span className="px-1.5 py-0.5 rounded-md bg-tertiary/80 border border-[var(--color-border-primary)] font-mono text-[10px] text-ink-secondary tabular-nums">
            v{appVersion}
          </span>
          <span className="hidden sm:inline font-mono text-[10px] uppercase tracking-wider text-ink-muted">
            Obsidian Glass · Rust Anvil Engine
          </span>
        </div>
        <div
          className={`ml-1.5 px-2 py-0.5 rounded-full text-[10px] font-mono border ${
            rustReady
              ? 'border-emerald-500/25 bg-emerald-500/10 text-emerald-600 dark:text-emerald-400'
              : 'border-amber-500/25 bg-amber-500/10 text-amber-600 dark:text-amber-400'
          }`}
        >
          {rustReady ? 'geo-core ready' : 'engine missing'}
        </div>
      </div>

      <div className="flex items-center gap-2 no-drag">
        <span
          title="Быстрый запуск генерации"
          className="hidden md:inline-flex items-center gap-1 px-2 py-0.5 rounded-md bg-tertiary/55 border border-[var(--color-border-primary)] font-mono text-[10px] text-ink-muted"
        >
          Ctrl+G · Старт
        </span>

        {updater.status === 'available' && (
          <button
            type="button"
            onClick={onDownloadUpdate}
            className="h-6 px-2.5 rounded-md btn-primary text-[10px] font-mono flex items-center gap-1"
          >
            <Download size={10} />
            <span>v{updater.version}</span>
          </button>
        )}
        {updater.status === 'downloading' && (
          <span className="h-6 px-2.5 rounded-md bg-tertiary/80 border border-[var(--color-border-primary)] text-[10px] font-mono text-ink-secondary flex items-center gap-1 tabular-nums">
            <Download size={10} />
            {updater.percent ?? 0}%
          </span>
        )}
        {updater.status === 'downloaded' && (
          <button
            type="button"
            onClick={onInstallUpdate}
            className="h-6 px-2.5 rounded-md btn-primary text-[10px] font-mono flex items-center gap-1"
          >
            <RotateCw size={10} />
            <span>Обновить v{updater.version}</span>
          </button>
        )}
        {(updater.status === 'idle' ||
          updater.status === 'not-available' ||
          updater.status === 'error' ||
          updater.status === 'checking') && (
          <button
            type="button"
            onClick={onCheckUpdate}
            title="Проверить обновления на GitHub"
            className="h-6 w-6 rounded-md flex items-center justify-center text-ink-muted hover:text-ink-primary hover:bg-tertiary/70 transition-colors"
          >
            <RefreshCw size={11} className={updater.status === 'checking' ? 'animate-spin' : ''} />
          </button>
        )}

        <div className="flex items-center p-0.5 rounded-lg bg-tertiary/70 border border-[var(--color-border-primary)]">
          {(['system', 'dark', 'light'] as ThemeMode[]).map((m) => (
            <button
              key={m}
              type="button"
              onClick={() => onThemeChange(m)}
              className={`px-2 py-0.5 rounded-md text-[10px] font-mono uppercase transition-colors ${
                theme === m
                  ? 'bg-accent text-ink-inverse'
                  : 'text-ink-muted hover:text-ink-primary'
              }`}
            >
              {m === 'system' ? 'sys' : m}
            </button>
          ))}
        </div>

        <div className="w-px h-4 bg-[var(--color-border-primary)] mx-1" />

        <button
          type="button"
          onClick={() => window.terraforge?.minimize()}
          className="w-7 h-7 rounded-lg flex items-center justify-center text-ink-secondary hover:bg-tertiary/80 hover:text-ink-primary transition-colors"
          aria-label="Minimize"
        >
          <Minus size={13} />
        </button>
        <button
          type="button"
          onClick={() => window.terraforge?.maximize()}
          className="w-7 h-7 rounded-lg flex items-center justify-center text-ink-secondary hover:bg-tertiary/80 hover:text-ink-primary transition-colors"
          aria-label="Maximize"
        >
          <Square size={11} />
        </button>
        <button
          type="button"
          onClick={() => window.terraforge?.close()}
          className="w-7 h-7 rounded-lg flex items-center justify-center text-ink-secondary hover:bg-rose-500/20 hover:text-rose-500 transition-colors"
          aria-label="Close"
        >
          <X size={14} />
        </button>
      </div>
    </header>
  );
};
