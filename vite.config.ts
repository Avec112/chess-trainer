import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**", "**/target/**"] },
    // The window remembers the styles of the last run and may ask for them before their
    // components are compiled. They would then be missing.
    warmup: { clientFiles: ["src/**/*.svelte"] },
  },
});
