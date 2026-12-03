import path from "node:path";
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";
import tauriConfig from "./src-tauri/tauri.conf.json" with { type: "json" };

const devCsp = Object.entries(tauriConfig.app.security.devCsp)
  .map(([directive, sources]) => `${directive} ${sources}`)
  .join("; ");

export default defineConfig(() => ({
  plugins: [react(), tailwindcss()],
  resolve: {
    alias: {
      "@": path.resolve(import.meta.dirname, "./src"),
    },
  },
  clearScreen: false,
  build: { assetsInlineLimit: 0 },
  server: {
    port: 1420,
    strictPort: true,
    host: "localhost",
    headers: { "Content-Security-Policy": devCsp },
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
}));
