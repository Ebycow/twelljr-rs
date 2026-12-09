// TOP 15 RANKING (FormT: クライアント 9840×5715 twips)。表は twelljr-core の ranking::Table、配置は egui 版 ranking.rs と同じ。
//
// キー操作は Form_KeyDown (FormEvent15):
//   F1 (proc_513AF8) … タイム ⇔ スピード (24000 / タイム)、ラップ ⇔ レベル (ラップ×8 のレベル)
//   F2 (proc_53896C) … 下段を TOP Lap 10 → Top Speed 10 → Worst Speed 10 → First Speed 10 と切替
//   F3 (proc_52C0D8 / proc_528ED4) … 下段をレベル表示 (First Speed 10 では無効)
// OK・Enter・Space (Command1_Click) で閉じ、今回の記録から開いたときは記録詳細へ進む。
// F5 はメイン画面の「TOP15」の切り替えなので、ここでも閉じる (記録詳細へは進まない)。
// 今回の記録の行は Timer1 (100ms) で列ごとに白 → 赤と塗り直す。

import type { ComponentChildren, CSSProperties } from "preact";
import { useEffect, useRef, useState } from "preact/hooks";
import { api, type Font } from "../api";
import { box, tw } from "../main/logic";
import { closeWindow, Frame, TipLayer, useFit, useScreen, useShrink } from "./common";

interface Lap {
  text: string;
  level: string;
  levelFont: Font;
  tip: string;
  under: boolean;
}

interface Row {
  name: string;
  time: string;
  speed: string;
  timeTip: string;
  level: string;
  levelFont: Font;
  laps: Lap[];
  misses: number;
  date: string;
}

interface Bottom {
  title: string;
  caps: string[];
  nums: string[];
  levels: [string, Font][] | null;
  red: boolean[];
}

export interface Top15View {
  title: string;
  modeLabel: string;
  modeColor: string;
  juni: number[];
  rows: Row[];
  newRow: number | null;
  bottoms: Bottom[];
  possible: [string, string, Font] | null;
  score: number;
}

const RED = "#ff0000";
/** lblMiss の ForeColor */
const MAROON = "#800000";
/** Label10 / Label11 (Possible) */
const POSSIBLE = "#400040";
/** Label12 */
const SCORE = "#000040";

const fontClass = (f: Font) => (f === "gothic" ? "g" : "pg");

/** 上段の列: (枠の Left, 枠の幅, ラベルの Left, ラベルの幅) */
const COLS: [number, number, number, number][] = [
  [270, 420, 75, 255],
  [690, 1755, 80, 1860],
  [2445, 960, 75, 765],
  [3405, 405, 30, 315],
  ...Array.from({ length: 8 }, (_, k): [number, number, number, number] => [3810 + 540 * k, 555, 75, 405]),
  [8145, 405, 75, 240],
  [8550, 1020, 90, 900],
];

export function Top15() {
  const s = useScreen<Top15View>();
  const ref = useFit(s?.look.zoom);
  const v = s?.body;
  return (
    <div ref={ref} class="screen sub top15" style={{ width: tw(9840), height: tw(5715) }}>
      {v && <Body v={v} />}
      <TipLayer />
    </div>
  );
}

/** Timer1: 今回の行を 1 列ずつ白に、続けて 1 列ずつ赤に戻す (28 回 × 100ms)。開いてからの回数 */
function useAnim(on: boolean): number {
  const [step, setStep] = useState(on ? 0 : 28);
  useEffect(() => {
    if (!on) return;
    const t0 = performance.now();
    const id = window.setInterval(() => {
      const n = Math.min(Math.floor((performance.now() - t0) / 100), 28);
      setStep(n);
      if (n >= 28) clearInterval(id);
    }, 100);
    return () => clearInterval(id);
  }, [on]);
  return step;
}

