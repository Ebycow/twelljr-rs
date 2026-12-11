// 通常モードとコンパクトモードで共通の部品

import type { MainView } from "../api";
import { achieved, indicatorCells, type Cell } from "./logic";
import { session, useFrame } from "./session";

type Box = { left: string; top: string; width: string; height: string };

/** かな欄・流れる文字の 1 字。打ち終えた語の区切り "_" は書体の字だと短いので、半角幅の場所に少し長い線を描く */
export function KanaGlyph({ s }: { s: string }) {
  return s === "_" ? <span class="sep-bar" /> : <>{s}</>;
}

/** 目標インジケーター (Timer3 / vt816): 目標ペースとの差を 20 マスで表示 */
export function Indicator({ v, cell }: { v: MainView; cell: (i: number) => Box }) {
  const running = v.phase === "running" || session.running;
  useFrame(running && !v.dialog);
  let cells: Cell[] = Array(20).fill("");
  const t = v.targetSecs;
  const n = v.now;
  if (t != null && n && v.text) {
    if (running) {
      cells = indicatorCells(t, n.pos, session.elapsed(), v.aheadStep, v.behindStep);
    } else if (v.phase === "done") {
      // 完走後は Timer3 が止まった時の色を残し、先頭のマスは目標達成なら青、未達成なら黄
      cells = indicatorCells(t, n.pos, v.shownTime, v.aheadStep, v.behindStep);
      if (v.result) cells[0] = achieved(t, v.result.time) ? "ahead" : "behind";
    }
  }
  return (
    <>
      {cells.map((c, i) => (
        <div class={`ind ${c ? `lit ${c}` : ""}`} style={cell(i)} />
      ))}
    </>
  );
}

/** ラップ (LapTime)。隠す設定は結果表示の間だけ解く */
export function LapBoxes({ v, box }: { v: MainView; box: (i: number) => Box }) {
  const hide = v.hideLaps && !v.reveal;
  const laps = v.now?.laps ?? [];
  return (
    <>
      {Array.from({ length: 8 }, (_, i) => (
        <div class={`sunken ${hide ? "face" : "white"}`} style={box(i)}>
          {!hide && laps[i] != null && (
            <span class="pg pre right lap" style={{ fontSize: "9pt" }}>
              {`${laps[i]!.toFixed(3)} `}
            </span>
          )}
        </div>
      ))}
    </>
  );
}
