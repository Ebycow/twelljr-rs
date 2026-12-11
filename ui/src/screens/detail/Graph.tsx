// 記録詳細の [F1] 1: グラフ (Frame5 / Picture2)。proc_522590 / proc_547104 / proc_51ED78 から。
// 赤 = 瞬間速度 (連続 20 打)、青 = 平均速度。マウスの位置の速さを Picture3 に出す (proc_517E14)

import type { ComponentChildren } from "preact";
import { useEffect, useRef } from "preact/hooks";
import type { DetailData, DetailView } from "../../api";
import { box, LEN, tw } from "../../main/logic";
import { Frame, level, levelClass, localXY, Num } from "../common";
import { avg, avgSpeed, avgTime, inst, instTime, range } from "./calc";
import type { ReplayAt } from "./Detail";
import { useLookVersion } from "../../look";
import { bg, cssVar, fg, resolve } from "../../skins/ink";

/** Picture2 の中 (枠の内側) の左上: 枠 (215, 300 twips) から 2px 内側 */
const IN_L = 215 / 15 + 2;
const IN_T = 300 / 15 + 2;
const IN_W = 6660 / 15 - 4;
const IN_H = Math.floor(1690 / 15 - 4);

/** リプレイの最初の 19 打は、0.5 秒ごとに「Ready」を点滅させる */
export const readyBlink = (at: ReplayAt) => !!at && at.n >= 1 && at.n <= 19 && (at.e / 1000) % 1 <= 0.5;

/** [F1] 1 / 2 の共通の枠: ラップごとのレベル (Label27) と初速の順位 (Label26 / lblRekidaiF) */
export function F1Frame({ v, d, children }: { v: DetailView; d: DetailData; children: ComponentChildren }) {
  return (
    <Frame l={330} t={2340} w={7080} h={2550} caption="[F1] : 表示切替">
      {d.laps.map((l, i) => {
        const t = l * 8;
        return (
          <div class={`sunken white center ${levelClass(t)} s9`} style={{ ...box(735 + 780 * i, 2070, 330, 240), lineHeight: tw(240) }}>
            {level(v.levels, t)}
          </div>
        );
      })}
      {d.rank_first != null && (
        <>
          <div class="pg s9 blue" style={box(210, 2100, 255, 180)}>
            Fst
          </div>
          <div class="pg s9 blue right" style={box(480, 2100, 180, 180)}>
            {d.rank_first}
          </div>
        </>
      )}
      {children}
    </Frame>
  );
}

