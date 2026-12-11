// 練習実績・日別練習履歴・月別起動履歴で共有する部品: 枠付きの文字・絵のボタン (ページ送り)・VB の ListBox

import type { ComponentChildren } from "preact";
import { useEffect, useLayoutEffect, useRef, useState } from "preact/hooks";
import { box } from "../../main/logic";
import { bg, fg } from "../../skins/ink";

/** BorderStyle = 1 のラベル (凹んだ枠) と、その中の文字。文字は枠で切る */
export function Boxed(props: { l: number; t: number; w: number; h: number; bg?: string; cls?: string; pt: number; c?: string; align?: "left" | "right" | "center"; children?: ComponentChildren }) {
  const align = props.align ?? "right";
  return (
    <div class="sunken clip" style={{ ...box(props.l, props.t, props.w, props.h), background: bg(props.bg ?? "#fff") }}>
      <span class={`${props.cls ?? "pg"} ${align}`} style={{ fontSize: `${props.pt}pt`, color: fg(props.c), inset: "1px 2px 0 1px", justifyContent: align === "center" ? "center" : align === "right" ? "flex-end" : "flex-start" }}>
        {props.children}
      </span>
    </div>
  );
}

/** Style = 1 (グラフィック) の CommandButton。絵 ('#' が点) は 32×32 をボタンの中央に置く (11 行目から) */
export function PicButton(props: { l: number; t: number; w: number; h: number; pic: string[]; enabled: boolean; tip: string; onClick: () => void }) {
  const dots = (dx: number, fill: string) =>
    props.pic.flatMap((row, y) => [...row].flatMap((ch, x) => (ch === "#" ? [<rect x={x + dx} y={11 + y + dx} width={1} height={1} style={{ fill }} />] : [])));
  return (
    <button class="btn pic-btn" style={box(props.l, props.t, props.w, props.h)} tabIndex={-1} disabled={!props.enabled} data-tip={props.tip} onClick={props.onClick}>
      <svg width={32} height={32} viewBox="0 0 32 32" shape-rendering="crispEdges">
        {props.enabled ? dots(0, "var(--ink)") : [...dots(1, "var(--bevel-hi)"), ...dots(0, "var(--dim)")]}
      </svg>
    </button>
  );
}

/** ListBox の状態 (選んでいる行・先頭の行) */
export interface ListSel {
  sel: number | null;
  top: number;
}

/**
 * VB の ListBox (IntegralHeight: 行の高さ = 文字の高さ)。項目が収まらないときは縦スクロールバーを出す。
 * フォーカスがあれば ↑↓・PageUp/Down・Home/End で選ぶ。onChange は VB の Click (選択が変わった)
 */
export function ListBox(props: {
  l: number;
  t: number;
  w: number;
  h: number;
  items: string[];
  cls?: string;
  pt: number;
  st: ListSel;
  set: (s: ListSel) => void;
  focused: boolean;
  onFocus?: () => void;
  onChange?: (i: number) => void;
  disabled?: boolean;
}) {
  const ih = Math.round((props.pt * 96) / 72);
  const innerH = props.h / 15 - 4;
  const rows = Math.max(Math.floor(innerH / ih), 1);
  const n = props.items.length;
  const maxTop = Math.max(n - rows, 0);
  const needSb = n > rows;
  const top = Math.min(props.st.top, maxTop);
  const st = { ...props.st, top };

  const pick = (i: number) => {
    let t = top;
    if (i < t) t = i;
    else if (i >= t + rows) t = i + 1 - rows;
    props.set({ sel: i, top: t });
    if (i !== props.st.sel) props.onChange?.(i);
  };

  // キー操作 (フォーカスがあるとき)
  const ref = useRef({ props, st, rows, n, pick });
  ref.current = { props, st, rows, n, pick };
  useEffect(() => {
    const h = (e: KeyboardEvent) => {
      const { props, st, rows, n, pick } = ref.current;
      if (!props.focused || props.disabled || n === 0) return;
      const cur = st.sel ?? 0;
      let next: number;
      switch (e.key) {
        case "ArrowUp":
          next = cur - 1;
          break;
        case "ArrowDown":
          next = st.sel == null ? 0 : cur + 1;
          break;
        case "PageUp":
          next = cur - (rows - 1);
          break;
        case "PageDown":
          next = cur + (rows - 1);
          break;
        case "Home":
          next = 0;
          break;
        case "End":
          next = n - 1;
          break;
        default:
          return;
      }
      e.preventDefault();
      pick(Math.min(Math.max(next, 0), n - 1));
    };
    window.addEventListener("keydown", h);
    return () => window.removeEventListener("keydown", h);
  }, []);

  // ホイール (1 行ずつ)
  const acc = useRef(0);
  const onWheel = (e: WheelEvent) => {
    if (!needSb) return;
    e.preventDefault();
    acc.current += e.deltaY;
    let t = top;
    while (acc.current >= ih) {
      acc.current -= ih;
      t = Math.min(t + 1, maxTop);
    }
    while (acc.current <= -ih) {
      acc.current += ih;
      t = Math.max(t - 1, 0);
    }
    if (t !== top) props.set({ ...st, top: t });
  };

  const onRowClick = (e: MouseEvent) => {
    props.onFocus?.();
    if (props.disabled) return;
    const el = e.currentTarget as HTMLElement;
    const r = el.getBoundingClientRect();
    const scale = el.offsetHeight ? r.height / el.offsetHeight : 1;
    const i = top + Math.floor((e.clientY - r.top) / scale / ih);
    if (i < n) pick(i);
  };

  const shown = props.items.slice(top, top + rows);
  const focusRow = props.focused && !props.disabled ? (st.sel ?? 0) - top : -1;
  return (
    <div class="sunken white listbox" style={box(props.l, props.t, props.w, props.h)} onWheel={onWheel}>
      <div class="lb-area" style={{ height: `${innerH}px`, right: needSb ? "17px" : "1px" }} onMouseDown={onRowClick}>
        {shown.map((s, k) => (
          <div class={`${props.cls ?? "g"} lb-row pre ${st.sel === top + k && !props.disabled ? "sel" : ""} ${k === focusRow ? "focus" : ""}`} style={{ top: `${ih * k}px`, height: `${ih}px`, fontSize: `${props.pt}pt`, lineHeight: `${ih}px` }}>
            {s}
          </div>
        ))}
      </div>
      {needSb && <ScrollBar top={top} maxTop={maxTop} rows={rows} n={n} h={innerH} set={(t) => props.set({ ...st, top: t })} />}
    </div>
  );
}

