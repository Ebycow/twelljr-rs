// 日別練習履歴 (frmAllRireki: クライアント 9840×5760 twips)。一覧は twelljr-core の history::listing、配置は egui 版 history.rs と同じ。
//
// 元は JR全履歴\yymmddt.txt (完走) / yymmdde.txt (中断) の固定幅の行を Mid で切り出して一覧にする
// (File1_Click / proc_5B6540)。開いた日のファイルは元と同じ形式で書き出す (Core::load_day_file)。
// 種目 (List2)・並び順 (List4) は設定に残す。OK・Enter・Space・Esc で閉じる。

import { useEffect, useState } from "preact/hooks";
import { api } from "../../api";
import { box, tw } from "../../main/logic";
import { closeWindow, Text, useCloseKeys, useFit, useScreen } from "../common";
import { ListBox, type ListSel } from "./parts";

interface Line {
  date: string;
  tod: string;
  mode: string;
  time: string;
  lv: string;
  laps: string[];
  miss: string;
  stable: string;
  ju: string;
}

export interface AllRirekiView {
  title: string;
  modeColor: string;
  files: string[];
  file: number | null;
  filter: number;
  sort: number;
  list: string[];
  rows: [number, Line][];
  total: number;
  avg: string[] | null;
}

const FILTERS = ["全　種目", "基本常用", "カタカナ", "漢　　字", "慣用こと"];
const SORTS = ["時刻昇順", "時刻降順", "タイム順"];
const DARK = "#000040";
const GRAY40 = "#404040";

const HELP = [
  "",
  "",
  "",
  "            -----------------------------------------------------------------------------",
  "　　 　　　　「全履歴」フォルダに入っている日別履歴ファイルは CSV形式で保存されています。",
  "　 　　　　　そのため表計算ソフトを利用して加工することができます。",
  "",
  "　　 　　　　加工する場合は、加工したいファイルを別のディレクトリにコピーして、拡張子を",
  "　　　 　　　\".txt\"から\".csv\"に変更してください。日別履歴ファイルは直接編集しないように",
  "　　　 　　　注意してください。直接編集するとリストが正しく表示されなくなります。",
  "            -----------------------------------------------------------------------------",
];

/** Average の欄 (Label14(0..=10)) の (左, 幅) */
const AVG_POS: [number, number][] = [
  [1605, 735],
  [2880, 540],
  [3600, 540],
  [4320, 540],
  [5040, 540],
  [5760, 540],
  [6480, 540],
  [7200, 540],
  [7920, 540],
  [2520, 180],
  [8640, 180],
];

/** 個別記録の枠: (見出しの左, 上, 幅, 値の左, 値の幅)。見出しの色は種目で変わる */
const BOXES: [number, number, number, number, number][] = [
  [3240, 4200, 735, 3960, 795],
  [4890, 4200, 735, 5610, 735],
  [6450, 4200, 735, 7170, 735],
  [6450, 4500, 735, 7170, 735],
  [4890, 4500, 735, 5610, 735],
  [4890, 4800, 735, 5610, 735],
  [4890, 5100, 735, 5610, 735],
  [6450, 4800, 735, 7170, 735],
  [6450, 5100, 735, 7170, 735],
  [8010, 4200, 735, 8730, 825],
  [8010, 4500, 735, 8730, 825],
  [3240, 4500, 735, 3960, 795],
  [3240, 5100, 735, 3960, 795],
];

export function AllRireki() {
  const s = useScreen<AllRirekiView>();
  const ref = useFit(s?.look.zoom);
  const v = s?.body;
  useCloseKeys(closeWindow, ["Escape"]);
  return (
    <div ref={ref} class="screen sub allrireki" style={{ width: tw(9840), height: tw(5760) }}>
      {v && <Body v={v} />}
    </div>
  );
}

const top0 = (sel: number | null): ListSel => ({ sel, top: 0 });

