import React, { useEffect, useRef } from "react";
import { useReminderDarkMode } from "./react-bits/useReminderDarkMode";

/**
 * Shooting Meteor — a sparse, cinematic meteor shower, rebuilt for Tauri.
 *
 * The previous version rained 40 identical grey 3px strokes at one fixed
 * angle, all the time: readable as falling sticks, not meteors. This one
 * is built around how real meteor showers look and behave:
 *
 * - A handful of meteors at a time (the `number` prop is now the maximum
 *   number visible simultaneously), spawning on a loose schedule with
 *   occasional bursts instead of constant rain.
 * - Every meteor radiates from the same direction with a slight jitter,
 *   like a real shower's radiant, at varied speeds and lengths.
 * - Trails are pre-rendered sprites — a tapered gradient that fades into
 *   the tail behind a glowing head — so per-frame cost stays at a few
 *   `drawImage` calls with zero per-frame gradient allocation (the
 *   software-renderer trap that made the original version stutter).
 * - Each meteor fades in as it enters and out as it leaves, with depth
 *   cues from length, width, brightness and warmth (rare warm fireballs).
 * - The sky itself is baked once per resize into an offscreen canvas:
 *   a deep gradient, faint nebula tints and a static starfield, plus a
 *   small set of twinkling stars drawn per frame.
 *
 * Rendering stays Tauri-friendly: 1x backing store, 30 fps cap, delta-time
 * motion, paused while hidden/off-screen, one static frame under
 * `prefers-reduced-motion`, and a pale dawn palette in light mode.
 */

const FRAME_BUDGET_MS = 1000 / 30;
const SPRITE_W = 320;
const SPRITE_H = 96;
const HEAD_X = 252;
const HEAD_Y = 48;
const TRAIL_LEN = 252;

type Rgb = [number, number, number];

const rgba = (c: Rgb, a: number) => `rgba(${c[0]}, ${c[1]}, ${c[2]}, ${a})`;

interface Meteor {
  x: number;
  y: number;
  vx: number;
  vy: number;
  angle: number;
  length: number;
  widthScale: number;
  opacity: number;
  sprite: HTMLCanvasElement;
  age: number;
  life: number;
}

interface Twinkle {
  x: number;
  y: number;
  r: number;
  color: Rgb;
  phase: number;
  speed: number;
}

interface SpriteSpec {
  mid: Rgb;
  head: Rgb;
}

const SPRITES_DARK: SpriteSpec[] = [
  { mid: [125, 170, 255], head: [214, 234, 255] }, // ice blue (common)
  { mid: [94, 221, 205], head: [196, 250, 240] }, // teal
  { mid: [255, 178, 102], head: [255, 228, 178] }, // warm fireball (rare)
];

const SPRITES_LIGHT: SpriteSpec[] = [
  { mid: [99, 102, 241], head: [67, 56, 202] },
  { mid: [13, 148, 136], head: [15, 118, 110] },
  { mid: [217, 119, 6], head: [180, 83, 9] },
];

function smoothstep(edge0: number, edge1: number, x: number): number {
  const t = Math.min(1, Math.max(0, (x - edge0) / (edge1 - edge0)));
  return t * t * (3 - 2 * t);
}

