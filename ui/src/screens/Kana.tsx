// カナ別成績 (frmRomeBetu: クライアント 9840×5715 twips)。配置は原版の forms.txt のまま。
// 集計は core の kana::Stats / Marks (twelljr-app views::kana)。ページ (前へ / 次へ) と通常 / ミスの切り替えは画面側
// グラフの長さは各欄の最大値に対する割合。速いものは水色、遅いものはピンク (通常の表示のときだけ)

import { useState } from "preact/hooks";
import { box, tw } from "../main/logic";
import { closeWindow, Frame, Text, TipLayer, useCloseKeys, useFit, useScreen, vbFixed, WLine } from "./common";
import { bg, fg } from "../skins/ink";

/** [通常タイム, ミスロス, サンプル数] */
type Cell = [number, number, number];

interface KanaView {
  title: string;
  color: string;
  labels: string[];
  kana: Cell[];
  vowel: Cell[];
  row: Cell[];
  marks: {
    vowelFast: number;
    vowelSlow: number;
    rowFast: [number, number];
    rowSlow: [number, number];
    kanaFast: number[];
    kanaSlow: number[];
  };
}

/** 速い (16706262)・遅い (15784190)・データなし (8421504)・ミスのグラフ (255) */
const FAST = "#d6eafe";
const SLOW = "#fed8f0";
const GRAY = "#808080";
const RED = "#ff0000";
const KANA_Y = [390, 630, 870, 1110, 1350, 1860, 2100, 2340, 2580, 2820];

/** 1 枠: カナ・値・グラフ (座標は枠の中) */
function Item(props: { lx: number; lw?: number; tx: number; gx: number; y: number; label: string; caption: string; gray: boolean; width: number; bg: string; tip?: number }) {
  const ink = props.gray ? GRAY : "#000";
  return (
    <>
      <Text l={props.lx} t={props.y} w={props.lw ?? 180} h={180} cls="pg center" pt={9} c={ink}>
        <span data-tip={props.tip != null ? `サンプル数　${props.tip}` : undefined}>{props.label}</span>
      </Text>
      <Text l={props.tx} t={props.y} cls="g" pt={9} c={ink}>
        {props.caption}
      </Text>
      {/* Shape (BorderStyle 1・BackStyle 1)。幅 0 でも枠の 1px は残る */}
      {props.width / 15 < 2 ? (
        <div style={{ ...box(props.gx, props.y + 15, 15, 135), background: fg(ink) }} />
      ) : (
        <div style={{ ...box(props.gx, props.y + 15, props.width, 135), background: bg(props.bg), border: `1px solid ${fg(ink)}` }} />
      )}
    </>
  );
}

