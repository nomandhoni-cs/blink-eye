import { useEffect, useRef } from "react";
import { useReminderDarkMode } from "./react-bits/useReminderDarkMode";

/**
 * Bouncy Balls — redesigned as calm glass orbs drifting through a soft
 * studio backdrop. Replaces the previous randomly-coloured bouncing
 * shapes: a curated jewel palette (indigo / sky / violet / cyan, plus an
 * occasional pearl), pre-rendered radial-gradient sprites with a
 * specular highlight and rim light, depth cueing by size/alpha/speed,
 * a gentle pointer parallax and a soft repel near the cursor. Orbs are
 * drawn from sprites (no per-frame gradients or shadowBlur), the
 * backdrop is rendered once per resize, and motion pauses offscreen,
 * when hidden, and under prefers-reduced-motion.
 */

type Shape = "circle" | "square" | "triangle" | "hexa" | "img";

interface CanvasShapesProps {
  size?: number;
  speed?: number;
  numberOfItems?: number;
  /** Legacy prop — the redesign is always orbs. Accepted for compatibility. */
  shape?: Shape;
  color?: string;
  /** Legacy prop — ignored. Accepted for compatibility. */
  image?: string;
}

type Rgb = [number, number, number];

interface Orb {
  x: number;
  y: number;
  vx: number;
  vy: number;
  r: number;
  depth: number; // 0.25 (far) .. 1 (near)
  sprite: number;
  phase: number;
}

const DARK_PALETTE: Rgb[] = [
  [129, 140, 248], // indigo-400
  [56, 189, 248], // sky-400
  [167, 139, 250], // violet-400
  [103, 232, 249], // cyan-300
  [196, 181, 253], // violet-300
  [226, 232, 240], // pearl (weighted by repeat below)
  [226, 232, 240],
];

const LIGHT_PALETTE: Rgb[] = [
  [99, 102, 241], // indigo-500
  [2, 132, 199], // sky-600
  [124, 58, 237], // violet-600
  [8, 145, 178], // cyan-600
  [139, 92, 246], // violet-500
  [148, 163, 184], // slate-400 pearl
  [148, 163, 184],
];

const clamp = (v: number, min: number, max: number) => Math.min(max, Math.max(min, v));

const mixWhite = (c: Rgb, t: number): Rgb => [
  Math.round(c[0] + (255 - c[0]) * t),
  Math.round(c[1] + (255 - c[1]) * t),
  Math.round(c[2] + (255 - c[2]) * t),
];

const rgba = (c: Rgb, a: number) => `rgba(${c[0]},${c[1]},${c[2]},${a})`;

