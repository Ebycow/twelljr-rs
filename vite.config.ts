import { defineConfig } from "vite";
import preact from "@preact/preset-vite";

// Windows では "/C:/..." になるので頭の "/" を外す
const at = (p: string) => decodeURIComponent(new URL(p, import.meta.url).pathname).replace(/^\/([A-Za-z]:)/, "$1");

// 画面。既定はデスクトップ版 (Tauri): tauri dev はこの dev サーバー (1420) を開き、tauri build は ui/dist を同梱する。
// --mode web は Web 版: バックエンドを WebAssembly (crates/twelljr-web → ui/wasm) にして、ui/dist-web に静的なページを作る
export default defineConfig(({ mode }) => {
  const web = mode === "web";
  return {
    root: "ui",
    // Web 版はどこに置いても動くよう相対パスにする (GitHub Pages のサブパスなど)
    base: web ? "./" : "/",
    plugins: [preact()],
    clearScreen: false,
    resolve: {
      alias: {
        "@backend": at(web ? "./ui/src/backend/web/index.tsx" : "./ui/src/backend/tauri.tsx"),
        "twelljr-wasm": at("./ui/wasm/twelljr_web.js"),
      },
    },
    server: {
      port: web ? 1421 : 1420,
      strictPort: true,
      watch: { ignored: ["**/src-tauri/**", "**/target/**"] },
    },
    build: { outDir: web ? "dist-web" : "dist", emptyOutDir: true, target: "es2022" },
  };
});
