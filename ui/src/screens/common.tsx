// 別窓に共通の部品: 中身の受け取り・枠 (Frame)・数値の欄・ツールチップ・レベル表

import type { ComponentChildren, CSSProperties } from "preact";
import { useEffect, useLayoutEffect, useRef, useState } from "preact/hooks";
import { api, onScreen, type Screen } from "../api";
import { fitTo } from "../fit";
import { applyLook } from "../look";
import { box, tw } from "../main/logic";

/** この窓の中身。最初に 1 回取りに行き、あとは "screen" イベントで受ける。見た目 (スキン・フォント) もここで合わせる */
export function useScreen<T>(): Screen<T> | null {
  const [s, set] = useState<Screen<T> | null>(null);
  useEffect(() => {
    const take = (v: Screen<T> | null) => {
      if (!v) return;
      applyLook(v.look);
      set(v);
    };
    const un = onScreen<T>(take);
    api.screenView<T>().then(take);
    return () => {
      un.then((f) => f());
    };
  }, []);
  return s;
}

/** 画面の大きさに窓を合わせる (窓の拡大率が変わったときも) */
export function useFit(zoom: number | undefined) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (zoom != null) fitTo(ref.current, zoom);
  }, [zoom]);
  return ref;
}

import { closeWindow } from "../api";
import { bg, fg } from "../skins/ink";
export { closeWindow };

/** マウスの位置を el の左上からの CSS px (拡大前) にする。Web 版は画面を transform で拡大しているので割り戻す */
export function localXY(e: MouseEvent, el: Element): [number, number] {
  const r = el.getBoundingClientRect();
  const h = el as HTMLElement;
  const sx = h.offsetWidth ? r.width / h.offsetWidth : 1;
  const sy = h.offsetHeight ? r.height / h.offsetHeight : 1;
  return [(e.clientX - r.left) / sx, (e.clientY - r.top) / sy];
}

/**
 * 幅の足りない文字を縮める (egui 版と同じく 85% まで。それでも入らない分は親で切る)。
 * root の中の .fit (中身は <span> 1 つ) を、描くたびに測り直す
 */
export function useShrink(root: { current: HTMLElement | null }, min = 0.85) {
  useLayoutEffect(() => {
    for (const el of root.current?.querySelectorAll<HTMLElement>(".fit") ?? []) {
      const span = el.firstElementChild as HTMLElement | null;
      el.style.fontSize = "";
      if (!span || !el.clientWidth) continue;
      const r = el.clientWidth / span.offsetWidth;
      if (r < 1) el.style.fontSize = `${parseFloat(getComputedStyle(el).fontSize) * Math.max(r, min)}px`;
    }
  });
}

/** Frame: 彫り込みの枠。見出しは上辺の上に重ねる (座標は twips、中身は枠の左上から) */
export function Frame(props: { l: number; t: number; w: number; h: number; caption?: string; capColor?: string; capCls?: string; capPt?: number; children?: ComponentChildren }) {
  // capPt: 見出しの大きさ (既定 9pt)。枠の上辺は見出しの高さの中央
  const capPx = props.capPt ? Math.round((props.capPt * 4) / 3) + 2 : 0;
  const cap: CSSProperties = {};
  if (props.capColor) cap.color = fg(props.capColor);
  if (capPx) Object.assign(cap, { fontSize: `${props.capPt}pt`, lineHeight: `${capPx}px` });
  return (
    <div style={box(props.l, props.t, props.w, props.h)}>
      <div class="frame-line" style={capPx ? { top: `${Math.round(capPx / 2) - 1}px` } : undefined} />
      {props.caption && (
        <div class={`${props.capCls ?? "pg"} frame-cap`} style={cap}>
          {props.caption}
        </div>
      )}
      {props.children}
    </div>
  );
}

/** AutoSize のラベル (座標は twips)。w があれば幅を決める (右寄せ・中央寄せに使う) */
export function Text(props: { l: number; t: number; w?: number; h?: number; cls?: string; pt: number; c?: string; fit?: boolean; style?: CSSProperties; children: ComponentChildren }) {
  const style: CSSProperties = { left: tw(props.l), top: tw(props.t), fontSize: `${props.pt}pt`, color: fg(props.c), lineHeight: 1, ...props.style };
  if (props.w != null) style.width = tw(props.w);
  if (props.h != null) style.height = tw(props.h);
  // fit: 幅が足りなければ縮める (useShrink)
  return (
    <div class={`${props.cls ?? "pg"} ${props.fit ? "fit" : ""}`} style={style}>
      {props.fit ? <span>{props.children}</span> : props.children}
    </div>
  );
}

