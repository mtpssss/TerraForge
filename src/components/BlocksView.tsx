import React, { useMemo, useState } from 'react';
import { Search, Check, Ban, RotateCcw, Snowflake, Flower2, Sparkles } from 'lucide-react';
import { ALL_WORLD_BLOCKS, BLOCK_CATEGORIES, BlockCategory } from '../lib/blocksCatalog';
import { RollingNumber } from './RollingNumber';
import { InteractiveGlassCard } from './InteractiveGlassCard';

interface BlocksViewProps {
  excludedBlocks: string[];
  onChange: (nextExcluded: string[]) => void;
}

export const BlocksView: React.FC<BlocksViewProps> = ({ excludedBlocks, onChange }) => {
  const [query, setQuery] = useState('');
  const [category, setCategory] = useState<BlockCategory>('all');

  const excludedSet = useMemo(() => new Set(excludedBlocks), [excludedBlocks]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return ALL_WORLD_BLOCKS.filter((b) => {
      if (category !== 'all' && b.category !== category) return false;
      if (!q) return true;
      return b.label.toLowerCase().includes(q) || b.id.toLowerCase().includes(q);
    });
  }, [query, category]);

  const toggleBlock = (id: string) => {
    const next = new Set(excludedSet);
    if (next.has(id)) next.delete(id);
    else next.add(id);
    onChange(Array.from(next));
  };

  const addExcluded = (ids: string[]) => {
    const next = new Set(excludedSet);
    ids.forEach((id) => next.add(id));
    onChange(Array.from(next));
  };

  const activeCount = ALL_WORLD_BLOCKS.length - excludedBlocks.length;

  return (
    <div className="h-full flex flex-col gap-3 overflow-hidden">
      {/* Header + Counters */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="font-display text-xl font-semibold text-ink-primary">
            Участвующие блоки
          </h2>
          <p className="text-[12px] text-ink-muted">
            Отключите любые ненужные блоки (снег, медь, цветы, вишню и т.д.) — движок автоматически подменит их на подходящий аналог или пропустит.
          </p>
        </div>

        <div className="flex items-center gap-2.5">
          <InteractiveGlassCard className="px-3.5 py-2 flex items-center gap-2">
            <span className="text-[11px] text-ink-muted">Активно</span>
            <RollingNumber
              value={activeCount}
              className="text-[15px] font-semibold text-ink-primary"
            />
          </InteractiveGlassCard>
          <InteractiveGlassCard className="px-3.5 py-2 flex items-center gap-2">
            <span className="text-[11px] text-ink-muted">Исключено</span>
            <RollingNumber
              value={excludedBlocks.length}
              className="text-[15px] font-semibold text-ink-primary"
            />
          </InteractiveGlassCard>
        </div>
      </div>

      {/* Search + Quick Exclusion Presets */}
      <div className="flex flex-wrap items-center gap-2.5">
        <div className="relative flex-1 min-w-[220px]">
          <Search
            size={14}
            className="absolute left-3 top-1/2 -translate-y-1/2 text-ink-muted pointer-events-none"
          />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Поиск блока (например: снег, copper, стекло)..."
            className="w-full h-10 pl-9 pr-3 rounded-xl glass text-[13px] text-ink-primary placeholder:text-ink-muted focus:outline-none focus:border-[var(--glass-border-hover)]"
          />
        </div>

        <button
          type="button"
          onClick={() => addExcluded(['minecraft:snow_block'])}
          className="h-10 px-3 rounded-xl glass flex items-center gap-1.5 text-[12px] font-medium text-ink-primary hover:border-[var(--glass-border-hover)] active:scale-[0.98]"
        >
          <Snowflake size={13} /> Без снега
        </button>
        <button
          type="button"
          onClick={() =>
            addExcluded([
              'minecraft:poppy',
              'minecraft:dandelion',
              'minecraft:cornflower',
              'minecraft:oxeye_daisy',
              'minecraft:short_grass',
              'minecraft:fern',
            ])
          }
          className="h-10 px-3 rounded-xl glass flex items-center gap-1.5 text-[12px] font-medium text-ink-primary hover:border-[var(--glass-border-hover)] active:scale-[0.98]"
        >
          <Flower2 size={13} /> Без цветов и травы
        </button>
        <button
          type="button"
          onClick={() =>
            addExcluded([
              'minecraft:oxidized_copper',
              'minecraft:weathered_copper',
              'minecraft:copper_block',
              'minecraft:cherry_leaves',
              'minecraft:cherry_log',
              'minecraft:pink_terracotta',
              'minecraft:lime_concrete',
              'minecraft:yellow_concrete',
              'minecraft:blue_concrete',
            ])
          }
          className="h-10 px-3 rounded-xl glass flex items-center gap-1.5 text-[12px] font-medium text-ink-primary hover:border-[var(--glass-border-hover)] active:scale-[0.98]"
        >
          <Sparkles size={13} /> Без ярких
        </button>
        <button
          type="button"
          onClick={() => onChange([])}
          className="h-10 px-3 rounded-xl btn-primary flex items-center gap-1.5 text-[12px] font-medium"
        >
          <RotateCcw size={13} /> Включить все
        </button>
      </div>

      {/* Category Pills */}
      <div className="flex flex-wrap items-center gap-1 p-1.5 rounded-2xl glass w-fit">
        {BLOCK_CATEGORIES.map((c) => {
          const active = category === c.id;
          return (
            <button
              key={c.id}
              type="button"
              onClick={() => setCategory(c.id)}
              className={`h-8 px-3 rounded-xl text-[11px] font-medium transition-colors ${
                active
                  ? 'bg-accent text-ink-inverse shadow-sm'
                  : 'text-ink-secondary hover:text-ink-primary hover:bg-tertiary/55'
              }`}
            >
              {c.label}
            </button>
          );
        })}
      </div>

      {/* Scrollable Block Grid */}
      <div className="flex-1 overflow-y-auto pr-1 pb-4">
        <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5 gap-2.5">
          {filtered.map((block) => {
            const isExcluded = excludedSet.has(block.id);
            return (
              <button
                key={block.id}
                type="button"
                onClick={() => toggleBlock(block.id)}
                className={`rounded-xl p-2.5 flex items-center gap-2.5 text-left border transition-all active:scale-[0.98] ${
                  isExcluded
                    ? 'bg-tertiary/30 border-rose-500/25 opacity-60 hover:opacity-85'
                    : 'glass border-[var(--color-border-primary)] hover:border-[var(--glass-border-hover)]'
                }`}
              >
                <div
                  className="w-8 h-8 rounded-lg shrink-0 border border-black/20 shadow-inner relative overflow-hidden"
                  style={{ backgroundColor: block.color }}
                >
                  {isExcluded && (
                    <div className="absolute inset-0 bg-black/55 flex items-center justify-center">
                      <Ban size={14} className="text-rose-400" />
                    </div>
                  )}
                </div>

                <div className="min-w-0 flex-1">
                  <div className="flex items-center justify-between gap-1">
                    <span
                      className={`text-[12px] font-medium truncate ${
                        isExcluded ? 'line-through text-ink-muted' : 'text-ink-primary'
                      }`}
                    >
                      {block.label}
                    </span>
                    {!isExcluded && (
                      <Check size={12} className="text-ink-secondary shrink-0 opacity-60" />
                    )}
                  </div>
                  <div className="font-mono text-[9.5px] text-ink-muted truncate">
                    {isExcluded ? `→ ${block.fallback}` : block.id.replace('minecraft:', '')}
                  </div>
                </div>
              </button>
            );
          })}
        </div>
      </div>
    </div>
  );
};
