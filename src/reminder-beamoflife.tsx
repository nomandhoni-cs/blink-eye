import React from "react";
import { WebGLSceneFallback } from "./components/backgrounds/react-bits/WebGLSceneFallback";
import ReactDOM from "react-dom/client";
import "./index.css";
import { ThemeProvider } from "./components/ThemeProvider";
import Lightfall from "./components/backgrounds/react-bits/Lightfall";
import { useReminderDarkMode } from "./components/backgrounds/react-bits/useReminderDarkMode";
import { initI18n } from "./i18n";
import {
  DeferredReminderOverlay,
  parseReminderWindowConfig,
} from "./components/reminder/DeferredReminderOverlay";

/**
 * Beam of Life — reminder-screen style (separate from the screen saver).
 *
 * The picker name and style key (`beamoflife`) are unchanged. This surface
 * deliberately does NOT reuse the LineWaves scene (that is the separate
 * "Line Waves" style, with its own diagonal flowing-wave animation):
 * Beam of Life is a Lightfall tunnel tuned to feel like beams of coloured
 * light falling past — many streak layers (5 vs the plain Lightfall
 * style's 2), higher density, much longer tails, slower graceful fall,
 * stronger twinkle/bloom, and the original beam gradient colours
 * (cyan -> violet -> purple, one colour picked per streak) under a violet
 * top glow. There is no standalone Lightfall style anymore — this tuned
 * variant is the only place the Lightfall engine runs.
 *
 * The screen saver keeps the original SVG beam animation from
 * `components/backgrounds/BeamOfLife` (`ScreenSaverWindow` still imports
 * it), so reminder and screen saver intentionally differ under one name,
 * and each picker uses a thumbnail matching the surface it launches.
 */
const BeamOfLifeReminderScene: React.FC<{ isPremium: boolean; minimal: boolean }> = ({ isPremium, minimal }) => {
  const isDark = useReminderDarkMode();
  const [rendererError, setRendererError] = React.useState<string | null>(null);
  const handleRendererError = React.useCallback((reason: string) => setRendererError(reason), []);
  return (
    <div
      className="relative h-screen w-screen overflow-hidden"
      style={{ background: isDark ? "#0a0818" : "#eceaff" }}
    >
      <Lightfall
        colors={["#18CCFC", "#6344F5", "#AE48FF", "#7dd3fc"]}
        backgroundColor={isDark ? "#6344F5" : "#a5b4fc"}
        speed={0.35}
        streakCount={5}
        streakWidth={1.15}
        streakLength={1.8}
        glow={1.15}
        density={1.1}
        twinkle={0.5}
        zoom={2.2}
        backgroundGlow={isDark ? 0.4 : 0.1}
        headGlow={0.85}
        depth={0.8}
        bloom={isDark ? 0.5 : 0.25}
        mouseInteraction
        mouseStrength={0.8}
        mouseRadius={0.5}
        lens={0.6}
        holdToWarp
        intro
        lightMode={!isDark}
        fade={0}
        dpr={1}
        maxFps={60}
        onRendererError={handleRendererError}
        style={{ position: "fixed", inset: 0, width: "100vw", height: "100vh" }}
      />
      {rendererError && <WebGLSceneFallback scene="beamOfLife" isDark={isDark} />}
      {!minimal && <DeferredReminderOverlay isPremium={isPremium} />}
    </div>
  );
};

const ReminderBeamOfLife: React.FC = () => {
  const { isPremium, minimal } = parseReminderWindowConfig();
  return (
    <ThemeProvider defaultTheme="dark" storageKey="vite-ui-theme">
      <BeamOfLifeReminderScene isPremium={isPremium} minimal={minimal} />
    </ThemeProvider>
  );
};

export default ReminderBeamOfLife;

initI18n().then(() => {
  ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <ReminderBeamOfLife />
  </React.StrictMode>,
  );
});
