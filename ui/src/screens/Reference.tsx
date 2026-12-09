// 参考指標一覧 (frmReference: クライアント 6225×4125 twips、メイン画面の F12)。配置は原版の forms.txt のまま。
// 計算は core の reference::Reference (前回・最高・1-4 ミス・ノーミス・Possible・Best Lap・初速・最高 / 最低速度・Place N)

import { box, tw } from "../main/logic";
import { closeWindow, fontClass, Text, TipLayer, useCloseKeys, useFit, useScreen } from "./common";

interface Row {
  time: string | null;
  speed: string | null;
  lv: [string, "gothic" | "pgothic"] | null;
  convert: string | null;
  ms: string | null;
  adjust: string | null;
  /** Convert の最大値 (下線) */
  best: boolean;
}

interface ReferenceView {
  title: string;
  first10: string;
  rows: Row[];
  place: string;
}

/** 行: rows の添字 (元の Label9x の Index)・縦位置・項目名 (Place は中身から) */
const ROWS: [number, number, string][] = [
  [9, 480, "LastTime"],
  [0, 720, "Best"],
  [1, 960, "Miss 4-1"],
  [2, 1200, "No Miss"],
  [3, 1560, "Possible"],
  [4, 1800, "Best Lap"],
  [5, 2040, "FstSpeed"],
  [6, 2280, "TopSpeed"],
  [7, 2520, "WstSpeed"],
  [8, 2880, ""],
];

const HEAD: [number, string][] = [
  [120, "Item"],
  [1290, "Time"],
  [2235, "Speed"],
  [3150, "Lv"],
  [3600, "Ms"],
  [4110, "Convert"],
  [4995, "Adjust"],
];

const GRAY = "#808080";

/** 右寄せの欄 (Alignment = 1) */
function Cell(props: { l: number; t: number; w: number; v: string | null; c?: string; under?: boolean; cls?: string }) {
  if (props.v == null) return null;
  return (
    <Text l={props.l} t={props.t} w={props.w} h={180} cls={props.cls ?? "g right"} pt={9} c={props.c} style={props.under ? { textDecoration: "underline" } : undefined}>
      <span style={{ whiteSpace: "pre" }}>{props.v}</span>
    </Text>
  );
}

export function Reference() {
  const s = useScreen<ReferenceView>();
  const ref = useFit(s?.look.zoom);
  const v = s?.body;
  // Command1 (OK) は TabIndex 0 なので Enter・Space で押せる
  useCloseKeys();
  return (
    <div ref={ref} class="screen sub form" style={{ width: tw(6225), height: tw(4125) }}>
      <div class="sunken white" style={box(240, 240, 5730, 3195)}>
        {v && (
          <>
            {[360, 1455, 2775].map((y) => (
              <div class="bline" style={box(90, y, 5490, 15)} />
            ))}
            {HEAD.map(([x, t]) => (
              <Text l={x} t={120} cls="g" pt={9}>
                {t}
              </Text>
            ))}
            {ROWS.map(([i, y, name]) => {
              const r = v.rows[i];
              // Possible・Best Lap・最高 / 最低速度の Convert と Adjust は灰色 (元の ForeColor)
              const gray = i === 3 || i === 4 || i === 6 || i === 7 ? GRAY : undefined;
              return (
                <>
                  <Text l={120} t={y} cls="g" pt={9}>
                    {name || v.place}
                  </Text>
                  <Cell l={1080} t={y} w={720} v={r.time} />
                  <Cell l={2040} t={y} w={810} v={r.speed} />
                  {r.lv && <Cell l={3150} t={y} w={180} v={r.lv[0]} cls={`${fontClass(r.lv[1])} center`} />}
                  <Cell l={3600} t={y} w={180} v={r.ms} />
                  <Cell l={4020} t={y} w={720} v={r.convert} c={gray} under={r.best} />
                  <Cell l={4935} t={y} w={630} v={r.adjust} c={gray} />
                </>
              );
            })}
          </>
        )}
      </div>
      {v && (
        <Text l={390} t={3600} cls="g" pt={9} style={{ cursor: "default" }}>
          <span data-tip="予想されるタイムロスの調整（便宜上初速第10位のタイムを利用）">Adjust : ({v.first10}s - Time / 400) * 14</span>
        </Text>
      )}
      <button class="btn" style={box(4920, 3540, 855, 375)} tabIndex={-1} onClick={closeWindow}>
        OK
      </button>
      <TipLayer />
    </div>
  );
}
