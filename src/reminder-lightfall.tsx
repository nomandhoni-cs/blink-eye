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

const LightfallScene: React.FC<{ isPremium: boolean; minimal: boolean }> = ({ isPremium, minimal }) => {
  const isDark = useReminderDarkMode();
  const [rendererError, setRendererError] = React.useState<string | null>(null);
  const handleRendererError = React.useCallback((reason: string) => setRendererError(reason), []);
  return (
    <div
      className="relative h-screen w-screen overflow-hidden"
      style={{ background: isDark ? "#0b1120" : "#94a3b8" }}
    >
      <Lightfall
        colors={isDark ? ["#ffffff"] : ["#475569"]}
        backgroundColor={isDark ? "#334155" : "#94a3b8"}
        speed={0.6}
        streakCount={2}
        streakWidth={0.8}
        streakLength={1}
        glow={1}
        density={0.6}
        twinkle={0.3}
        zoom={3}
        backgroundGlow={isDark ? 0.25 : 0.1}
        headGlow={0.6}
        depth={0.5}
        bloom={isDark ? 0.35 : 0.15}
        mouseInteraction
        mouseStrength={0.65}
        mouseRadius={0.45}
        lens={0.5}
        intro
        lightMode={!isDark}
        // Ambient fullscreen scene: render at 1x and let Lightfall's
        // adaptive governor step down (resolution, then bloom) on engines
        // where frames miss budget, instead of stuttering at full DPR.
        dpr={1}
        maxFps={60}
        onRendererError={handleRendererError}
        style={{ position: "fixed", inset: 0, width: "100vw", height: "100vh" }}
      />
      {rendererError && <WebGLSceneFallback scene="lightfall" isDark={isDark} />}
      {!minimal && <DeferredReminderOverlay isPremium={isPremium} />}
    </div>
  );
};

const ReminderLightfall: React.FC = () => {
  const { isPremium, minimal } = parseReminderWindowConfig();
  return (
    <ThemeProvider defaultTheme="dark" storageKey="vite-ui-theme">
      <LightfallScene isPremium={isPremium} minimal={minimal} />
    </ThemeProvider>
  );
};

export default ReminderLightfall;

initI18n().then(() => {
  ReactDOM.createRoot(document.getElementById("root")!).render(
    <React.StrictMode>
      <ReminderLightfall />
    </React.StrictMode>,
  );
});
