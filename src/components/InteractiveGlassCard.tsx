import React, { useRef } from 'react';
import { motion, useMotionTemplate, useMotionValue, useSpring } from 'framer-motion';

interface InteractiveGlassCardProps {
  children: React.ReactNode;
  className?: string;
  tiltMax?: number;
  strong?: boolean;
  onClick?: () => void;
}

/**
 * Tactile cursor-depressed 3D tilt glass card with radial pointer spotlight
 * and specular top border. Zero React re-renders during pointer tracking.
 */
export const InteractiveGlassCard: React.FC<InteractiveGlassCardProps> = ({
  children,
  className = '',
  tiltMax = 4.2,
  strong = false,
  onClick,
}) => {
  const ref = useRef<HTMLDivElement | null>(null);
  const safeTilt = Math.max(0, Math.min(6, tiltMax));

  const mouseX = useMotionValue(-300);
  const mouseY = useMotionValue(-300);
  const rotX = useMotionValue(0);
  const rotY = useMotionValue(0);
  const hoverAlpha = useMotionValue(0);

  const springConfig = { stiffness: 260, damping: 24, mass: 0.55 };
  const smoothRotX = useSpring(rotX, springConfig);
  const smoothRotY = useSpring(rotY, springConfig);
  const smoothAlpha = useSpring(hoverAlpha, { stiffness: 300, damping: 28 });

  const spotlight = useMotionTemplate`radial-gradient(320px circle at ${mouseX}px ${mouseY}px, var(--glass-spotlight), transparent 72%)`;

  const handlePointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    const el = ref.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const x = e.clientX - rect.left;
    const y = e.clientY - rect.top;
    mouseX.set(x);
    mouseY.set(y);
    const nx = (x / rect.width - 0.5) * 2;
    const ny = (y / rect.height - 0.5) * 2;
    // Depress the corner under the cursor
    rotX.set(ny * safeTilt);
    rotY.set(-nx * safeTilt);
  };

  const handlePointerEnter = () => {
    hoverAlpha.set(1);
  };

  const handlePointerLeave = () => {
    hoverAlpha.set(0);
    rotX.set(0);
    rotY.set(0);
    mouseX.set(-300);
    mouseY.set(-300);
  };

  return (
    <motion.div
      ref={ref}
      onClick={onClick}
      onPointerMove={handlePointerMove}
      onPointerEnter={handlePointerEnter}
      onPointerLeave={handlePointerLeave}
      style={{
        rotateX: smoothRotX,
        rotateY: smoothRotY,
        transformPerspective: 950,
      }}
      className={`relative rounded-2xl ${strong ? 'glass-strong' : 'glass'} ${className}`}
    >
      {/* Top 1px specular highlight */}
      <div
        className="pointer-events-none absolute inset-x-4 top-0 h-px rounded-full"
        style={{
          background:
            'linear-gradient(90deg, transparent, var(--color-border-specular), transparent)',
        }}
      />
      {/* Radial surface spotlight */}
      <motion.div
        className="pointer-events-none absolute inset-0 rounded-2xl"
        style={{
          background: spotlight,
          opacity: smoothAlpha,
        }}
      />
      <div className="relative z-10 h-full">{children}</div>
    </motion.div>
  );
};
