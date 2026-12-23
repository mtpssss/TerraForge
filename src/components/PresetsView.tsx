import React, { useState } from 'react';
import { ArrowRight, MapPin, BookmarkPlus, Trash2, Check, Layers } from 'lucide-react';
import { GenerationConfig, SavedLocation } from '../types';
import { LANDMARK_PRESETS, LandmarkPreset, estimateAreaBlocks } from '../lib/presets';
import { InteractiveGlassCard } from './InteractiveGlassCard';

interface PresetsViewProps {
  currentConfig: GenerationConfig;
  savedLocations: SavedLocation[];
  onApplyBuiltIn: (preset: LandmarkPreset) => void;
  onApplySaved: (loc: SavedLocation) => void;
  onSaveCurrent: (name: string, note: string, tag: string) => void;
  onDeleteSaved: (id: string) => void;
}

const TAG_OPTIONS = ['CUSTOM', 'CITY', 'VILLAGE', 'NATURE', 'DISTRICT'];

export const PresetsView: React.FC<PresetsViewProps> = ({
  currentConfig,
  savedLocations,
  onApplyBuiltIn,
  onApplySaved,
  onSaveCurrent,
  onDeleteSaved,
}) => {
  const [name, setName] = useState(currentConfig.world_name || '');
  const [note, setNote] = useState('');
  const [tag, setTag] = useState('CUSTOM');
  const [savedFlash, setSavedFlash] = useState(false);

  const curEst = estimateAreaBlocks(currentConfig.bbox, currentConfig.scale_meters_per_block);

  const handleSave = (e: React.FormEvent) => {
    e.preventDefault();
    const cleanName = (name.trim() || currentConfig.world_name.trim() || 'Новая локация');
    onSaveCurrent(cleanName, note.trim(), tag);
    setNote('');
    setSavedFlash(true);
    window.setTimeout(() => setSavedFlash(false), 1600);
  };

  return (
    <div className="h-full overflow-y-auto pr-1 pb-4 space-y-6">
      {/* Save current selection card */}
      <InteractiveGlassCard className="p-5 space-y-3">
        <div className="flex flex-wrap items-start justify-between gap-3">
          <div>
            <h2 className="font-display text-lg font-semibold text-ink-primary flex items-center gap-2">
              <BookmarkPlus size={18} /> Сохранить текущее место
            </h2>
            <p className="text-[12px] text-ink-muted mt-0.5">
              Сохраняет координаты, форму выреза (рамку / круг / обводку / район), масштаб, пресет зданий, цветовую схему и версию Minecraft.
            </p>
          </div>
          <div className="px-2.5 py-1 rounded-lg bg-tertiary/70 border border-[var(--color-border-primary)] font-mono text-[11px] text-ink-secondary flex items-center gap-1.5">
            <Layers size={11} />
            <span>
              {curEst.width}×{curEst.length} бл.
              {currentConfig.clip_polygon ? ` · фигура ${currentConfig.clip_polygon.length}т` : ''}
            </span>
          </div>
        </div>

        <form onSubmit={handleSave} className="grid grid-cols-1 md:grid-cols-12 gap-2.5 items-center">
          <input
            type="text"
            value={name}
            onChange={(e) => setName(e.target.value)}
            placeholder="Название локации..."
            className="md:col-span-4 h-10 px-3 rounded-xl bg-tertiary/60 border border-[var(--color-border-primary)] text-[13px] text-ink-primary placeholder:text-ink-muted focus:outline-none focus:border-[var(--glass-border-hover)]"
          />
          <input
            type="text"
            value={note}
            onChange={(e) => setNote(e.target.value)}
            placeholder="Заметка (район, город, особенности)..."
            className="md:col-span-4 h-10 px-3 rounded-xl bg-tertiary/60 border border-[var(--color-border-primary)] text-[13px] text-ink-primary placeholder:text-ink-muted focus:outline-none focus:border-[var(--glass-border-hover)]"
          />
          <select
            value={tag}
            onChange={(e) => setTag(e.target.value)}
            className="md:col-span-2 h-10 px-2.5 rounded-xl bg-tertiary/60 border border-[var(--color-border-primary)] font-mono text-[11px] text-ink-primary focus:outline-none"
          >
            {TAG_OPTIONS.map((t) => (
              <option key={t} value={t} className="bg-secondary text-ink-primary">
                {t}
              </option>
            ))}
          </select>
          <button
            type="submit"
            className="md:col-span-2 btn-primary h-10 px-4 rounded-xl flex items-center justify-center gap-1.5 text-[13px] font-medium"
          >
            {savedFlash ? (
              <>
                <Check size={14} /> Сохранено
              </>
            ) : (
              <>
                <BookmarkPlus size={14} /> Сохранить
              </>
            )}
          </button>
        </form>
      </InteractiveGlassCard>

      {/* User Saved Locations */}
      {savedLocations.length > 0 && (
        <div className="space-y-3">
          <div className="flex items-center justify-between">
            <h3 className="font-display text-lg font-semibold text-ink-primary">
              Мои сохранённые места
            </h3>
            <span className="px-2 py-0.5 rounded-md bg-tertiary font-mono text-[11px] text-ink-muted tabular-nums">
              {savedLocations.length}
            </span>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4">
            {savedLocations.map((loc) => {
              const est = estimateAreaBlocks(loc.bbox, loc.scale);
              const midLat = (loc.bbox.south + loc.bbox.north) * 0.5;
              const midLon = (loc.bbox.west + loc.bbox.east) * 0.5;
              return (
                <InteractiveGlassCard
                  key={loc.id}
                  className="p-5 flex flex-col justify-between gap-3 group"
                >
                  <div className="space-y-2">
                    <div className="flex items-center justify-between gap-2">
                      <span className="px-2 py-0.5 rounded-md bg-accent text-ink-inverse font-mono text-[10px] tracking-wider">
                        {loc.tag}
                      </span>
                      <div className="flex items-center gap-2">
                        <span className="font-mono text-[10px] text-ink-muted tabular-nums">
                          1:{loc.scale.toFixed(1)} · MC {loc.mcVersion}
                        </span>
                        <button
                          type="button"
                          onClick={(e) => {
                            e.stopPropagation();
                            onDeleteSaved(loc.id);
                          }}
                          title="Удалить локацию"
                          className="w-6 h-6 rounded-md flex items-center justify-center text-ink-muted hover:text-rose-500 hover:bg-tertiary/70 transition-colors"
                        >
                          <Trash2 size={13} />
                        </button>
                      </div>
                    </div>

                    <div>
                      <h4 className="font-display font-semibold text-[15px] text-ink-primary leading-snug">
                        {loc.name}
                      </h4>
                      <div className="font-mono text-[10.5px] text-ink-muted mt-0.5 tabular-nums">
                        {midLat.toFixed(4)}°, {midLon.toFixed(4)}° · {est.width}×{est.length} бл.
                        {loc.clipPolygon ? ` · вырез ${loc.clipPolygon.length}т` : ''}
                      </div>
                    </div>

                    {loc.note && (
                      <p className="text-[12px] text-ink-secondary leading-relaxed">
                        {loc.note}
                      </p>
                    )}
                  </div>

                  <button
                    type="button"
                    onClick={() => onApplySaved(loc)}
                    className="pt-2.5 border-t border-[var(--color-border-primary)] flex items-center justify-between text-[12px] font-medium text-ink-primary hover:opacity-80 transition-opacity"
                  >
                    <span>Открыть на карте</span>
                    <ArrowRight size={14} className="transition-transform group-hover:translate-x-1" />
                  </button>
                </InteractiveGlassCard>
              );
            })}
          </div>
        </div>
      )}

      {/* Built-in landmark presets */}
      <div className="space-y-3">
        <div>
          <h3 className="font-display text-lg font-semibold text-ink-primary">
            Встроенные локации
          </h3>
          <p className="text-[12px] text-ink-muted mt-0.5">
            Выберите известное место мира, чтобы мгновенно загрузить координаты и оптимальный масштаб.
          </p>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4">
          {LANDMARK_PRESETS.map((preset) => (
            <InteractiveGlassCard
              key={preset.id}
              className="p-5 flex flex-col justify-between gap-4 cursor-pointer group"
              onClick={() => onApplyBuiltIn(preset)}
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
                  <h4 className="font-display font-semibold text-[15px] text-ink-primary leading-snug">
                    {preset.name}
                  </h4>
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
    </div>
  );
};
