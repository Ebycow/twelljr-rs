import { defineConfig } from "vite";
import preact from "@preact/preset-vite";

// Tauri 版の画面。tauri dev はこの dev サーバー (1420) を開き、tauri build は ui/dist を同梱する
export default defineConfig({
  root: "ui",
  plugins: [preact()],
  clearScreen: false,
  server: { port: 1420, strictPort: true, watch: { ignored: ["**/src-tauri/**", "**/target/**"] } },
  build: { outDir: "dist", emptyOutDir: true, target: "es2022" },
});
