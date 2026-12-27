import React, { useEffect, useRef } from "react";

/**
 * Optimized for Tauri's native WebViews (especially WebKit).
 *
 * The previous version set `shadowBlur` on every star every frame. Canvas
 * shadows are a software-rendered path in WebKit/WebKitGTK and were the
 * main cause of stutter, on top of an uncapped devicePixelRatio (4x the
 * pixels on retina) and a `ctx.scale(dpr)` that compounded on every
 * resize. This version:
 * - draws each star's glow from a single pre-rendered radial sprite
 *   (`drawImage`, hardware accelerated everywhere) — no shadowBlur,
 * - renders at 1x backing resolution (ambient scene; CSS upscales),
 * - caps the loop at 30 fps with delta-time motion,
 * - cancels its RAF on unmount and pauses while hidden/off-screen,
 * - draws one static frame under `prefers-reduced-motion`.
 */

const STAR_COLORS = [
  "#ffffff",
  "#ffd700",
  "#00d4b4",
  "#a1c4fd",
  "#ff74d0",
  ...Array(98).fill("#fff"),
];
const FRAME_BUDGET_MS = 1000 / 30;

interface Star {
  x: number;
  y: number;
  radius: number;
  color: string;
  dy: number; // px per second, upward
  phase: number;
  twinkleSpeed: number;
}

const StarryBackground: React.FC = () => {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d", { alpha: true });
    if (!ctx) return;

    const reducedMotion =
      window.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? false;

    // Pre-rendered soft glow sprite (white; tinted per star via globalAlpha
    // + a solid core). Replaces per-frame shadowBlur entirely.
    const glowSprite = document.createElement("canvas");
    glowSprite.width = 32;
    glowSprite.height = 32;
    const glowCtx = glowSprite.getContext("2d");
    if (glowCtx) {
      const gradient = glowCtx.createRadialGradient(16, 16, 0, 16, 16, 16);
      gradient.addColorStop(0, "rgba(255,255,255,0.9)");
      gradient.addColorStop(0.35, "rgba(255,255,255,0.35)");
      gradient.addColorStop(1, "rgba(255,255,255,0)");
      glowCtx.fillStyle = gradient;
      glowCtx.fillRect(0, 0, 32, 32);
    }

    let width = 0;
    let height = 0;
    let stars: Star[] = [];

    const makeStar = (x?: number, y?: number): Star => ({
      x: x ?? Math.random() * Math.max(width, 1),
      y: y ?? Math.random() * Math.max(height, 1),
      radius: 0.5 + Math.random() * 1.1,
      color: STAR_COLORS[Math.floor(Math.random() * STAR_COLORS.length)],
      dy: -(4 + Math.random() * 14),
      phase: Math.random() * Math.PI * 2,
      twinkleSpeed: 0.6 + Math.random() * 1.6,
    });

    const draw = (nowMs: number, dtSeconds: number) => {
      ctx.clearRect(0, 0, width, height);
      const t = nowMs / 1000;
      for (const star of stars) {
        if (!reducedMotion) {
          star.y += star.dy * dtSeconds;
          if (star.y < -4) Object.assign(star, makeStar(undefined, height + 4));
        }
        const twinkle = reducedMotion
          ? 0.8
          : 0.55 + 0.45 * Math.sin(t * star.twinkleSpeed + star.phase);
        // Soft glow sprite…
        const glowSize = star.radius * 9;
        ctx.globalAlpha = twinkle * 0.55;
        ctx.drawImage(glowSprite, star.x - glowSize / 2, star.y - glowSize / 2, glowSize, glowSize);
        // …plus a crisp core. No shadows, no strokes.
        ctx.globalAlpha = 0.5 + 0.5 * twinkle;
        ctx.fillStyle = star.color;
        ctx.beginPath();
        ctx.arc(star.x, star.y, star.radius, 0, Math.PI * 2);
        ctx.fill();
      }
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
      // Motion delta spans the skipped frames, so speed is frame-rate
      // independent at the capped 30 fps.
      const motionDt = lastDraw ? Math.min(0.1, (now - lastDraw) / 1000) : 0;
      lastDraw = now;
      draw(now, motionDt);
    };

    const resize = () => {
      const prevWidth = width;
      const prevHeight = height;
      width = window.innerWidth;
      height = window.innerHeight;
      // 1x backing store at CSS size — the CSS gradient backdrop hides the
      // slight softness, and motion stays smooth at a quarter of the cost
      // of retina rendering.
      canvas.width = width;
      canvas.height = height;
      canvas.style.width = `${width}px`;
      canvas.style.height = `${height}px`;
      ctx.setTransform(1, 0, 0, 1, 0, 0);
      if (prevWidth > 0 && prevHeight > 0 && stars.length) {
        // Keep the field instead of re-rolling every star on resize.
        for (const star of stars) {
          star.x *= width / prevWidth;
          star.y *= height / prevHeight;
        }
      } else {
        stars = Array.from({ length: 150 }, () => makeStar());
      }
      lastDraw = 0;
      draw(performance.now(), 0);
    };

    const wake = () => {
      if (!raf) {
        lastDraw = 0;
        raf = requestAnimationFrame(frame);
      }
    };
    const onVisibility = () => wake();
    const intersection = new IntersectionObserver((entries) => {
      visible = entries.some((entry) => entry.isIntersecting);
      if (visible) wake();
    });
    intersection.observe(canvas);

    resize();
    if (reducedMotion) {
      draw(performance.now(), 0);
    } else {
      wake();
    }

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
    <canvas
      ref={canvasRef}
      className="w-full h-full fixed inset-0 -z-10 overflow-hidden"
      style={{
        background:
          "linear-gradient(to bottom, rgba(0, 0, 0, 0.2), rgba(0, 0, 0, 0.6))",
      }}
    />
  );
};

export default StarryBackground;
