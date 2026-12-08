// まだ Tauri 版に移していない画面の仮の中身

import { useEffect, useState } from "preact/hooks";
import { getCurrentWindow } from "@tauri-apps/api/window";

export function Placeholder() {
  const [title, setTitle] = useState("");
  useEffect(() => {
    getCurrentWindow().title().then(setTitle);
  }, []);
  return (
    <div class="placeholder">
      <p class="pg">「{title}」の画面は、Tauri 版にはまだ移していません。</p>
      <p class="pg dim">egui 版 (cargo run -p twelljr) では使えます。</p>
      <button class="btn default" onClick={() => getCurrentWindow().close()}>
        閉じる
      </button>
    </div>
  );
}
