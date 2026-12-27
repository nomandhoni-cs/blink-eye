import React from "react";
import { WebGLSceneFallback } from "./components/backgrounds/react-bits/WebGLSceneFallback";
import ReactDOM from "react-dom/client";
import "./index.css";
import { ThemeProvider } from "./components/ThemeProvider";
import Grainient from "./components/backgrounds/react-bits/Grainient";
import { useReminderDarkMode } from "./components/backgrounds/react-bits/useReminderDarkMode";
import { initI18n } from "./i18n";
import {
  DeferredReminderOverlay,
  parseReminderWindowConfig,
} from "./components/reminder/DeferredReminderOverlay";

// The "Gradient Animation" style is now the Grainient scene (domain-warped
// LAB colour ramp with film grain); the style key and entry name are kept.
const GrainientScene: React.FC<{ isPremium: boolean; minimal: boolean }> = ({ isPremium, minimal }) => {
  const isDark = useReminderDarkMode();
  const [rendererError, setRendererError] = React.useState<string | null>(null);
  const handleRendererError = React.useCallback((reason: string) => setRendererError(reason), []);
  return (
    <div
      className="relative h-screen w-screen overflow-hidden"
      style={{ background: isDark ? "#120f17" : "#fdf9f4" }}
    >
      <Grainient
        lightMode={!isDark}
        // Ambient fullscreen scene: 1x backing store (the component's
        // half-res field texture + 2400px cap guard huge displays).
        dpr={1}
        onRendererError={handleRendererError}
        style={{ position: "fixed", inset: 0, width: "100vw", height: "100vh" }}
      />
      {rendererError && <WebGLSceneFallback scene="plainGradientAnimation" isDark={isDark} />}
      {!minimal && <DeferredReminderOverlay isPremium={isPremium} />}
    </div>
  );
};

const ReminderPlainGradientAnimation: React.FC = () => {
  const { isPremium, minimal } = parseReminderWindowConfig();
  return (
    <ThemeProvider defaultTheme="dark" storageKey="vite-ui-theme">
      <GrainientScene isPremium={isPremium} minimal={minimal} />
    </ThemeProvider>
  );
};

export default ReminderPlainGradientAnimation;

initI18n().then(() => {
  ReactDOM.createRoot(document.getElementById("root")!).render(
    <React.StrictMode>
      <ReminderPlainGradientAnimation />
    </React.StrictMode>,
  );
});
