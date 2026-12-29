import React, { useState } from 'react';
import { motion } from 'framer-motion';
import {
  Mountain,
  Building2,
  Route,
  Droplets,
  Trees,
  Sparkles,
  Palette,
  Flame,
  Database,
  FolderOpen,
  RotateCcw,
  Zap,
} from 'lucide-react';
import { BlockPaletteSettings, GenerationConfig } from '../types';
import {
  BUILDING_COLOR_SCHEMES,
  BUILDING_PRESETS,
  BuildingPresetCategory,
  DEFAULT_CONFIG,
} from '../lib/presets';
import { InteractiveGlassCard } from './InteractiveGlassCard';
import { GlassSlider } from './GlassSlider';
import { GlassToggle } from './GlassToggle';
import { GlassDropdown } from './GlassDropdown';

interface SettingsViewProps {
  config: GenerationConfig;
  onChange: (next: GenerationConfig) => void;
  onPickFolder: () => void;
}

type SettingsSection =
  | 'terrain'
  | 'buildings'
  | 'roads'
  | 'water'
  | 'vegetation'
  | 'details'
  | 'palette'
  | 'post_war'
  | 'sources';

const SECTIONS: { id: SettingsSection; label: string; icon: React.ElementType }[] = [
  { id: 'terrain', label: 'Рельеф и слои', icon: Mountain },
  { id: 'buildings', label: 'Здания', icon: Building2 },
  { id: 'roads', label: 'Дороги и ж/д', icon: Route },
  { id: 'water', label: 'Вода', icon: Droplets },
  { id: 'vegetation', label: 'Природа и биомы', icon: Trees },
  { id: 'details', label: 'Микродетали', icon: Sparkles },
  { id: 'palette', label: 'Палитра блоков', icon: Palette },
  { id: 'post_war', label: 'После войны', icon: Flame },
  { id: 'sources', label: 'Источники и экспорт', icon: Database },
];

const PALETTE_PRESETS: { name: string; sub: string; palette: Omit<BlockPaletteSettings, 'excluded_blocks'> }[] = [
  {
    name: 'Реалистичный город',
    sub: 'Авто OSM + бетон и стекло',
    palette: {
      override_osm_materials: false,
      wall_block: 'auto',
      roof_block: 'auto',
      window_block: 'minecraft:light_gray_stained_glass',
      road_block: 'minecraft:gray_concrete',
      sidewalk_block: 'minecraft:smooth_stone',
      ground_block: 'auto',
      plinth_block: 'minecraft:polished_andesite',
      floor_block: 'minecraft:oak_planks',
      default_roof_style: 'auto',
    },
  },
  {
    name: 'Средневековье',
    sub: 'Камень, дерево, черепица',
    palette: {
      override_osm_materials: true,
      wall_block: 'minecraft:stone_bricks',
      roof_block: 'minecraft:dark_oak_planks',
      window_block: 'minecraft:glass',
      road_block: 'minecraft:cobblestone',
      sidewalk_block: 'minecraft:andesite',
      ground_block: 'minecraft:grass_block',
      plinth_block: 'minecraft:deepslate_bricks',
      floor_block: 'minecraft:spruce_planks',
      default_roof_style: 'gabled',
    },
  },
  {
    name: 'Модерн / Стекло',
    sub: 'Белый бетон и тонированное стекло',
    palette: {
      override_osm_materials: true,
      wall_block: 'minecraft:white_concrete',
      roof_block: 'minecraft:gray_concrete',
      window_block: 'minecraft:cyan_stained_glass',
      road_block: 'minecraft:black_concrete',
      sidewalk_block: 'minecraft:light_gray_concrete',
      ground_block: 'auto',
      plinth_block: 'minecraft:polished_blackstone',
      floor_block: 'minecraft:quartz_block',
      default_roof_style: 'flat',
    },
  },
  {
    name: 'Песчаный город',
    sub: 'Песчаник, терракота, песок',
    palette: {
      override_osm_materials: true,
      wall_block: 'minecraft:smooth_sandstone',
      roof_block: 'minecraft:terracotta',
      window_block: 'minecraft:brown_stained_glass',
      road_block: 'minecraft:sandstone',
      sidewalk_block: 'minecraft:cut_sandstone',
      ground_block: 'minecraft:sand',
      plinth_block: 'minecraft:mud_bricks',
      floor_block: 'minecraft:acacia_planks',
      default_roof_style: 'flat',
    },
  },
];