export function Graph(props: { v: DetailView; d: DetailData; at: ReplayAt; f7: number; cursor: number | null; onHover: (i: number | null) => void }) {
  const { v, d, at, f7, cursor } = props;
  const canvas = useRef<HTMLCanvasElement>(null);
  const upto = at ? at.n : LEN;
  const shownCursor = at ? null : cursor;
  const look = useLookVersion();

  useEffect(() => {
    const cv = canvas.current;
    const g = cv?.getContext("2d");
    if (!cv || !g) return;
    const dpr = window.devicePixelRatio || 1;
    if (cv.width !== Math.round(IN_W * dpr)) {
      cv.width = Math.round(IN_W * dpr);
      cv.height = Math.round(IN_H * dpr);
    }
    g.setTransform(dpr, 0, 0, dpr, 0, 0);
    g.clearRect(0, 0, IN_W, IN_H);
    const rg = range(d);
    const xi = (i: number) => i + 2 * Math.floor(i / 50) + 18 + 0.5;
    const yv = (s: number) => 100 - ((s - d.worst) * 90) / rg;
    const dots = (y: number, from: number, c: string) => {
      g.fillStyle = c;
      for (let i = from; i < LEN; i++) g.fillRect(xi(i) - 0.5, y, 1, 1);
    };
    const vrun = (x: number, y1: number, y2: number, c: string) => {
      const [a, b] = y1 <= y2 ? [y1, y2] : [y2, y1];
      g.fillStyle = c;
      g.fillRect(x - 0.5, a, 1, Math.max(b - a, 1));
    };
    // 色は配色の変数から (canvas は CSS の変数を読めない)
    const mute = cssVar("--mute") || "#808080";
    const red = cssVar("--c-red") || "#ff0000";
    const avgLine = cssVar("--typed-kana") || "#c0c0c0";
    // 種目の色は暗い配色では文字の色に寄せる
    const mode = resolve(fg(v.modeColor));
    dots(10, 10, mute);
    dots(100, 10, mute);
    dots(yv(avgSpeed(d)), 19, avgLine);
    for (let i = 19; i < LEN - 1 && i + 1 < upto; i++) {
      vrun(xi(i), yv(inst(d, i)), yv(inst(d, i + 1)), red);
      vrun(xi(i), yv(avg(d, i)), yv(avg(d, i + 1)), mode);
    }
    // F7: 予想ペースの線
    if (!at && f7 > 0) {
      const a = f7 === 1 ? d.front_at : d.back_at;
      const y = yv(avg(d, a));
      g.fillStyle = f7 === 1 ? "#8080ff" : "#ff00ff";
      for (let i = a; i < LEN; i++) g.fillRect(xi(i) - 0.5, y, 1, 1);
    }
    // カーソル (Line10): ミスした文字なら薄い赤
    if (shownCursor != null) {
      g.fillStyle = resolve(bg(d.loss[shownCursor] > 0 ? "#ffc0c0" : "#c0c0ff"));
      g.fillRect(xi(shownCursor) - 0.5, 11, 1, 89.33);
    }
  }, [d, upto, at == null, f7, shownCursor, v.modeColor, look]);

  // マウスの位置でカーソル (proc_517E14)。行の切れ目 (50 打ごとの 2px) と上下の外は外す
  const onMove = (e: MouseEvent) => {
    if (at) return;
    const [x, y] = localXY(e, e.currentTarget as Element);
    const col = Math.round(x - 18);
    const row = Math.min(Math.max(Math.trunc(col / 52), 0), 7);
    const i = col - 2 * row;
    const inGap = col - row * 52 >= 50;
    const yOk = y >= 10 - 13 && y <= 100 + 7;
    props.onHover(i >= 19 && i < LEN && !inGap && yOk ? i : null);
  };

  const rg = range(d);
  const label = (y: number, t: number) => (
    <div class={`${levelClass(t)} s9 center`} style={box(60, y, 300, 180)}>
      {level(v.levels, t)}
    </div>
  );
  const v37 = at ? (at.n > 19 ? avg(d, at.n - 1).toFixed(1) : "") : avgSpeed(d).toFixed(1);
  const stab: [number, string, string][] = [
    [450, d.stab[0], "ラップ安定度"],
    [2010, d.stab[1], "高速側安定度"],
    [2790, d.stab[2], "低速側安定度"],
  ];
  return (
    <F1Frame v={v} d={d}>
      <div class="sunken white" style={box(215, 300, 6660, 1690)} />
      <div class="graph-in" style={{ left: `${IN_L}px`, top: `${IN_T}px`, width: `${IN_W}px`, height: `${IN_H}px` }} onMouseMove={onMove}>
        <canvas ref={canvas} style={{ position: "absolute", left: 0, top: 0, width: `${IN_W}px`, height: `${IN_H}px` }} />
        {/* レベル (Label25): 上 = トップ, 下 = ワースト, 平均の高さ */}
        {label(60, 24000 / d.top)}
        {label(1395, 24000 / d.worst)}
        {label(1410 - ((avgSpeed(d) - d.worst) * 1350) / rg, d.time)}
        {v.stability && stab.map(([x, val, tip]) => <Num b={box(x, 1230, 570, 240)} v={val} tip={tip} />)}
        <Num b={box(5895, 1230, 570, 240)} v={v37} tip="平均打鍵速度（打/分）" />
        {readyBlink(at) && (
          <div class="pg s9 red" style={box(5925, 270, 480, 180)}>
            Ready
          </div>
        )}
        {shownCursor != null && <Popup v={v} d={d} i={shownCursor} />}
      </div>
    </F1Frame>
  );
}

/** Picture3: カーソルの位置の瞬間速度・平均速度とレベル。前半は右、後半は左に出す */
function Popup({ v, d, i }: { v: DetailView; d: DetailData; i: number }) {
  const last = i === LEN - 1;
  const [av, al] = last ? [avgSpeed(d), d.time] : [avg(d, i), avgTime(d, i)];
  const it = instTime(d, i);
  const q = (l: number, t: number, w: number) => box(l, t, w, 180);
  return (
    <div class="graph-pop" style={box(i < 204 ? 3870 : 480, 240, 2550, 675)}>
      <div class="pg s9" style={q(120, 120, 1230)}>
        瞬間速度（赤） ：
      </div>
      <div class="pg s9 right" style={q(1410, 120, 690)}>
        {inst(d, i).toFixed(1)} st
      </div>
      <div class={`${levelClass(it)} s9 center`} style={q(2190, 120, 210)}>
        {level(v.levels, it)}
      </div>
      <div class="pg s9" style={q(120, 360, 1230)}>
        平均速度（青） ：
      </div>
      <div class="pg s9 right" style={q(1410, 360, 690)}>
        {av.toFixed(1)} st
      </div>
      <div class={`${levelClass(al)} s9 center`} style={q(2190, 360, 210)}>
        {level(v.levels, al)}
      </div>
    </div>
  );
}
