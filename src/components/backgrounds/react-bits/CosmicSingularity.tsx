'use client';

/**
 * Cosmic Singularity — a WebGL black hole drawn in a single shader:
 * a lensed starfield, an inclined accretion disk with differential
 * rotation and a Doppler-bright side, a photon ring and a lensed halo
 * arching over the shadow (Lightswind Labs, supplied by the maintainer).
 * WebGL1 shader, kept verbatim from upstream.
 *
 * Adapted for Blink Eye's Tauri WebViews like the other scenes here:
 * settings kept in a ref from an effect (not during render), low-power
 * context hints instead of upstream `high-performance`, a `dpr` prop
 * (call sites pass 1) plus the shared 2400px longest-dimension cap, an
 * `onRendererError` callback so call sites can show
 * `WebGLSceneFallback` on engines without WebGL, context-loss
 * regeneration (upstream has none), and the template's `cn()` helper /
 * `children` layer dropped for consistency with the other scenes.
 * Call sites pass explicit `color`/`background` per theme, so the
 * upstream `theme="auto"` defaulting is only a fallback.
 */

import { useCallback, useEffect, useRef, useState, useSyncExternalStore, type CSSProperties, type HTMLAttributes } from 'react';

import './CosmicSingularity.css';

export interface CosmicSingularityProps extends HTMLAttributes<HTMLDivElement> {
  /** Size of the event horizon (multiplier). */
  size?: number;
  /** Outer reach of the accretion disk (multiplier). */
  diskRadius?: number;
  /** Viewing angle of the disk in degrees: 0 is face-on, 90 is edge-on. */
  inclination?: number;
  /** Orbital speed of the disk (multiplier). 0 freezes it. */
  spin?: number;
  /** Strength of gravitational lensing on the star field (0–2). */
  lensing?: number;
  /** Star field density (0–2). */
  starDensity?: number;
  /** Overall exposure (multiplier). */
  brightness?: number;
  /** How much brighter the approaching side of the disk is (0–1). */
  doppler?: number;
  /** Light colour. Defaults to white in dark theme and near-black ink in light theme (a negative plate). */
  color?: string;
  /** Optional accent for the accretion disk only; stars keep `color`. */
  accentColor?: string;
  /** Background colour. Defaults to near-black in dark theme and paper white in light theme. */
  background?: string;
  /** Pointer tilts the disk and pans the view slightly. */
  interactive?: boolean;
  /** Film grain amount (0–0.2). */
  grain?: number;
  /** "auto" follows the `dark` class on <html>. */
  theme?: 'auto' | 'light' | 'dark';
  /** Freezes the clock (the disk stops orbiting and swaying). */
  paused?: boolean;
  /** Maximum device pixel ratio before the 0.85 internal scale. */
  dpr?: number;
  onRendererError?: (reason: string) => void;
}

const MAX_RENDER_DIM = 2400;

function useIsDark(mode: 'auto' | 'light' | 'dark') {
  const subscribe = useCallback((onStoreChange: () => void) => {
    if (mode !== 'auto') return () => {};
    const root = document.documentElement;
    const mq = window.matchMedia('(prefers-color-scheme: dark)');
    const mo = new MutationObserver(onStoreChange);
    mo.observe(root, { attributes: true, attributeFilter: ['class'] });
    mq.addEventListener('change', onStoreChange);
    return () => {
      mo.disconnect();
      mq.removeEventListener('change', onStoreChange);
    };
  }, [mode]);
  const getSnapshot = useCallback(() => {
    const root = document.documentElement;
    return (
      root.classList.contains('dark') ||
      (!root.classList.contains('light') && window.matchMedia('(prefers-color-scheme: dark)').matches)
    );
  }, []);
  const autoDark = useSyncExternalStore(subscribe, getSnapshot, () => false);
  return mode === 'auto' ? autoDark : mode === 'dark';
}

function toRgb01(css: string): [number, number, number] {
  const c = document.createElement('canvas').getContext('2d');
  if (!c) return [1, 1, 1];
  c.fillStyle = '#ffffff';
  c.fillStyle = css;
  const v = String(c.fillStyle);
  if (v.startsWith('#')) {
    const n = parseInt(v.slice(1, 7), 16);
    return [((n >> 16) & 255) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255];
  }
  const m = v.match(/[\d.]+/g);
  return m ? [Number(m[0]) / 255, Number(m[1]) / 255, Number(m[2]) / 255] : [1, 1, 1];
}

