// Geometry for the screen-sized timers, shared with the onboarding previews.

/** Dial tick opacity for time still to go vs. time already spent. */
export const DIAL_OPACITY = { remaining: 0.92, elapsed: 0.2 };

/** Ruler mark opacity beside the vertical bar. */
export const BAR_OPACITY = { major: 0.9, minor: 0.5, elapsed: 0.18 };

type Tick = { x1: number; y1: number; x2: number; y2: number };

/**
 * Lays ticks evenly along a rounded rectangle inset from the screen edge,
 * starting at 12 o'clock and running clockwise. Each tick points at the
 * screen center, like a watch dial stretched to the display.
 */
export function layoutDial(width: number, height: number) {
  const vmin = Math.min(width, height);
  const inset = vmin * 0.032;
  const strokeWidth = Math.max(2.5, vmin * 0.0048);
  // Round caps add half a stroke at each end; keep the visible length steady.
  const length = vmin * 0.023 - strokeWidth;
  const spacing = vmin * 0.03;

  const x0 = inset;
  const y0 = inset;
  const x1 = width - inset;
  const y1 = height - inset;
  const w = x1 - x0;
  const h = y1 - y0;
  const r = Math.min(vmin * 0.075, w / 2, h / 2);
  const cx = width / 2;
  const cy = height / 2;
  const quarterArc = (Math.PI * r) / 2;

  // Clockwise from top center; arcs are [center, start angle].
  const segments: (
    | { kind: "line"; len: number; from: [number, number]; dir: [number, number] }
    | { kind: "arc"; len: number; center: [number, number]; start: number }
  )[] = [
    { kind: "line", len: w / 2 - r, from: [cx, y0], dir: [1, 0] },
    { kind: "arc", len: quarterArc, center: [x1 - r, y0 + r], start: -Math.PI / 2 },
    { kind: "line", len: h - 2 * r, from: [x1, y0 + r], dir: [0, 1] },
    { kind: "arc", len: quarterArc, center: [x1 - r, y1 - r], start: 0 },
    { kind: "line", len: w - 2 * r, from: [x1 - r, y1], dir: [-1, 0] },
    { kind: "arc", len: quarterArc, center: [x0 + r, y1 - r], start: Math.PI / 2 },
    { kind: "line", len: h - 2 * r, from: [x0, y1 - r], dir: [0, -1] },
    { kind: "arc", len: quarterArc, center: [x0 + r, y0 + r], start: Math.PI },
    { kind: "line", len: w / 2 - r, from: [x0 + r, y0], dir: [1, 0] },
  ];
  const perimeter = segments.reduce((sum, seg) => sum + seg.len, 0);

  const pointAt = (distance: number): [number, number] => {
    let s = distance;
    for (const seg of segments) {
      if (s <= seg.len || seg === segments[segments.length - 1]) {
        if (seg.kind === "line") {
          return [seg.from[0] + seg.dir[0] * s, seg.from[1] + seg.dir[1] * s];
        }
        const angle = seg.start + s / r;
        return [seg.center[0] + r * Math.cos(angle), seg.center[1] + r * Math.sin(angle)];
      }
      s -= seg.len;
    }
    return [cx, y0];
  };

  // A multiple of four puts ticks exactly at 12, 3, 6 and 9 o'clock.
  const count = Math.max(8, Math.round(perimeter / spacing / 4) * 4);
  const ticks: Tick[] = [];
  for (let i = 0; i < count; i++) {
    const [x, y] = pointAt((i * perimeter) / count);
    const dx = cx - x;
    const dy = cy - y;
    const d = Math.hypot(dx, dy) || 1;
    ticks.push({ x1: x, y1: y, x2: x + (dx / d) * length, y2: y + (dy / d) * length });
  }

  return { ticks, strokeWidth };
}

/** Every fifth ruler tick is a long one, like minute marks on a watch. */
const MAJOR_EVERY = 5;

export function layoutBar(height: number, vmin: number) {
  const inset = vmin * 0.045;
  const barWidth = Math.max(8, vmin * 0.011);
  const gap = barWidth * 1.6;
  const majorLength = vmin * 0.022;
  const minorLength = vmin * 0.011;
  const trackHeight = Math.max(0, height - inset * 2);
  const count =
    Math.max(1, Math.round(trackHeight / (vmin * 0.022) / MAJOR_EVERY)) *
    MAJOR_EVERY;
  const width = barWidth + (gap + majorLength) * 2;
  const mid = width / 2;

  const ticks = Array.from({ length: count + 1 }, (_, i) => {
    const major = i % MAJOR_EVERY === 0;
    const len = major ? majorLength : minorLength;
    const from = barWidth / 2 + gap;
    return {
      y: (i * trackHeight) / count,
      major,
      left: [mid - from, mid - from - len] as const,
      right: [mid + from, mid + from + len] as const,
    };
  });

  return { barWidth, trackHeight, width, ticks };
}

