import React, { useEffect, useRef } from "react";

/**
 * Optimized for Tauri WebViews: this canvas is a soft blurred gradient by
 * design, so it now renders into a half-resolution backing store that CSS
 * upscales (invisible for a gradient, 4x cheaper to paint), and the old
 * CSS `blur-3xl` filter — which forced WebKit to re-blur the whole layer
 * every frame — is gone. Also: real resize handling (the canvas used to
 * stay at the 300x150 default), a 30 fps cap, delta-time motion, pause
 * while hidden/off-screen, and a static frame for reduced motion.
 */

const FRAME_BUDGET_MS = 1000 / 30;
const RENDER_SCALE = 0.5;

const PlainGradientAnimation: React.FC = () => {
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d", { alpha: true });
    if (!ctx) return;

    const reducedMotion =
      window.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? false;
    const colors = ["#004643", "#001e1d", "#0a4a3b", "#1a2e2b"];

    const draw = (timeSeconds: number) => {
      const { width, height } = canvas;
      if (!width || !height) return;
      const gradientX = Math.sin(timeSeconds * 0.8) * width * 0.25;
      const gradientY = Math.cos(timeSeconds * 0.8) * height * 0.25;
      const gradient = ctx.createRadialGradient(
        width / 2 + gradientX,
        height / 2 + gradientY,
        0,
        width / 2,
        height / 2,
        width / 1.5,
      );
      gradient.addColorStop(0, colors[0]);
      gradient.addColorStop(0.5, colors[1]);
      gradient.addColorStop(0.75, colors[2]);
      gradient.addColorStop(1, colors[3]);
      ctx.fillStyle = gradient;
      ctx.fillRect(0, 0, width, height);
    };

    let raf = 0;
    let lastDraw = 0;
    let visible = true;
    const start = performance.now();

    const frame = (now: number) => {
      raf = requestAnimationFrame(frame);
      if (document.hidden || !visible) {
        lastDraw = 0;
        return;
      }
      if (now - lastDraw < FRAME_BUDGET_MS) return;
      lastDraw = now;
      draw((now - start) / 1000);
    };

    const wake = () => {
      if (!raf) {
        lastDraw = 0;
        raf = requestAnimationFrame(frame);
      }
    };

    const resize = () => {
      canvas.width = Math.max(1, Math.round(window.innerWidth * RENDER_SCALE));
      canvas.height = Math.max(1, Math.round(window.innerHeight * RENDER_SCALE));
      draw(reducedMotion ? 0 : (performance.now() - start) / 1000);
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

  // No `blur-3xl`/`transform-gpu`: the backing store is already soft, and a
  // CSS blur filter on an animating fullscreen layer is a known WebKit
  // repaint sink.
  return (
    <canvas
      ref={canvasRef}
      className="w-full h-full fixed inset-0 -z-10 overflow-hidden"
      aria-hidden="true"
    />
  );
};

export default PlainGradientAnimation;
