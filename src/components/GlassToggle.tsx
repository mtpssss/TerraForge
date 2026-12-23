import React from 'react';
import { motion } from 'framer-motion';

interface GlassToggleProps {
  label: string;
  description?: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
}

export const GlassToggle: React.FC<GlassToggleProps> = ({
  label,
  description,
  checked,
  onChange,
}) => {
  return (
    <button
      type="button"
      onClick={() => onChange(!checked)}
      className="w-full flex items-center justify-between gap-3 py-2 px-2.5 rounded-xl hover:bg-tertiary/50 transition-colors text-left active:scale-[0.99]"
    >
      <div className="min-w-0">
        <div className="text-[13px] font-medium text-ink-primary">{label}</div>
        {description && (
          <div className="text-[11px] text-ink-muted leading-snug mt-0.5">{description}</div>
        )}
      </div>
      <div
        className={`relative w-10 h-5.5 shrink-0 rounded-full p-0.5 border transition-colors ${
          checked
            ? 'bg-accent border-accent'
            : 'bg-tertiary border-[var(--color-border-secondary)]'
        }`}
        style={{ height: 22 }}
      >
        <motion.div
          animate={{ x: checked ? 18 : 0 }}
          transition={{ type: 'spring', stiffness: 460, damping: 32 }}
          className={`w-4 h-4 rounded-full shadow-sm ${
            checked ? 'bg-ink-inverse' : 'bg-ink-muted'
          }`}
        />
      </div>
    </button>
  );
};
