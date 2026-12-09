// Web 版のメニューバーと右クリックメニュー。中身は twelljr-app の menu.rs (Item の JSON)

import type { CSSProperties } from "preact";
import { useEffect, useLayoutEffect, useRef, useState } from "preact/hooks";

export type Item =
  | { kind: "sep" }
  | { kind: "act"; id: string; text: string; on: boolean; key: string | null }
  | { kind: "check"; id: string; text: string; on: boolean; checked: boolean }
  | { kind: "sub"; text: string; on: boolean; items: Item[] };

/** メニューの外を押したら・Esc で閉じる */
function useDismiss(active: boolean, root: { current: HTMLElement | null }, close: () => void) {
  useEffect(() => {
    if (!active) return;
    const down = (e: MouseEvent) => {
      if (!root.current?.contains(e.target as Node)) close();
    };
    const key = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        e.stopImmediatePropagation();
        close();
      }
    };
    const blur = () => close();
    window.addEventListener("mousedown", down, true);
    window.addEventListener("keydown", key, true);
    window.addEventListener("blur", blur);
    return () => {
      window.removeEventListener("mousedown", down, true);
      window.removeEventListener("keydown", key, true);
      window.removeEventListener("blur", blur);
    };
  }, [active]);
}

/** 項目の並び (ドロップダウン・サブメニュー・右クリックメニューで共通) */
function List(props: { items: Item[]; onPick: (id: string) => void; style?: CSSProperties; nested?: boolean }) {
  const [sub, setSub] = useState<number | null>(null);
  const ref = useRef<HTMLDivElement>(null);
  // 画面の右・下からはみ出すなら反対側に出す
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    const r = el.getBoundingClientRect();
    if (r.right > window.innerWidth) {
      if (props.nested) {
        el.style.left = "auto";
        el.style.right = "100%";
      } else el.style.left = `${Math.max(0, el.offsetLeft - (r.right - window.innerWidth))}px`;
    }
    if (r.bottom > window.innerHeight) el.style.top = `${el.offsetTop - Math.min(r.top, r.bottom - window.innerHeight)}px`;
  }, []);
  return (
    <div ref={ref} class={`wm-list${props.nested ? " nested" : ""}`} style={props.style}>
      {props.items.map((it, i) => {
        if (it.kind === "sep") return <div key={i} class="wm-sep" />;
        const off = !it.on;
        if (it.kind === "sub")
          return (
            <div key={i} class={`wm-item${off ? " off" : ""}${sub === i ? " hot" : ""}`} onMouseEnter={() => setSub(i)}>
              <span class="wm-mark" />
              <span class="wm-text">{it.text}</span>
              <span class="wm-key">▸</span>
              {sub === i && !off && <List items={it.items} onPick={props.onPick} nested />}
            </div>
          );
        return (
          <div
            key={i}
            class={`wm-item${off ? " off" : ""}`}
            onMouseEnter={() => setSub(null)}
            onClick={(e) => {
              e.stopPropagation();
              if (!off) props.onPick(it.id);
            }}
          >
            <span class="wm-mark">{it.kind === "check" && it.checked ? "✓" : ""}</span>
            <span class="wm-text">{it.text}</span>
            <span class="wm-key">{it.kind === "act" ? (it.key ?? "") : ""}</span>
          </div>
        );
      })}
    </div>
  );
}

/** メニューバー。disabled はメイン画面以外を出しているとき */
export function MenuBar(props: { items: Item[]; disabled: boolean; onPick: (id: string) => void }) {
  const [open, setOpen] = useState<number | null>(null);
  const ref = useRef<HTMLDivElement>(null);
  useDismiss(open != null, ref, () => setOpen(null));
  useEffect(() => {
    if (props.disabled) setOpen(null);
  }, [props.disabled]);
  const pick = (id: string) => {
    setOpen(null);
    props.onPick(id);
  };
  return (
    <div ref={ref} class={`wm-bar${props.disabled ? " off" : ""}`}>
      {props.items.map((it, i) =>
        it.kind === "sub" ? (
          <div
            key={i}
            class={`wm-top${open === i ? " open" : ""}${it.on && !props.disabled ? "" : " off"}`}
            onMouseDown={(e) => {
              e.preventDefault();
              // 開いたメニューの中の項目を押したときは閉じない (項目は click で選ぶ)
              if ((e.target as Element).closest(".wm-list")) return;
              if (it.on && !props.disabled) setOpen(open === i ? null : i);
            }}
            onMouseEnter={() => open != null && it.on && setOpen(i)}
          >
            {it.text}
            {open === i && <List items={it.items} onPick={pick} />}
          </div>
        ) : null,
      )}
    </div>
  );
}

/** 右クリックメニュー。x, y はページの座標 (px) */
export function Popup(props: { x: number; y: number; items: Item[]; onPick: (id: string) => void; onClose: () => void }) {
  const ref = useRef<HTMLDivElement>(null);
  useDismiss(true, ref, props.onClose);
  return (
    <div ref={ref} class="wm-popup">
      <List items={props.items} onPick={props.onPick} style={{ left: `${props.x}px`, top: `${props.y}px` }} />
    </div>
  );
}
