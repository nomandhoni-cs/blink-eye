import React from "react";
import { WebGLSceneFallback } from "./components/backgrounds/react-bits/WebGLSceneFallback";
import ReactDOM from "react-dom/client";
import "./index.css";
import { ThemeProvider } from "./components/ThemeProvider";
import LineWaves from "./components/backgrounds/react-bits/LineWaves";
import { useReminderDarkMode } from "./components/backgrounds/react-bits/useReminderDarkMode";
import { initI18n } from "./i18n";
import {
  DeferredReminderOverlay,
  parseReminderWindowConfig,
} from "./components/reminder/DeferredReminderOverlay";

/**
 * Beam of Life — reminder-screen style (separate from the screen saver).
 *
 * The picker name and style key (`beamoflife`) are unchanged, but the
 * break-reminder window no longer uses the SVG beam animation from
 * `components/backgrounds/BeamOfLife`. It now uses a LineWaves scene
 * tinted with the original beam gradient colours (cyan → violet → purple)
 * drifting through fine diagonal waves. The screen saver keeps the
 * original SVG beams (`ScreenSaverWindow` still imports `BeamOfLife`),
 * so the two surfaces intentionally show different animations under the
 * same name.
 */
const BeamOfLifeReminderScene: React.FC<{ isPremium: boolean; minimal: boolean }> = ({ isPremium, minimal }) => {
  const isDark = useReminderDarkMode();
  const [rendererError, setRendererError] = React.useState<string | null>(null);
  const handleRendererError = React.useCallback((reason: string) => setRendererError(reason), []);
  return (
    <div
      className="relative h-screen w-screen overflow-hidden"
      style={{ background: isDark ? "#080716" : "#eef0ff" }}
    >
      <LineWaves
        color1="#18CCFC"
        color2="#6344F5"
        color3="#AE48FF"
        colorCycleSpeed={0.6}
        speed={0.5}
        lineCount={72}
        lineWidth={1.3}
        glow={0.8}
        brightness={isDark ? 1 : 0.95}
        highlight={1}
        highlightWidth={1}
        warpIntensity={1}
        warpScale={1}
        rotation={-33}
        edgeFade={0.12}
        enableMouseInteraction
        mouseInfluence={2}
        clickRipple
        intro
        lightMode={!isDark}
        opacity={1}
        maxDevicePixelRatio={1}
        onRendererError={handleRendererError}
        style={{ position: "fixed", inset: 0, width: "100vw", height: "100vh" }}
      />
      {rendererError && <WebGLSceneFallback scene="lineWaves" isDark={isDark} />}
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
