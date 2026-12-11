// 総合成績 (frmSougou: クライアント 8310×4440 twips)。計算は twelljr-core の sougou::Summary、配置は egui 版 sougou.rs と同じ。
//
// F2 で 通常 → ミス１％以内 → ノーミス を切り替える (Form_KeyDown。開くたびに通常から)。OK・Enter・Space で閉じる。

import { useEffect, useRef } from "preact/hooks";
import { api, type Font } from "../api";
import { box, tw } from "../main/logic";
import { closeWindow, fontClass, Frame, Text, useCloseKeys, useFit, useScreen, useShrink } from "./common";
import { fg } from "../skins/ink";

interface Cell {
  name: string;
  color: string;
  time: string;
  level: string;
  levelFont: Font;
  point: string;
  date: string;
}

type Band =
  | { kind: "text"; text: string }
  | { kind: "band"; upper: [string, Font]; lower: [string, Font]; level: [string, Font]; leftBox: boolean; marker: number | null; rest: number };

export interface SougouView {
  title: string;
  modesCaption: string;
  totalCaption: string;
  cells: Cell[];
  total: number;
  latest: string;
  band: Band;
  class: number | null;
}

const DATE = "#404040";
const DARK = "#000040";
const NAVY = "#000080";
const MAROON = "#800000";
const RED = "#ff0000";
const CLASS = "#0a3761";

const TIME_X = [420, 2250, 4080, 5910];
const SEC_X = [1230, 3090, 4890, 6720];
const LV_X = [1680, 3510, 5340, 7155];
const PT_X = [1110, 2940, 4770, 6600];
const DATE_X = [855, 2685, 4515, 6345];

export function Sougou() {
  const s = useScreen<SougouView>();
  const ref = useFit(s?.look.zoom);
  const v = s?.body;
  useCloseKeys();
  useEffect(() => {
    const h = (e: KeyboardEvent) => {
      if (e.key === "F2") {
        e.preventDefault();
        api.act("f2");
      }
    };
    window.addEventListener("keydown", h);
    return () => window.removeEventListener("keydown", h);
  }, []);
  return (
    <div ref={ref} class="screen sub sougou" style={{ width: tw(8310), height: tw(4440) }}>
      {v && <Body v={v} />}
    </div>
  );
}

/** 白い BorderStyle=1 の数値の欄 */
function NumBox(props: { l: number; t: number; w: number; h: number; pt: number; bold?: boolean; children: string }) {
  return (
    <div class="sunken white clip" style={box(props.l, props.t, props.w, props.h)}>
      <div class={`pg right fit ${props.bold ? "bold" : ""}`} style={{ inset: "0 3px 0 2px", fontSize: `${props.pt}pt`, alignItems: "center" }}>
        <span>{props.children}</span>
      </div>
    </div>
  );
}

