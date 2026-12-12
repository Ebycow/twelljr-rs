// まだ Tauri 版に移していない画面の仮の中身

import { useEffect, useState } from "preact/hooks";
import { closeWindow, windowTitle } from "../api";

export function Placeholder() {
  const [title, setTitle] = useState("");
  useEffect(() => {
    windowTitle().then(setTitle);
  }, []);
  return (
    <div class="placeholder">
      <p class="pg">「{title}」の画面は、まだ移していません。</p>
      <button class="btn default" onClick={closeWindow}>
        閉じる
      </button>
    </div>
  );
}
