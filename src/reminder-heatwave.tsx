import React from "react";
import { WebGLSceneFallback } from "./components/backgrounds/react-bits/WebGLSceneFallback";
import ReactDOM from "react-dom/client";
import "./index.css";
import { ThemeProvider } from "./components/ThemeProvider";
import Heatwave from "./components/backgrounds/react-bits/Heatwave";
import { useReminderDarkMode } from "./components/backgrounds/react-bits/useReminderDarkMode";
import { initI18n } from "./i18n";
import {
  DeferredReminderOverlay,
  parseReminderWindowConfig,
} from "./components/reminder/DeferredReminderOverlay";

const HeatwaveScene: React.FC<{ isPremium: boolean; minimal: boolean }> = ({ isPremium, minimal }) => {
  const isDark = useReminderDarkMode();
  const [rendererError, setRendererError] = React.useState<string | null>(null);
  const handleRendererError = React.useCallback((reason: string) => setRendererError(reason), []);
  return (
    <div
      className="relative h-screen w-screen overflow-hidden"
      // Heatwave paints premultiplied ink with alpha over the page, so the
      // page background is part of the look (deep indigo in dark mode).
      style={{ background: isDark ? "#0d0a26" : "#eef0ff" }}
    >
      <Heatwave
        colors={
          isDark
            ? ["#4a3a9c", "#8eb2ea", "#6e8c3c", "#d6f2ef", "#f2d48c"]
            : ["#4338ca", "#2563eb", "#4d7c0f", "#0f766e", "#b45309"]
        }
        source="bottom"
        speed={1}
        // Ambient fullscreen scene: 1x backing store (the component's
        // 2400px longest-dimension cap is a second guard on huge displays).
        dpr={1}
        onRendererError={handleRendererError}
        style={{ position: "fixed", inset: 0, width: "100vw", height: "100vh" }}
      />
      {rendererError && <WebGLSceneFallback scene="heatwave" isDark={isDark} />}
      {!minimal && <DeferredReminderOverlay isPremium={isPremium} />}
    </div>
  );
};

const ReminderHeatwave: React.FC = () => {
  const { isPremium, minimal } = parseReminderWindowConfig();
  return (
    <ThemeProvider defaultTheme="dark" storageKey="vite-ui-theme">
      <HeatwaveScene isPremium={isPremium} minimal={minimal} />
    </ThemeProvider>
  );
};

export default ReminderHeatwave;

initI18n().then(() => {
  ReactDOM.createRoot(document.getElementById("root")!).render(
    <React.StrictMode>
      <ReminderHeatwave />
    </React.StrictMode>,
  );
});
