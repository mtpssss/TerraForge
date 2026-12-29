import React from 'react';
import { motion } from 'framer-motion';
import {
  Map,
  SlidersHorizontal,
  Grid3x3,
  Compass,
  Box,
  PanelLeftClose,
  PanelLeftOpen,
  Play,
  Cpu,
  Flame,
} from 'lucide-react';
import { NavTab } from '../types';
import { RollingNumber } from './RollingNumber';

interface SidebarProps {
  activeTab: NavTab;
  onSelectTab: (tab: NavTab) => void;
  collapsed: boolean;
  onToggleCollapse: () => void;
  estimatedWidth: number;
  estimatedLength: number;
  estimatedChunks: number;
  areaKm2: number;
  scaleMetersPerBlock: number;
  mcVersion: string;
  generationMode: 'standard' | 'full';
  postWarEnabled: boolean;
  excludedBlocksCount: number;
  hasPreview: boolean;
  onGenerate: () => void;
  generating: boolean;
}

const NAV_ITEMS: { id: NavTab; label: string; sub: string; shortcut: string; icon: React.ElementType }[] = [
  { id: 'map', label: 'Карта мира', sub: 'Выбор области', shortcut: '1', icon: Map },
  { id: 'settings', label: 'Настройки', sub: 'Детализация', shortcut: '2', icon: SlidersHorizontal },
  { id: 'blocks', label: 'Блоки', sub: 'Фильтр палитры', shortcut: '3', icon: Grid3x3 },
  { id: 'presets', label: 'Локации', sub: 'Готовые места', shortcut: '4', icon: Compass },
  { id: 'preview', label: 'Превью', sub: 'Инспектор мира', shortcut: '5', icon: Box },
];