/** One tapered, glowing meteor trail pointing +x, head at (HEAD_X, HEAD_Y). */
function makeMeteorSprite(spec: SpriteSpec, dark: boolean): HTMLCanvasElement {
  const c = document.createElement("canvas");
  c.width = SPRITE_W;
  c.height = SPRITE_H;
  const ctx = c.getContext("2d");
  if (!ctx) return c;

  // Tapered trail: transparent at the tail, brightening toward the head.
  const trail = ctx.createLinearGradient(0, 0, HEAD_X, 0);
  trail.addColorStop(0, rgba(spec.mid, 0));
  trail.addColorStop(0.45, rgba(spec.mid, dark ? 0.12 : 0.1));
  trail.addColorStop(0.75, rgba(spec.mid, dark ? 0.45 : 0.38));
  trail.addColorStop(0.92, rgba(spec.head, dark ? 0.9 : 0.8));
  trail.addColorStop(1, rgba(spec.head, 1));
  ctx.fillStyle = trail;
  ctx.beginPath();
  ctx.moveTo(2, HEAD_Y);
  ctx.quadraticCurveTo(120, HEAD_Y - 6, HEAD_X - 22, HEAD_Y - 11);
  ctx.quadraticCurveTo(HEAD_X + 8, HEAD_Y, HEAD_X - 22, HEAD_Y + 11);
  ctx.quadraticCurveTo(120, HEAD_Y + 6, 2, HEAD_Y);
  ctx.closePath();
  ctx.fill();

  // Bright core streak along the last stretch of the trail.
  const core = ctx.createLinearGradient(HEAD_X - 90, 0, HEAD_X, 0);
  core.addColorStop(0, "rgba(255, 255, 255, 0)");
  core.addColorStop(1, `rgba(255, 255, 255, ${dark ? 0.95 : 0.75})`);
  ctx.strokeStyle = core;
  ctx.lineWidth = 2.5;
  ctx.lineCap = "round";
  ctx.beginPath();
  ctx.moveTo(HEAD_X - 90, HEAD_Y);
  ctx.lineTo(HEAD_X - 4, HEAD_Y);
  ctx.stroke();

  // Head glow.
  const glow = ctx.createRadialGradient(HEAD_X, HEAD_Y, 0, HEAD_X, HEAD_Y, 34);
  glow.addColorStop(0, `rgba(255, 255, 255, ${dark ? 0.95 : 0.5})`);
  glow.addColorStop(0.25, rgba(spec.head, dark ? 0.55 : 0.4));
  glow.addColorStop(1, rgba(spec.head, 0));
  ctx.fillStyle = glow;
  ctx.fillRect(0, 0, SPRITE_W, SPRITE_H);

  // Hot core.
  ctx.fillStyle = `rgba(255, 255, 255, ${dark ? 1 : 0.85})`;
  ctx.beginPath();
  ctx.arc(HEAD_X, HEAD_Y, 3, 0, Math.PI * 2);
  ctx.fill();
  return c;
}

/** Soft white dot sprite for star glow (drawImage, no shadowBlur). */
function makeGlowSprite(): HTMLCanvasElement {
  const c = document.createElement("canvas");
  c.width = 32;
  c.height = 32;
  const ctx = c.getContext("2d");
  if (ctx) {
    const g = ctx.createRadialGradient(16, 16, 0, 16, 16, 16);
    g.addColorStop(0, "rgba(255,255,255,0.9)");
    g.addColorStop(0.35, "rgba(255,255,255,0.35)");
    g.addColorStop(1, "rgba(255,255,255,0)");
    ctx.fillStyle = g;
    ctx.fillRect(0, 0, 32, 32);
  }
  return c;
}

