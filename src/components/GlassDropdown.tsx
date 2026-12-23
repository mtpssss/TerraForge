import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { ChevronDown, Check } from 'lucide-react';
import { AnimatePresence, motion } from 'framer-motion';

export interface DropdownOption<T extends string> {
  value: T;
  label: string;
  sub?: string;
}

interface GlassDropdownProps<T extends string> {
  value: T;
  options: DropdownOption<T>[];
  onChange: (value: T) => void;
  className?: string;
}

/**
 * React Portal dropdown so overflow-hidden glass cards never clip menus.
 */
export function GlassDropdown<T extends string>({
  value,
  options,
  onChange,
  className = '',
}: GlassDropdownProps<T>) {
  const [open, setOpen] = useState(false);
  const triggerRef = useRef<HTMLButtonElement | null>(null);
  const menuRef = useRef<HTMLDivElement | null>(null);
  const [pos, setPos] = useState({ top: 0, left: 0, width: 160 });

  const current = options.find((o) => o.value === value) || options[0];

  useEffect(() => {
    if (!open) return;
    const updatePos = () => {
      const r = triggerRef.current?.getBoundingClientRect();
      if (!r) return;
      setPos({ top: r.bottom + 6, left: r.left, width: Math.max(r.width, 160) });
    };
    updatePos();

    const onDown = (e: MouseEvent) => {
      if (
        !triggerRef.current?.contains(e.target as Node) &&
        !menuRef.current?.contains(e.target as Node)
      ) {
        setOpen(false);
      }
    };
    window.addEventListener('mousedown', onDown);
    window.addEventListener('resize', updatePos);
    return () => {
      window.removeEventListener('mousedown', onDown);
      window.removeEventListener('resize', updatePos);
    };
  }, [open]);

  return (
    <>
      <button
        ref={triggerRef}
        type="button"
        onClick={() => setOpen((o) => !o)}
        className={`h-10 px-3 rounded-xl glass flex items-center justify-between gap-2 text-[13px] font-medium text-ink-primary hover:border-[var(--glass-border-hover)] transition-colors active:scale-[0.98] ${className}`}
      >
        <span className="truncate">{current?.label}</span>
        <ChevronDown
          size={15}
          className={`text-ink-muted shrink-0 transition-transform ${open ? 'rotate-180' : ''}`}
        />
      </button>

      {createPortal(
        <AnimatePresence>
          {open && (
            <motion.div
              ref={menuRef}
              initial={{ opacity: 0, y: -6, scale: 0.97 }}
              animate={{ opacity: 1, y: 0, scale: 1 }}
              exit={{ opacity: 0, y: -6, scale: 0.97 }}
              transition={{ duration: 0.14 }}
              style={{
                position: 'fixed',
                top: pos.top,
                left: pos.left,
                minWidth: pos.width,
                zIndex: 9999,
              }}
              className="glass-strong rounded-xl p-1.5 shadow-2xl"
            >
              {options.map((opt) => {
                const active = opt.value === value;
                return (
                  <button
                    key={opt.value}
                    type="button"
                    onClick={() => {
                      onChange(opt.value);
                      setOpen(false);
                    }}
                    className={`w-full px-2.5 py-2 rounded-lg flex items-center justify-between gap-3 text-left transition-colors ${
                      active
                        ? 'bg-accent text-ink-inverse'
                        : 'text-ink-primary hover:bg-tertiary/70'
                    }`}
                  >
                    <div>
                      <div className="text-[13px] font-medium">{opt.label}</div>
                      {opt.sub && (
                        <div
                          className={`text-[10px] ${
                            active ? 'opacity-75' : 'text-ink-muted'
                          }`}
                        >
                          {opt.sub}
                        </div>
                      )}
                    </div>
                    {active && <Check size={14} />}
                  </button>
                );
              })}
            </motion.div>
          )}
        </AnimatePresence>,
        document.body,
      )}
    </>
  );
}
