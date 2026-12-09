// Web 版のバックエンドと、画面のまわり (メニューバー・右クリックメニュー・拡大・終了・注意書き)

import type { ComponentChildren } from "preact";
import { useEffect, useLayoutEffect, useRef, useState } from "preact/hooks";
import { useSession } from "../../main/session";
import { guideOf, KeyBoard } from "../../screens/KeyGuide";
import type { Backend } from "../types";
import { closeScreen, currentLabel, dropFiles, invoke, menuBar, on, runMenu, start } from "./core";
import { MenuBar, Popup, type Item } from "./Menu";
import "./web.css";

export const backend: Backend = {
  singlePage: true,
  init: async () => {
    document.documentElement.classList.add("web");
    await start();
  },
  label: currentLabel,
  onLabel: (f) => on("label", f),
  invoke: async (cmd, args) => invoke(cmd, args) as never,
  listen: async (event, f) => on(event, f),
  closeWindow: () => closeScreen(),
  windowTitle: async () => document.title,
  setCursorPosition: () => {},
};

/** メイン画面のクライアントの大きさ (twips 9840×5430 / 15) と、F11 の右クリックメニューの位置 */
const MAIN_W = 9840 / 15;
const MAIN_H = 5430 / 15;
/** キーのガイド (KeyGuid: 4620×1665 twips) */
const KG_W = 4620 / 15;
const KG_H = 1665 / 15;

/** 知らせを受けて描き直す。get があれば、購読したときにも今の値を読み直す (描いてから購読するまでの知らせを落とさない) */
function useEvent<T>(event: string, init: T, get?: () => T): [T, (v: T) => void] {
  const [v, set] = useState<T>(init);
  useEffect(() => {
    const un = on<T>(event, set);
    if (get) set(get());
    return un;
  }, []);
  return [v, set];
}

export function Shell(props: { children: ComponentChildren }) {
  const v = useSession();
  const [label] = useEvent("label", currentLabel(), currentLabel);
  const [menu] = useEvent<Item[]>("menu", menuBar(), menuBar);
  const [ctx, setCtx] = useEvent<{ at: [number, number] | null; items: Item[] } | null>("context-menu", null);
  const [quit] = useEvent("quit", false as unknown);
  const zoom = v?.zoom ?? 1;
  const compact = !!v?.compact;
  const inner = useRef<HTMLDivElement>(null);
  const [size, setSize] = useState<[number, number]>([MAIN_W, MAIN_H]);

  // 画面の大きさ (拡大前) を測り、拡大した分だけ場所を取る
  useLayoutEffect(() => {
    const el = inner.current;
    if (!el) return;
    const measure = () => setSize([el.offsetWidth, el.offsetHeight]);
    measure();
    const ro = new ResizeObserver(measure);
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  // 外部リプレイ (Dtld*.log) のドロップ
  useEffect(() => {
    const over = (e: DragEvent) => {
      if (e.dataTransfer?.types.includes("Files")) e.preventDefault();
    };
    const drop = (e: DragEvent) => {
      const files = [...(e.dataTransfer?.files ?? [])];
      if (!files.length) return;
      e.preventDefault();
      if (currentLabel() === "main") dropFiles(files);
    };
    window.addEventListener("dragover", over);
    window.addEventListener("drop", drop);
    return () => {
      window.removeEventListener("dragover", over);
      window.removeEventListener("drop", drop);
    };
  }, []);

  // 右クリックメニューの位置: 画面の中の座標 (拡大前) をページの座標にする。F11 は流れる文字の枠のあたり
  let popup = null;
  if (ctx && inner.current) {
    const r = inner.current.getBoundingClientRect();
    const [x, y] = ctx.at ?? (compact ? [6, 6] : [MAIN_W * 0.2, MAIN_H / 2]);
    popup = (
      <Popup
        x={r.left + x * zoom}
        y={r.top + y * zoom}
        items={ctx.items}
        onClose={() => setCtx(null)}
        onPick={(id) => {
          setCtx(null);
          runMenu(id);
        }}
      />
    );
  }

  return (
    <div class="web-page">
      <div class="web-window">
        {!(compact && label === "main") && <MenuBar items={menu} disabled={label !== "main"} onPick={runMenu} />}
        <div class="web-stage" style={{ width: `${size[0] * zoom}px`, height: `${size[1] * zoom}px` }}>
          <div ref={inner} class="web-zoom" style={{ transform: zoom === 1 ? undefined : `scale(${zoom})` }}>
            {props.children}
          </div>
        </div>
        {v?.keyGuide && !compact && label === "main" && (
          // キーのガイド: デスクトップ版はメイン画面の下に付ける窓、Web 版はメイン画面の下に並べる
          <div class="web-keyguide" style={{ height: `${KG_H * zoom}px` }}>
            <div class="screen sub key-guide" style={{ width: `${KG_W}px`, height: `${KG_H}px`, transform: zoom === 1 ? undefined : `scale(${zoom})` }}>
              <KeyBoard {...guideOf(v.phase === "running" ? v.now : null, v.keyGuideMissOnly)} />
            </div>
          </div>
        )}
      </div>
      {popup}
      {quit ? (
        <div class="web-quit">
          <div class="dlg-box">
            <p>終了しました。記録はこのブラウザに保存されています。</p>
            <button class="btn default" onClick={() => location.reload()}>
              もう一度はじめる
            </button>
          </div>
        </div>
      ) : null}
      <footer class="web-note">
        非公式の移植です。原版「タイプウェル国語Ｒ」の作者 坂口 友樹 (GANGAS) 氏とは関係がなく、原作者へは問い合わせないでください。
        <br />
        入力は IME オフ (直接入力)・Caps Lock オフで。記録はこのブラウザの中 (IndexedDB) にだけ保存されます。
      </footer>
    </div>
  );
}