/** Sky gradient + nebula tints + static stars, baked once per resize. */
function bakeSky(
  w: number,
  h: number,
  dark: boolean,
): { canvas: HTMLCanvasElement; twinkles: Twinkle[] } {
  const c = document.createElement("canvas");
  c.width = Math.max(1, w);
  c.height = Math.max(1, h);
  const ctx = c.getContext("2d");
  const twinkles: Twinkle[] = [];
  if (!ctx) return { canvas: c, twinkles };

  const sky = ctx.createLinearGradient(0, 0, 0, h);
  if (dark) {
    sky.addColorStop(0, "#030510");
    sky.addColorStop(0.45, "#060a1a");
    sky.addColorStop(0.78, "#0a1226");
    sky.addColorStop(1, "#0d1730");
  } else {
    sky.addColorStop(0, "#dbe4f4");
    sky.addColorStop(0.5, "#e9eef8");
    sky.addColorStop(1, "#f7f8fc");
  }
  ctx.fillStyle = sky;
  ctx.fillRect(0, 0, w, h);

  // Faint nebula washes — colour without competing with the overlay text.
  const nebula = (x: number, y: number, r: number, color: Rgb, alpha: number) => {
    const g = ctx.createRadialGradient(x, y, 0, x, y, r);
    g.addColorStop(0, rgba(color, alpha));
    g.addColorStop(1, rgba(color, 0));
    ctx.fillStyle = g;
    ctx.fillRect(x - r, y - r, r * 2, r * 2);
  };
  const diag = Math.max(w, h);
  if (dark) {
    nebula(w * 0.8, h * 0.15, diag * 0.5, [99, 102, 241], 0.13);
    nebula(w * 0.12, h * 0.82, diag * 0.45, [45, 212, 191], 0.08);
    nebula(w * 0.55, h * 0.45, diag * 0.35, [244, 114, 182], 0.05);
  } else {
    nebula(w * 0.8, h * 0.15, diag * 0.5, [99, 102, 241], 0.08);
    nebula(w * 0.12, h * 0.82, diag * 0.45, [45, 212, 191], 0.06);
    nebula(w * 0.55, h * 0.45, diag * 0.35, [244, 114, 182], 0.04);
  }

  // Static starfield.
  const starColors: Rgb[] = dark
    ? [
        [255, 255, 255],
        [207, 228, 255],
        [255, 233, 196],
      ]
    : [
        [99, 102, 241],
        [15, 23, 42],
        [100, 116, 139],
      ];
  const count = Math.min(220, Math.max(90, Math.round((w * h) / 9000)));
  for (let i = 0; i < count; i++) {
    const r = Math.random() < 0.85 ? 0.4 + Math.random() * 0.9 : 1.4 + Math.random() * 0.6;
    const alpha = (dark ? 0.25 + Math.random() * 0.65 : 0.12 + Math.random() * 0.32);
    const color = starColors[Math.floor(Math.random() * starColors.length)];
    ctx.fillStyle = rgba(color, alpha);
    ctx.beginPath();
    ctx.arc(Math.random() * w, Math.random() * h, r, 0, Math.PI * 2);
    ctx.fill();
  }

  // A small set of twinkling stars, animated per frame.
  for (let i = 0; i < 24; i++) {
    twinkles.push({
      x: Math.random() * w,
      y: Math.random() * h,
      r: 0.8 + Math.random() * 0.8,
      color: starColors[Math.floor(Math.random() * starColors.length)],
      phase: Math.random() * Math.PI * 2,
      speed: 0.6 + Math.random() * 1.2,
    });
  }
  return { canvas: c, twinkles };
}