/** レベルなどの書体 */
export const fontClass = (f: "gothic" | "pgothic") => (f === "gothic" ? "g" : "pg");

/** Enter・Space (と extra のキー) で閉じる。OK ボタンだけの画面に */
export function useCloseKeys(onClose: () => void = closeWindow, extra: string[] = []) {
  const ref = useRef(onClose);
  ref.current = onClose;
  useEffect(() => {
    const h = (e: KeyboardEvent) => {
      if (e.key === " ") e.preventDefault();
      if (e.repeat) return;
      if (e.key === "Enter" || e.key === " " || extra.includes(e.key)) ref.current();
    };
    window.addEventListener("keydown", h);
    return () => window.removeEventListener("keydown", h);
  }, []);
}

/** 白い区切り線 (Line) */
export function WLine({ l, t, w }: { l: number; t: number; w: number }) {
  return <div class="wline" style={{ left: tw(l), top: tw(t), width: tw(w) }} />;
}

/** BorderStyle=1 の数値の欄 (右寄せ)。入りきらないときは文字を小さくする */
export function Num(props: { b: CSSProperties; v: string; bg?: string; tip?: string; class?: string; onClick?: () => void }) {
  const ref = useRef<HTMLSpanElement>(null);
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    el.style.fontSize = "";
    const over = el.scrollWidth / Math.max(el.clientWidth, 1);
    if (over > 1) el.style.fontSize = `${9 / over}pt`;
  }, [props.v]);
  return (
    <div class={`sunken ${props.class ?? ""}`} style={{ ...props.b, background: bg(props.bg ?? "#fff") }} data-tip={props.tip} onClick={props.onClick}>
      <span ref={ref} class="pg right num">
        {props.v}
      </span>
    </div>
  );
}

/**
 * ツールチップ。data-tip を持つ要素の上で少し止まると出す (OS のツールチップと違い、スキンで見た目を変えられる)
 */
export function TipLayer() {
  const [tip, setTip] = useState<{ text: string; x: number; y: number; w: number; h: number } | null>(null);
  useEffect(() => {
    let timer = 0;
    let cur: Element | null = null;
    const move = (e: MouseEvent) => {
      const el = (e.target as Element | null)?.closest?.("[data-tip]") ?? null;
      const text = el?.getAttribute("data-tip") ?? "";
      if (el !== cur) {
        cur = el;
        clearTimeout(timer);
        setTip(null);
        // 座標は画面 (.screen) の左上から。デスクトップ版は窓、Web 版は拡大したページの中の画面
        const screen = el?.closest(".screen") as HTMLElement | null;
        if (el && text && screen) {
          const [x, y] = localXY(e, screen);
          const [w, h] = [screen.offsetWidth, screen.offsetHeight];
          timer = window.setTimeout(() => setTip({ text, x, y, w, h }), 450);
        }
      }
    };
    const hide = () => {
      cur = null;
      clearTimeout(timer);
      setTip(null);
    };
    window.addEventListener("mousemove", move);
    window.addEventListener("mousedown", hide);
    document.addEventListener("mouseleave", hide);
    return () => {
      window.removeEventListener("mousemove", move);
      window.removeEventListener("mousedown", hide);
      document.removeEventListener("mouseleave", hide);
    };
  }, []);
  if (!tip) return null;
  // 窓の右・下からはみ出さないよう、端では反対側に出す
  const right = tip.x > tip.w - 160;
  const below = tip.y < tip.h - 40;
  const style: CSSProperties = {
    left: right ? undefined : `${tip.x + 2}px`,
    right: right ? `${tip.w - tip.x + 2}px` : undefined,
    top: below ? `${tip.y + 18}px` : undefined,
    bottom: below ? undefined : `${tip.h - tip.y + 4}px`,
  };
  return (
    <div class="tip" style={style}>
      {tip.text}
    </div>
  );
}

/** レベル表 (この秒数未満, レベル)。画面の中身と一緒に届く */
export type Levels = [number, string][];

/** タイム (400 打換算の秒) → レベル。表を外れたら "-" */
export function level(levels: Levels, t: number): string {
  for (const [lim, name] of levels) if (t < lim) return name;
  return "-";
}

/** レベルの書体: 2 文字のレベル (76 秒未満) は ＭＳ ゴシック、1 文字と「-」は ＭＳ Ｐゴシック */
export const levelClass = (t: number) => (t < 76 ? "g" : "pg");

/** VB の Format(v, "#0.000")。ちょうど半分は切り上げる */
export function vbFixed(v: number, digits: number): string {
  const k = 10 ** digits;
  return (Math.round(v * k * (1 + 1e-12)) / k).toFixed(digits);
}
