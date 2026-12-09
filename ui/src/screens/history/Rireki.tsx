// 練習実績 (frmRireki: クライアント 9840×5715 twips)。表は twelljr-core の history::PastLog、配置は egui 版 history.rs と同じ。
//
// 元は Past.log (1 日 1 行・最新が 0 行目・最大 360 日) を 15 日ずつ出す (proc_54A79C)。
// その日の最高タイムは、その日に TOP1 を更新していれば青、最後に更新した日は赤。
// F1 = 一番古い実績, F2 = ひとつ前, F3 = 次, F4 = 一番新しい実績 (Form_KeyDown)。OK・Enter・Space で閉じる。

import { useEffect, useRef, useState } from "preact/hooks";
import type { Font } from "../../api";
import { box, tw } from "../../main/logic";
import { closeWindow, fontClass, Text, TipLayer, useCloseKeys, useFit, useScreen, useShrink } from "../common";
import { Boxed, PicButton } from "./parts";

interface Cell {
  time: string;
  level: string;
  levelFont: Font;
  n: number;
  color: "black" | "red" | "blue";
}

export interface RirekiView {
  title: string;
  days: { date: string; cells: (Cell | null)[] }[];
  nDays: number;
  counts: number[];
  total: number;
  pages: number;
}

const COLOR = { black: "#000", red: "#ff0000", blue: "#0000ff" };

/** ページ送りボタンの絵 (frmRireki_cmdKuri(n)_Picture.ico の 11〜20 行目) */
const KURI: string[][] = [
  [".........#........##", ".........#......####", ".........#....######", ".........#..########", ".........###########", ".........###########", ".........#..########", ".........#....######", ".........#......####", ".........#........##"],
  ["..................##", "................####", "..............######", "............########", "..........##########", "..........##########", "............########", "..............######", "................####", "..................##"],
  ["..........##........", "..........####......", "..........######....", "..........########..", "..........##########", "..........##########", "..........########..", "..........######....", "..........####......", "..........##........"],
  ["..........##........#", "..........####......#", "..........######....#", "..........########..#", "..........###########", "..........###########", "..........########..#", "..........######....#", "..........####......#", "..........##........#"],
];
const TIPS = ["一番古い実績へ [F1]", "ひとつ前の実績へ [F2]", "次の実績へ [F3]", "一番新しい実績へ [F4]"];

export function Rireki() {
  const s = useScreen<RirekiView>();
  const ref = useFit(s?.look.zoom);
  const v = s?.body;
  useCloseKeys();
  return (
    <div ref={ref} class="screen sub rireki" style={{ width: tw(9840), height: tw(5715) }}>
      {v && <Body v={v} />}
      <TipLayer />
    </div>
  );
}

