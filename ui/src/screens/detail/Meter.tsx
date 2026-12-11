// 記録詳細の [F1] 2: 速度メーター (Frame5 / Picture1 など)。リプレイ中は平均速度・瞬間速度の棒が伸び縮みする

import type { DetailData, DetailView } from "../../api";
import { box, LEN, tw } from "../../main/logic";
import { level, levelClass, Num } from "../common";
import { avg, avgSpeed, avgTime, inst, instTime, range } from "./calc";
import type { ReplayAt } from "./Detail";
import { F1Frame, readyBlink } from "./Graph";
import { fg } from "../../skins/ink";

/** ended: リプレイを最後まで見た (Timer2 の終了処理後)。棒は最終の値のまま */
export function Meter({ v, d, at, ended: endedState }: { v: DetailView; d: DetailData; at: ReplayAt; ended: boolean }) {
  const line6 = 1290;
  const rg = range(d);
  const scale = (s: number) => ((s - d.worst) * 5475) / rg;
  const pos = line6 + scale(avgSpeed(d));
  const live = at && at.n > 19 ? at.n - 1 : null;
  const ended = !at && endedState;
  const lv = (t: number): [string, string] => [level(v.levels, t), levelClass(t)];

  let w0: number, w1: number;
  let v0: string, l0: [string, string], v1: string, l1: [string, string];
  if (live != null) {
    [w0, w1] = [Math.max(scale(avg(d, live)), 0), Math.max(scale(inst(d, live)), 0)];
    [v0, l0, v1, l1] = [avg(d, live).toFixed(1), lv(avgTime(d, live)), inst(d, live).toFixed(1), lv(instTime(d, live))];
  } else if (at) {
    [w0, w1] = [0, 0];
    [v0, l0, v1, l1] = ["0", ["-", "g"], "0", ["-", "g"]];
  } else if (ended) {
    [w0, w1] = [pos - line6, Math.max(scale(inst(d, LEN - 1)), 0)];
    [v0, l0, v1, l1] = [avgSpeed(d).toFixed(1), lv(d.time), inst(d, LEN - 1).toFixed(1), lv(instTime(d, LEN - 1))];
  } else {
    [w0, w1] = [pos - line6, 5475];
    [v0, l0, v1, l1] = ["0", ["-", "g"], "0", ["-", "g"]];
  }
  const count = at ? `${at.n}` : ended ? "400" : "0";

  // Label31: 平均速度の棒が届いたいちばん右のレベル
  const peakUpto = live ?? (ended ? LEN - 1 : null);
  let peak = null;
  if (peakUpto != null) {
    let bi = 19;
    let bv = avg(d, 19);
    for (let k = 20; k <= peakUpto; k++) {
      const s = avg(d, k);
      if (s > bv) [bv, bi] = [s, k];
    }
    const pt = avgTime(d, bi);
    peak = (
      <div class={`meter-peak center ${levelClass(pt)} s9 navy2`} style={box(1305 + Math.max(scale(bv), 0), 720, 210, 210)}>
        {level(v.levels, pt)}
      </div>
    );
  }
  const vline = (x: number, y1: number, y2: number, c: string) => <div style={{ left: tw(x), top: tw(y1), width: "1px", height: tw(y2 - y1), background: fg(c) }} />;

  return (
    <F1Frame v={v} d={d}>
      {(
        [
          [1185, 24000 / d.worst],
          [6660, 24000 / d.top],
          [pos - 90, d.time],
        ] as [number, number][]
      ).map(([x, t]) => (
        <div class={`${levelClass(t)} s9 center`} style={box(x, 390, 225, 180)}>
          {level(v.levels, t)}
        </div>
      ))}
      <Num b={box(6060, 360, 360, 240)} v={count} />
      <div class="pg s9" style={box(1500, 510, 720, 180)}>
        平均速度
      </div>
      <div class="pg s9" style={box(1500, 1080, 720, 180)}>
        瞬間速度
      </div>
      {(
        [
          [690, v0, l0],
          [1275, v1, l1],
        ] as [number, string, [string, string]][]
      ).map(([y, val, [name, cls]]) => (
        <>
          <Num b={box(270, y, 570, 240)} v={val} />
          <div class={`sunken center ${cls} s9`} style={{ ...box(840, y, 330, 240), background: "var(--d-sep)", lineHeight: tw(240) }}>
            {name}
          </div>
        </>
      ))}
      <div style={{ ...box(1305, 720, w0, 210), background: v.modeColor }} />
      <div style={{ ...box(1305, 1290, w1, 210), background: fg("#800000") }} />
      {peak}
      {vline(line6, 690, 1530, "#000")}
      {vline(6780, 690, 1530, "#000")}
      {vline(pos, 690, 960, "#000080")}
      {vline(pos, 1260, 1530, "#000080")}
      <Num b={box(pos - 300, 990, 570, 240)} v={avgSpeed(d).toFixed(1)} bg="#e0e0e0" />
      {readyBlink(at) && (
        <div class="pg s9 red" style={box(6000, 1020, 480, 180)}>
          Ready
        </div>
      )}
      <div class="pg s9" style={box(780, 1680, 975, 180)}>
        ﾜｰｽﾄｽﾋﾟｰﾄﾞ
      </div>
      <div class="pg s9" style={box(pos - 420, 1680, 870, 180)}>
        最終ｽﾋﾟｰﾄﾞ
      </div>
      <div class="pg s9" style={box(6015, 1680, 855, 180)}>
        ﾄｯﾌﾟｽﾋﾟｰﾄﾞ
      </div>
    </F1Frame>
  );
}
