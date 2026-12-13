// バックエンドとのやりとり。型は twelljr-app (state.rs / views.rs) の Serialize と同じ形。
// 裏はデスクトップ版 (Tauri) と Web 版 (WebAssembly) で差し替える (backend/)。画面のコードは invoke / listen を直接呼ばない

import { backend } from "@backend";

type UnlistenFn = () => void;
// backend は呼ぶときに読む (Web 版の backend は画面の部品を読み込むので、読み込みが循環する)
const invoke = <T>(cmd: string, args?: Record<string, unknown>) => backend.invoke<T>(cmd, args);
const listen = <T>(event: string, f: (payload: T) => void) => backend.listen<T>(event, f);

export type Mode = "Kihon" | "Katakana" | "Kanji" | "Kotowaza";
export type Phase = "idle" | "countdown" | "running" | "done";
export type Skin = "Modern" | "Classic" | "Flat" | "Emboss";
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
  /** Web 版の画面の大きさの決め方: 0 = zoom の割合でブラウザの窓に収める、1 = 窓の横幅に合わせる、2 = 窓の縦幅に合わせる、3 = 幅を webWidth に固定 */
  webFit: number;
  /** Web 版で幅を固定するときのメイン画面の幅 (px) */
  webWidth: number;
  skin: Skin;
  /** 配色・Web 版のページの背景 (skins/ の id) */
  palette: string;
  pageBg: string;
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

/** この画面での操作 (twelljr-app views::act)。what は操作の名前。画面へ返す値を返す */
const act = <T = null>(what: string, arg?: unknown) => invoke<T>("screen_act", { what, arg: arg ?? null });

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

  // 別窓
  /** この窓の今の中身 (src-tauri/src/views.rs) */
  screenView: <T>() => invoke<Screen<T> | null>("screen_view"),
  act,
  detailToggle: (what: "view" | "perKey" | "stability") => act(what),
  detailDeepRank: () => act<DeepRank | null>("deepRank"),
  detailHeavy: () => act("heavy"),
};

/** どの別窓にも共通の見た目 */
export interface Look {
  skin: Skin;
  palette: string;
  pageBg: string;
  fontSet: number;
  zoom: number;
}

/** 別窓へ送る中身 */
export interface Screen<T> {
  look: Look;
  body: T;
}

/** 状態が変わって別窓の中身が変わったとき */
export function onScreen<T>(f: (s: Screen<T>) => void): Promise<UnlistenFn> {
  return listen<Screen<T>>("screen", f);
}

/** 記録詳細の集計 (twelljr-core detail::Data。名前はそのまま snake_case) */
export interface DetailData {
  mode: Mode;
  ch: string[];
  ms: number[];
  /** 位置 → 語番号 (区切りは 400) */
  word: number[];
  /** ミスロス ms (> 0 でミス) */
  loss: number[];
  time: number;
  laps: number[];
  misses: number;
  disp: string[];
  cum: number[];
  good: [number, number][];
  bad: [number, number, number][];
  slow: [string, number, number][];
  syl: number[];
  total_loss: number;
  top: number;
  worst: number;
  top_at: number;
  worst_at: number;
  lap_mark: [string, boolean][];
  rank: number | null;
  rank_top: number | null;
  rank_worst: number | null;
  rank_first: number | null;
  pred: [string, string, string];
  front_at: number;
  back_at: number;
  stab: [string, string, string];
}

export interface DetailView {
  title: string;
  external: boolean;
  data: DetailData | null;
  upper: boolean;
  modeColor: string;
  view: number;
  perKey: boolean;
  stability: boolean;
  canHeavy: boolean;
  levels: [number, string][];
}

export type DeepRank = { Rank: { rank: number; index: number; total: number } } | "Overflow";

/** 打鍵ごとの進み (キーのガイドの窓へ送る) */
export function onTrialNow(f: (n: TrialNow) => void): Promise<UnlistenFn> {
  return listen<TrialNow>("trial-now", f);
}

/** メニューなど画面の外で状態が変わったとき */
export function onView(f: (v: MainView) => void): Promise<UnlistenFn> {
  return listen<MainView>("view", f);
}

/** 今出している画面のラベル (メイン画面は "main") */
export const currentLabel = () => backend.label();
/** この画面を閉じる (Web 版はひとつ前の画面に戻る) */
export const closeWindow = () => backend.closeWindow();
export const windowTitle = () => backend.windowTitle();
/** マウスをメイン画面の (x, y) に動かす (CSS px、拡大前)。Web 版は何もしない */
export const setCursorPosition = (x: number, y: number, zoom: number) => backend.setCursorPosition(x, y, zoom);
