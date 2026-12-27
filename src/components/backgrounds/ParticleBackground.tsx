import { useEffect, useRef } from "react";

/**
 * Optimized for Tauri WebViews. The original linked every particle pair
 * (O(n^2) distance checks + one `stroke()` per link, n = ~830 on a 4K
 * screen: ~340k checks per frame, which is what made WebKit stutter).
 * This version:
 * - caps the particle count (density-based, max 150),
 * - finds neighbours with a spatial grid instead of the all-pairs loop,
 * - batches link strokes into 4 alpha buckets (4 strokes per frame),
 * - sets fill/stroke styles once instead of per particle/frame,
 * - uses delta-time motion capped at 30 fps, cancels its RAF on unmount,
 *   pauses while hidden/off-screen, static frame for reduced motion.
 */

const FRAME_BUDGET_MS = 1000 / 30;
const MAX_PARTICLES = 150;
const MAX_DISTANCE = 120;

interface Particle {
  x: number;
  y: number;
  vx: number; // px per second
  vy: number;
}

const ParticleBackground: React.FC = () => {
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d", { alpha: true });
    if (!ctx) return;

    const reducedMotion =
      window.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? false;

    let width = window.innerWidth;
    let height = window.innerHeight;
    let particles: Particle[] = [];

    const particleCount = () =>
      Math.max(24, Math.min(MAX_PARTICLES, Math.floor((width * height) / 16000)));

    const spawn = (existing?: Particle): Particle => {
      const base = 30; // px per second, matches the old 0.5px/frame at 60fps
      return {
        x: existing ? existing.x * (width / Math.max(existing.x, 1)) : Math.random() * width,
        y: Math.random() * height,
        vx: (Math.random() - 0.5) * base,
        vy: (Math.random() - 0.5) * base,
      };
    };

    const reseed = () => {
      particles = Array.from({ length: particleCount() }, () => spawn());
    };

    const drawLinks = () => {
      // Spatial grid: cell = link radius, so only neighbouring cells can
      // contain a particle within MAX_DISTANCE.
      const cell = MAX_DISTANCE;
      const grid = new Map<string, number[]>();
      for (let i = 0; i < particles.length; i++) {
        const key = `${Math.floor(particles[i].x / cell)},${Math.floor(particles[i].y / cell)}`;
        const bucket = grid.get(key);
        if (bucket) bucket.push(i);
        else grid.set(key, [i]);
      }

      // Bucket links by alpha so the whole frame is 4 strokes, not one
      // beginPath/stroke per link.
      const buckets: [number, [number, number, number, number][]][] = [
        [0.85, []],
        [0.6, []],
        [0.35, []],
        [0.15, []],
      ];
      const maxD2 = MAX_DISTANCE * MAX_DISTANCE;

      for (let i = 0; i < particles.length; i++) {
        const p = particles[i];
        const cx = Math.floor(p.x / cell);
        const cy = Math.floor(p.y / cell);
        // Forward half of the 3x3 neighbourhood (plus same cell, j > i).
        for (let gx = cx; gx <= cx + 1; gx++) {
          for (let gy = cy - 1; gy <= cy + 1; gy++) {
            if (gx === cx && gy < cy) continue;
            const bucket = grid.get(`${gx},${gy}`);
            if (!bucket) continue;
            for (const j of bucket) {
              if (j <= i) continue;
              const q = particles[j];
              const dx = p.x - q.x;
              const dy = p.y - q.y;
              const d2 = dx * dx + dy * dy;
              if (d2 >= maxD2) continue;
              const ratio = 1 - Math.sqrt(d2) / MAX_DISTANCE;
              const slot = ratio > 0.75 ? 0 : ratio > 0.5 ? 1 : ratio > 0.25 ? 2 : 3;
              buckets[slot][1].push([p.x, p.y, q.x, q.y]);
            }
          }
        }
      }

      ctx.lineWidth = 0.5;
      ctx.strokeStyle = "#888888";
      for (const [alpha, segments] of buckets) {
        if (!segments.length) continue;
        ctx.globalAlpha = alpha * 0.7;
        ctx.beginPath();
        for (const [x1, y1, x2, y2] of segments) {
          ctx.moveTo(x1, y1);
          ctx.lineTo(x2, y2);
        }
        ctx.stroke();
      }
    };

    const draw = (dtSeconds: number) => {
      ctx.clearRect(0, 0, width, height);
      if (!reducedMotion) {
        for (const particle of particles) {
          particle.x += particle.vx * dtSeconds;
          particle.y += particle.vy * dtSeconds;
          if (particle.x > width || particle.x < 0) particle.vx = -particle.vx;
          if (particle.y > height || particle.y < 0) particle.vy = -particle.vy;
          particle.x = Math.min(Math.max(particle.x, 0), width);
          particle.y = Math.min(Math.max(particle.y, 0), height);
        }
      }
      ctx.globalAlpha = 0.7;
      ctx.fillStyle = "#888888";
      ctx.beginPath();
      for (const particle of particles) {
        ctx.moveTo(particle.x + 1.5, particle.y);
        ctx.arc(particle.x, particle.y, 1.5, 0, Math.PI * 2);
      }
      ctx.fill();
      drawLinks();
      ctx.globalAlpha = 1;
    };

    let raf = 0;
    let lastDraw = 0;
    let visible = true;

    const frame = (now: number) => {
      raf = requestAnimationFrame(frame);
      if (document.hidden || !visible) {
        lastDraw = 0;
        return;
      }
      if (now - lastDraw < FRAME_BUDGET_MS) return;
      const dt = lastDraw ? Math.min(0.1, (now - lastDraw) / 1000) : 0;
      lastDraw = now;
      draw(dt);
    };

    const wake = () => {
      if (!raf) {
        lastDraw = 0;
        raf = requestAnimationFrame(frame);
      }
    };

    const resize = () => {
      width = window.innerWidth;
      height = window.innerHeight;
      canvas.width = width; // 1x backing store
      canvas.height = height;
      reseed();
      draw(0);
    };

    const onVisibility = () => wake();
    const intersection = new IntersectionObserver((entries) => {
      visible = entries.some((entry) => entry.isIntersecting);
      if (visible) wake();
    });
    intersection.observe(canvas);

    resize();
    if (!reducedMotion) wake();

    window.addEventListener("resize", resize);
    document.addEventListener("visibilitychange", onVisibility);
    return () => {
      cancelAnimationFrame(raf);
      raf = 0;
      intersection.disconnect();
      window.removeEventListener("resize", resize);
      document.removeEventListener("visibilitychange", onVisibility);
    };
  }, []);

  return (
    <div id="particle-canvas" className="absolute top-0 left-0 w-full h-full z-0">
      <canvas
        ref={canvasRef}
        className="fixed inset-0 -z-10 overflow-hidden"
        aria-hidden="true"
      />
    </div>
  );
};

export default ParticleBackground;