const VERT = `
attribute vec2 aPos;
void main() { gl_Position = vec4(aPos, 0.0, 1.0); }
`;

const FRAG = `
precision highp float;
uniform vec2 uView;
uniform float uClock;
uniform vec2 uLean;
uniform float uHorizon;
uniform float uRimIn;
uniform float uRimOut;
uniform float uTilt;
uniform float uBend;
uniform float uStarAmt;
uniform float uExposure;
uniform float uBeam;
uniform float uNoiseAmt;
uniform float uAccentOn;
uniform vec3 uLight;
uniform vec3 uAccent;
uniform vec3 uVoid;

float cellHash(vec2 p) {
  vec3 q = fract(vec3(p.xyx) * 0.1031);
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}

float smoothNoise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  vec2 w = f * f * (3.0 - 2.0 * f);
  return mix(mix(cellHash(i), cellHash(i + vec2(1.0, 0.0)), w.x),
             mix(cellHash(i + vec2(0.0, 1.0)), cellHash(i + vec2(1.0, 1.0)), w.x), w.y);
}

float layered(vec2 p) {
  float total = 0.0;
  float amp = 0.5;
  for (int i = 0; i < 4; i++) {
    total += amp * smoothNoise(p);
    p = mat2(1.7, 1.1, -1.1, 1.7) * p + vec2(2.9, 5.3);
    amp *= 0.5;
  }
  return total;
}

float starLayer(vec2 p, float cells, float keep) {
  vec2 g = p * cells;
  vec2 id = floor(g);
  vec2 f = fract(g) - 0.5;
  float pick = cellHash(id + 17.0);
  vec2 off = vec2(cellHash(id + 3.1), cellHash(id + 9.7)) - 0.5;
  float d = length(f - off * 0.7);
  float on = step(1.0 - keep, pick);
  float twinkle = 0.75 + 0.25 * sin(uClock * (1.0 + pick * 3.0) + pick * 40.0);
  return on * smoothstep(0.09, 0.0, d) * (0.35 + 0.65 * cellHash(id + 41.0)) * twinkle;
}

// Accretion disk brightness at disk-plane position p.
float ring(vec2 p) {
  float rad = length(p);
  if (rad < uRimIn * 0.85 || rad > uRimOut * 1.15) return 0.0;
  float span = uRimOut - uRimIn;
  float inner = smoothstep(uRimIn * 0.93, uRimIn * 1.06, rad);
  float outer = 1.0 - smoothstep(uRimIn + span * 0.35, uRimOut, rad);
  // differential rotation: inner orbits run faster
  float ang = atan(p.y, p.x) + uClock * 0.9 / pow(rad / uRimIn, 1.5);
  vec2 circle = vec2(cos(ang), sin(ang));
  float streaks = layered(vec2(rad * 26.0 / uRimOut, 0.0) + circle * 1.4);
  float clumps = layered(circle * 3.0 + vec2(rad * 9.0, 1.7));
  float heat = pow(1.0 - clamp((rad - uRimIn) / span, 0.0, 1.0), 1.7);
  float beam = 1.0 - uBeam * p.x / rad;
  return inner * outer * (0.35 + 0.85 * streaks * (0.6 + 0.6 * clumps)) * (0.2 + 1.3 * heat) * beam;
}

void main() {
  vec2 uv = (gl_FragCoord.xy - 0.5 * uView) / uView.y;
  uv -= uLean * 0.035;
  float r = length(uv);
  vec2 dir = uv / max(r, 1e-4);
  float rs = uHorizon;

  // starfield seen through the bent light around the hole
  float bend = uBend * rs * rs / max(r, rs * 0.5);
  vec2 sky = uv - dir * bend * 1.3 + uLean * 0.02;
  float stars = starLayer(sky, 34.0, 0.10 * uStarAmt) + 0.7 * starLayer(sky + 7.3, 70.0, 0.14 * uStarAmt);
  float dust = 0.05 * smoothstep(0.35, 0.85, layered(sky * 2.2 + uClock * 0.01));
  float outside = smoothstep(rs * 0.985, rs * 1.015, r);
  float bg = (stars + dust) * outside;

  // tilted disk: rotate slightly with the pointer, then stretch y back into the disk plane
  float roll = uLean.x * 0.12 - 0.08;
  mat2 rot = mat2(cos(roll), sin(roll), -sin(roll), cos(roll));
  vec2 q = rot * uv;
  float squash = max(cos(uTilt + uLean.y * 0.15), 0.06);
  vec2 plane = vec2(q.x, q.y / squash);
  float diskLum = ring(plane);
  float farSide = step(0.0, q.y);

  float light = bg;
  float diskPart = diskLum * farSide * outside;

  // the far side of the disk is lensed up and over the horizon as a thin halo
  float band = (r - rs * 1.04) / (rs * 0.85);
  if (band > 0.0 && band < 1.0) {
    vec2 hp = vec2(q.x, abs(q.y)) / max(r, 1e-4);
    float hr = mix(uRimIn * 1.02, uRimIn + (uRimOut - uRimIn) * 0.45, band);
    diskPart += ring(hp * hr) * pow(1.0 - band, 1.5) * 0.9;
  }

  // photon ring hugging the shadow
  float pr = (r - rs * 1.03) / (rs * 0.03);
  diskPart += exp(-pr * pr) * 0.85;

  // near side of the disk passes in front of everything
  float nearSide = 1.0 - farSide;
  float cover = clamp(diskLum * 1.6, 0.0, 1.0) * nearSide;
  light = light * (1.0 - cover);
  diskPart = diskPart * (1.0 - cover) + diskLum * nearSide;

  float total = (light + diskPart) * uExposure;
  total = 1.0 - exp(-total * 1.35);
  float share = clamp(diskPart / max(light + diskPart, 1e-3), 0.0, 1.0) * uAccentOn;
  vec3 ink = mix(uLight, uAccent, share);
  vec3 col = mix(uVoid, ink, clamp(total, 0.0, 1.0));
  col += (cellHash(gl_FragCoord.xy + fract(uClock * 3.0) * 523.0) - 0.5) * uNoiseAmt;
  gl_FragColor = vec4(clamp(col, 0.0, 1.0), 1.0);
}
`;

