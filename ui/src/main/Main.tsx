// メイン画面の窓 (ラベル "main")

import { useEffect, useRef } from "preact/hooks";
import { api, currentLabel } from "../api";
import { localXY } from "../screens/common";
import { fitTo } from "../fit";
import { applyLook } from "../look";
import { Classic } from "./Classic";
import { Compact } from "./Compact";
import { Dialogs } from "./Dialogs";
import { session, useSession } from "./session";

export function Main() {
  const v = useSession();
  const root = useRef<HTMLDivElement>(null);
  useEffect(() => {
    session.init();
    const key = (e: KeyboardEvent) => session.onKey(e);
    const screen = () => root.current?.firstElementChild ?? null;
    const move = (e: MouseEvent) => {
      const el = screen();
      if (el) session.mouse = localXY(e, el);
    };
    // 右クリックメニュー (frmMain の MouseUp: Button = 2)。WebView の既定のメニューは出さない
    const ctx = (e: MouseEvent) => {
      e.preventDefault();
      const el = screen();
      if (el && currentLabel() === "main") api.contextMenu(...localXY(e, el));
    };
    window.addEventListener("keydown", key);
    window.addEventListener("mousemove", move);
    window.addEventListener("contextmenu", ctx);
    return () => {
      window.removeEventListener("keydown", key);
      window.removeEventListener("mousemove", move);
      window.removeEventListener("contextmenu", ctx);
    };
  }, []);
  useEffect(() => {
    if (v) applyLook(v);
  }, [v?.skin, v?.fontSet, v?.palette, v?.pageBg]);
  // 通常モード ⇔ コンパクトモード・拡大率を変えたら、窓の中に画面がちょうど収まるようにする
  useEffect(() => {
    if (v) fitTo(root.current?.firstElementChild as HTMLElement, v.zoom);
  }, [v?.compact, v?.zoom, !!v]);
  if (!v) return null;
  return (
    <div ref={root}>
      {v.compact ? <Compact v={v} /> : <Classic v={v} />}
      <Dialogs v={v} />
    </div>
  );
}