function Body({ v }: { v: AllRirekiView }) {
  const [list, setList] = useState<ListSel>(top0(0));
  const [files, setFiles] = useState<ListSel>(top0(null));
  const [filters, setFilters] = useState<ListSel>(top0(v.filter));
  const [sorts, setSorts] = useState<ListSel>(top0(v.sort));
  /** 「?」で説明を出している */
  const [help, setHelp] = useState(false);
  /** フォーカスのあるリスト (1 = List1, 5 = List5, 2 = List2, 4 = List4) */
  const [focus, setFocus] = useState(0);

  // 開いたファイル・種目・並び順が変わったら一覧の先頭を選び直す (File1_Click / List2_Click / List4_Click)
  const key = `${v.title}|${v.list.length}`;
  useEffect(() => {
    setList(top0(0));
  }, [key]);

  const sel = list.sel != null ? v.rows[list.sel] : undefined;
  const line = sel?.[1];
  const no = sel?.[0] ?? 0;

  return (
    <div class="layer">
      {/* 見出し (Label1 / Label2) */}
      <div class="sunken" style={{ ...box(300, 300, 9255, 315), background: v.modeColor }} />
      {(
        [
          [345, "   No"],
          [975, "Mode"],
          [1875, "Time"],
          [2505, "Lvl"],
          [3000, "Lap1"],
          [3720, "Lap2"],
          [4440, "Lap3"],
          [5160, "Lap4"],
          [5880, "Lap5"],
          [6600, "Lap6"],
          [7320, "Lap7"],
          [8040, "Lap8"],
          [8580, "Mis"],
          [8985, "Ju"],
        ] as [number, string][]
      ).map(([x, s]) => (
        <Text l={x} t={360} cls="pg pre" pt={9} c="#fff">
          {s}
        </Text>
      ))}

      {/* List1。「?」(Command2_Click) は List1.Enabled = False にして説明に入れ替えるだけ (選んだ記録は覚えたまま) */}
      {help ? (
        <ListBox l={300} t={600} w={9255} h={2760} items={HELP} pt={9} st={top0(null)} set={() => {}} focused={false} disabled />
      ) : (
        <ListBox l={300} t={600} w={9255} h={2760} items={v.list} pt={9} st={list} set={setList} focused={focus === 1} onFocus={() => setFocus(1)} />
      )}

      {/* Average (Label12 / Label13 / Label14) */}
      <div class="sunken" style={{ ...box(300, 3350, 1320, 270), background: v.modeColor }} />
      <Text l={600} t={3390} pt={9} c="#fff">
        Average
      </Text>
      <div class="sunken white" style={box(1605, 3350, 7950, 270)} />
      {AVG_POS.map(([x, w], k) => (
        <Text l={x - 90} t={3390} w={w + 180} h={180} cls="g right pre clip" pt={9}>
          {v.avg && !help ? v.avg[k] : "   -  "}
        </Text>
      ))}

      {/* 日別履歴ファイル (Label5 / Command2 / List5) */}
      <Text l={300} t={3810} pt={9} c={DARK}>
        日別履歴ファイル
      </Text>
      <button
        class="btn"
        style={box(1680, 3780, 240, 240)}
        tabIndex={-1}
        onClick={() => {
          setHelp(true);
          if (focus === 1) setFocus(0);
        }}
      >
        ?
      </button>
      <ListBox
        l={300}
        t={4185}
        w={1635}
        h={1230}
        items={v.files}
        pt={9.75}
        st={{ ...files, sel: files.sel == null ? null : v.file }}
        set={setFiles}
        focused={focus === 5}
        onFocus={() => setFocus(5)}
        onChange={(i) => {
          setHelp(false);
          api.act("file", i);
        }}
      />

      {/* 種目 (List2) と並び順 (List4) */}
      <ListBox
        l={2085}
        t={3765}
        w={975}
        h={960}
        items={FILTERS}
        pt={9}
        st={filters}
        set={setFilters}
        focused={focus === 2}
        onFocus={() => setFocus(2)}
        onChange={(i) => {
          setHelp(false);
          api.act("filter", i);
        }}
      />
      <ListBox
        l={2085}
        t={4815}
        w={975}
        h={600}
        items={SORTS}
        pt={9}
        st={sorts}
        set={setSorts}
        focused={focus === 4}
        onFocus={() => setFocus(4)}
        onChange={(i) => {
          setHelp(false);
          api.act("sort", i);
        }}
      />

      {/* 個別記録 (Label6〜Label11) */}
      <div style={{ ...box(3240, 3765, 3600, 300), background: "#e0e0e0" }} />
      <div style={{ ...box(7020, 3765, 1200, 300), background: "#fff" }} />
      <div style={{ ...box(8340, 3765, 1200, 300), background: "#fff" }} />
      <Text l={3360} t={3825} w={3375} cls="g center" pt={9.75} c={DARK}>
        {`個別記録　Record No. ${no} / ${v.total}`}
      </Text>
      <Text l={7140} t={3825} w={945} cls="g center" pt={9.75}>
        {line?.date ?? "-"}
      </Text>
      <Text l={8520} t={3825} w={840} cls="g center" pt={9.75}>
        {line?.tod ?? "-"}
      </Text>
      {BOXES.map(([bx, y, bw, wx, ww]) => (
        <>
          <div class="sunken" style={{ ...box(bx, y, bw, 300), background: v.modeColor }} />
          <div class="sunken white" style={box(wx, y, ww, 300)} />
        </>
      ))}
      {(
        [
          [3405, 4245, "Time"],
          [3390, 4545, "Level"],
          [3405, 5145, "Rank"],
          [5070, 4245, "Lap1"],
          [5070, 4545, "Lap2"],
          [5070, 4845, "Lap3"],
          [5070, 5145, "Lap4"],
          [6630, 4245, "Lap5"],
          [6630, 4545, "Lap6"],
          [6630, 4845, "Lap7"],
          [6630, 5145, "Lap8"],
          [8190, 4245, "Miss"],
          [8130, 4545, "Stable"],
        ] as [number, number, string][]
      ).map(([x, y, s]) => (
        <Text l={x} t={y} pt={9} c="#fff">
          {s}
        </Text>
      ))}
      <Text l={3270} t={4890} pt={9} c={GRAY40}>
        記録達成時順位
      </Text>
      <Text l={4080 - 90} t={4260} w={570 + 180} h={180} cls="pg right pre clip" pt={9}>
        {line?.time ?? "-"}
      </Text>
      {Array.from({ length: 8 }, (_, k) => (
        <Text l={(k < 4 ? 5640 : 7215) - 90} t={4260 + 300 * (k % 4)} w={570 + 180} h={180} cls="pg right pre clip" pt={9}>
          {line?.laps[k] ?? "-  "}
        </Text>
      ))}
      {/* Label11 は AutoSize (文字に合わせて広がるので切れない) */}
      <Text l={4470} t={4560} w={180} cls="g right pre" pt={9}>
        {line?.lv ?? "-"}
      </Text>
      <Text l={4470} t={5160} w={180} cls="pg right pre" pt={9}>
        {line?.ju ?? ""}
      </Text>
      <Text l={9240} t={4260} w={180} cls="pg right pre" pt={9}>
        {line?.miss ?? ""}
      </Text>
      <Text l={8880} t={4560} w={570} cls="pg right pre" pt={9}>
        {line?.stable ?? ""}
      </Text>

      <button class="btn" style={box(8610, 5040, 945, 375)} tabIndex={-1} onClick={closeWindow}>
        OK
      </button>
    </div>
  );
}
