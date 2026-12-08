// バックエンド (src-tauri) とのやりとり。型は src-tauri/src/state.rs の Serialize と同じ形

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type Mode = "Kihon" | "Katakana" | "Kanji" | "Kotowaza";
export type Phase = "idle" | "countdown" | "running" | "done";
export type Skin = "Modern" | "Classic";
/** ＭＳ ゴシック (等幅) か ＭＳ Ｐゴシック (プロポーショナル) か */
export type Font = "gothic" | "pgothic";

export type Dialog =
  | { kind: "message"; text: string; keikoku: boolean }
  | { kind: "rank"; rank: number; tie: number | null; diff: [number, number]; memo: string; memoEnabled: boolean; warn: boolean }
  | { kind: "rank2"; title: string; rank: string; time: string; level: string; levelFont: Font; misses: string };

/** 練習中に変わらない部分 */
export interface TrialText {
  /** 打つローマ字 400 字 ('_' は語の区切り) */
  exp: string;
  kana: string[];
  kanaBlue: boolean[];
  reachableKana: number;
}

/** 打鍵のたびに変わる部分 */
export interface TrialNow {
  pos: number;
  kpos: number;
  misses: number;
  curMissed: boolean;
  laps: (number | null)[];
  waitingBs: boolean;
  nextChar: string | null;
  done: boolean;
  kanaMissed: boolean[] | null;
  romajiMissed: boolean[] | null;
  missed: boolean;
}

export interface ResultView {
  time: number;
  level: string;
  levelFont: Font;
}

export interface MainView {
  mode: Mode;
  modeName: string;
  modeColor: string;
  phase: Phase;
  countdown: number;
  uppercase: boolean;
  flowBox: boolean;
  hideElapsed: boolean;
  hideLaps: boolean;
  hideMisses: boolean;
  reveal: boolean;
  compact: boolean;
  zoom: number;
  skin: Skin;
  fontSet: number;
  keyGuide: boolean;
  keyGuideMissOnly: boolean;
  aheadStep: number;
  behindStep: number;
  targetSecs: number | null;
  targetCaption: string | null;
  targetTooltip: string | null;
  text: TrialText | null;
  now: TrialNow | null;
  result: ResultView | null;
  shownTime: number;
  dialog: Dialog | null;
  modal: boolean;
  version: string;
}

export interface KeyReply {
  now: TrialNow | null;
  view: MainView | null;
}

export const api = {
  mainView: () => invoke<MainView>("main_view"),
  start: () => invoke<MainView>("start"),
  go: () => invoke<MainView>("go"),
  /** ch = null は BackSpace。ms は GO からのミリ秒 */
  key: (ch: string | null, ms: number) => invoke<KeyReply>("key", { ch, ms }),
  tick: (ms: number) => invoke<MainView | null>("tick", { ms }),
  hotkey: (key: string, ctrl: boolean, shift: boolean, repeat: boolean) => invoke<MainView>("hotkey", { key, ctrl, shift, repeat }),
  closeMessage: () => invoke<MainView>("close_message"),
  closeRank: (memo: string | null) => invoke<MainView>("close_rank", { memo }),
  closeRank2: () => invoke<MainView>("close_rank2"),
  contextMenu: (x: number, y: number) => invoke<void>("context_menu", { x, y }),
  exitApp: () => invoke<void>("exit_app"),
  autotypeMs: () => invoke<number | null>("autotype_ms"),
  /** 見えている大きさの不足 (論理 px) を窓に足してもらう */
  fitWindow: (dw: number, dh: number) => invoke<void>("fit_window", { dw, dh }),
};

/** メニューなど画面の外で状態が変わったとき */
export function onView(f: (v: MainView) => void): Promise<UnlistenFn> {
  return listen<MainView>("view", (e) => f(e.payload));
}
