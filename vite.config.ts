import { defineConfig } from "vite";
import react, { reactCompilerPreset } from "@vitejs/plugin-react";
import babel from "@rolldown/plugin-babel";
import path from "path";
import tailwindcss from "@tailwindcss/vite";

const host = process.env.TAURI_DEV_HOST;

// https://vitejs.dev/config/
export default defineConfig(async () => ({
  plugins: [
    react(),
    babel({ presets: [reactCompilerPreset()] }),
    tailwindcss(),
  ],
  resolve: {
    alias: {
      "@": path.resolve(__dirname, "./src"),
    },
  },

  // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
  //
  build: {
    rollupOptions: {
      input: {
        main: "index.html",
        alert: "alert.html",
        // Small top-center task reminder popup (spawned by task_reminders.rs).
        "task-alert": "task-alert.html",
        // Standalone premium nudge window (spawned by premium_nudge.rs).
        "premium-nudge": "premium-nudge.html",
        // Per-background entries (each ships only its own background JS).
        // Add a new style: 1) drop one HTML/TSX pair  2) append to registry.ts
        // 3) add an "input" row here.
        "reminder-default": "reminder-default.html",
        "reminder-aurora": "reminder-aurora.html",
        "reminder-freesprit": "reminder-freesprit.html",
        "reminder-beamoflife": "reminder-beamoflife.html",
        "reminder-particles": "reminder-particles.html",
        "reminder-starry": "reminder-starry.html",
        "reminder-meteor": "reminder-meteor.html",
        "reminder-gradient": "reminder-gradient.html",
        "reminder-canvas": "reminder-canvas.html",
        "reminder-iridescence": "reminder-iridescence.html",
        "reminder-balatro": "reminder-balatro.html",
        "reminder-acidsquares": "reminder-acidsquares.html",
        "reminder-antigravity": "reminder-antigravity.html",
        "reminder-ballpit": "reminder-ballpit.html",
        "reminder-crtwarp": "reminder-crtwarp.html",
        "reminder-darkveil": "reminder-darkveil.html",
        "reminder-dither": "reminder-dither.html",
        "reminder-dotgrid": "reminder-dotgrid.html",
        "reminder-faultyterminal": "reminder-faultyterminal.html",
        "reminder-ferrofluid": "reminder-ferrofluid.html",
        "reminder-floatinglines": "reminder-floatinglines.html",
        "reminder-galaxy": "reminder-galaxy.html",
        "reminder-linewaves": "reminder-linewaves.html",
        "reminder-heatwave": "reminder-heatwave.html",
        "reminder-linespiral": "reminder-linespiral.html",
        "reminder-silk": "reminder-silk.html",
        "reminder-cosmicsingularity": "reminder-cosmicsingularity.html",
      },
    },
  },
  // 1. prevent vite from obscuring rust errors
  clearScreen: false,
  // 2. tauri expects a fixed port, fail if that port is not available
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    // Allow the Arena preview host (and any other proxied host) so the web
    // build can be opened outside the Tauri shell.
    allowedHosts: true,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      // 3. tell vite to ignore watching `src-tauri`
      ignored: ["**/src-tauri/**"],
    },
  },
}));
