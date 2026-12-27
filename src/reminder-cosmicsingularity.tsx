import React from "react";
import { WebGLSceneFallback } from "./components/backgrounds/react-bits/WebGLSceneFallback";
import ReactDOM from "react-dom/client";
import "./index.css";
import { ThemeProvider } from "./components/ThemeProvider";
import CosmicSingularity from "./components/backgrounds/react-bits/CosmicSingularity";
import { useReminderDarkMode } from "./components/backgrounds/react-bits/useReminderDarkMode";
import { initI18n } from "./i18n";
import {
  DeferredReminderOverlay,
  parseReminderWindowConfig,
} from "./components/reminder/DeferredReminderOverlay";

const CosmicSingularityScene: React.FC<{ isPremium: boolean; minimal: boolean }> = ({ isPremium, minimal }) => {
  const isDark = useReminderDarkMode();
  const [rendererError, setRendererError] = React.useState<string | null>(null);
  const handleRendererError = React.useCallback((reason: string) => setRendererError(reason), []);
  return (
    <div
      className="relative h-screen w-screen overflow-hidden"
      style={{ background: isDark ? "#050505" : "#f4f4f5" }}
    >
      <CosmicSingularity
        color={isDark ? "#f5f5f4" : "#0a0a0a"}
        background={isDark ? "#050505" : "#f4f4f5"}
        spin={0.7}
        // Ambient fullscreen scene: upstream renders at 0.85x of this,
        // and the component also caps the longest dimension at 2400px.
        dpr={1}
        onRendererError={handleRendererError}
        style={{ position: "fixed", inset: 0, width: "100vw", height: "100vh" }}
      />
      {rendererError && <WebGLSceneFallback scene="cosmicSingularity" isDark={isDark} />}
      {!minimal && <DeferredReminderOverlay isPremium={isPremium} />}
    </div>
  );
};

const ReminderCosmicSingularity: React.FC = () => {
  const { isPremium, minimal } = parseReminderWindowConfig();
  return (
    <ThemeProvider defaultTheme="dark" storageKey="vite-ui-theme">
      <CosmicSingularityScene isPremium={isPremium} minimal={minimal} />
    </ThemeProvider>
  );
};

export default ReminderCosmicSingularity;

initI18n().then(() => {
  ReactDOM.createRoot(document.getElementById("root")!).render(
    <React.StrictMode>
      <ReminderCosmicSingularity />
    </React.StrictMode>,
  );
});