function Body({ v }: { v: SougouView }) {
  const root = useRef<HTMLDivElement>(null);
  useShrink(root);
  return (
    <div class="layer" ref={root}>
      {/* Frame2: 各モードの成績 */}
      <Frame l={240} t={210} w={7815} h={2065} caption={v.modesCaption} capColor="#000">
        {/* Label14(1) は枠の上辺に重なる (背景で線を隠す) */}
        <Text l={4350} t={15} pt={9} cls="pg pre so-over">
          {" [F2]で通常⇔ミス１％以内⇔ノーミス切替 "}
        </Text>
        {v.cells.map((c, i) => {
          const x0 = 240 + 1830 * i;
          return (
            <>
              <div class="sunken" style={{ ...box(x0, 390, 1830, 375), background: c.color }} />
              <Text l={x0 + 60} t={480} w={1710} cls="g center" pt={9} c="#fff">
                {c.name}
              </Text>
              <div class="sunken face" style={box(x0, 750, 1830, 1020)} />
              <Text l={TIME_X[i]} t={855} w={765} cls="pg right" pt={11.25} c={c.color}>
                {c.time}
              </Text>
              <Text l={SEC_X[i]} t={885} pt={9.75} c={c.color}>
                秒
              </Text>
              <Text l={LV_X[i] - 200} t={855} w={610} cls={`${fontClass(c.levelFont)} center`} pt={11.25} c={c.color}>
                {c.level}
              </Text>
              <Text l={TIME_X[i]} t={1200} pt={9}>
                ポイント
              </Text>
              <NumBox l={PT_X[i]} t={1155} w={855} h={255} pt={9.75}>
                {c.point}
              </NumBox>
              <Text l={DATE_X[i] - 200} t={1500} w={1060} cls="pg center" pt={9} c={DATE}>
                {c.date}
              </Text>
            </>
          );
        })}
      </Frame>

      {/* Frame1: 総合成績 */}
      <Frame l={240} t={2430} w={6690} h={1725} caption={v.totalCaption} capColor="#000">
        <div class="sunken face" style={box(270, 360, 1335, 1110)} />
        <Text l={420} t={540} pt={9}>
          【ポイント】
        </Text>
        <NumBox l={390} t={810} w={1095} h={300} pt={11.25} bold>
          {`${v.total}`}
        </NumBox>
        <Text l={412} t={1188} w={1048} cls="pg center" pt={9}>
          {v.latest}
        </Text>
        <Text l={3825} t={390} pt={9}>
          【レベル】
        </Text>
        <BandView b={v.band} />
      </Frame>

      {/* Label11: Machine / Genius / Professional / Amateur */}
      {(
        [
          ["Machine", 7125, 2550],
          ["Genius", 7125, 2850],
          ["Professional", 7095, 3150],
          ["Amateur", 7125, 3450],
        ] as [string, number, number][]
      ).map(([s, x, y], i) => (
        <Text l={x - 100} t={y} w={1145} cls={`pg center ${v.class === i ? "" : "so-disabled"}`} pt={9} c={v.class === i ? CLASS : undefined}>
          {s}
        </Text>
      ))}

      <button class="btn default" style={box(7200, 3780, 855, 375)} tabIndex={-1} onClick={closeWindow}>
        OK
      </button>
    </div>
  );
}

function BandView({ b }: { b: Band }) {
  if (b.kind === "text") {
    return (
      <Text l={2670} t={720} w={3135} h={375} cls="g so-wrap" pt={12} c={MAROON} style={{ lineHeight: 1.25 }}>
        {b.text}
      </Text>
    );
  }
  const bx = b.leftBox ? 3120 : 4680;
  return (
    <>
      {/* 線と目盛り (Line1 / Line2 / Line3) */}
      <div style={{ left: tw(1830), top: `${985 / 15 - 1}px`, width: tw(6390 - 1830), height: "2px", background: fg(NAVY) }} />
      {[2520, 5700].map((x) => (
        <div style={{ left: tw(x), top: tw(870), width: "1px", height: tw(210), background: fg(NAVY) }} />
      ))}
      <Text l={1980} t={570} w={420} cls={`${fontClass(b.upper[1])} center bold`} pt={11.25} c={DARK}>
        {b.upper[0]}
      </Text>
      <Text l={5850} t={570} w={420} cls={`${fontClass(b.lower[1])} center bold`} pt={11.25} c={DARK}>
        {b.lower[0]}
      </Text>
      {/* 今のレベルの枠: ▼ が右寄り (あと半分以上) なら左の枠、そうでなければ右の枠 */}
      <div class="sunken white" style={box(bx, 480, 495, 345)}>
        <span class={`${fontClass(b.level[1])} bold`} style={{ fontSize: "12pt", justifyContent: "center", paddingTop: "3px" }}>
          {b.level[0]}
        </span>
      </div>
      {b.marker != null && (
        <Text l={2430 + 3180 * b.marker} t={750} pt={11.25} c={RED}>
          ▼
        </Text>
      )}
      <Text l={2640} t={1230} pt={9}>
        上のレベルまであと
      </Text>
      <NumBox l={4200} t={1200} w={720} h={255} pt={9.75}>
        {`${b.rest}`}
      </NumBox>
      <Text l={5025} t={1230} pt={9}>
        ポイント
      </Text>
    </>
  );
}
