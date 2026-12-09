// 画面のコードが使う、バックエンドとのやりとりの口。
// デスクトップ版 (tauri.tsx) と Web 版 (web/) が同じ形で出し、vite の別名 "@backend" でどちらかを選ぶ (vite.config.ts)

import type { ComponentChildren, VNode } from "preact";

export interface Backend {
  /** true: 1 枚のページの中で画面を切り替える (Web 版)。false: 画面ごとに OS の窓 (デスクトップ版) */
  singlePage: boolean;
  /** 起動の準備 (Web 版は WebAssembly と保存した記録を読む) */
  init(): Promise<void>;
  /** 今出している画面のラベル。メイン画面は "main"、別の画面は twelljr-app の Win::label */
  label(): string;
  /** 画面が切り替わったとき (Web 版だけ) */
  onLabel(f: (label: string) => void): () => void;
  /** コマンドを呼ぶ (名前と引数・戻り値は src-tauri/src/main.rs のコマンドと同じ) */
  invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T>;
  /** 状態が変わったという知らせ ("view" / "screen") */
  listen<T>(event: string, f: (payload: T) => void): Promise<() => void>;
  /** この画面を閉じる (Web 版はひとつ前の画面に戻る) */
  closeWindow(): void;
  /** この画面のタイトル */
  windowTitle(): Promise<string>;
  /** マウスをメイン画面の (x, y) に動かす (CSS px、拡大前)。Web 版は何もしない */
  setCursorPosition(x: number, y: number, zoom: number): void;
}

/** 画面のまわり (Web 版のメニューバーなど)。デスクトップ版は中身をそのまま出す */
export type Shell = (props: { children: ComponentChildren }) => VNode | null;
