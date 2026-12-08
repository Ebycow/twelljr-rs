// 「すでに起動しています。」だけを出して終わる (frmMain.Form_Load: MsgBox のあと End)

import { useEffect } from "preact/hooks";
import { api } from "../api";

export function Already() {
  useEffect(() => {
    const h = (e: KeyboardEvent) => {
      if (e.key === "Enter" || e.key === "Escape") api.exitApp();
    };
    window.addEventListener("keydown", h);
    return () => window.removeEventListener("keydown", h);
  }, []);
  return (
    <div class="already">
      <p class="pg">すでに起動しています。</p>
      <button class="btn default" onClick={() => api.exitApp()}>
        OK
      </button>
    </div>
  );
}
