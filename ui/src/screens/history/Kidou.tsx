// 月別起動履歴 (frmKidou: クライアント 9840×5760 twips)。行と集計は twelljr-core の history (boot_rows / boot_stats)、
// 配置は egui 版 history.rs と同じ。
//
// 元は JR起動ログ\yymmBoot.txt (終了時に 1 行) を読む (File1_Click)。ここでは終了済みのセッションから同じ行を作る。
// 今起動しているぶんは元と同じく出さない。1 件のときの平均 0 も元のまま (boot_stats)。
// 並び順 (List2) は設定に残す。OK・Enter・Space で閉じる。

import { useState } from "preact/hooks";
import { api } from "../../api";
import { box, tw } from "../../main/logic";
import { closeWindow, Text, useCloseKeys, useFit, useScreen } from "../common";
import { ListBox, type ListSel } from "./parts";

export interface KidouView {
  title: string;
  list: string[];
  sort: number;
  months: string[];
  month: number | null;
  stats: string[];
}

const BOOT_SORTS = ["日付昇順", "日付降順", "使用時間順", "打切回数順", "Esc 回数順"];

export function Kidou() {
  const s = useScreen<KidouView>();
  const ref = useFit(s?.look.zoom);
  const v = s?.body;
  useCloseKeys();
  return (
    <div ref={ref} class="screen sub kidou" style={{ width: tw(9840), height: tw(5760) }}>
      {v && <Body v={v} />}
    </div>
  );
}

const top0 = (sel: number | null): ListSel => ({ sel, top: 0 });

function Body({ v }: { v: KidouView }) {
  const [list, setList] = useState<ListSel>(top0(null));
  const [sorts, setSorts] = useState<ListSel>(top0(v.sort));
  const [months, setMonths] = useState<ListSel>(top0(0));
  /** フォーカスのあるリスト (2 = List2, 4 = List4) */
  const [focus, setFocus] = useState(0);

  return (
    <div class="layer">
      {/* 見出し (Label1 / label2) */}
      <div class="sunken" style={{ ...box(300, 300, 9255, 315), background: "#000" }} />
      {(
        [
          [330, 360, "   No"],
          [1035, 375, "起動日"],
          [1875, 375, "起動時刻"],
          [3195, 375, "終了日"],
          [4035, 375, "終了時刻"],
          [5160, 375, "使用時間"],
          [6240, 375, "打切時間計・回数"],
          [7815, 375, "Esc時間計・回数"],
        ] as [number, number, string][]
      ).map(([x, y, s]) => (
        <Text l={x} t={y} cls="pg pre" pt={9} c="#fff">
          {s}
        </Text>
      ))}

      {/* List1。List1_Click は List2.SetFocus だけ (一覧は見るだけで、キー操作は並び順に戻る) */}
      <ListBox l={300} t={600} w={9255} h={3660} items={v.list} pt={9} st={list} set={setList} focused={false} onFocus={() => setFocus(2)} />

      {/* 並び順 (List2) */}
      <ListBox
        l={300}
        t={4440}
        w={1095}
        h={960}
        items={BOOT_SORTS}
        pt={9}
        st={sorts}
        set={setSorts}
        focused={focus === 2}
        onFocus={() => setFocus(2)}
        onChange={(i) => {
          setList(top0(null));
          api.act("sort", i);
        }}
      />

      {/* 集計 (Label3 / Label4 / Label5) */}
      {(
        [
          [1560, 2805],
          [3885, 5130],
          [6210, 7455],
        ] as [number, number][]
      ).map(([bx, wx]) =>
        [4440, 4800, 5100].map((y) => (
          <>
            <div class="sunken" style={{ ...box(bx, y, 1260, 300), background: "#000" }} />
            <div class="sunken white" style={box(wx, y, 1020, 300)} />
          </>
        )),
      )}
      {(
        [
          [1635, 4500, "平均使用時間"],
          [1635, 4860, "総起動回数"],
          [1635, 5160, "総使用時間 m"],
          [3960, 4500, "平均打切回数"],
          [3960, 4860, "総打切回数"],
          [3960, 5160, "総打切時間 m"],
          [6285, 4500, "平均Esc回数"],
          [6285, 4860, "総Esc回数"],
          [6285, 5160, "総Esc時間 m"],
        ] as [number, number, string][]
      ).map(([x, y, s]) => (
        <Text l={x} t={y} cls="pg pre" pt={9} c="#fff">
          {s}
        </Text>
      ))}
      {(
        [
          [2970, 4500],
          [2970, 4860],
          [2970, 5160],
          [5295, 4500],
          [5295, 4860],
          [5295, 5160],
          [7620, 4500],
          [7620, 4860],
          [7620, 5160],
        ] as [number, number][]
      ).map(([x, y], k) => (
        // Label5(0) だけ AutoSize で左寄せ
        <Text l={x} t={y} w={720} cls={`g pre ${k === 0 ? "" : "right"}`} pt={9}>
          {v.stats[k]}
        </Text>
      ))}

      {/* 月 (List4) */}
      <ListBox
        l={8640}
        t={4440}
        w={915}
        h={420}
        items={v.months}
        pt={9}
        st={{ ...months, sel: v.month }}
        set={setMonths}
        focused={focus === 4}
        onFocus={() => setFocus(4)}
        onChange={(i) => {
          setList(top0(null));
          api.act("month", i);
        }}
      />

      <button class="btn" style={box(8655, 5040, 900, 375)} tabIndex={-1} onClick={closeWindow}>
        OK
      </button>
    </div>
  );
}
