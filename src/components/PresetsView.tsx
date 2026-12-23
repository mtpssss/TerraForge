import React from 'react';
import { ArrowRight, MapPin } from 'lucide-react';
import { LANDMARK_PRESETS, LandmarkPreset } from '../lib/presets';
import { InteractiveGlassCard } from './InteractiveGlassCard';

interface PresetsViewProps {
  onApply: (preset: LandmarkPreset) => void;
}

export const PresetsView: React.FC<PresetsViewProps> = ({ onApply }) => {
  return (
    <div className="h-full overflow-y-auto pr-1 pb-4 space-y-4">
      <div>
        <h2 className="font-display text-xl font-semibold text-ink-primary">
          Готовые локации
        </h2>
        <p className="text-[13px] text-ink-muted mt-0.5">
          Выберите известное место мира, чтобы мгновенно загрузить координаты и оптимальный масштаб.
        </p>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4">
        {LANDMARK_PRESETS.map((preset) => (
          <InteractiveGlassCard
            key={preset.id}
            className="p-5 flex flex-col justify-between gap-4 cursor-pointer group"
            onClick={() => onApply(preset)}
          >
            <div className="space-y-2.5">
              <div className="flex items-center justify-between gap-2">
                <span className="px-2 py-0.5 rounded-md bg-tertiary/80 border border-[var(--color-border-primary)] font-mono text-[10px] tracking-wider text-ink-secondary">
                  {preset.tag}
                </span>
                <span className="font-mono text-[11px] text-ink-muted tabular-nums">
                  1:{preset.scale.toFixed(1)}
                </span>
              </div>

              <div>
                <h3 className="font-display font-semibold text-[15px] text-ink-primary leading-snug">
                  {preset.name}
                </h3>
                <div className="flex items-center gap-1 text-[11px] text-ink-muted mt-1">
                  <MapPin size={11} />
                  <span>{preset.region}</span>
                </div>
              </div>

              <p className="text-[12px] text-ink-secondary leading-relaxed">
                {preset.description}
              </p>
            </div>

            <div className="pt-2 border-t border-[var(--color-border-primary)] flex items-center justify-between text-[12px] font-medium text-ink-primary">
              <span>Открыть на карте</span>
              <ArrowRight
                size={14}
                className="transition-transform group-hover:translate-x-1"
              />
            </div>
          </InteractiveGlassCard>
        ))}
      </div>
    </div>
  );
};
