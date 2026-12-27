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

const LineWavesScene: React.FC<{ isPremium: boolean; minimal: boolean }> = ({ isPremium, minimal }) => {
  const isDark = useReminderDarkMode();
  const [rendererError, setRendererError] = React.useState<string | null>(null);
  const handleRendererError = React.useCallback((reason: string) => setRendererError(reason), []);
  return (
    <div
      className="relative h-screen w-screen overflow-hidden"
      style={{ background: isDark ? "#0a0f1e" : "#eef1f6" }}
    >
      <LineWaves
        color1={isDark ? "#ffffff" : "#475569"}
        color2={isDark ? "#ffffff" : "#6366f1"}
        color3={isDark ? "#ffffff" : "#0ea5e9"}
        colorCycleSpeed={1}
        speed={0.5}
        lineCount={72}
        lineWidth={1.3}
        glow={0.6}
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
        // Ambient fullscreen scene: 1x backing store (the component's
        // 2.4 MP pixel budget is a second guard on huge displays).
        maxDevicePixelRatio={1}
        onRendererError={handleRendererError}
        style={{ position: "fixed", inset: 0, width: "100vw", height: "100vh" }}
      />
      {rendererError && <WebGLSceneFallback scene="lineWaves" isDark={isDark} />}
      {!minimal && <DeferredReminderOverlay isPremium={isPremium} />}
    </div>
  );
};

const ReminderLineWaves: React.FC = () => {
  const { isPremium, minimal } = parseReminderWindowConfig();
  return (
    <ThemeProvider defaultTheme="dark" storageKey="vite-ui-theme">
      <LineWavesScene isPremium={isPremium} minimal={minimal} />
    </ThemeProvider>
  );
};

export default ReminderLineWaves;

initI18n().then(() => {
  ReactDOM.createRoot(document.getElementById("root")!).render(
    <React.StrictMode>
      <ReminderLineWaves />
    </React.StrictMode>,
  );
});