const parseHex = (value: string): Rgb | null => {
  const m = value.trim().replace(/^#/, "");
  if (/^[0-9a-f]{3}$/i.test(m)) {
    return [0, 1, 2].map((i) => parseInt(m[i] + m[i], 16)) as Rgb;
  }
  if (/^[0-9a-f]{6}$/i.test(m)) {
    return [0, 2, 4].map((i) => parseInt(m.slice(i, i + 2), 16)) as Rgb;
  }
  return null;
};

/** Pre-render one glass orb sprite (160x160, orb radius 79). */
const makeOrbSprite = (color: Rgb, dark: boolean): HTMLCanvasElement => {
  const S = 160;
  const c = document.createElement("canvas");
  c.width = S;
  c.height = S;
  const ctx = c.getContext("2d");
  if (!ctx) return c;
  const cx = S / 2;
  const cy = S / 2;
  const R = 79;

  // soft outer halo
  const halo = ctx.createRadialGradient(cx, cy, R * 0.55, cx, cy, R * 1.02);
  halo.addColorStop(0, rgba(color, dark ? 0.16 : 0.1));
  halo.addColorStop(1, rgba(color, 0));
  ctx.fillStyle = halo;
  ctx.fillRect(0, 0, S, S);

  ctx.save();
  ctx.beginPath();
  ctx.arc(cx, cy, R, 0, Math.PI * 2);
  ctx.clip();

  // glass body, lit from the top-left
  const body = ctx.createRadialGradient(cx - 26, cy - 30, 6, cx, cy, R * 1.05);
  const hi = mixWhite(color, dark ? 0.55 : 0.35);
  body.addColorStop(0, rgba(hi, dark ? 0.95 : 0.95));
  body.addColorStop(0.35, rgba(color, dark ? 0.72 : 0.78));
  body.addColorStop(0.75, rgba(color, dark ? 0.5 : 0.62));
  body.addColorStop(1, rgba(color, dark ? 0.32 : 0.48));
  ctx.fillStyle = body;
  ctx.fillRect(0, 0, S, S);

  // warm shade pooling at the lower right
  const shade = ctx.createRadialGradient(cx + 34, cy + 42, 4, cx + 34, cy + 42, 74);
  shade.addColorStop(0, dark ? "rgba(6,8,20,0.28)" : "rgba(15,23,42,0.14)");
  shade.addColorStop(1, "rgba(6,8,20,0)");
  ctx.fillStyle = shade;
  ctx.fillRect(0, 0, S, S);

  // specular highlight
  const spec = ctx.createRadialGradient(cx - 28, cy - 34, 1, cx - 28, cy - 34, 30);
  spec.addColorStop(0, "rgba(255,255,255,0.85)");
  spec.addColorStop(0.45, "rgba(255,255,255,0.28)");
  spec.addColorStop(1, "rgba(255,255,255,0)");
  ctx.fillStyle = spec;
  ctx.fillRect(0, 0, S, S);

  ctx.restore();

  // rim light
  ctx.beginPath();
  ctx.arc(cx, cy, R - 1.5, 0, Math.PI * 2);
  ctx.strokeStyle = dark ? "rgba(255,255,255,0.38)" : "rgba(15,23,42,0.20)";
  ctx.lineWidth = 2.5;
  ctx.stroke();

  return c;
};

const CanvasShapes: React.FC<CanvasShapesProps> = ({
  size = 10,
  speed = 10,
  numberOfItems = 150,
  color,
}) => {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const isDark = useReminderDarkMode();

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    const reducedMotion = window.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? false;
    const ratio = Math.min(window.devicePixelRatio || 1, 1.5);
    const sizeScale = clamp(size / 10, 0.5, 2);
    const speedScale = clamp(speed / 10, 0, 3);

    const override = color ? parseHex(color) : null;
    const palette: Rgb[] = override ? [override] : isDark ? DARK_PALETTE : LIGHT_PALETTE;
    const sprites = palette.map((c) => makeOrbSprite(c, isDark));

    let width = Math.max(1, window.innerWidth);
    let height = Math.max(1, window.innerHeight);

    // Static backdrop, rendered once per resize: vertical gradient,
    // a soft centre glow and a gentle vignette.
    let backdrop: HTMLCanvasElement | null = null;
    const renderBackdrop = (): void => {
      backdrop = document.createElement("canvas");
      backdrop.width = Math.max(1, Math.round(width * ratio));
      backdrop.height = Math.max(1, Math.round(height * ratio));
      const bctx = backdrop.getContext("2d");
      if (!bctx) return;
      bctx.scale(ratio, ratio);
      const grad = bctx.createLinearGradient(0, 0, 0, height);
      if (isDark) {
        grad.addColorStop(0, "#0c1122");
        grad.addColorStop(0.55, "#080b16");
        grad.addColorStop(1, "#05070d");
      } else {
        grad.addColorStop(0, "#f8fafc");
        grad.addColorStop(0.55, "#eef2f8");
        grad.addColorStop(1, "#e4eaf4");
      }
      bctx.fillStyle = grad;
      bctx.fillRect(0, 0, width, height);

      const glow = bctx.createRadialGradient(
        width / 2, height * 0.42, 10,
        width / 2, height * 0.42, Math.max(width, height) * 0.62,
      );
      glow.addColorStop(0, isDark ? "rgba(99,102,241,0.13)" : "rgba(255,255,255,0.65)");
      glow.addColorStop(1, "rgba(0,0,0,0)");
      bctx.fillStyle = glow;
      bctx.fillRect(0, 0, width, height);

      const vignette = bctx.createRadialGradient(
        width / 2, height / 2, Math.min(width, height) * 0.42,
        width / 2, height / 2, Math.max(width, height) * 0.78,
      );
      vignette.addColorStop(0, "rgba(0,0,0,0)");
      vignette.addColorStop(1, isDark ? "rgba(0,0,0,0.34)" : "rgba(100,116,139,0.14)");
      bctx.fillStyle = vignette;
      bctx.fillRect(0, 0, width, height);
    };

    const count = Math.max(0, Math.round(numberOfItems));
    const orbs: Orb[] = [];
    for (let i = 0; i < count; i++) {
      const r = (13 + Math.pow(Math.random(), 2.2) * 58) * sizeScale;
      const depth = clamp(r / (70 * sizeScale), 0.25, 1);
      const angle = Math.random() * Math.PI * 2;
      const mag = (5 + depth * 15) * speedScale;
      orbs.push({
        x: r + Math.random() * Math.max(1, width - r * 2),
        y: r + Math.random() * Math.max(1, height - r * 2),
        vx: Math.cos(angle) * mag,
        vy: Math.sin(angle) * mag,
        r,
        depth,
        sprite: Math.floor(Math.random() * palette.length),
        phase: Math.random() * Math.PI * 2,
      });
    }
    // Far orbs first so near ones overlap them.
    orbs.sort((a, b) => a.depth - b.depth);

    const pointer = { x: 0, y: 0, tx: 0, ty: 0, inside: false };

    const draw = (now: number): void => {
      ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
      if (backdrop) {
        ctx.drawImage(backdrop, 0, 0, width, height);
      } else {
        ctx.fillStyle = isDark ? "#080b16" : "#eef2f8";
        ctx.fillRect(0, 0, width, height);
      }
      const t = now / 1000;
      for (const orb of orbs) {
        const bob = reducedMotion ? 0 : Math.sin(t * 0.45 + orb.phase) * 3 * orb.depth;
        const px = pointer.x * orb.depth * 20;
        const py = pointer.y * orb.depth * 14;
        const x = orb.x + px;
        const y = orb.y + bob + py;
        if (!isDark) {
          ctx.beginPath();
          ctx.ellipse(x, y + orb.r * 0.96, orb.r * 0.52, orb.r * 0.13, 0, 0, Math.PI * 2);
          ctx.fillStyle = "rgba(15,23,42,0.08)";
          ctx.fill();
        }
        ctx.globalAlpha = 0.45 + 0.55 * orb.depth;
        const d = orb.r * 2;
        ctx.drawImage(sprites[orb.sprite], x - orb.r, y - orb.r, d, d);
      }
      ctx.globalAlpha = 1;
    };

    let raf = 0;
    let last = 0;
    let visible = true;
    const frame = (now: number): void => {
      raf = 0;
      if (!visible || document.hidden) return;
      const dt = last ? Math.min(0.05, (now - last) / 1000) : 0;
      last = now;
      if (dt > 0 && !reducedMotion) {
        const follow = 1 - Math.exp(-dt / 0.08);
        pointer.x += (pointer.tx - pointer.x) * follow;
        pointer.y += (pointer.ty - pointer.y) * follow;
        for (const orb of orbs) {
          orb.x += orb.vx * dt;
          orb.y += orb.vy * dt;
          if (orb.x < orb.r) { orb.x = orb.r; orb.vx = Math.abs(orb.vx); }
          else if (orb.x > width - orb.r) { orb.x = width - orb.r; orb.vx = -Math.abs(orb.vx); }
          if (orb.y < orb.r) { orb.y = orb.r; orb.vy = Math.abs(orb.vy); }
          else if (orb.y > height - orb.r) { orb.y = height - orb.r; orb.vy = -Math.abs(orb.vy); }
          // soft repel from the pointer
          if (pointer.inside) {
            const mwx = width / 2 + pointer.tx * (width / 2);
            const mwy = height / 2 - pointer.ty * (height / 2);
            const dx = orb.x - mwx;
            const dy = orb.y - mwy;
            const reach = orb.r + 110;
            const dist2 = dx * dx + dy * dy;
            if (dist2 < reach * reach && dist2 > 0.01) {
              const dist = Math.sqrt(dist2);
              const push = ((reach - dist) / reach) * 130 * dt * orb.depth;
              orb.vx += (dx / dist) * push;
              orb.vy += (dy / dist) * push;
              const sp = Math.hypot(orb.vx, orb.vy);
              const maxSp = (8 + orb.depth * 22) * Math.max(speedScale, 0.2);
              if (sp > maxSp) {
                orb.vx = (orb.vx / sp) * maxSp;
                orb.vy = (orb.vy / sp) * maxSp;
              }
            }
          }
        }
      }
      draw(now);
      if (!reducedMotion) raf = requestAnimationFrame(frame);
      else last = 0;
    };

    const wake = (): void => {
      if (!raf && visible && !document.hidden && !reducedMotion) {
        last = 0;
        raf = requestAnimationFrame(frame);
      }
    };

    const onPointerMove = (event: PointerEvent): void => {
      pointer.tx = clamp((event.clientX / Math.max(1, width)) * 2 - 1, -1, 1);
      pointer.ty = clamp(-(((event.clientY / Math.max(1, height)) * 2) - 1), -1, 1);
      pointer.inside = true;
      wake();
    };
    const onPointerLeave = (): void => {
      pointer.tx = 0;
      pointer.ty = 0;
      pointer.inside = false;
      wake();
    };
    const onVisibility = (): void => {
      last = 0;
      wake();
    };

    const resize = (): void => {
      width = Math.max(1, window.innerWidth);
      height = Math.max(1, window.innerHeight);
      canvas.width = Math.round(width * ratio);
      canvas.height = Math.round(height * ratio);
      for (const orb of orbs) {
        orb.x = clamp(orb.x, orb.r, Math.max(orb.r, width - orb.r));
        orb.y = clamp(orb.y, orb.r, Math.max(orb.r, height - orb.r));
      }
      renderBackdrop();
      if (reducedMotion) draw(performance.now());
      else wake();
    };

    const intersection = new IntersectionObserver((entries) => {
      visible = entries.some((entry) => entry.isIntersecting);
      if (visible) wake();
    });
    intersection.observe(canvas);
    document.addEventListener("visibilitychange", onVisibility);
    window.addEventListener("pointermove", onPointerMove, { passive: true });
    document.documentElement.addEventListener("pointerleave", onPointerLeave);
    window.addEventListener("resize", resize);

    resize();
    if (reducedMotion) draw(performance.now());
    else wake();

    return () => {
      cancelAnimationFrame(raf);
      intersection.disconnect();
      document.removeEventListener("visibilitychange", onVisibility);
      window.removeEventListener("pointermove", onPointerMove);
      document.documentElement.removeEventListener("pointerleave", onPointerLeave);
      window.removeEventListener("resize", resize);
    };
  }, [color, isDark, numberOfItems, size, speed]);

  return (
    <canvas
      ref={canvasRef}
      aria-hidden="true"
      className="fixed inset-0 -z-10 h-full w-full pointer-events-auto"
    />
  );
};

export default CanvasShapes;