export const SettingsView: React.FC<SettingsViewProps> = ({
  config,
  onChange,
  onPickFolder,
}) => {
  const [section, setSection] = useState<SettingsSection>('terrain');
  const [presetCat, setPresetCat] = useState<BuildingPresetCategory>('all');

  const update = <K extends keyof GenerationConfig>(key: K, value: GenerationConfig[K]) => {
    onChange({ ...config, [key]: value });
  };

  return (
    <div className="h-full flex flex-col gap-3.5 overflow-hidden">
      {/* Quick Master Profiles + Generation Mode selector + Reset Defaults */}
      <div className="flex flex-wrap items-center justify-between gap-3 px-3.5 py-2.5 rounded-2xl glass">
        <div className="flex flex-wrap items-center gap-1.5">
          <span className="text-[11px] font-mono uppercase tracking-wider text-ink-muted flex items-center gap-1 mr-1">
            <Zap size={12} /> Профили:
          </span>
          {[
            {
              label: '1:1 Ультра-реализм',
              apply: () =>
                onChange({
                  ...config,
                  scale_meters_per_block: 1.0,
                  generation_mode: 'full',
                  post_war: { ...config.post_war, enabled: false },
                  buildings: { ...config.buildings, interiors: true, modular_facades: true, roof_shapes: true },
                }),
            },
            {
              label: 'Город баланс 1:2',
              apply: () =>
                onChange({
                  ...config,
                  scale_meters_per_block: 2.0,
                  generation_mode: 'full',
                  post_war: { ...config.post_war, enabled: false },
                  buildings: { ...config.buildings, interiors: true, modular_facades: true },
                }),
            },
            {
              label: 'Мегаполис 1:4',
              apply: () =>
                onChange({
                  ...config,
                  scale_meters_per_block: 4.0,
                  generation_mode: 'standard',
                  post_war: { ...config.post_war, enabled: false },
                }),
            },
            {
              label: 'После боёв 1:1.5',
              apply: () =>
                onChange({
                  ...config,
                  scale_meters_per_block: 1.5,
                  generation_mode: 'full',
                  post_war: { enabled: true, destruction: 0.65, fires: true, craters: true, rubble: true },
                }),
            },
          ].map((prof) => (
            <button
              key={prof.label}
              type="button"
              onClick={prof.apply}
              className="h-7 px-2.5 rounded-lg bg-tertiary/65 hover:bg-tertiary border border-[var(--color-border-primary)] text-[11px] font-medium text-ink-primary transition-colors active:scale-[0.98]"
            >
              {prof.label}
            </button>
          ))}
        </div>

        <div className="flex items-center gap-2 shrink-0">
          <div className="flex items-center gap-1 p-1 rounded-xl bg-tertiary/60 border border-[var(--color-border-primary)]">
            {(
              [
                { id: 'standard', label: 'Обычная' },
                { id: 'full', label: 'Полная' },
              ] as const
            ).map((m) => {
              const active = (config.generation_mode ?? 'full') === m.id;
              return (
                <button
                  key={m.id}
                  type="button"
                  onClick={() => update('generation_mode', m.id)}
                  className={`h-7 px-3 rounded-lg text-[12px] font-medium transition-colors ${
                    active
                      ? 'bg-accent text-ink-inverse shadow-sm'
                      : 'text-ink-secondary hover:text-ink-primary'
                  }`}
                >
                  {m.label}
                </button>
              );
            })}
          </div>

          <button
            type="button"
            title="Сбросить настройки генератора по умолчанию (сохраняя текущую область карты)"
            onClick={() =>
              onChange({
                ...DEFAULT_CONFIG,
                world_name: config.world_name,
                output_dir: config.output_dir,
                bbox: config.bbox,
                clip_polygon: config.clip_polygon,
              })
            }
            className="h-9 px-2.5 rounded-xl glass flex items-center gap-1.5 text-[11px] font-medium text-ink-secondary hover:text-ink-primary hover:border-[var(--glass-border-hover)]"
          >
            <RotateCcw size={12} /> Сброс
          </button>
        </div>
      </div>

      {/* Shared-layout category pill bar */}
      <div className="flex flex-wrap items-center gap-1.5 p-1.5 rounded-2xl glass w-fit">
        {SECTIONS.map((s) => {
          const Icon = s.icon;
          const active = section === s.id;
          return (
            <button
              key={s.id}
              type="button"
              onClick={() => setSection(s.id)}
              className={`relative h-9 px-3.5 rounded-xl flex items-center gap-2 text-[12px] font-medium transition-colors ${
                active ? 'text-ink-inverse' : 'text-ink-secondary hover:text-ink-primary'
              }`}
            >
              {active && (
                <motion.div
                  layoutId="settings-tab-pill"
                  transition={{ type: 'spring', stiffness: 400, damping: 32 }}
                  className="absolute inset-0 rounded-xl bg-accent"
                />
              )}
              <span className="relative z-10">
                <Icon size={14} />
              </span>
              <span className="relative z-10 whitespace-nowrap">{s.label}</span>
            </button>
          );
        })}
      </div>

      {/* Scrollable glass settings grid */}
      <div className="flex-1 overflow-y-auto pr-1 pb-4">
        {section === 'terrain' && (
          <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
            <InteractiveGlassCard className="p-5 space-y-5">
              <div className="flex items-center justify-between">
                <div>
                  <h3 className="font-display font-semibold text-[15px] text-ink-primary">
                    Масштаб и высота
                  </h3>
                  <p className="text-[12px] text-ink-muted">
                    Управление точностью переноса рельефа DEM
                  </p>
                </div>
              </div>

              <GlassSlider
                label="Масштаб (метров на блок)"
                description="1.0 = реальный размер 1:1, 0.5 = двойная детализация, до 10.0 для больших городов"
                value={config.scale_meters_per_block}
                min={0.5}
                max={10.0}
                step={0.1}
                decimals={1}
                suffix="м"
                onChange={(v) => update('scale_meters_per_block', v)}
              />

              <GlassSlider
                label="Преувеличение высоты"
                description="Усиливает перепады гор и холмов"
                value={config.elevation.vertical_exaggeration}
                min={0.5}
                max={4.0}
                step={0.05}
                decimals={2}
                suffix="×"
                onChange={(v) =>
                  update('elevation', { ...config.elevation, vertical_exaggeration: v })
                }
              />

              <GlassSlider
                label="Базовая высота (Y)"
                value={config.elevation.base_height}
                min={32}
                max={140}
                step={1}
                decimals={0}
                suffix="Y"
                onChange={(v) => update('elevation', { ...config.elevation, base_height: v })}
              />

              <GlassSlider
                label="Сглаживание рельефа"
                description="Убирает ступеньки растрового DEM"
                value={config.elevation.smoothing_passes}
                min={0}
                max={5}
                step={1}
                decimals={0}
                suffix="п"
                onChange={(v) =>
                  update('elevation', { ...config.elevation, smoothing_passes: v })
                }
              />
            </InteractiveGlassCard>

            <InteractiveGlassCard className="p-5 space-y-4">
              <div>
                <h3 className="font-display font-semibold text-[15px] text-ink-primary">
                  Геология и породы
                </h3>
                <p className="text-[12px] text-ink-muted">
                  Реалистичные подземные слои, скалы и снежная линия
                </p>
              </div>

              <GlassToggle
                label="Включить реальный рельеф"
                description="Использовать AWS Terrarium DEM"
                checked={config.elevation.enabled}
                onChange={(c) => update('elevation', { ...config.elevation, enabled: c })}
              />
              <GlassToggle
                label="Глубокая стратиграфия (-64Y)"
                description="Бедрок → сланец → туф → камень → земля"
                checked={config.elevation.deep_strata}
                onChange={(c) => update('elevation', { ...config.elevation, deep_strata: c })}
              />
              <GlassToggle
                label="Вкрапления породы под землёй"
                description="Андезит и туф для естественного разреза"
                checked={config.elevation.carve_caves_hint}
                onChange={(c) =>
                  update('elevation', { ...config.elevation, carve_caves_hint: c })
                }
              />

              <GlassSlider
                label="Снежная линия (высота)"
                value={config.elevation.snow_line_meters}
                min={200}
                max={4500}
                step={50}
                decimals={0}
                suffix="м"
                onChange={(v) =>
                  update('elevation', { ...config.elevation, snow_line_meters: v })
                }
              />

              <GlassSlider
                label="Порог скалистых склонов"
                value={config.elevation.cliff_rock_slope}
                min={0.2}
                max={2.0}
                step={0.05}
                decimals={2}
                onChange={(v) =>
                  update('elevation', { ...config.elevation, cliff_rock_slope: v })
                }
              />
            </InteractiveGlassCard>
          </div>
        )}

        {section === 'buildings' && (
          <div className="space-y-4">
            {/* Modular Architectural Building Presets by Country / City / Village */}
            <div className="space-y-3">
              <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                  <h3 className="font-display font-semibold text-[15px] text-ink-primary">
                    Стили стран, городов и сёл ({BUILDING_PRESETS.length})
                  </h3>
                  <p className="text-[12px] text-ink-muted">
                    Каждый стиль строится из уникальных модулей и автоматически варьирует оттенки домов.
                  </p>
                </div>

                {/* Category filter pills */}
                <div className="flex items-center gap-1 p-1 rounded-xl glass">
                  {(
                    [
                      { id: 'all', label: 'Все' },
                      { id: 'city', label: 'Города' },
                      { id: 'village', label: 'Сёла и деревни' },
                      { id: 'special', label: 'Особые' },
                    ] as { id: BuildingPresetCategory; label: string }[]
                  ).map((cat) => (
                    <button
                      key={cat.id}
                      type="button"
                      onClick={() => setPresetCat(cat.id)}
                      className={`h-7 px-2.5 rounded-lg text-[11px] font-medium transition-colors ${
                        presetCat === cat.id
                          ? 'bg-accent text-ink-inverse'
                          : 'text-ink-secondary hover:text-ink-primary'
                      }`}
                    >
                      {cat.label}
                    </button>
                  ))}
                </div>
              </div>

              {/* Recolor & Multi-Color Variation Bar */}
              <InteractiveGlassCard className="p-4 space-y-3">
                <div className="flex flex-wrap items-center justify-between gap-3">
                  <div>
                    <div className="text-[13px] font-semibold text-ink-primary">
                      Перекраска и вариативность оттенков
                    </div>
                    <div className="text-[11px] text-ink-muted">
                      Мгновенно перекрашивает любой выбранный стиль страны или села, сохраняя архитектуру
                    </div>
                  </div>
                  <div className="w-60">
                    <GlassToggle
                      label="Разные цвета домов"
                      checked={config.buildings.color_variation}
                      onChange={(c) =>
                        update('buildings', { ...config.buildings, color_variation: c })
                      }
                    />
                  </div>
                </div>
                <div className="grid grid-cols-2 sm:grid-cols-4 xl:grid-cols-7 gap-2">
                  {BUILDING_COLOR_SCHEMES.map((cs) => {
                    const active = config.buildings.color_scheme === cs.id;
                    return (
                      <button
                        key={cs.id}
                        type="button"
                        onClick={() =>
                          update('buildings', { ...config.buildings, color_scheme: cs.id })
                        }
                        className={`rounded-xl p-2 text-left border transition-all active:scale-[0.98] ${
                          active
                            ? 'bg-accent text-ink-inverse border-accent shadow-sm'
                            : 'bg-tertiary/55 border-[var(--color-border-primary)] text-ink-primary hover:border-[var(--glass-border-hover)]'
                        }`}
                      >
                        <div className="h-2.5 w-full rounded overflow-hidden flex mb-1.5 border border-black/15">
                          {cs.swatches.map((hex, i) => (
                            <div key={i} className="flex-1 h-full" style={{ backgroundColor: hex }} />
                          ))}
                        </div>
                        <div className="text-[11px] font-medium truncate">{cs.label}</div>
                      </button>
                    );
                  })}
                </div>
              </InteractiveGlassCard>

              <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-3">
                {BUILDING_PRESETS.filter(
                  (bp) => presetCat === 'all' || bp.category === presetCat,
                ).map((bp) => {
                  const active = config.buildings.preset === bp.id;
                  return (
                    <button
                      key={bp.id}
                      type="button"
                      onClick={() =>
                        update('buildings', {
                          ...config.buildings,
                          preset: bp.id,
                        })
                      }
                      className={`text-left rounded-2xl p-4 transition-all active:scale-[0.99] border ${
                        active
                          ? 'glass-strong border-accent shadow-[var(--shadow-accent-glow)]'
                          : 'glass border-[var(--color-border-primary)] hover:border-[var(--glass-border-hover)]'
                      }`}
                    >
                      <div className="flex items-center justify-between gap-2 mb-1">
                        <span className="font-display font-semibold text-[13px] text-ink-primary truncate">
                          {bp.name}
                        </span>
                        <span
                          className={`px-1.5 py-0.5 rounded font-mono text-[9px] uppercase tracking-wider shrink-0 ${
                            active
                              ? 'bg-accent text-ink-inverse'
                              : 'bg-tertiary text-ink-muted'
                          }`}
                        >
                          {bp.tag}
                        </span>
                      </div>
                      <div className="text-[10px] font-mono text-ink-muted mb-2">
                        {bp.region} · {bp.category === 'village' ? 'село / пригород' : bp.category === 'city' ? 'город' : 'универсальный'}
                      </div>

                      {/* Multi-color swatch strip */}
                      <div className="h-3.5 w-full rounded-md overflow-hidden flex border border-[var(--color-border-primary)] mb-2.5">
                        {bp.swatches.map((hex, i) => (
                          <div
                            key={i}
                            className="flex-1 h-full"
                            style={{ backgroundColor: hex }}
                          />
                        ))}
                      </div>

                      <p className="text-[11px] text-ink-secondary leading-snug mb-2.5">
                        {bp.description}
                      </p>

                      <div className="flex flex-wrap gap-1">
                        {bp.parts.map((part) => (
                          <span
                            key={part}
                            className="px-1.5 py-0.5 rounded-md bg-tertiary/70 text-[10px] text-ink-muted font-mono"
                          >
                            {part}
                          </span>
                        ))}
                      </div>
                    </button>
                  );
                })}
              </div>
            </div>

            <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
              <InteractiveGlassCard className="p-5 space-y-5">
                <div>
                  <h3 className="font-display font-semibold text-[15px] text-ink-primary">
                    Архитектура и этажность
                  </h3>
                  <p className="text-[12px] text-ink-muted">
                    Построение фасадов из тегов OpenStreetMap
                  </p>
                </div>

                <GlassToggle
                  label="Генерировать здания"
                  checked={config.buildings.enabled}
                  onChange={(c) => update('buildings', { ...config.buildings, enabled: c })}
                />

                <GlassSlider
                  label="Множитель высоты зданий"
                  value={config.buildings.height_multiplier}
                  min={0.5}
                  max={2.0}
                  step={0.05}
                  decimals={2}
                  suffix="×"
                  onChange={(v) =>
                    update('buildings', { ...config.buildings, height_multiplier: v })
                  }
                />

                <GlassSlider
                  label="Этажей по умолчанию"
                  value={config.buildings.default_levels}
                  min={1}
                  max={20}
                  step={1}
                  decimals={0}
                  onChange={(v) =>
                    update('buildings', { ...config.buildings, default_levels: v })
                  }
                />

                <GlassSlider
                  label="Шаг окон (блоки)"
                  value={config.buildings.window_spacing}
                  min={2}
                  max={6}
                  step={1}
                  decimals={0}
                  onChange={(v) =>
                    update('buildings', { ...config.buildings, window_spacing: v })
                  }
                />
              </InteractiveGlassCard>

              <InteractiveGlassCard className="p-5 space-y-1.5">
                <div className="mb-3">
                  <h3 className="font-display font-semibold text-[15px] text-ink-primary">
                    Модули фасада, крыши и интерьеры
                  </h3>
                  <p className="text-[12px] text-ink-muted">
                    Максимальная архитектурная детализация
                  </p>
                </div>

                <GlassToggle
                  label="Модульные фасады"
                  description="Угловые пилястры, межэтажные пояски, рёбра и карниз"
                  checked={config.buildings.modular_facades}
                  onChange={(c) =>
                    update('buildings', { ...config.buildings, modular_facades: c })
                  }
                />
                <GlassToggle
                  label="Балконы, козырьки и подоконники"
                  description="Выступающие балконы с перилами, навес и фонарь над входом"
                  checked={config.buildings.awnings_balconies}
                  onChange={(c) =>
                    update('buildings', { ...config.buildings, awnings_balconies: c })
                  }
                />
                <GlassToggle
                  label="Реальные цвета фасадов (OSM)"
                  description="Подбор ближайшего блока по hex/названию цвета (отключите для чистого пресета)"
                  checked={config.buildings.use_osm_colors}
                  onChange={(c) => update('buildings', { ...config.buildings, use_osm_colors: c })}
                />
                <GlassToggle
                  label="Материалы стен и крыш (OSM)"
                  description="Кирпич, бетон, камень, медь, шифер, дерево"
                  checked={config.buildings.use_osm_materials}
                  onChange={(c) =>
                    update('buildings', { ...config.buildings, use_osm_materials: c })
                  }
                />
                <GlassToggle
                  label="Сложные формы крыш"
                  description="Двускатные с фронтонами, вальмовые, пирамиды, купола"
                  checked={config.buildings.roof_shapes}
                  onChange={(c) => update('buildings', { ...config.buildings, roof_shapes: c })}
                />
                <GlassToggle
                  label="Окна и двери"
                  checked={config.buildings.windows}
                  onChange={(c) =>
                    update('buildings', { ...config.buildings, windows: c, doors: c })
                  }
                />
                <GlassToggle
                  label="Перекрытия этажей и освещение"
                  description="Полы и светильники внутри в стиле пресета"
                  checked={config.buildings.interiors}
                  onChange={(c) =>
                    update('buildings', {
                      ...config.buildings,
                      interiors: c,
                      interior_lighting: c,
                    })
                  }
                />
                <GlassToggle
                  label="Детали на крышах"
                  description="Парапеты, вентблоки, световые окна, террасы, дымоходы и шпили"
                  checked={config.buildings.roof_details}
                  onChange={(c) => update('buildings', { ...config.buildings, roof_details: c })}
                />
                <GlassToggle
                  label="Фундаменты на склонах"
                  checked={config.buildings.foundations}
                  onChange={(c) => update('buildings', { ...config.buildings, foundations: c })}
                />
              </InteractiveGlassCard>
            </div>
          </div>
        )}

        {section === 'roads' && (
          <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
            <InteractiveGlassCard className="p-5 space-y-4">
              <div>
                <h3 className="font-display font-semibold text-[15px] text-ink-primary">
                  Дорожная сеть и транспорт
                </h3>
                <p className="text-[12px] text-ink-muted">
                  Асфальт, разметка, тротуары, мосты и тоннели
                </p>
              </div>
              <GlassToggle
                label="Генерировать дороги"
                checked={config.roads.enabled}
                onChange={(c) => update('roads', { ...config.roads, enabled: c })}
              />
              <GlassToggle
                label="Разметка (осевые линии)"
                checked={config.roads.markings}
                onChange={(c) => update('roads', { ...config.roads, markings: c })}
              />
              <GlassToggle
                label="Тротуары и бордюры"
                checked={config.roads.sidewalks}
                onChange={(c) =>
                  update('roads', { ...config.roads, sidewalks: c, curbs: c })
                }
              />
              <GlassToggle
                label="Старение асфальта"
                description="Смешивает серый бетон, терракоту и чернит"
                checked={config.roads.asphalt_weathering}
                onChange={(c) => update('roads', { ...config.roads, asphalt_weathering: c })}
              />
              <GlassSlider
                label="Масштаб ширины дорог"
                value={config.roads.highway_width_scale}
                min={0.7}
                max={1.8}
                step={0.05}
                decimals={2}
                suffix="×"
                onChange={(v) => update('roads', { ...config.roads, highway_width_scale: v })}
              />
            </InteractiveGlassCard>

            <InteractiveGlassCard className="p-5 space-y-4">
              <div>
                <h3 className="font-display font-semibold text-[15px] text-ink-primary">
                  Инфраструктура и ж/д
                </h3>
                <p className="text-[12px] text-ink-muted">
                  Опоры, фонари, мосты и железнодорожные пути
                </p>
              </div>
              <GlassToggle
                label="Уличные фонари"
                checked={config.roads.streetlights}
                onChange={(c) => update('roads', { ...config.roads, streetlights: c })}
              />
              <GlassSlider
                label="Шаг фонарей (блоки)"
                value={config.roads.streetlight_spacing}
                min={6}
                max={28}
                step={1}
                decimals={0}
                onChange={(v) => update('roads', { ...config.roads, streetlight_spacing: v })}
              />
              <GlassToggle
                label="Мосты с опорами и перилами"
                checked={config.roads.bridges}
                onChange={(c) => update('roads', { ...config.roads, bridges: c })}
              />
              <GlassToggle
                label="Тоннели с обделкой"
                checked={config.roads.tunnels}
                onChange={(c) => update('roads', { ...config.roads, tunnels: c })}
              />
              <GlassToggle
                label="Железные дороги и рельсы"
                checked={config.roads.railways}
                onChange={(c) => update('roads', { ...config.roads, railways: c })}
              />
              <GlassToggle
                label="Опоры контактной сети"
                checked={config.roads.catenary_poles}
                onChange={(c) => update('roads', { ...config.roads, catenary_poles: c })}
              />
            </InteractiveGlassCard>
          </div>
        )}

        {section === 'water' && (
          <InteractiveGlassCard className="p-5 space-y-4 max-w-2xl">
            <div>
              <h3 className="font-display font-semibold text-[15px] text-ink-primary">
                Гидрология и водоёмы
              </h3>
              <p className="text-[12px] text-ink-muted">
                Реки, озёра, пруды, фонтаны и прибрежные зоны
              </p>
            </div>
            <GlassToggle
              label="Включить воду"
              checked={config.water.enabled}
              onChange={(c) => update('water', { ...config.water, enabled: c })}
            />
            <GlassSlider
              label="Глубина рек"
              value={config.water.river_depth}
              min={1}
              max={8}
              step={1}
              decimals={0}
              suffix="бл"
              onChange={(v) => update('water', { ...config.water, river_depth: v })}
            />
            <GlassSlider
              label="Глубина озёр"
              value={config.water.lake_depth}
              min={1}
              max={10}
              step={1}
              decimals={0}
              suffix="бл"
              onChange={(v) => update('water', { ...config.water, lake_depth: v })}
            />
            <GlassToggle
              label="Естественное дно и берега"
              description="Песок, гравий и глина вместо ровной земли"
              checked={config.water.natural_banks}
              onChange={(c) => update('water', { ...config.water, natural_banks: c })}
            />
            <GlassToggle
              label="Подводная растительность и кувшинки"
              checked={config.water.aquatic_detail}
              onChange={(c) => update('water', { ...config.water, aquatic_detail: c })}
            />
            <GlassToggle
              label="Городские фонтаны"
              checked={config.water.fountains}
              onChange={(c) => update('water', { ...config.water, fountains: c })}
            />
          </InteractiveGlassCard>
        )}

        {section === 'vegetation' && (
          <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
            <InteractiveGlassCard className="p-5 space-y-4">
              <div>
                <h3 className="font-display font-semibold text-[15px] text-ink-primary">
                  Деревья и леса
                </h3>
                <p className="text-[12px] text-ink-muted">
                  Точные точки деревьев OSM и реалистичные кроны
                </p>
              </div>
              <GlassToggle
                label="Включить растительность"
                checked={config.vegetation.enabled}
                onChange={(c) => update('vegetation', { ...config.vegetation, enabled: c })}
              />
              <GlassToggle
                label="Точные деревья из OSM"
                checked={config.vegetation.osm_trees}
                onChange={(c) => update('vegetation', { ...config.vegetation, osm_trees: c })}
              />
              <GlassToggle
                label="Заполнять леса и парки"
                checked={config.vegetation.forest_scatter}
                onChange={(c) =>
                  update('vegetation', { ...config.vegetation, forest_scatter: c })
                }
              />
              <GlassSlider
                label="Плотность деревьев"
                value={config.vegetation.tree_density}
                min={0.1}
                max={1.0}
                step={0.05}
                decimals={2}
                onChange={(v) => update('vegetation', { ...config.vegetation, tree_density: v })}
              />
            </InteractiveGlassCard>

            <InteractiveGlassCard className="p-5 space-y-2">
              <div className="mb-3">
                <h3 className="font-display font-semibold text-[15px] text-ink-primary">
                  Породы, флора и биомы
                </h3>
              </div>
              <GlassToggle
                label="Разные породы деревьев"
                description="Дуб, берёза, ель, тёмный дуб, вишня, акация"
                checked={config.vegetation.varied_species}
                onChange={(c) =>
                  update('vegetation', { ...config.vegetation, varied_species: c })
                }
              />
              <GlassToggle
                label="Объёмные кроны разной высоты"
                checked={config.vegetation.custom_tree_shapes}
                onChange={(c) =>
                  update('vegetation', { ...config.vegetation, custom_tree_shapes: c })
                }
              />
              <GlassToggle
                label="Живые изгороди (hedges)"
                checked={config.vegetation.hedges}
                onChange={(c) => update('vegetation', { ...config.vegetation, hedges: c })}
              />
              <GlassToggle
                label="Трава и цветы в парках"
                checked={config.vegetation.grass_and_flowers}
                onChange={(c) =>
                  update('vegetation', { ...config.vegetation, grass_and_flowers: c })
                }
              />
              <GlassToggle
                label="Сельхозполя с посевами"
                checked={config.vegetation.crop_farmland}
                onChange={(c) =>
                  update('vegetation', { ...config.vegetation, crop_farmland: c })
                }
              />
              <GlassToggle
                label="Автоматический подбор биомов MC"
                checked={config.vegetation.biome_matching}
                onChange={(c) =>
                  update('vegetation', { ...config.vegetation, biome_matching: c })
                }
              />
            </InteractiveGlassCard>
          </div>
        )}

        {section === 'details' && (
          <InteractiveGlassCard className="p-5 space-y-2 max-w-2xl">
            <div className="mb-3">
              <h3 className="font-display font-semibold text-[15px] text-ink-primary">
                Городская среда и микродетали
              </h3>
              <p className="text-[12px] text-ink-muted">
                Малые архитектурные формы и разметка площадок
              </p>
            </div>
            <GlassToggle
              label="Включить микродетали"
              checked={config.details.enabled}
              onChange={(c) => update('details', { ...config.details, enabled: c })}
            />
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-1 pt-2">
              <GlassToggle
                label="Скамейки"
                checked={config.details.benches}
                onChange={(c) => update('details', { ...config.details, benches: c })}
              />
              <GlassToggle
                label="Заборы и стены"
                checked={config.details.fences_walls}
                onChange={(c) => update('details', { ...config.details, fences_walls: c })}
              />
              <GlassToggle
                label="Парковки с разметкой"
                checked={config.details.parking_lots}
                onChange={(c) => update('details', { ...config.details, parking_lots: c })}
              />
              <GlassToggle
                label="Спортивные площадки"
                checked={config.details.sports_pitches}
                onChange={(c) => update('details', { ...config.details, sports_pitches: c })}
              />
              <GlassToggle
                label="Светофоры"
                checked={config.details.traffic_signals}
                onChange={(c) => update('details', { ...config.details, traffic_signals: c })}
              />
              <GlassToggle
                label="Памятники и монументы"
                checked={config.details.monuments}
                onChange={(c) => update('details', { ...config.details, monuments: c })}
              />
              <GlassToggle
                label="Опоры ЛЭП и столбы"
                checked={config.details.power_poles}
                onChange={(c) => update('details', { ...config.details, power_poles: c })}
              />
              <GlassToggle
                label="Болларды и урны"
                checked={config.details.bollards}
                onChange={(c) =>
                  update('details', { ...config.details, bollards: c, waste_baskets: c })
                }
              />
            </div>
          </InteractiveGlassCard>
        )}

        {section === 'palette' && (
          <div className="space-y-4">
            <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3">
              {PALETTE_PRESETS.map((p) => (
                <button
                  key={p.name}
                  type="button"
                  onClick={() =>
                    update('palette', {
                      ...p.palette,
                      excluded_blocks: config.palette.excluded_blocks,
                    })
                  }
                  className="glass rounded-2xl p-3.5 text-left hover:border-[var(--glass-border-hover)] transition-colors active:scale-[0.99]"
                >
                  <div className="text-[13px] font-semibold text-ink-primary">{p.name}</div>
                  <div className="text-[11px] text-ink-muted mt-0.5">{p.sub}</div>
                </button>
              ))}
            </div>

            <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
              <InteractiveGlassCard className="p-5 space-y-4">
                <div>
                  <h3 className="font-display font-semibold text-[15px] text-ink-primary">
                    Здания и крыши
                  </h3>
                  <p className="text-[12px] text-ink-muted">
                    Выберите конкретные блоки или оставьте авто-подбор по OSM
                  </p>
                </div>

                <GlassToggle
                  label="Принудительно заменить все материалы OSM"
                  description="Если выключено — выбранные блоки применяются там, где OSM не указал материал"
                  checked={config.palette.override_osm_materials}
                  onChange={(c) =>
                    update('palette', { ...config.palette, override_osm_materials: c })
                  }
                />

                <div className="space-y-1.5">
                  <div className="text-[12px] text-ink-secondary">Форма крыш по умолчанию (без тега OSM)</div>
                  <GlassDropdown
                    value={config.palette.default_roof_style}
                    onChange={(v) => update('palette', { ...config.palette, default_roof_style: v })}
                    options={[
                      { value: 'auto', label: 'Авто (смесь скатных и плоских)', sub: 'Не делает всё плоским' },
                      { value: 'gabled', label: 'Двускатная (gabled)' },
                      { value: 'hipped', label: 'Вальмовая (hipped)' },
                      { value: 'dome', label: 'Купольная (dome)' },
                      { value: 'flat', label: 'Плоская (flat)' },
                    ]}
                    className="w-full"
                  />
                </div>

                <div className="grid grid-cols-2 gap-3">
                  <div className="space-y-1.5">
                    <div className="text-[12px] text-ink-secondary">Стены</div>
                    <GlassDropdown
                      value={config.palette.wall_block}
                      onChange={(v) => update('palette', { ...config.palette, wall_block: v })}
                      options={[
                        { value: 'auto', label: 'Авто (OSM)' },
                        { value: 'minecraft:white_concrete', label: 'Белый бетон' },
                        { value: 'minecraft:light_gray_concrete', label: 'Светло-серый бетон' },
                        { value: 'minecraft:bricks', label: 'Кирпич' },
                        { value: 'minecraft:stone_bricks', label: 'Каменный кирпич' },
                        { value: 'minecraft:smooth_sandstone', label: 'Гладкий песчаник' },
                        { value: 'minecraft:calcite', label: 'Кальцит' },
                        { value: 'minecraft:terracotta', label: 'Терракота' },
                        { value: 'minecraft:oak_planks', label: 'Дубовые доски' },
                        { value: 'minecraft:deepslate_bricks', label: 'Сланцевый кирпич' },
                      ]}
                      className="w-full"
                    />
                  </div>
                  <div className="space-y-1.5">
                    <div className="text-[12px] text-ink-secondary">Крыши</div>
                    <GlassDropdown
                      value={config.palette.roof_block}
                      onChange={(v) => update('palette', { ...config.palette, roof_block: v })}
                      options={[
                        { value: 'auto', label: 'Авто (OSM)' },
                        { value: 'minecraft:deepslate_tiles', label: 'Сланцевая плитка' },
                        { value: 'minecraft:red_terracotta', label: 'Красная терракота' },
                        { value: 'minecraft:terracotta', label: 'Терракота' },
                        { value: 'minecraft:oxidized_copper', label: 'Окисленная медь' },
                        { value: 'minecraft:gray_concrete', label: 'Серый бетон' },
                        { value: 'minecraft:dark_oak_planks', label: 'Тёмный дуб' },
                        { value: 'minecraft:spruce_planks', label: 'Еловые доски' },
                        { value: 'minecraft:stone_bricks', label: 'Каменный кирпич' },
                      ]}
                      className="w-full"
                    />
                  </div>
                </div>
              </InteractiveGlassCard>

              <InteractiveGlassCard className="p-5 space-y-4">
                <div>
                  <h3 className="font-display font-semibold text-[15px] text-ink-primary">
                    Окна, дороги и поверхность
                  </h3>
                  <p className="text-[12px] text-ink-muted">
                    Настройте внешний вид улиц, полов и земли
                  </p>
                </div>

                <div className="grid grid-cols-2 gap-3">
                  <div className="space-y-1.5">
                    <div className="text-[12px] text-ink-secondary">Окна / стекло</div>
                    <GlassDropdown
                      value={config.palette.window_block}
                      onChange={(v) => update('palette', { ...config.palette, window_block: v })}
                      options={[
                        { value: 'minecraft:light_gray_stained_glass', label: 'Светло-серое' },
                        { value: 'minecraft:gray_stained_glass', label: 'Тёмно-серое' },
                        { value: 'minecraft:cyan_stained_glass', label: 'Бирюзовое' },
                        { value: 'minecraft:glass', label: 'Обычное стекло' },
                        { value: 'minecraft:black_stained_glass', label: 'Чёрное стекло' },
                        { value: 'minecraft:brown_stained_glass', label: 'Коричневое' },
                        { value: 'minecraft:light_blue_stained_glass', label: 'Голубое' },
                      ]}
                      className="w-full"
                    />
                  </div>
                  <div className="space-y-1.5">
                    <div className="text-[12px] text-ink-secondary">Дороги</div>
                    <GlassDropdown
                      value={config.palette.road_block}
                      onChange={(v) => update('palette', { ...config.palette, road_block: v })}
                      options={[
                        { value: 'minecraft:gray_concrete', label: 'Серый бетон' },
                        { value: 'minecraft:black_concrete', label: 'Чёрный бетон' },
                        { value: 'minecraft:polished_blackstone', label: 'Полир. чернит' },
                        { value: 'minecraft:cobblestone', label: 'Булыжник' },
                        { value: 'minecraft:stone_bricks', label: 'Каменный кирпич' },
                        { value: 'minecraft:gravel', label: 'Гравий' },
                        { value: 'minecraft:sandstone', label: 'Песчаник' },
                      ]}
                      className="w-full"
                    />
                  </div>
                  <div className="space-y-1.5">
                    <div className="text-[12px] text-ink-secondary">Тротуары</div>
                    <GlassDropdown
                      value={config.palette.sidewalk_block}
                      onChange={(v) => update('palette', { ...config.palette, sidewalk_block: v })}
                      options={[
                        { value: 'minecraft:smooth_stone', label: 'Гладкий камень' },
                        { value: 'minecraft:polished_andesite', label: 'Полир. андезит' },
                        { value: 'minecraft:light_gray_concrete', label: 'Светло-серый бетон' },
                        { value: 'minecraft:andesite', label: 'Андезит' },
                        { value: 'minecraft:cut_sandstone', label: 'Резной песчаник' },
                        { value: 'minecraft:stone_bricks', label: 'Каменный кирпич' },
                      ]}
                      className="w-full"
                    />
                  </div>
                  <div className="space-y-1.5">
                    <div className="text-[12px] text-ink-secondary">Цоколь / фундамент</div>
                    <GlassDropdown
                      value={config.palette.plinth_block}
                      onChange={(v) => update('palette', { ...config.palette, plinth_block: v })}
                      options={[
                        { value: 'minecraft:polished_andesite', label: 'Полир. андезит' },
                        { value: 'minecraft:stone_bricks', label: 'Каменный кирпич' },
                        { value: 'minecraft:deepslate_bricks', label: 'Сланцевый кирпич' },
                        { value: 'minecraft:polished_blackstone', label: 'Полир. чернит' },
                        { value: 'minecraft:cobblestone', label: 'Булыжник' },
                        { value: 'minecraft:mud_bricks', label: 'Саманный кирпич' },
                      ]}
                      className="w-full"
                    />
                  </div>
                  <div className="space-y-1.5">
                    <div className="text-[12px] text-ink-secondary">Пол внутри зданий</div>
                    <GlassDropdown
                      value={config.palette.floor_block}
                      onChange={(v) => update('palette', { ...config.palette, floor_block: v })}
                      options={[
                        { value: 'minecraft:oak_planks', label: 'Дубовые доски' },
                        { value: 'minecraft:spruce_planks', label: 'Еловые доски' },
                        { value: 'minecraft:birch_planks', label: 'Берёзовые доски' },
                        { value: 'minecraft:quartz_block', label: 'Кварц' },
                        { value: 'minecraft:acacia_planks', label: 'Акациевые доски' },
                      ]}
                      className="w-full"
                    />
                  </div>
                  <div className="space-y-1.5">
                    <div className="text-[12px] text-ink-secondary">Земля / поверхность</div>
                    <GlassDropdown
                      value={config.palette.ground_block}
                      onChange={(v) => update('palette', { ...config.palette, ground_block: v })}
                      options={[
                        { value: 'auto', label: 'Авто (спутник + трава)' },
                        { value: 'minecraft:grass_block', label: 'Трава' },
                        { value: 'minecraft:moss_block', label: 'Мох' },
                        { value: 'minecraft:podzol', label: 'Подзол' },
                        { value: 'minecraft:sand', label: 'Песок' },
                        { value: 'minecraft:snow_block', label: 'Снег' },
                        { value: 'minecraft:stone', label: 'Камень' },
                      ]}
                      className="w-full"
                    />
                  </div>
                </div>
              </InteractiveGlassCard>
            </div>
          </div>
        )}

        {section === 'sources' && (
          <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
            <InteractiveGlassCard className="p-5 space-y-4">
              <div>
                <h3 className="font-display font-semibold text-[15px] text-ink-primary">
                  Источники реальных данных
                </h3>
                <p className="text-[12px] text-ink-muted">
                  Работают напрямую из Rust без API-ключей
                </p>
              </div>
              <GlassToggle
                label="AWS Terrarium DEM (высоты)"
                checked={config.sources.use_terrarium_dem}
                onChange={(c) =>
                  update('sources', { ...config.sources, use_terrarium_dem: c })
                }
              />
              <GlassToggle
                label="OpenStreetMap Overpass API"
                checked={config.sources.use_overpass_osm}
                onChange={(c) =>
                  update('sources', { ...config.sources, use_overpass_osm: c })
                }
              />
              <GlassToggle
                label="Спутниковые цвета ESRI World Imagery"
                description="Красит землю в ближайшие блоки Minecraft по реальному фото"
                checked={config.sources.use_satellite_color}
                onChange={(c) =>
                  update('sources', { ...config.sources, use_satellite_color: c })
                }
              />
              <GlassToggle
                label="Кэшировать скачанные тайлы"
                checked={config.sources.cache_tiles}
                onChange={(c) => update('sources', { ...config.sources, cache_tiles: c })}
              />
              <GlassToggle
                label="Оффлайн / демо-режим"
                description="Сгенерировать тестовый город без интернета"
                checked={config.offline_mode}
                onChange={(c) => update('offline_mode', c)}
              />
            </InteractiveGlassCard>

            <InteractiveGlassCard className="p-5 space-y-4">
              <div>
                <h3 className="font-display font-semibold text-[15px] text-ink-primary">
                  Экспорт в Minecraft
                </h3>
                <p className="text-[12px] text-ink-muted">
                  Формат Anvil (.mca) + level.dat + icon.png
                </p>
              </div>

              <div className="space-y-1.5">
                <div className="text-[12px] text-ink-secondary">Папка сохранения</div>
                <div className="flex gap-2">
                  <input
                    type="text"
                    value={config.output_dir}
                    onChange={(e) => update('output_dir', e.target.value)}
                    className="flex-1 h-10 px-3 rounded-xl bg-tertiary/60 border border-[var(--color-border-primary)] text-[12px] font-mono text-ink-primary focus:outline-none"
                  />
                  <button
                    type="button"
                    onClick={onPickFolder}
                    className="h-10 px-3 rounded-xl glass flex items-center gap-1.5 text-[12px] font-medium text-ink-primary hover:border-[var(--glass-border-hover)]"
                  >
                    <FolderOpen size={14} /> Обзор
                  </button>
                </div>
              </div>

              <div className="grid grid-cols-2 gap-3">
                <div className="space-y-1.5">
                  <div className="text-[12px] text-ink-secondary">Версия Minecraft</div>
                  <GlassDropdown
                    value={config.mc_version}
                    onChange={(v) => update('mc_version', v)}
                    options={[
                      { value: '1.21.5', label: '1.21.5', sub: 'DataVersion 4325 · latest' },
                      { value: '1.21.4', label: '1.21.4', sub: 'DataVersion 4189' },
                      { value: '1.21.3', label: '1.21.3', sub: 'DataVersion 4082' },
                      { value: '1.21.1', label: '1.21.1', sub: 'DataVersion 3955' },
                      { value: '1.21', label: '1.21', sub: 'DataVersion 3953' },
                      { value: '1.20.6', label: '1.20.6', sub: 'DataVersion 3839' },
                      { value: '1.20.4', label: '1.20.4', sub: 'DataVersion 3700' },
                      { value: '1.20.1', label: '1.20.1', sub: 'DataVersion 3465 · mods' },
                      { value: '1.19.4', label: '1.19.4', sub: 'DataVersion 3337' },
                      { value: '1.19.2', label: '1.19.2', sub: 'DataVersion 3120 · mods' },
                      { value: '1.18.2', label: '1.18.2', sub: 'DataVersion 2975 · mods' },
                    ]}
                    className="w-full"
                  />
                </div>
                <div className="space-y-1.5">
                  <div className="text-[12px] text-ink-secondary">Режим игры</div>
                  <GlassDropdown
                    value={config.export.game_mode}
                    onChange={(v) => update('export', { ...config.export, game_mode: v })}
                    options={[
                      { value: 'creative', label: 'Творческий' },
                      { value: 'survival', label: 'Выживание' },
                      { value: 'spectator', label: 'Наблюдатель' },
                    ]}
                    className="w-full"
                  />
                </div>
              </div>

              <div className="space-y-1.5">
                <div className="text-[12px] text-ink-secondary">Мир вокруг выбранной карты</div>
                <GlassDropdown
                  value={config.export.surrounding_world}
                  onChange={(v) => update('export', { ...config.export, surrounding_world: v })}
                  options={[
                    { value: 'flat', label: 'Плоский мир (равнина)', sub: 'Ровная трава Y=63 вокруг карты' },
                    { value: 'normal', label: 'Обычный мир Minecraft', sub: 'Горы, леса, океаны и биомы' },
                    { value: 'void', label: 'Пустота (диорама)', sub: 'Идеально для фигур и вырезов района' },
                    { value: 'ocean', label: 'Бесконечный океан', sub: 'Карта как остров в море' },
                    { value: 'desert', label: 'Пустыня', sub: 'Ровные пески вокруг карты' },
                    { value: 'snow', label: 'Заснеженная равнина', sub: 'Снег и зимний биом' },
                  ]}
                  className="w-full"
                />
              </div>

              <GlassToggle
                label="Смена дня и ночи"
                checked={config.export.daylight_cycle}
                onChange={(c) => update('export', { ...config.export, daylight_cycle: c })}
              />
              <GlassToggle
                label="Генерировать иконку мира (icon.png)"
                checked={config.export.write_icon}
                onChange={(c) => update('export', { ...config.export, write_icon: c })}
              />
            </InteractiveGlassCard>
          </div>
        )}

        {section === 'post_war' && (
          <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
            <InteractiveGlassCard className="p-5 space-y-5">
              <div>
                <h3 className="font-display font-semibold text-[15px] text-ink-primary flex items-center gap-2">
                  <Flame size={16} className="text-orange-400" />
                  Режим «После войны»
                </h3>
                <p className="text-[12px] text-ink-muted mt-0.5">
                  Разрушает дома, выбивает окна, обрушивает крыши, добавляет пожары, дым от костров, воронки и обгоревшие деревья
                </p>
              </div>

              <GlassToggle
                label="Включить режим «После войны»"
                description="Применяет боевые разрушения ко всей выбранной карте"
                checked={config.post_war.enabled}
                onChange={(c) => update('post_war', { ...config.post_war, enabled: c })}
              />

              <div className={config.post_war.enabled ? '' : 'opacity-50 pointer-events-none'}>
                <GlassSlider
                  label="Интенсивность разрушений"
                  value={Math.round(config.post_war.destruction * 100)}
                  min={10}
                  max={100}
                  step={5}
                  decimals={0}
                  suffix="%"
                  onChange={(v) =>
                    update('post_war', { ...config.post_war, destruction: v / 100 })
                  }
                />
              </div>

              <div className="space-y-3 pt-1">
                <GlassToggle
                  label="Пожары и дым"
                  description="Огонь, раскалённые блоки и столбы дыма из костров"
                  checked={config.post_war.fires}
                  onChange={(c) => update('post_war', { ...config.post_war, fires: c })}
                />
                <GlassToggle
                  label="Воронки на дорогах и земле"
                  description="Кратеры от снарядов с выбросами грунта и гари"
                  checked={config.post_war.craters}
                  onChange={(c) => update('post_war', { ...config.post_war, craters: c })}
                />
                <GlassToggle
                  label="Завалы и обгоревшие деревья"
                  description="Осыпавшиеся кирпичи/щебень вокруг руин и голые стволы"
                  checked={config.post_war.rubble}
                  onChange={(c) => update('post_war', { ...config.post_war, rubble: c })}
                />
              </div>
            </InteractiveGlassCard>

            <InteractiveGlassCard className="p-5 space-y-4">
              <h3 className="font-display font-semibold text-[15px] text-ink-primary">
                Быстрые сценарии
              </h3>
              <div className="grid grid-cols-1 gap-2.5">
                {[
                  {
                    title: 'Локальные повреждения',
                    sub: '35% · выборочные пробоины, разбитые окна, редкий дым',
                    cfg: { enabled: true, destruction: 0.35, fires: true, craters: false, rubble: true },
                  },
                  {
                    title: 'После боёв',
                    sub: '65% · обрушенные крыши, воронки, пожары, завалы и голые деревья',
                    cfg: { enabled: true, destruction: 0.65, fires: true, craters: true, rubble: true },
                  },
                  {
                    title: 'Тотальные руины',
                    sub: '95% · почти все здания разрушены, сильные пожары и кратеры',
                    cfg: { enabled: true, destruction: 0.95, fires: true, craters: true, rubble: true },
                  },
                  {
                    title: 'Обычный мир',
                    sub: 'Отключить все разрушения',
                    cfg: { enabled: false, destruction: 0.65, fires: true, craters: true, rubble: true },
                  },
                ].map((sc) => (
                  <button
                    key={sc.title}
                    type="button"
                    onClick={() => update('post_war', sc.cfg)}
                    className={`text-left p-3.5 rounded-xl border transition-all active:scale-[0.99] ${
                      config.post_war.enabled === sc.cfg.enabled &&
                      (!sc.cfg.enabled || Math.abs(config.post_war.destruction - sc.cfg.destruction) < 0.05)
                        ? 'glass-strong border-accent shadow-[var(--shadow-accent-glow)]'
                        : 'glass border-[var(--color-border-primary)] hover:border-[var(--glass-border-hover)]'
                    }`}
                  >
                    <div className="text-[13px] font-semibold text-ink-primary">{sc.title}</div>
                    <div className="text-[11px] text-ink-muted mt-0.5">{sc.sub}</div>
                  </button>
                ))}
              </div>
            </InteractiveGlassCard>
          </div>
        )}
      </div>
    </div>
  );
};
