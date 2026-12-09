// メイン画面の表示の規則 (egui 版 classic.rs から)。色の名前は CSS のクラスで、実際の色はスキン (styles/skins) が決める

import type { TrialNow, TrialText } from "../api";

/** 1 回の打鍵数 */
export const LEN = 400;
/** かな欄のマス数 (44 × 6 行) */
export const MAX_KANA = 264;

/** twips を CSS の px にする (15 twips = 1 px) */
export const tw = (t: number) => `${t / 15}px`;

/** 絶対配置の箱 (twips の 左, 上, 幅, 高さ) */
export function box(l: number, t: number, w: number, h: number) {
  return { left: tw(l), top: tw(t), width: tw(w), height: tw(h) };
}

/** カウントダウン欄の文字 (Timer2)。left = 残り秒 */
export function countdownText(left: number): string {
  const n = Math.ceil(left);
  if (n === 3) return " 3";
  if (n === 2) return "   2";
  if (n === 1) return "     1";
  if (n > 3) return ` ${n}`;
  return " GO!";
}

export type Cell = "" | "ahead" | "behind" | "late";

/**
 * Timer3_Timer: 目標タイム (合計秒) と現在打数・経過秒から 20 マスの色を決める。
 * 元ソフトは `For i = 0 To Int(diff / step)` で 0..=n を塗るため (diff / step).floor() + 1 マス点灯する
 */
export function indicatorCells(targetSecs: number, pos: number, elapsed: number, aheadStep: number, behindStep: number): Cell[] {
  const cells: Cell[] = Array(20).fill("");
  const expect = (targetSecs / LEN) * pos;
  if (expect - elapsed < 0) {
    // 遅れ: behind_step 秒ごとに 1 マス。10 マスまで黄色、それ以降は赤
    const n = Math.min(Math.floor((elapsed - expect) / Math.max(behindStep, 0.1)) + 1, 20);
    for (let i = 0; i < n; i++) cells[i] = i < 10 ? "behind" : "late";
  } else {
    // 先行: ahead_step 秒ごとに 1 マス、青
    const n = Math.min(Math.floor((expect - elapsed) / Math.max(aheadStep, 0.1)) + 1, 20);
    for (let i = 0; i < n; i++) cells[i] = "ahead";
  }
  return cells;
}

const ms = (t: number) => Math.round(t * 1000);

/** 目標を達成したか (proc_5286BC: m196 * 8 > m148) */
export const achieved = (targetSecs: number, time: number) => ms(time) < ms(targetSecs);

/** 完走後の目標の表示 (Label9) */
export function targetMessage(targetSecs: number, time: number): { text: string; red: boolean } {
  if (achieved(targetSecs, time)) return { text: "目標達成！", red: true };
  return { text: `目標まであと ${(Math.max(time - targetSecs, 0) + 0.001).toFixed(3)} 秒`, red: false };
}

/** かなの色。null = 出さない (未入力の区切り "_") */
export type KanaColor = "typed" | "miss" | "unreach" | "blue" | "ink" | null;

export function kanaColor(text: TrialText, now: TrialNow, k: number, done: boolean): KanaColor {
  const s = text.kana[k];
  if (done) {
    // 終了時 (proc_5286BC): 全部黒、ミスした文字は赤、区切りは非表示
    if (s === "_") return null;
    return now.kanaMissed?.[k] ? "miss" : "ink";
  }
  if (k < now.kpos) return "typed";
  if (k === now.kpos && now.curMissed) return "miss";
  if (s === "_") return null;
  if (k >= text.reachableKana) return "unreach";
  if (text.kanaBlue[k]) return "blue";
  return "ink";
}

/** 左寄せで出すかな (Start_Click でこれらだけ Alignment = 0 にする) */
export const LEFT_KANA = new Set(["み", "の", "ぬ", "か", "ふ", "へ", "が", "ぶ", "べ"]);

/** 太字にする「いま打っている語」の範囲 (lblMoji の FontBold, KeyPress の区切り処理) */
export function currentWord(exp: string, pos: number): [number, number] {
  const p = Math.min(pos, LEN - 1);
  let s = p;
  while (s > 0 && exp[s - 1] !== "_") s--;
  // 区切りの上にいるときは次の語
  if (exp[p] === "_") s = pos + 1;
  let e = s;
  while (e < LEN && exp[e] !== "_") e++;
  return [s, e];
}

/** ローマ字欄に出す文字。区切りはミスしたときだけ "_" を出す */
export function romajiChar(ch: string, upper: boolean, showSep: boolean): string {
  if (ch === "_") return showSep ? "_" : " ";
  return upper ? ch.toUpperCase() : ch;
}

/** 経過タイムの表示 (小数 1 桁) */
export const secs1 = (v: number) => `${v.toFixed(1)} `;