/** ListBox の縦スクロールバー: 上下の矢印・つまみのドラッグ・溝のクリックで 1 ページ */
function ScrollBar(props: { top: number; maxTop: number; rows: number; n: number; h: number; set: (t: number) => void }) {
  const track = props.h - 32;
  const th = Math.max((track * props.rows) / props.n, 8);
  const ty = 16 + ((track - th) * props.top) / Math.max(props.maxTop, 1);
  const [drag, setDrag] = useState<{ y0: number; t0: number; scale: number } | null>(null);
  const p = useRef(props);
  p.current = props;
  useLayoutEffect(() => {
    if (!drag) return;
    const move = (e: MouseEvent) => {
      const { maxTop, set } = p.current;
      const per = (track - th) / Math.max(maxTop, 1);
      const d = Math.round((e.clientY - drag.y0) / drag.scale / Math.max(per, 0.1));
      set(Math.min(Math.max(drag.t0 + d, 0), maxTop));
    };
    const up = () => setDrag(null);
    window.addEventListener("mousemove", move);
    window.addEventListener("mouseup", up);
    return () => {
      window.removeEventListener("mousemove", move);
      window.removeEventListener("mouseup", up);
    };
  }, [drag]);
  const onTrack = (e: MouseEvent) => {
    const el = e.currentTarget as HTMLElement;
    const r = el.getBoundingClientRect();
    const scale = el.offsetHeight ? r.height / el.offsetHeight : 1;
    const y = (e.clientY - r.top) / scale;
    if (y < ty) props.set(Math.max(props.top - props.rows, 0));
    else if (y > ty + th) props.set(Math.min(props.top + props.rows, props.maxTop));
  };
  return (
    <div class="lb-sb" style={{ height: `${props.h}px` }} onMouseDown={(e) => e.stopPropagation()}>
      <div class="lb-track" style={{ top: 0, height: `${props.h}px` }} onMouseDown={onTrack} />
      <button class="btn lb-arrow up" style={{ left: 0, top: 0 }} tabIndex={-1} onMouseDown={() => props.set(Math.max(props.top - 1, 0))} />
      <button class="btn lb-arrow down" style={{ left: 0, top: `${props.h - 16}px` }} tabIndex={-1} onMouseDown={() => props.set(Math.min(props.top + 1, props.maxTop))} />
      <button
        class="btn lb-thumb"
        style={{ left: 0, top: `${ty}px`, height: `${th}px` }}
        tabIndex={-1}
        onMouseDown={(e) => {
          e.stopPropagation();
          const el = e.currentTarget as HTMLElement;
          const r = el.getBoundingClientRect();
          setDrag({ y0: e.clientY, t0: props.top, scale: el.offsetHeight ? r.height / el.offsetHeight : 1 });
        }}
      />
    </div>
  );
}
