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

/** 文字・画面サイズの「最大」(原版 136%)。これで窓いっぱい */
const LARGEST_ZOOM = 1.357;

/** ページの上下の余白・画面と注意書きの間・左右の余白 (web.css の .web-page) */
const PAGE_PAD_Y = 24 + 12 + 16;
const PAGE_PAD_X = 12 * 2;

/** スクロールバーの太さ (重ねて出す環境では 0)。一度だけ測る */
let scrollbarSize: number | null = null;
function scrollbar(): number {
  if (scrollbarSize == null) {
    const d = document.createElement("div");
    d.style.cssText = "position:absolute;top:-999px;width:100px;height:100px;overflow:scroll";
    document.body.appendChild(d);
    scrollbarSize = d.offsetWidth - d.clientWidth;
    d.remove();
  }
  return scrollbarSize;
}

/**
 * ブラウザの窓に合わせる倍率。メイン画面 (とキーのガイド) を基準にし、今の画面 (TOP15 など) がそれより大きければその画面も収める。
 * 窓の大きさのうち、メニューバー・注意書き・枠の分は拡大しないので先に引く。off のあいだは測らない。
 * fit (Settings::web_fit): 0 = 縦横とも収める、1 = 横幅に合わせる、2 = 縦幅に合わせる。
 * 合わせないほうの辺ははみ出してページがスクロールするので、そのスクロールバーの分も引く。
 * 横幅に合わせるときは縦のスクロールバーの場所をいつも空けておく (出たり消えたりで横幅が変わり、倍率が揺れないように)。
 * 右だけ空けると左右の余白がずれるので、左にも同じだけ空ける (both-edges)
 */
function useFitZoom(size: [number, number], keyGuide: boolean, off: boolean, fit: number): number | null {
  const [z, setZ] = useState<number | null>(null);
  useLayoutEffect(() => {
    if (off) return;
    document.documentElement.style.scrollbarGutter = fit === 1 ? "stable both-edges" : "";
    const calc = () => {
      const win = document.querySelector<HTMLElement>(".web-window");
      const stage = document.querySelector<HTMLElement>(".web-stage");
      const guide = document.querySelector<HTMLElement>(".web-keyguide");
      const note = document.querySelector<HTMLElement>(".web-note");
      if (!win || !stage) return;
      // 窓の枠とメニューバー (拡大しない部分) の高さ・幅。幅は枠だけ (画面がメニューバーより狭いと窓はメニューバーの幅になるので、
      // 窓と画面の差では測らない。測ると小さくした画面ほど枠が広く見え、倍率がさらに小さくなっていく)
      const fixedH = win.offsetHeight - stage.offsetHeight - (guide?.offsetHeight ?? 0);
      const fixedW = win.offsetWidth - win.clientWidth;
      const w = Math.max(MAIN_W, size[0]);
      const h = Math.max(MAIN_H, size[1]) + (keyGuide ? KG_H : 0);
      const availW = window.innerWidth - PAGE_PAD_X - fixedW;
      const availH = window.innerHeight - PAGE_PAD_Y - (note?.offsetHeight ?? 0) - fixedH;
      let r: number;
      let cut = 0;
      if (fit === 1) r = (availW - scrollbar() * 2) / w;
      else if (fit === 2) {
        r = availH / h;
        if (r * w > availW) {
          cut = scrollbar();
          r = (availH - cut) / h;
        }
      } else r = Math.min(availW / w, availH / h);
      document.documentElement.style.setProperty("--page-cut", `${cut}px`);
      setZ(Math.max(0.5, r));
    };
    calc();
    window.addEventListener("resize", calc);
    return () => {
      window.removeEventListener("resize", calc);
      document.documentElement.style.scrollbarGutter = "";
      document.documentElement.style.removeProperty("--page-cut");
    };
  }, [size[0], size[1], keyGuide, off, fit]);
  return off ? null : z;
}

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
  const compact = !!v?.compact;
  const inner = useRef<HTMLDivElement>(null);
  const [size, setSize] = useState<[number, number]>([MAIN_W, MAIN_H]);
  const keyGuide = !!(v?.keyGuide && !compact && label === "main");
  // 大きさ: ブラウザの窓に収まる倍率 × 文字・画面サイズの割合。文字・画面サイズは窓に対する画面の大きさ (まわりの余白) で、
  // 「最大」で窓いっぱい、ほかは原版の倍率の比 (「小」は最大の 74%)。窓の大きさを変えると、その割合のまま拡大縮小する。
  // 「ウインドウ横幅 (縦幅) に合わせる」は、その辺いっぱいにして、はみ出したもう一方の辺はページをスクロールする。
  // 「幅 ○px で固定」は窓に関係なく、メイン画面がその幅になる倍率 (ほかの画面も同じ倍率)。
  // コンパクトモードは小さく使うものなので、窓には合わせずメニューの倍率
  const webFit = v?.webFit ?? 0;
  const fixed = webFit === 3;
  const fit = useFitZoom(size, keyGuide, compact || fixed, webFit);
  const share = webFit ? 1 : Math.min((v?.zoom ?? 1) / LARGEST_ZOOM, 1);
  const zoom = compact ? (v?.zoom ?? 1) : fixed ? (v?.webWidth ?? MAIN_W) / MAIN_W : fit == null ? (v?.zoom ?? 1) : fit * share;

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
        {keyGuide && (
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
        タイプウェル国語Ｒの
        {/* 別のタブで開く (このページから離れると、計測中なら中断になり、起動の記録もそこで閉じる)。
            押したあとフォーカスが残ると、READY などの Enter でもう一度開いてしまうので外す */}
        <a
          href="https://x.com/w_h/status/1258745697655943168"
          target="_blank"
          rel="noopener noreferrer"
          title="非公式の移植の可否について、第三者が原作者に問い合わせた内容 (X の投稿)"
          tabIndex={-1}
          onClick={(e) => e.currentTarget.blur()}
        >
          非公式移植
        </a>
        ですので、原作者へ問い合わせないでください。
        <br />
        タイピングの時はIMEとCaps Lockをオフにしてください。記録はブラウザの中にだけ保存され、外部には送信されません。
        <br />
        利用は自己責任で。記録のバックアップは「オプション → その他の設定」から定期的に行ってください。
      </footer>
    </div>
  );
}
