import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: "127.0.0.1",
    watch: { ignored: ["**/src-tauri/**"] },
  },
  build: {
    rollupOptions: { input: { overlay: "overlay.html", library: "library.html", editor: "editor.html", countdown: "countdown.html", scroll: "scroll.html", preferences: "preferences.html" } },
  },
});
