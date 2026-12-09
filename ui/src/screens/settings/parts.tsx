// 設定ダイアログ (ミス制限・目標インジケーター・経過タイム等・苦手語句・ローマ字表示) で共有する部品:
// TextBox・OptionButton・CheckBox、OK / キャンセルのキー、OK の結果 (エラーなら説明の行を赤にして入力欄を空にする)

import type { ComponentChildren, CSSProperties } from "preact";
import { useEffect, useRef, useState } from "preact/hooks";
import { api } from "../../api";
import { box } from "../../main/logic";
import { closeWindow } from "../common";

/** TextBox (白い凹んだ欄)。focus = 開いたときにフォーカスを置き、カーソルを末尾へ */
export function TextBox(props: { l: number; t: number; w: number; h: number; value: string; set: (s: string) => void; focus?: boolean; refocus?: number }) {
  const ref = useRef<HTMLInputElement>(null);
  useEffect(() => {
    const el = ref.current;
    if (!el || !props.focus) return;
    el.focus();
    el.setSelectionRange(el.value.length, el.value.length);
  }, [props.focus, props.refocus]);
  return (
    <input
      ref={ref}
      class="pg tb"
      style={box(props.l, props.t, props.w, props.h)}
      value={props.value}
      spellcheck={false}
      autocomplete="off"
      onInput={(e) => props.set((e.currentTarget as HTMLInputElement).value)}
    />
  );
}

/** OptionButton / CheckBox。文字は ＭＳ Ｐゴシック 9pt (cls で変える) */
export function Choice(props: { l: number; t: number; w: number; h: number; type: "radio" | "checkbox"; checked: boolean; onChange: (v: boolean) => void; cls?: string; style?: CSSProperties; disabled?: boolean; children: ComponentChildren }) {
  return (
    <label class={`choice ${props.cls ?? "pg"} ${props.disabled ? "off" : ""}`} style={{ ...box(props.l, props.t, props.w, props.h), ...props.style }}>
      <input type={props.type} checked={props.checked} disabled={props.disabled} tabIndex={-1} onChange={(e) => props.onChange((e.currentTarget as HTMLInputElement).checked)} />
      <span>{props.children}</span>
    </label>
  );
}

/** OK / キャンセル (Command1 / Command2)。Enter は OK、Esc はキャンセル (Command2 が Cancel ボタン) */
export function OkCancel(props: { ok: [number, number]; cancel: [number, number]; onOk: () => void }) {
  const ok = useRef(props.onOk);
  ok.current = props.onOk;
  useEffect(() => {
    const h = (e: KeyboardEvent) => {
      if (e.isComposing) return;
      if (e.key === "Enter" && !e.repeat) {
        e.preventDefault();
        ok.current();
      } else if (e.key === "Escape") closeWindow();
    };
    window.addEventListener("keydown", h);
    return () => window.removeEventListener("keydown", h);
  }, []);
  return (
    <>
      <button class="btn" style={box(props.ok[0], props.ok[1], 975, 375)} tabIndex={-1} onClick={() => props.onOk()}>
        OK
      </button>
      <button class="btn" style={box(props.cancel[0], props.cancel[1], 975, 375)} tabIndex={-1} onClick={closeWindow}>
        ｷｬﾝｾﾙ
      </button>
    </>
  );
}

/** OK の結果: エラーの文と、どの欄か (その欄を空にする)。うまくいけば窓は閉じる */
export type OkError = { error: string; field: number } | null;

/** 下書き (開いたときの値から始め、あとから届く中身では上書きしない) と、OK を送ってエラーを受ける */
export function useDraft<T>(init: T | undefined) {
  const [draft, setDraft] = useState<T | null>(null);
  const [error, setError] = useState<OkError>(null);
  /** エラーで欄を空にしたとき、フォーカスを置き直す */
  const [refocus, setRefocus] = useState(0);
  useEffect(() => {
    if (init !== undefined && draft == null) setDraft(init);
  }, [init]);
  const submit = async (arg: T, clear: (d: T, field: number) => T) => {
    const r = await api.act<OkError>("ok", arg);
    if (r) {
      setError(r);
      setDraft(clear(arg, r.field));
      setRefocus((n) => n + 1);
    }
  };
  return { draft, setDraft, error, submit, refocus };
}

/** 説明の行 (Label2 / Label3)。エラーのときは赤 (ForeColor 255) でエラー文に変わる。通常は &H800000 (紺) */
export function hintColor(err: OkError) {
  return err ? "#ff0000" : "#000080";
}