/**
 * Fluid, screen-relative type sizes for the break overlay.
 *
 * The countdown used to consume most of the screen height, crowding the
 * message and controls out. Sizes are now set from a deliberate type
 * hierarchy (font-size, as a share of the short viewport side):
 * countdown ≈ 0.18–0.21, message ≈ 0.036, time/meta row ≈ 0.0165 — roughly
 * a 6:1 step from digits to message and 2.2:1 from message to meta, so the
 * time row reads as a quiet caption under the reminder text, never rivaling it,
 * keeps the timer the hero without letting it swallow the composition.
 * (Font-size overstates the visible height: Quicksand's cap height is
 * ≈0.70em, so a dial font of 0.21·vmin renders digits ≈0.15·vmin tall.)
 *
 * Each size is a `clamp()` bounded by BOTH width and height so the string
 * always fits the screen it is drawn on, however narrow or short:
 * - width caps use real string widths at 600 weight (digits advance
 *   ≈0.51–0.61em, the colon ≈0.24em; `MM:SS` ≈ 2.6em all-in), keeping the
 *   digits within their share of the width with air to spare,
 * - height caps keep the digit cap-height a modest share of the screen,
 * - the rem floor keeps text legible; the rem ceiling stops 4K ballooning.
 */

/** Conservative per-digit advance at 600 weight, incl. the digit padding. */
const DIGIT_ADV_EM = 0.6;
/** Colon advance at 600 weight under tabular figures, plus its padding. */
const COLON_ADV_EM = 0.27;
/** Full `MM:SS` string width in em (4 digits + colon). */
const CLOCK_WIDTH_EM = DIGIT_ADV_EM * 4 + COLON_ADV_EM;

/** Digits for the dial timer, centered inside the tick frame. */
export function dialDigitSize(width: number, height: number): string {
  const vmin = Math.min(width, height);
  const preferred = vmin * 0.21;
  // Centered in the frame: cap the string at 62% of the width so the dial
  // ticks keep clear air around the digits on any aspect ratio.
  const byWidth = (width * 0.62) / CLOCK_WIDTH_EM;
  const byHeight = height * 0.3;
  return `clamp(1.75rem, ${Math.min(preferred, byWidth, byHeight)}px, 24rem)`;
}

/** Digits for the vertical timer, sitting beside the draining bar. */
export function verticalDigitSize(width: number, height: number): string {
  const vmin = Math.min(width, height);
  const preferred = vmin * 0.17;
  // The bar and message take the middle and right of the screen, so the
  // digits get a little over a fifth of the width.
  const byWidth = (width * 0.22) / CLOCK_WIDTH_EM;
  const byHeight = height * 0.24;
  return `clamp(1.5rem, ${Math.min(preferred, byWidth, byHeight)}px, 20rem)`;
}

/**
 * Big seconds for the bar timer, above the progress bar.
 *
 * `glyphs` is the rendered length of the countdown (`20` → 2, `300` → 3), so a
 * Pomodoro-length break shrinks the digits instead of clipping them.
 */
export function barDigitSize(
  width: number,
  height: number,
  glyphs = 2,
): string {
  const vmin = Math.min(width, height);
  const preferred = vmin * 0.175;
  // Digits plus the small "s" suffix stay within half the viewport width,
  // so a Pomodoro-length break (`300`) shrinks instead of overflowing.
  const stringEm = glyphs * DIGIT_ADV_EM + 0.45;
  const byWidth = (width * 0.52) / stringEm;
  const byHeight = height * 0.27;
  return `clamp(2rem, ${Math.min(preferred, byWidth, byHeight)}px, 18rem)`;
}

/**
 * Ring diameter for the circle timer, in px.
 *
 * Sized to hug the digits instead of dominating them: roughly a third of
 * the short side (the 19-inch-laptop benchmark and up), also capped by
 * width and by the top section's share of the height. The digit sizing
 * below is derived from this ring, so a three-character break (`300`)
 * still fits comfortably inside it.
 */
export function circleRingSize(width: number, height: number): number {
  const vmin = Math.min(width, height);
  return Math.round(
    Math.min(vmin * 0.36, width * 0.66, height * 0.44, 544),
  );
}

/** Digits inside the circle timer's ring; `glyphs` as in `barDigitSize`. */
export function circleDigitSize(
  width: number,
  height: number,
  glyphs = 2,
): string {
  const ring = circleRingSize(width, height);
  // Digits fill a good share of the ring (cap height ≈ 28% of its diameter)
  // while the width cap guarantees even `300` fits inside the ring stroke.
  const preferred = ring * 0.4;
  const byWidth = (ring * 0.82) / (glyphs * DIGIT_ADV_EM);
  const byHeight = height * 0.17;
  return `clamp(1.5rem, ${Math.min(preferred, byWidth, byHeight)}px, 13rem)`;
}

/** The "Ready?" splash shown while the overlay loads. Deliberately giant:
 * it fills the screen for a moment before the break begins. */
export function splashSize(width: number, height: number): string {
  const preferred = Math.min(width, height) * 0.16;
  const cap = Math.min(width * 0.6, height * 0.4);
  return `clamp(2.5rem, ${Math.min(preferred, cap)}px, 12rem)`;
}

/** Reminder message under the timer; long copy stays readable on any screen. */
export function messageSize(width: number, height: number): string {
  const preferred = Math.min(width, height) * 0.036;
  const cap = Math.min(width * 0.04, height * 0.06);
  return `clamp(1.125rem, ${Math.min(preferred, cap)}px, 3rem)`;
}

/** Current-time / screen-on-time row: well below the message in size (and
 * lighter/quieter in weight and opacity at the call site), so it supports
 * the reminder text instead of competing with it. */
export function metaSize(width: number, height: number): string {
  const preferred = Math.min(width, height) * 0.0165;
  const cap = Math.min(width * 0.016, height * 0.028);
  return `clamp(0.875rem, ${Math.min(preferred, cap)}px, 1.25rem)`;
}