const ShootingMeteor: React.FC<{ number?: number }> = ({ number = 6 }) => {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const isDark = useReminderDarkMode();
  // `number` is the maximum number of meteors visible at once.
  const maxConcurrent = Math.min(10, Math.max(1, Math.round(number)));

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d", { alpha: true });
    if (!ctx) return;

    const reducedMotion =
      window.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? false;

    const sprites = (isDark ? SPRITES_DARK : SPRITES_LIGHT).map((spec) =>
      makeMeteorSprite(spec, isDark),
    );
    const glowSprite = makeGlowSprite();

    let width = window.innerWidth;
    let height = window.innerHeight;
    let sky = bakeSky(width, height, isDark);
    let meteors: Meteor[] = [];
    let elapsed = 0;
    let nextSpawnAt = 0.8;

    const pickSprite = (): HTMLCanvasElement => {
      const roll = Math.random();
      if (roll < 0.15) return sprites[2]; // warm fireball, rare
      if (roll < 0.4) return sprites[1]; // teal
      return sprites[0]; // ice blue, the shower's usual colour
    };

    const spawn = (midFlight = false): Meteor | null => {
      const scale = Math.max(300, Math.min(width, height));
      const speed = scale * (0.42 + Math.random() * 0.48);
      // Shared radiant: down-and-to-the-left, jittered a few degrees.
      const angle = Math.PI - (0.5 + Math.random() * 0.18);
      const vx = Math.cos(angle) * speed;
      const vy = Math.sin(angle) * speed;

      let x: number;
      let y: number;
      if (Math.random() < 0.3) {
        x = width + 70;
        y = -40 + Math.random() * height * 0.45;
      } else {
        x = Math.random() * width * 1.05;
        y = -70;
      }

      // Time until the ray leaves an expanded box around the screen.
      const minX = -80;
      const maxX = width + 80;
      const minY = -80;
      const maxY = height + 80;
      const tx = vx < 0 ? (minX - x) / vx : vx > 0 ? (maxX - x) / vx : Infinity;
      const ty = vy < 0 ? (minY - y) / vy : vy > 0 ? (maxY - y) / vy : Infinity;
      const life = Math.min(tx, ty);
      if (!Number.isFinite(life) || life <= 0) return null;

      const age = midFlight ? life * (0.12 + Math.random() * 0.55) : 0;
      return {
        x: x + vx * age,
        y: y + vy * age,
        vx,
        vy,
        angle,
        length: scale * (0.18 + Math.random() * 0.26),
        widthScale: 0.75 + Math.random() * 0.8,
        opacity: 0.5 + Math.random() * 0.5,
        sprite: pickSprite(),
        age,
        life,
      };
    };

    const seedMeteors = () => {
      meteors = [];
      const initial = Math.min(maxConcurrent, reducedMotion ? 3 : 2);
      for (let i = 0; i < initial; i++) {
        const m = spawn(true);
        if (m) meteors.push(m);
      }
      nextSpawnAt = elapsed + 0.8;
    };

    const scheduleNext = () => {
      // Loose shower rhythm: denser caps spawn a little more often.
      nextSpawnAt =
        elapsed + ((1.2 + Math.random() * 1.8) / Math.sqrt(maxConcurrent));
    };

    const draw = (dtSeconds: number, nowMs: number) => {
      ctx.setTransform(1, 0, 0, 1, 0, 0);
      ctx.drawImage(sky.canvas, 0, 0);

      if (!reducedMotion) {
        elapsed += dtSeconds;
        if (meteors.length < maxConcurrent && elapsed >= nextSpawnAt) {
          const m = spawn(false);
          if (m) meteors.push(m);
          scheduleNext();
        }
        for (let i = meteors.length - 1; i >= 0; i--) {
          const m = meteors[i];
          m.age += dtSeconds;
          m.x += m.vx * dtSeconds;
          m.y += m.vy * dtSeconds;
          if (m.age >= m.life) meteors.splice(i, 1);
        }
      }

      // Twinkling stars (glow sprite + core, no shadows).
      const t = nowMs / 1000;
      for (const star of sky.twinkles) {
        const tw = reducedMotion
          ? 0.8
          : 0.35 + 0.65 * (0.5 + 0.5 * Math.sin(t * star.speed + star.phase));
        const glowSize = star.r * 9;
        ctx.globalAlpha = tw * 0.5;
        ctx.drawImage(
          glowSprite,
          star.x - glowSize / 2,
          star.y - glowSize / 2,
          glowSize,
          glowSize,
        );
        ctx.globalAlpha = tw;
        ctx.fillStyle = rgba(star.color, 1);
        ctx.beginPath();
        ctx.arc(star.x, star.y, star.r, 0, Math.PI * 2);
        ctx.fill();
      }

      // Meteors: additive glow over the night sky; plain source-over in
      // light mode so the trails stay dusty indigo instead of blowing out.
      ctx.globalCompositeOperation = isDark ? "lighter" : "source-over";
      for (const m of meteors) {
        const p = m.age / m.life;
        const envelope =
          smoothstep(0, 0.12, p) * (1 - smoothstep(0.72, 1, p));
        const alpha = m.opacity * envelope;
        if (alpha <= 0.01) continue;
        const scaleX = m.length / TRAIL_LEN;
        const scaleY = scaleX * m.widthScale;
        ctx.save();
        ctx.translate(m.x, m.y);
        ctx.rotate(m.angle);
        ctx.globalAlpha = alpha;
        ctx.drawImage(
          m.sprite,
          -HEAD_X * scaleX,
          -HEAD_Y * scaleY,
          SPRITE_W * scaleX,
          SPRITE_H * scaleY,
        );
        ctx.restore();
      }
      ctx.globalAlpha = 1;
      ctx.globalCompositeOperation = "source-over";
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
      draw(dt, now);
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
      // 1x backing store at CSS size; the baked sky hides the softness and
      // motion stays cheap on retina (see StarryBackground).
      canvas.width = width;
      canvas.height = height;
      canvas.style.width = `${width}px`;
      canvas.style.height = `${height}px`;
      sky = bakeSky(width, height, isDark);
      seedMeteors();
      lastDraw = 0;
      draw(0, performance.now());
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
  }, [isDark, maxConcurrent]);

  return (
    <canvas
      ref={canvasRef}
      className="fixed inset-0 -z-10"
      aria-hidden="true"
    />
  );
};

export default ShootingMeteor;