function Body({ v }: { v: RirekiView }) {
  const root = useRef<HTMLDivElement>(null);
  useShrink(root);
  /** 表示している先頭の行 (m116。0 = 最新) */
  const [off, setOff] = useState(0);
  const last = v.days.length - 1;
  const older = off + 15 <= last;
  const newer = off >= 15;
  const go = [
    () => setOff(Math.floor(Math.max(last, 0) / 15) * 15),
    () => older && setOff(off + 15),
    () => newer && setOff(off - 15),
    () => setOff(0),
  ];
  const keys = useRef(go);
  keys.current = go;
  useEffect(() => {
    const h = (e: KeyboardEvent) => {
      const k = ["F1", "F2", "F3", "F4"].indexOf(e.key);
      if (k < 0) return;
      e.preventDefault();
      keys.current[k]();
    };
    window.addEventListener("keydown", h);
    return () => window.removeEventListener("keydown", h);
  }, []);

  const timeX = [1710, 3690, 5670, 7650];
  const lvX: [number, number][] = [
    [2610, 270],
    [4590, 255],
    [6570, 285],
    [8550, 285],
  ];
  const noX = [3000, 4980, 6970, 8950];
  return (
    <div class="layer" ref={root}>
      {/* 見出し (Label3 / Label9 / Label4 / Label16) */}
      {(
        [
          [360, 1200, "#404040"],
          [1560, 1980, "#000080"],
          [3540, 1980, "#0a3761"],
          [5520, 1980, "#00404a"],
          [7500, 1980, "#220158"],
        ] as [number, number, string][]
      ).map(([x, w, c]) => (
        <div class="sunken" style={{ ...box(x, 300, w, 600), background: c }} />
      ))}
      <Text l={810} t={510} w={375} cls="pg center" pt={9} c="#fff">
        日付
      </Text>
      {(
        [
          [1800, 1575, "基本常用語"],
          [4035, 1005, "カタカナ語"],
          [6240, 615, "漢　字"],
          [7695, 1605, "慣用句・ことわざ"],
        ] as [number, number, string][]
      ).map(([x, w, s]) => (
        <Text l={x} t={420} w={w} cls="g center bold" pt={9} c="#fff">
          {s}
        </Text>
      ))}
      {[0, 1, 2, 3].map((k) => (
        <>
          <Text l={[1935, 3915, 5910, 7875][k]} t={660} pt={9} c="#fff">
            Time
          </Text>
          <Text l={[2640, 4605, 6600, 8580][k]} t={660} pt={9} c="#fff">
            Lv
          </Text>
          <Text l={3120 + 1980 * k} t={675} pt={9} c="#fff">
            No
          </Text>
        </>
      ))}

      {/* 表の枠 (Label5 / Label6 / Label7 / Label8) */}
      <div class="sunken face" style={box(360, 900, 1200, 3735)} />
      <div class="sunken face" style={box(360, 4620, 1200, 420)} />
      {[0, 1, 2, 3].map((k) => (
        <>
          <div class="sunken face" style={box(1560 + 1980 * k, 900, 1980, 3735)} />
          <div class="sunken face" style={box(1560 + 1980 * k, 4620, 1980, 420)} />
        </>
      ))}

      {/* 15 日分 (proc_54A79C) */}
      {Array.from({ length: 15 }, (_, i) => {
        const y = 960 + 240 * i;
        const row = v.days[off + i];
        return (
          <>
            <Text l={570} t={y} w={810} h={225} cls="pg center clip" pt={11.25} fit>
              {row?.date ?? "-"}
            </Text>
            {[0, 1, 2, 3].map((k) => {
              const c = row?.cells[k];
              return c ? (
                <>
                  <Text l={timeX[k]} t={y} w={765} h={225} cls="pg right clip" pt={11.25} c={COLOR[c.color]} fit>
                    {c.time}
                  </Text>
                  <Text l={lvX[k][0]} t={y} w={lvX[k][1]} h={225} cls={`${fontClass(c.levelFont)} center clip`} pt={11.25}>
                    {c.level}
                  </Text>
                  <Boxed l={noX[k]} t={y} w={420} h={255} pt={9.75}>
                    {`${c.n}`}
                  </Boxed>
                </>
              ) : (
                <>
                  <Text l={timeX[k]} t={y} w={765} h={225} cls="pg center clip" pt={11.25}>
                    -
                  </Text>
                  <Text l={lvX[k][0]} t={y} w={lvX[k][1]} h={225} cls="pg center clip" pt={11.25}>
                    -
                  </Text>
                </>
              );
            })}
          </>
        );
      })}

      {/* 合計 (Label10〜15) */}
      <Text l={540} t={4745} pt={9}>
        日数
      </Text>
      <Boxed l={930} t={4695} w={495} h={255} pt={9.75}>
        {`${v.nDays}`}
      </Boxed>
      {[0, 1, 2, 3].map((k) => (
        <>
          <Text l={1800 + 1980 * k} t={4745} pt={9}>
            通算回数
          </Text>
          <Boxed l={[2640, 4620, 6600, 8580][k]} t={4695} w={735} h={255} pt={9.75}>
            {`${v.counts[k]}`}
          </Boxed>
        </>
      ))}
      <Text l={480} t={5235} pt={9}>
        総通算回数
      </Text>
      {/* Label2 (総通算回数。高さは 300 twips) */}
      <Boxed l={1560} t={5175} w={855} h={300} pt={11.25}>
        {`${v.total}`}
      </Boxed>

      {/* ページ (lblBunshi) */}
      <Text l={2925} t={5250} pt={9}>
        {`${Math.floor(off / 15) + 1}`}
      </Text>
      <Text l={3175} t={5250} pt={9}>
        /
      </Text>
      <Text l={3360} t={5250} w={180} cls="pg right" pt={9}>
        {`${v.pages}`}
      </Text>

      {/* cmdKuri (proc_50E958 で使える/使えないを決める) */}
      {[5520, 6000, 6660, 7140].map((x, k) => (
        <PicButton l={x} t={5190} w={375} h={300} pic={KURI[k]} enabled={k < 2 ? older : newer} tip={TIPS[k]} onClick={go[k]} />
      ))}

      <button class="btn default" style={box(8400, 5145, 975, 375)} tabIndex={-1} onClick={closeWindow}>
        OK
      </button>
    </div>
  );
}