export const Sidebar: React.FC<SidebarProps> = ({
  activeTab,
  onSelectTab,
  collapsed,
  onToggleCollapse,
  estimatedWidth,
  estimatedLength,
  estimatedChunks,
  areaKm2,
  scaleMetersPerBlock,
  mcVersion,
  generationMode,
  postWarEnabled,
  excludedBlocksCount,
  hasPreview,
  onGenerate,
  generating,
}) => {
  const estSeconds = Math.max(
    4,
    Math.round((estimatedChunks / (generationMode === 'full' ? 175 : 260)) + 4),
  );
  const loadLabel =
    estimatedChunks > 8000
      ? 'Мегаполис'
      : estimatedChunks > 3200
      ? 'Крупная'
      : estimatedChunks > 900
      ? 'Средняя'
      : 'Быстрая';

  return (
    <motion.aside
      animate={{ width: collapsed ? 76 : 268 }}
      transition={{ type: 'spring', stiffness: 320, damping: 32 }}
      className="relative z-20 h-full shrink-0 border-r border-[var(--color-border-primary)] glass flex flex-col justify-between p-3"
    >
      <div className="space-y-4">
        <div className="flex items-center justify-between px-1">
          {!collapsed && (
            <span className="font-mono text-[10px] uppercase tracking-widest text-ink-muted">
              Навигация
            </span>
          )}
          <button
            type="button"
            onClick={onToggleCollapse}
            className="w-8 h-8 rounded-lg flex items-center justify-center text-ink-secondary hover:bg-tertiary/70 hover:text-ink-primary transition-colors ml-auto"
            aria-label="Toggle sidebar"
          >
            {collapsed ? <PanelLeftOpen size={15} /> : <PanelLeftClose size={15} />}
          </button>
        </div>

        <nav className="space-y-1.5">
          {NAV_ITEMS.map((item) => {
            const Icon = item.icon;
            const active = activeTab === item.id;
            const badge =
              item.id === 'blocks' && excludedBlocksCount > 0
                ? String(excludedBlocksCount)
                : item.id === 'preview' && hasPreview
                ? '•'
                : null;
            return (
              <button
                key={item.id}
                type="button"
                title={collapsed ? `${item.label} (Ctrl+${item.shortcut})` : `Ctrl+${item.shortcut}`}
                onClick={() => onSelectTab(item.id)}
                className={`relative w-full h-11 rounded-xl flex items-center gap-3 px-3 transition-colors ${
                  active ? 'text-ink-inverse' : 'text-ink-secondary hover:text-ink-primary hover:bg-tertiary/45'
                }`}
              >
                {active && (
                  <motion.div
                    layoutId="sidebar-active-pill"
                    transition={{ type: 'spring', stiffness: 380, damping: 32 }}
                    className="absolute inset-0 rounded-xl bg-accent shadow-[var(--shadow-accent-glow)]"
                  />
                )}
                <span className="relative z-10 shrink-0">
                  <Icon size={17} />
                </span>
                {!collapsed && (
                  <div className="relative z-10 flex-1 flex items-center justify-between min-w-0">
                    <div className="text-left min-w-0 leading-tight">
                      <div className="text-[13px] font-medium truncate">{item.label}</div>
                      <div
                        className={`text-[10px] truncate ${
                          active ? 'opacity-70' : 'text-ink-muted'
                        }`}
                      >
                        {item.sub}
                      </div>
                    </div>
                    {badge ? (
                      <span
                        className={`ml-2 px-1.5 py-0.5 rounded-md font-mono text-[10px] tabular-nums ${
                          active
                            ? 'bg-black/20 text-ink-inverse'
                            : 'bg-tertiary text-ink-secondary'
                        }`}
                      >
                        {badge}
                      </span>
                    ) : (
                      <span
                        className={`ml-2 font-mono text-[9px] ${
                          active ? 'opacity-55' : 'text-ink-muted opacity-60'
                        }`}
                      >
                        ^{item.shortcut}
                      </span>
                    )}
                  </div>
                )}
              </button>
            );
          })}
        </nav>
      </div>

      {/* Bottom telemetry & generate CTA */}
      <div className="space-y-3">
        {!collapsed && (
          <div className="rounded-xl p-3 bg-tertiary/55 border border-[var(--color-border-primary)] space-y-2.5">
            <div className="flex items-center justify-between text-[10px] font-mono uppercase tracking-wider text-ink-muted">
              <span className="flex items-center gap-1.5">
                <Cpu size={11} /> Оценка мира
              </span>
              <span className="px-1.5 py-0.5 rounded bg-primary/60 text-ink-secondary">
                {loadLabel} · ~{estSeconds}с
              </span>
            </div>
            <div className="grid grid-cols-2 gap-2 pt-0.5">
              <div>
                <div className="text-[10px] text-ink-muted">Блоки X</div>
                <RollingNumber value={estimatedWidth} className="text-[14px] font-semibold text-ink-primary" />
              </div>
              <div>
                <div className="text-[10px] text-ink-muted">Блоки Z</div>
                <RollingNumber value={estimatedLength} className="text-[14px] font-semibold text-ink-primary" />
              </div>
              <div>
                <div className="text-[10px] text-ink-muted">Чанков</div>
                <RollingNumber
                  value={estimatedChunks}
                  groupThousands
                  className="text-[13px] font-medium text-ink-primary"
                />
              </div>
              <div>
                <div className="text-[10px] text-ink-muted">Площадь</div>
                <RollingNumber
                  value={areaKm2}
                  decimals={2}
                  suffix="km²"
                  className="text-[13px] font-medium text-ink-primary"
                />
              </div>
            </div>
            <div className="pt-2 border-t border-[var(--color-border-primary)] flex flex-wrap items-center gap-1.5 font-mono text-[10px] text-ink-secondary">
              <span className="px-1.5 py-0.5 rounded bg-primary/65 tabular-nums">
                1:{scaleMetersPerBlock.toFixed(1)}
              </span>
              <span className="px-1.5 py-0.5 rounded bg-primary/65">
                MC {mcVersion}
              </span>
              <span className="px-1.5 py-0.5 rounded bg-primary/65">
                {generationMode === 'full' ? 'ПОЛНАЯ' : 'ОБЫЧНАЯ'}
              </span>
              {postWarEnabled && (
                <span className="px-1.5 py-0.5 rounded bg-amber-500/15 text-amber-500 flex items-center gap-0.5">
                  <Flame size={10} /> RUINS
                </span>
              )}
            </div>
          </div>
        )}

        <button
          type="button"
          onClick={onGenerate}
          disabled={generating}
          className="btn-primary w-full h-11 rounded-xl flex items-center justify-center gap-2 font-medium text-[13px] disabled:opacity-50"
        >
          <Play size={15} fill="currentColor" />
          {!collapsed && <span>{generating ? 'Генерация...' : 'Создать мир'}</span>}
        </button>
      </div>
    </motion.aside>
  );
};
