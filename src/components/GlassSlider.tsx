import React, { useRef, useState } from 'react';
import { RollingNumber } from './RollingNumber';

interface GlassSliderProps {
  label: string;
  description?: string;
  value: number;
  min: number;
  max: number;
  step?: number;
  decimals?: number;
  suffix?: string;
  onChange: (value: number) => void;
}

/**
 * Smooth PointerEvent slider using setPointerCapture with ZERO CSS transitions while dragging.
 */
export const GlassSlider: React.FC<GlassSliderProps> = ({
  label,
  description,
  value,
  min,
  max,
  step = 0.1,
  decimals = 1,
  suffix = '',
  onChange,
}) => {
  const trackRef = useRef<HTMLDivElement | null>(null);
  const [dragging, setDragging] = useState(false);

  const clamped = Math.max(min, Math.min(max, value));
  const pct = max === min ? 0 : ((clamped - min) / (max - min)) * 100;

  const updateFromClientX = (clientX: number, snap: boolean) => {
    const el = trackRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const ratio = Math.max(0, Math.min(1, (clientX - rect.left) / rect.width));
    let next = min + ratio * (max - min);
    if (snap && step > 0) {
      next = Math.round(next / step) * step;
    } else if (step >= 1) {
      next = Math.round(next / step) * step;
    }
    onChange(Number(Math.max(min, Math.min(max, next)).toFixed(Math.max(decimals, 2))));
  };

  return (
    <div className="space-y-2 select-none">
      <div className="flex items-center justify-between gap-2">
        <div className="min-w-0">
          <div className="text-[13px] font-medium text-ink-primary truncate">{label}</div>
          {description && (
            <div className="text-[11px] text-ink-muted leading-tight mt-0.5">{description}</div>
          )}
        </div>
        <div className="px-2 py-0.5 rounded-md bg-tertiary/70 border border-[var(--color-border-primary)] text-[12px] text-ink-primary shrink-0">
          <RollingNumber value={clamped} decimals={decimals} suffix={suffix} />
        </div>
      </div>

      <div
        ref={trackRef}
        onPointerDown={(e) => {
          e.currentTarget.setPointerCapture(e.pointerId);
          setDragging(true);
          updateFromClientX(e.clientX, false);
        }}
        onPointerMove={(e) => {
          if (!dragging) return;
          updateFromClientX(e.clientX, false);
        }}
        onPointerUp={(e) => {
          if (dragging) {
            setDragging(false);
            updateFromClientX(e.clientX, true);
          }
          if (e.currentTarget.hasPointerCapture(e.pointerId)) {
            e.currentTarget.releasePointerCapture(e.pointerId);
          }
        }}
        className="relative h-5 flex items-center cursor-pointer touch-none"
      >
        <div className="w-full h-1.5 rounded-full bg-tertiary border border-[var(--color-border-primary)] overflow-hidden">
          <div
            style={{ width: `${pct}%` }}
            className={`h-full rounded-full bg-accent ${
              dragging ? '' : 'transition-[width] duration-150 ease-out'
            }`}
          />
        </div>
        <div
          style={{ left: `${pct}%` }}
          className={`absolute -translate-x-1/2 w-3.5 h-3.5 rounded-full bg-accent border-2 border-primary shadow-md ${
            dragging ? 'scale-110' : 'transition-[left,transform] duration-150 ease-out'
          }`}
        />
      </div>
    </div>
  );
};
