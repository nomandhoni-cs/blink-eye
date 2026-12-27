import React, { useEffect, useRef } from "react";

/**
 * Optimized for Tauri WebViews: the blob's linear gradient is now created
 * once per resize instead of every frame, the CSS `blur-3xl` filter (a
 * fullscreen re-blur on every frame in WebKit) is gone, motion is
 * delta-time capped at 30 fps, and the RAF loop is actually cancelled on
 * unmount and paused while hidden/off-screen. Reduced motion draws one
 * static frame.
 */

const FRAME_BUDGET_MS = 1000 / 30;

// Define the type for a point in the blob path
type Point = [number, number];

// Function to generate a random blob path
const generateRandomBlobPath = (numPoints: number): Point[] => {
  const path: Point[] = [];
  for (let i = 0; i < numPoints; i++) {
    const x = Math.random() * 100; // Random x coordinate (0 to 100%)
    const y = Math.random() * 100; // Random y coordinate (0 to 100%)
    path.push([x, y]);
  }
  return path;
};

const PolygonAnimation: React.FC = () => {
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
    let gradient: CanvasGradient | null = null;

    const rebuildGradient = () => {
      gradient = ctx.createLinearGradient(0, 0, width, height);
      gradient.addColorStop(0, "#FE4C55");
      gradient.addColorStop(1, "#FEF4E2");
    };

    const blobPath: Point[] = generateRandomBlobPath(10);

    const drawBlob = (timeSeconds: number) => {
      if (!gradient) rebuildGradient();
      ctx.clearRect(0, 0, width, height);
      const scale = 1 + Math.sin(timeSeconds * 0.6) * 0.5;
      const offsetX = Math.sin(timeSeconds * 0.12) * 50;
      const offsetY = Math.cos(timeSeconds * 0.12) * 50;

      ctx.save();
      ctx.translate(width / 2, height / 2);
      ctx.scale(scale, scale);
      ctx.translate(-width / 2 + offsetX, -height / 2 + offsetY);

      ctx.beginPath();
      ctx.moveTo((blobPath[0][0] / 100) * width, (blobPath[0][1] / 100) * height);
      for (const [x, y] of blobPath) {
        ctx.lineTo((x / 100) * width, (y / 100) * height);
      }
      ctx.closePath();
      ctx.fillStyle = gradient;
      ctx.fill();
      ctx.strokeStyle = "rgba(0, 0, 0, 0.3)";
      ctx.stroke();
      ctx.restore();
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
      drawBlob((now - start) / 1000);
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
      rebuildGradient();
      drawBlob(reducedMotion ? 0 : (performance.now() - start) / 1000);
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
    <canvas
      ref={canvasRef}
      className="fixed inset-0 -z-10 overflow-hidden"
      aria-hidden="true"
    />
  );
};

export default PolygonAnimation;
