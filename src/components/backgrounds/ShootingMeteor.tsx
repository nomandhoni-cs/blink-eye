import React, { useEffect, useRef } from "react";

/**
 * Optimized for Tauri WebViews (WebKit in particular): the previous version
 * allocated a `CanvasGradient` per meteor per frame and never cancelled its
 * RAF loop. Meteors are now two stroked segments (faint trail + bright
 * head) with round caps — visually near-identical, no per-frame allocation —
 * on a 1x backing store with delta-time motion capped at 30 fps, paused
 * while hidden/off-screen, and a single static frame for reduced motion.
 */

const FRAME_BUDGET_MS = 1000 / 30;

interface Meteor {
  x: number;
  y: number;
  length: number; // px
  vx: number; // px per second
  vy: number;
  opacity: number;
}

const ShootingMeteor: React.FC<{ number?: number }> = ({ number = 20 }) => {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d", { alpha: true });
    if (!ctx) return;

    const reducedMotion =
      window.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? false;

    let width = window.innerWidth;
    let height = window.innerHeight;

    const respawn = (meteor: Meteor) => {
      meteor.x = Math.random() * width;
      meteor.y = (Math.random() * height) / 2;
      meteor.length = 30 + Math.random() * 50;
      meteor.vx = 30 + Math.random() * 90;
      meteor.vy = 30 + Math.random() * 90;
      meteor.opacity = 0.5 + Math.random() * 0.5;
    };

    const meteors: Meteor[] = Array.from(
      { length: Math.min(Math.max(number, 0), 40) },
      () => {
        const meteor: Meteor = { x: 0, y: 0, length: 0, vx: 0, vy: 0, opacity: 0 };
        respawn(meteor);
        // Stagger the first frame so meteors aren't all on screen at once.
        meteor.x = Math.random() * width;
        meteor.y = Math.random() * height;
        return meteor;
      },
    );

    const draw = (dtSeconds: number) => {
      ctx.clearRect(0, 0, width, height);
      ctx.lineCap = "round";
      for (const meteor of meteors) {
        if (!reducedMotion) {
          meteor.x += meteor.vx * dtSeconds;
          meteor.y += meteor.vy * dtSeconds;
          if (meteor.x > width || meteor.y > height) respawn(meteor);
        }
        const tailX = meteor.x - meteor.length;
        const tailY = meteor.y - meteor.length;
        const headX = meteor.x - meteor.length * 0.35;
        const headY = meteor.y - meteor.length * 0.35;
        // Faint full trail, then the brighter head segment. Two strokes
        // with solid colours instead of a fresh gradient per meteor.
        ctx.globalAlpha = meteor.opacity * 0.35;
        ctx.strokeStyle = "#64748b";
        ctx.lineWidth = 2;
        ctx.beginPath();
        ctx.moveTo(tailX, tailY);
        ctx.lineTo(meteor.x, meteor.y);
        ctx.stroke();
        ctx.globalAlpha = meteor.opacity;
        ctx.lineWidth = 3;
        ctx.beginPath();
        ctx.moveTo(headX, headY);
        ctx.lineTo(meteor.x, meteor.y);
        ctx.stroke();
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
      canvas.width = width; // 1x backing store; see StarryBackground.
      canvas.height = height;
      draw(0);
    };

    const onVisibility = () => wake();
    const intersection = new IntersectionObserver((entries) => {
      visible = entries.some((entry) => entry.isIntersecting);
      if (visible) wake();
    });
    intersection.observe(canvas);

    resize();
    if (reducedMotion) {
      draw(0);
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
  }, [number]);

  return (
    <canvas
      ref={canvasRef}
      className="fixed inset-0 -z-10"
      aria-hidden="true"
    />
  );
};

export default ShootingMeteor;
