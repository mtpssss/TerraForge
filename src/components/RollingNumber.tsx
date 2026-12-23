import React from 'react';
import { motion } from 'framer-motion';

interface RollingNumberProps {
  value: number;
  decimals?: number;
  suffix?: string;
  prefix?: string;
  className?: string;
  groupThousands?: boolean;
}

const DIGITS = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9'];

/**
 * Mechanical odometer rolling digit drum.
 * Keys digits from the right so adding/removing leading digits never jumps lower places.
 */
export const RollingNumber: React.FC<RollingNumberProps> = ({
  value,
  decimals = 0,
  suffix = '',
  prefix = '',
  className = '',
  groupThousands = false,
}) => {
  const safeVal = Number.isFinite(value) ? value : 0;
  let formatted = safeVal.toFixed(decimals);
  if (groupThousands) {
    const [intPart, decPart] = formatted.split('.');
    const grouped = intPart.replace(/\B(?=(\d{3})+(?!\d))/g, ' ');
    formatted = decPart !== undefined ? `${grouped}.${decPart}` : grouped;
  }
  const chars = formatted.split('');
  const totalLen = chars.length;

  return (
    <span className={`inline-flex items-baseline tabular-nums font-mono ${className}`}>
      {prefix && <span className="mr-[1px]">{prefix}</span>}
      {chars.map((ch, idx) => {
        const placeFromRight = totalLen - 1 - idx;
        if (ch >= '0' && ch <= '9') {
          const digit = Number(ch);
          return (
            <span
              key={`d-${placeFromRight}`}
              className="relative inline-block overflow-hidden"
              style={{ height: '1.15em', width: '1ch', lineHeight: '1.15em' }}
            >
              <motion.span
                animate={{ y: `${-digit * 10}%` }}
                transition={{ type: 'spring', stiffness: 380, damping: 30, mass: 0.65 }}
                className="flex flex-col items-center"
              >
                {DIGITS.map((d) => (
                  <span key={d} style={{ height: '1.15em', lineHeight: '1.15em' }}>
                    {d}
                  </span>
                ))}
              </motion.span>
            </span>
          );
        }
        return (
          <span key={`s-${placeFromRight}`} className="inline-block">
            {ch === ' ' ? '\u00A0' : ch}
          </span>
        );
      })}
      {suffix && <span className="ml-[2px] opacity-70">{suffix}</span>}
    </span>
  );
};
