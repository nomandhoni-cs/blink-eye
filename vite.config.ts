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
        alert: "html/alert.html",
        // Small top-center task reminder popup (spawned by task_reminders.rs).
        "task-alert": "html/task-alert.html",
        // Standalone premium nudge window (spawned by premium_nudge.rs).
        "premium-nudge": "html/premium-nudge.html",
        // Per-background entries (each ships only its own background JS).
        // All window HTML shells live in the `html/` directory.
        // Add a new style: 1) drop one HTML/TSX pair  2) append to registry.ts
        // 3) add an "input" row here.
        "reminder-default": "html/reminder-default.html",
        "reminder-aurora": "html/reminder-aurora.html",
        "reminder-freesprit": "html/reminder-freesprit.html",
        "reminder-beamoflife": "html/reminder-beamoflife.html",
        "reminder-particles": "html/reminder-particles.html",
        "reminder-starry": "html/reminder-starry.html",
        "reminder-meteor": "html/reminder-meteor.html",
        "reminder-gradient": "html/reminder-gradient.html",
        "reminder-canvas": "html/reminder-canvas.html",
        "reminder-iridescence": "html/reminder-iridescence.html",
        "reminder-balatro": "html/reminder-balatro.html",
        "reminder-acidsquares": "html/reminder-acidsquares.html",
        "reminder-antigravity": "html/reminder-antigravity.html",
        "reminder-ballpit": "html/reminder-ballpit.html",
        "reminder-crtwarp": "html/reminder-crtwarp.html",
        "reminder-darkveil": "html/reminder-darkveil.html",
        "reminder-dither": "html/reminder-dither.html",
        "reminder-dotgrid": "html/reminder-dotgrid.html",
        "reminder-faultyterminal": "html/reminder-faultyterminal.html",
        "reminder-ferrofluid": "html/reminder-ferrofluid.html",
        "reminder-floatinglines": "html/reminder-floatinglines.html",
        "reminder-galaxy": "html/reminder-galaxy.html",
        "reminder-linewaves": "html/reminder-linewaves.html",
        "reminder-heatwave": "html/reminder-heatwave.html",
        "reminder-linespiral": "html/reminder-linespiral.html",
        "reminder-silk": "html/reminder-silk.html",
        "reminder-cosmicsingularity": "html/reminder-cosmicsingularity.html",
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