const clamp01 = (value: number) => Math.max(0, Math.min(1, value));

const CosmicSingularity = ({
  size = 1,
  diskRadius = 1,
  inclination = 76,
  spin = 1,
  lensing = 1,
  starDensity = 1,
  brightness = 1,
  doppler = 0.55,
  color,
  accentColor,
  background,
  interactive = true,
  grain = 0.03,
  theme = 'auto',
  paused = false,
  dpr,
  onRendererError,
  className = '',
  style,
  ...rest
}: CosmicSingularityProps) => {
  const wrapRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const wakeRef = useRef<(() => void) | null>(null);
  const [generation, setGeneration] = useState(0);
  const isDark = useIsDark(theme);
  const ink = color ?? (isDark ? '#f5f5f4' : '#0a0a0a');
  const voidColor = background ?? (isDark ? '#121212' : '#f4f4f5');
  const live = useRef({ size, diskRadius, inclination, spin, lensing, starDensity, brightness, doppler, interactive, grain, paused, dpr });
  const colors = useRef({ ink: [1, 1, 1] as number[], accent: [1, 1, 1] as number[], bg: [0, 0, 0] as number[], accentOn: 0 });
  const redraw = useRef<() => void>(() => {});

  useEffect(() => {
    live.current = { size, diskRadius, inclination, spin, lensing, starDensity, brightness, doppler, interactive, grain, paused, dpr };
  });

  useEffect(() => {
    colors.current = {
      ink: toRgb01(ink),
      accent: accentColor ? toRgb01(accentColor) : toRgb01(ink),
      bg: toRgb01(voidColor),
      accentOn: accentColor ? 1 : 0,
    };
    redraw.current();
  }, [ink, accentColor, voidColor]);

  useEffect(() => {
    redraw.current();
  }, [size, diskRadius, inclination, spin, lensing, starDensity, brightness, doppler, grain]);

  useEffect(() => {
    wakeRef.current?.();
  });

  useEffect(() => {
    const canvas = canvasRef.current;
    const wrap = wrapRef.current;
    if (!canvas || !wrap) return undefined;

    let reportedError = false;
    const reportError = (reason: string) => {
      if (reportedError) return;
      reportedError = true;
      console.error(`[CosmicSingularity] ${reason}`);
      onRendererError?.(reason);
    };

    const gl = canvas.getContext('webgl', {
      antialias: false,
      alpha: false,
      powerPreference: 'low-power',
      desynchronized: true
    }) as WebGLRenderingContext | null;
    if (!gl) {
      reportError('WebGL is unavailable in this WebView.');
      return undefined;
    }

    const build = (type: number, src: string) => {
      const s = gl.createShader(type);
      if (!s) return null;
      gl.shaderSource(s, src);
      gl.compileShader(s);
      if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) {
        if (!gl.isContextLost()) console.error(gl.getShaderInfoLog(s));
        gl.deleteShader(s);
        return null;
      }
      return s;
    };
    const vs = build(gl.VERTEX_SHADER, VERT);
    const fs = build(gl.FRAGMENT_SHADER, FRAG);
    const prog = vs && fs ? gl.createProgram() : null;
    if (!vs || !fs || !prog) {
      reportError('Cosmic Singularity shaders failed to compile or link.');
      if (vs) gl.deleteShader(vs);
      if (fs) gl.deleteShader(fs);
      return undefined;
    }
    gl.attachShader(prog, vs);
    gl.attachShader(prog, fs);
    gl.linkProgram(prog);
    if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) {
      reportError('Cosmic Singularity shaders failed to compile or link.');
      if (!gl.isContextLost()) console.error(gl.getProgramInfoLog(prog));
      gl.deleteProgram(prog);
      return undefined;
    }
    gl.useProgram(prog);

    const buf = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, buf);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
    const loc = gl.getAttribLocation(prog, 'aPos');
    gl.enableVertexAttribArray(loc);
    gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);

    const U = (n: string) => gl.getUniformLocation(prog, n);
    const uni = {
      view: U('uView'),
      clock: U('uClock'),
      lean: U('uLean'),
      horizon: U('uHorizon'),
      rimIn: U('uRimIn'),
      rimOut: U('uRimOut'),
      tilt: U('uTilt'),
      bend: U('uBend'),
      starAmt: U('uStarAmt'),
      exposure: U('uExposure'),
      beam: U('uBeam'),
      noise: U('uNoiseAmt'),
      accentOn: U('uAccentOn'),
      light: U('uLight'),
      accent: U('uAccent'),
      void: U('uVoid'),
    };

    const reduce = window.matchMedia('(prefers-reduced-motion: reduce)');
    const resize = () => {
      const rect = canvas.getBoundingClientRect();
      const cssW = Math.max(1, rect.width);
      const cssH = Math.max(1, rect.height);
      let dprScale = Math.min(live.current.dpr || window.devicePixelRatio || 1, 2) * 0.85;
      const longest = Math.max(cssW, cssH) * dprScale;
      if (longest > MAX_RENDER_DIM) dprScale *= MAX_RENDER_DIM / longest;
      canvas.width = Math.max(1, Math.round(cssW * dprScale));
      canvas.height = Math.max(1, Math.round(cssH * dprScale));
      gl.viewport(0, 0, canvas.width, canvas.height);
      draw();
    };

    const lean = { x: 0, y: 0, tx: 0, ty: 0 };
    let hovering = false;
    let lost = false;
    let alive = true;
    const onMove = (e: PointerEvent) => {
      if (!live.current.interactive || lost) return;
      const rect = canvas.getBoundingClientRect();
      lean.tx = Math.max(-1, Math.min(1, ((e.clientX - rect.left) / Math.max(1, rect.width)) * 2 - 1));
      lean.ty = Math.max(-1, Math.min(1, -(((e.clientY - rect.top) / Math.max(1, rect.height)) * 2 - 1)));
      hovering = true;
      kick();
    };
    const onLeave = () => {
      hovering = false;
      lean.tx = 0;
      lean.ty = 0;
      kick();
    };
    wrap.addEventListener('pointermove', onMove, { passive: true });
    wrap.addEventListener('pointerleave', onLeave);

    let clock = 4.0;
    let drift = 0;
    let last = performance.now();
    let raf = 0;
    let onScreen = true;

    function draw() {
      if (lost || gl!.isContextLost()) return;
      const s = live.current;
      const c = colors.current;
      const g = gl!;
      const horizon = 0.105 * Math.max(0.3, s.size);
      g.uniform2f(uni.view, canvas!.width, canvas!.height);
      g.uniform1f(uni.clock, clock);
      g.uniform2f(uni.lean, lean.x, lean.y);
      g.uniform1f(uni.horizon, horizon);
      g.uniform1f(uni.rimIn, horizon * 1.9);
      g.uniform1f(uni.rimOut, Math.max(horizon * 2.6, 0.58 * Math.max(0.3, s.diskRadius) * Math.max(0.6, s.size)));
      g.uniform1f(uni.tilt, (Math.max(0, Math.min(89, s.inclination)) * Math.PI) / 180);
      g.uniform1f(uni.bend, Math.max(0, s.lensing));
      g.uniform1f(uni.starAmt, Math.max(0, s.starDensity));
      g.uniform1f(uni.exposure, Math.max(0, s.brightness));
      g.uniform1f(uni.beam, clamp01(s.doppler));
      g.uniform1f(uni.noise, Math.max(0, s.grain));
      g.uniform1f(uni.accentOn, c.accentOn);
      g.uniform3f(uni.light, c.ink[0], c.ink[1], c.ink[2]);
      g.uniform3f(uni.accent, c.accent[0], c.accent[1], c.accent[2]);
      g.uniform3f(uni.void, c.bg[0], c.bg[1], c.bg[2]);
      g.drawArrays(g.TRIANGLES, 0, 3);
      if (g.getError() !== g.NO_ERROR) {
        reportError('WebGL rejected the first Cosmic Singularity render.');
      }
    }

    const frame = (now: number) => {
      raf = 0;
      if (!alive || lost || gl!.isContextLost()) return;
      const dt = Math.min(0.05, (now - last) / 1000);
      last = now;
      const s = live.current;
      const moving = !reduce.matches && s.spin > 0 && !s.paused;
      if (moving) {
        clock += dt * 0.5 * s.spin;
        drift += dt;
      }
      // a slow idle sway when nobody is steering
      const idleX = moving && !hovering ? Math.sin(drift * 0.23) * 0.35 : 0;
      const idleY = moving && !hovering ? Math.sin(drift * 0.17 + 1.2) * 0.25 : 0;
      const tx = hovering ? lean.tx : idleX;
      const ty = hovering ? lean.ty : idleY;
      const ease = 1 - Math.exp(-dt * 3);
      lean.x += (tx - lean.x) * ease;
      lean.y += (ty - lean.y) * ease;
      draw();
      const settling = Math.abs(tx - lean.x) > 0.002 || Math.abs(ty - lean.y) > 0.002;
      if (moving || settling) kick();
    };

    function kick() {
      if (raf || !alive || lost || !onScreen || document.hidden) return;
      last = performance.now();
      raf = requestAnimationFrame(frame);
    }

    redraw.current = () => {
      draw();
      kick();
    };
    wakeRef.current = redraw.current;

    const onLost = (event: Event) => {
      event.preventDefault();
      lost = true;
      cancelAnimationFrame(raf);
      raf = 0;
    };
    const onRestored = () => setGeneration(value => value + 1);
    canvas.addEventListener('webglcontextlost', onLost);
    canvas.addEventListener('webglcontextrestored', onRestored);

    const ro = new ResizeObserver(resize);
    ro.observe(canvas);
    resize();
    const io = new IntersectionObserver(([en]) => {
      onScreen = en.isIntersecting;
      if (onScreen) kick();
    });
    io.observe(canvas);
    const onVis = () => kick();
    document.addEventListener('visibilitychange', onVis);
    reduce.addEventListener('change', onVis);
    kick();

    return () => {
      alive = false;
      cancelAnimationFrame(raf);
      if (wakeRef.current === redraw.current) wakeRef.current = null;
      redraw.current = () => {};
      ro.disconnect();
      io.disconnect();
      document.removeEventListener('visibilitychange', onVis);
      reduce.removeEventListener('change', onVis);
      wrap.removeEventListener('pointermove', onMove);
      wrap.removeEventListener('pointerleave', onLeave);
      canvas.removeEventListener('webglcontextlost', onLost);
      canvas.removeEventListener('webglcontextrestored', onRestored);
      if (!gl!.isContextLost()) {
        gl!.deleteBuffer(buf);
        gl!.deleteProgram(prog);
        gl!.deleteShader(vs);
        gl!.deleteShader(fs);
      }
      // The canvas is reused when the effect re-runs, so keep its context alive;
      // the browser frees it when the canvas unmounts.
    };
  }, [generation, onRendererError]);

  return (
    <div
      ref={wrapRef}
      className={`cosmic-singularity-container${className ? ` ${className}` : ''}`}
      style={{ background: voidColor, ...(style as CSSProperties | undefined) }}
      {...rest}
    >
      <canvas ref={canvasRef} aria-hidden="true" className="cosmic-singularity-canvas" />
    </div>
  );
};

export default CosmicSingularity;
