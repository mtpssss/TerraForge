import React, { useEffect, useRef } from 'react';

/**
 * High-FPS behind-the-glass ambient topographic contour & drifting particle canvas.
 * Driven by a single requestAnimationFrame loop writing directly to the canvas —
 * zero React setState on pointermove or animation ticks.
 */
export const AmbientCanvas: React.FC = () => {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const pointerRef = useRef({ x: -1000, y: -1000 });

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    let rafId = 0;
    let width = 0;
    let height = 0;
    const dpr = Math.min(window.devicePixelRatio || 1, 2);

    const resize = () => {
      width = window.innerWidth;
      height = window.innerHeight;
      canvas.width = Math.floor(width * dpr);
      canvas.height = Math.floor(height * dpr);
      canvas.style.width = `${width}px`;
      canvas.style.height = `${height}px`;
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    };
    resize();

    const particles = Array.from({ length: 42 }, (_, i) => ({
      x: Math.random() * width,
      y: Math.random() * height,
      vx: (Math.random() - 0.5) * 0.22,
      vy: (Math.random() - 0.5) * 0.22,
      size: 1 + (i % 3) * 0.65,
      glyph: i % 5 === 0 ? '+' : i % 7 === 0 ? '·' : '',
    }));

    const onPointerMove = (e: PointerEvent) => {
      pointerRef.current.x = e.clientX;
      pointerRef.current.y = e.clientY;
    };
    window.addEventListener('resize', resize);
    window.addEventListener('pointermove', onPointerMove, { passive: true });

    let t = 0;
    const render = () => {
      t += 0.004;
      const isDark = document.documentElement.classList.contains('dark');
      ctx.clearRect(0, 0, width, height);

      const lineColor = isDark ? 'rgba(255,255,255,0.045)' : 'rgba(10,10,12,0.05)';
      const dotColor = isDark ? 'rgba(255,255,255,0.22)' : 'rgba(10,10,12,0.18)';
      const glowColor = isDark ? 'rgba(255,255,255,0.06)' : 'rgba(10,10,12,0.035)';

      // Subtle drifting topographic contour waves
      ctx.strokeStyle = lineColor;
      ctx.lineWidth = 1;
      const rings = 9;
      for (let r = 0; r < rings; r++) {
        ctx.beginPath();
        const baseY = (height / (rings + 1)) * (r + 1);
        for (let x = 0; x <= width; x += 26) {
          const wave =
            Math.sin(x * 0.0032 + t * 1.4 + r * 0.7) * 24 +
            Math.cos(x * 0.0068 - t * 0.8 + r * 1.1) * 12;
          const px = pointerRef.current.x;
          const py = pointerRef.current.y;
          const dist = Math.hypot(x - px, baseY + wave - py);
          const pull = dist < 240 ? ((240 - dist) / 240) * 14 : 0;
          const y = baseY + wave + pull;
          if (x === 0) ctx.moveTo(x, y);
          else ctx.lineTo(x, y);
        }
        ctx.stroke();
      }

      // Soft cursor proximity halo behind glass
      if (pointerRef.current.x > -500) {
        const grad = ctx.createRadialGradient(
          pointerRef.current.x,
          pointerRef.current.y,
          10,
          pointerRef.current.x,
          pointerRef.current.y,
          280,
        );
        grad.addColorStop(0, glowColor);
        grad.addColorStop(1, 'transparent');
        ctx.fillStyle = grad;
        ctx.fillRect(0, 0, width, height);
      }

      // Drifting coordinate particles
      ctx.fillStyle = dotColor;
      ctx.font = '10px "JetBrains Mono", monospace';
      for (const p of particles) {
        p.x += p.vx;
        p.y += p.vy;
        if (p.x < -10) p.x = width + 10;
        if (p.x > width + 10) p.x = -10;
        if (p.y < -10) p.y = height + 10;
        if (p.y > height + 10) p.y = -10;

        if (p.glyph) {
          ctx.fillText(p.glyph, p.x, p.y);
        } else {
          ctx.beginPath();
          ctx.arc(p.x, p.y, p.size, 0, Math.PI * 2);
          ctx.fill();
        }
      }

      rafId = requestAnimationFrame(render);
    };

    rafId = requestAnimationFrame(render);
    return () => {
      cancelAnimationFrame(rafId);
      window.removeEventListener('resize', resize);
      window.removeEventListener('pointermove', onPointerMove);
    };
  }, []);

  return (
    <canvas
      ref={canvasRef}
      className="fixed inset-0 z-0 pointer-events-none select-none"
      aria-hidden="true"
    />
  );
};