function Body({ v }: { v: Top15View }) {
  // m132: F1 (タイム → スピード、ラップ → レベル)、下段の表示 (F2)、m164: F3 (下段をレベル表示)
  const [speed, setSpeed] = useState(false);
  const [lapView, setLapView] = useState(0);
  const [lv, setLv] = useState(false);
  const step = useAnim(v.newRow != null);
  const firstSpeed = lapView === 3;

  const f1 = () => setSpeed((x) => !x);
  const f2 = () => {
    setLapView((x) => (x + 1) % 4);
    setLv(false);
  };
  const f3 = () => {
    if (!firstSpeed) setLv((x) => !x);
  };
  const ok = () => api.act("ok");

  const keys = useRef({ f1, f2, f3, ok });
  keys.current = { f1, f2, f3, ok };
  useEffect(() => {
    const h = (e: KeyboardEvent) => {
      const k = e.key;
      if (/^F\d+$/.test(k) || k === " ") e.preventDefault();
      const f = keys.current;
      if (k === "F1") f.f1();
      else if (k === "F2") f.f2();
      else if (k === "F3") f.f3();
      else if (k === "F5") closeWindow();
      else if ((k === "Enter" || k === " ") && !e.repeat) f.ok();
    };
    window.addEventListener("keydown", h);
    return () => window.removeEventListener("keydown", h);
  }, []);

  const theme = v.modeColor;
  /** 今回の行の色 (アニメーション中は白) */
  const color = (row: number, col: number, normal: string) => {
    if (v.newRow !== row) return normal;
    return step > col && step <= col + 14 ? "#fff" : RED;
  };
  const b = v.bottoms[lapView];
  const root = useRef<HTMLDivElement>(null);
  useShrink(root);

  return (
    <div class="layer" ref={root}>
      {/* 見出しの帯 (Label1) */}
      <div class="sunken" style={{ ...box(270, 285, 9300, 390), background: theme }} />
      <div class="sunken" style={{ ...box(270, 4530, 8100, 345), background: theme }} />
      <button class="btn" style={box(360, 375, 210, 210)} tabIndex={-1} data-tip="表示切替" onClick={f1} />
      <button class="btn" style={box(360, 4605, 195, 195)} tabIndex={-1} data-tip="表示切替" onClick={f2} />
      {!firstSpeed && <button class="btn" style={box(7725, 4605, 195, 195)} tabIndex={-1} data-tip="表示切替" onClick={f3} />}

      {/* 上段の見出し */}
      <Text l={2640} t={330} cls="pg bold pre" pt={14.25} c="#fff">
        TOP 15{"  "}RANKING
      </Text>
      <Text l={5940} t={360} cls="g bold" pt={11.25} c="#fff">
        {v.modeLabel}
      </Text>
      <Text l={615} t={390} cls="pg" pt={9} c="#fff">
        [F1]
      </Text>
      <div class="sunken face" style={box(270, 645, 9300, 270)} />
      {(
        [
          [390, "Rk"],
          [930, "Name etc."],
          [2730, speed ? "Speed" : "Time"],
          [3525, "Lv"],
          ...Array.from({ length: 8 }, (_, k) => [4050 + 540 * k, `${k + 1}`]),
          [8250, "Ms"],
          [8850, "Date"],
        ] as [number, string][]
      ).map(([l, s]) => (
        <Text l={l} t={690} cls="pg" pt={9} c="#000">
          {s}
        </Text>
      ))}

      {/* 上段の表 (PictureBox ごとの列) */}
      {COLS.map(([bl, bw, cl, cw], c) => (
        <div class="sunken face" style={box(bl, 885, bw, 3465)}>
          <div class="t15-col">
            {Array.from({ length: 15 }, (_, row) => {
              const r = v.rows[row];
              const cell = (text: string, cls: string, col: string, extra?: { tip?: string; under?: boolean; bold?: boolean }) => (
                <div
                  class={`${cls} t15-cell fit ${extra?.bold ? "bold" : ""}`}
                  style={{ left: tw(cl), top: tw(225 * row), width: tw(cw), color: col, textDecoration: extra?.under ? "underline" : undefined }}
                  data-tip={extra?.tip}
                >
                  <span>{text}</span>
                </div>
              );
              if (c === 0) return cell(`${v.juni[row]}`, "pg center", color(row, 0, theme));
              if (!r) return null;
              if (c === 1) return cell(r.name, "g", color(row, 1, theme));
              if (c === 2) return cell(speed ? r.speed : r.time, "pg right", color(row, 2, "#000"), { tip: r.timeTip, bold: true });
              if (c === 3) return cell(r.level, `${fontClass(r.levelFont)} center`, color(row, 3, theme));
              if (c < 12) {
                const l = r.laps[c - 4];
                if (!l) return null;
                const col = color(row, c, theme);
                return speed
                  ? cell(l.level, `${fontClass(l.levelFont)} center`, col, { tip: l.tip, under: l.under })
                  : cell(l.text, "pg right", col, { tip: l.tip, under: l.under });
              }
              if (c === 12) return cell(`${r.misses}`, "pg right", color(row, 12, MAROON));
              return cell(r.date, "pg", color(row, 13, theme));
            })}
          </div>
        </div>
      ))}

      {/* 下段: TOP Lap 10 など */}
      <Text l={2640} t={4560} cls="pg bold" pt={12} c="#fff">
        {b.title}
      </Text>
      <Text l={4920} t={4605} cls="g" pt={9.75} c="#fff">
        {v.modeLabel}
      </Text>
      <Text l={600} t={4605} cls="pg" pt={9} c="#fff">
        [F2]
      </Text>
      {!firstSpeed && (
        <Text l={7965} t={4605} cls="pg" pt={9} c="#fff">
          [F3]
        </Text>
      )}
      <div class="sunken face" style={box(270, 4845, 8100, 270)} />
      {[600, 1260, 1950, 2640, 3330, 4020, 4695, 5400, 6090, 6765].map((x, i) => (
        <Text l={x} t={4905} cls="pg" pt={9} c="#000">
          {b.nums[i]}
        </Text>
      ))}
      <Text l={7440} t={4905} cls="pg" pt={9} c="#000">
        Possible
      </Text>
      {Array.from({ length: 10 }, (_, i) => {
        const c = b.red[i] ? RED : theme;
        const lvl = lv ? b.levels?.[i] : null;
        return (
          <div class="sunken face clip" style={box(270 + 690 * i, 5100, 690, 330)}>
            <div class={`${lvl ? `${fontClass(lvl[1])} center` : "pg right"} t15-cell fit`} style={{ ...box(75 - 15, 75 - 15, 570, 195), fontSize: "9.75pt", color: c }}>
              <span>{lvl ? lvl[0] : b.caps[i]}</span>
            </div>
          </div>
        );
      })}
      <div class="sunken face clip" style={box(7200, 5100, 795, 330)}>
        {v.possible && (
          <div class="pg right t15-cell fit" style={{ ...box(0, 60, 735, 195), fontSize: "9.75pt", color: POSSIBLE }}>
            <span>{v.possible[0]}</span>
          </div>
        )}
      </div>
      <div class="sunken face clip" style={box(7995, 5100, 375, 330)}>
        {v.possible && (
          <div class={`${fontClass(v.possible[2])} center t15-cell`} style={{ ...box(45, 60, 255, 195), fontSize: "9.75pt", color: POSSIBLE }}>
            {v.possible[1]}
          </div>
        )}
      </div>

      {/* Frame1 / Label12 */}
      <Frame l={8550} t={4445} w={1035} h={480} />
      <Text l={8640} t={4595} w={810} cls="pg right" pt={12} c={SCORE}>
        {`${v.score}`}
      </Text>

      <button class="btn default" style={box(8700, 5040, 825, 405)} tabIndex={-1} onClick={ok}>
        OK
      </button>
    </div>
  );
}

/** AutoSize のラベル */
function Text(props: { l: number; t: number; w?: number; cls: string; pt: number; c: string; children: ComponentChildren }) {
  const style: CSSProperties = { left: tw(props.l), top: tw(props.t), fontSize: `${props.pt}pt`, color: props.c, lineHeight: 1 };
  if (props.w != null) style.width = tw(props.w);
  return (
    <div class={props.cls} style={style}>
      {props.children}
    </div>
  );
}