export function Kana() {
  const s = useScreen<KanaView>();
  const ref = useFit(s?.look.zoom);
  const v = s?.body;
  /** 0 = 1 ページ目 (ア〜ン)、1 = 2 ページ目 (ラ〜拗音) */
  const [page, setPage] = useState(0);
  const [miss, setMiss] = useState(false);
  // Command1 (OK) は既定のボタン
  useCloseKeys();
  if (!v) return <div ref={ref} class="screen sub form" style={{ width: tw(9840), height: tw(5715) }} />;

  const barColor = miss ? RED : v.color;
  const val = (c: Cell) => (miss ? c[1] : c[0]);
  const maxOf = (cs: Cell[]) => cs.reduce((m, c) => Math.max(m, val(c)), 0);

  // 母音別・行別: 灰色は通常タイムで決め、ミスの表示でもそのまま (proc_51F324 は灰色を付け直さない)
  const boin = (c: Cell, max: number, full: number) => ({
    caption: max === 0 ? "0.000" : vbFixed(val(c), 3),
    gray: vbFixed(c[0], 3) === "0.000",
    width: max === 0 ? 0 : (full * val(c)) / max,
    tip: max !== 0 ? c[2] : undefined,
  });
  const vmax = maxOf(v.vowel);
  const rmax = maxOf(v.row);
  const kmax = maxOf(v.kana);
  const mk = v.marks;

  const vowelBg = (j: number) => (miss ? barColor : j === mk.vowelSlow ? SLOW : j === mk.vowelFast ? FAST : barColor);
  // 塗る順: 速い 1 番 → 遅い 1 番 → 遅い 2 番 → 速い 2 番 (後から塗った色が残る)
  const rowBg = (j: number) => {
    let bg = barColor;
    if (!miss)
      for (const [k, c] of [
        [mk.rowFast[0], FAST],
        [mk.rowSlow[0], SLOW],
        [mk.rowSlow[1], SLOW],
        [mk.rowFast[1], FAST],
      ] as [number, string][])
        if (k === j) bg = c;
    return bg;
  };
  const kanaBg = (k: number) => {
    let bg = barColor;
    if (!miss)
      for (let i = 0; i < 5; i++) {
        if (mk.kanaFast[i] === k) bg = FAST;
        if (mk.kanaSlow[i] === k) bg = SLOW;
      }
    return bg;
  };
  const bold = { fontWeight: 700 };

  return (
    <div ref={ref} class="screen sub form" style={{ width: tw(9840), height: tw(5715) }}>
      <Frame l={270} t={225} w={2505} h={1785} caption="母音別" capColor="#000">
        {v.vowel.map((c, j) => (
          <Item lx={255} tx={555} gx={1140} y={390 + 240 * j} label={["ア", "イ", "ウ", "エ", "オ"][j]} bg={vowelBg(j)} {...boin(c, vmax, 1110)} />
        ))}
      </Frame>
      <Frame l={2910} t={225} w={6660} h={1785} caption="行別" capColor="#000">
        {v.row.map((c, j) => {
          const [lx, tx, gx] = [
            [255, 575, 1165],
            [2400, 2715, 3300],
            [4530, 4835, 5415],
          ][Math.floor(j / 5)];
          const label = ["ア", "カ", "サ", "タ", "ナ", "ハ", "マ", "ヤ", "ラ", "ワ", "ガ", "ザ", "ダ", "バ", "パ"][j];
          return <Item lx={lx} tx={tx} gx={gx} y={390 + 240 * (j % 5)} label={label} bg={rowBg(j)} {...boin(c, rmax, 990)} />;
        })}
      </Frame>
      <Frame l={270} t={2160} w={8310} h={3270} caption="カナ別" capColor="#000">
        {Array.from({ length: 40 }, (_, slot) => {
          const k = page * 40 + slot;
          const c = v.kana[k];
          const col = Math.floor(slot / 10);
          const caption = kmax === 0 ? "0.000" : vbFixed(val(c), 3);
          return (
            <Item
              lx={[255, 2265, 4275, 6270][col]}
              lw={col === 3 ? 225 : 180}
              tx={[555, 2565, 4575, 6585][col]}
              gx={[1140, 3150, 5160, 7170][col]}
              y={KANA_Y[slot % 10]}
              label={v.labels[k]}
              caption={caption}
              // 通常は表示が 0.000、ミスはサンプル数 0 で灰色
              gray={miss ? c[2] === 0 : caption === "0.000"}
              width={kmax === 0 ? 0 : (885 * val(c)) / kmax}
              bg={kanaBg(k)}
              tip={kmax !== 0 ? c[2] : undefined}
            />
          );
        })}
      </Frame>
      {/* 右側: ページ (1 / 2) と ﾐｽ の表示、ボタン */}
      <Text l={8805} t={2310} w={180} cls="pg center" pt={9} c={page === 0 ? RED : "#000"} style={bold}>
        1
      </Text>
      <Text l={9075} t={2310} w={180} cls="pg center" pt={9} c={page === 1 ? RED : "#000"} style={bold}>
        2
      </Text>
      <Text l={9330} t={2310} w={240} cls="pg center" pt={9} c={miss ? RED : "#000"} style={bold}>
        ﾐｽ
      </Text>
      <WLine l={8760} t={2640} w={795} />
      <WLine l={8760} t={3720} w={795} />
      <button class="btn" style={box(8760, 2760, 810, 375)} tabIndex={-1} disabled={page === 0} onClick={() => setPage(0)}>
        前へ
      </button>
      <button class="btn" style={box(8760, 3240, 810, 375)} tabIndex={-1} disabled={page === 1} onClick={() => setPage(1)}>
        次へ
      </button>
      <button class="btn" style={box(8760, 3840, 810, 375)} tabIndex={-1} disabled={!miss} onClick={() => setMiss(false)}>
        通常
      </button>
      <button class="btn" style={box(8760, 4320, 810, 375)} tabIndex={-1} disabled={miss} onClick={() => setMiss(true)}>
        ミス
      </button>
      <button class="btn" style={box(8760, 5040, 810, 375)} tabIndex={-1} onClick={closeWindow}>
        OK
      </button>
      <TipLayer />
    </div>
  );
}
