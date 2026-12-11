// ローマ字表示設定 (frmSetting: クライアント 9840×5715 twips)。配置は原版の forms.txt のまま。
// 選べるカナ (ジ・フ・ン・シャ行・カクコ・チャ行・ウォ) の表記と大文字 / 小文字。保存は twelljr-app views::act ("ok")
// 選べない 28 カナの枠は、既定の表記だけを紺で選んだまま出す (ほかは使えない)

import { box, tw } from "../../main/logic";
import { Frame, Text, useFit, useScreen } from "../common";
import { Choice, OkCancel, useDraft } from "./parts";
import { fg } from "../../skins/ink";

interface RomajiPrefs {
  ji: boolean;
  fu: boolean;
  sha: boolean;
  who: number;
  xn: boolean;
  ca: boolean;
  cha: number;
}

interface RomajiView {
  title: string;
  romaji: RomajiPrefs;
  upper: boolean;
}

/** 枠: 位置・大きさ・見出し・表記 (上から 330, 600, 870)・各表記の幅 */
interface Box {
  l: number;
  t: number;
  w: number;
  h: number;
  cap: string;
  opts: string[];
  ow: number;
}

/** 選べない枠と、選んだままの表記 */
const FIXED: [Box, number][] = [
  [{ l: 255, t: 540, w: 1170, h: 1005, cap: "シ", opts: ["SI", "SHI"], ow: 855 }, 0],
  [{ l: 2805, t: 540, w: 1170, h: 1005, cap: "チ", opts: ["TI", "CHI"], ow: 855 }, 0],
  [{ l: 4080, t: 540, w: 1170, h: 1005, cap: "ツ", opts: ["TU", "TSU"], ow: 855 }, 0],
  [{ l: 5355, t: 1740, w: 1755, h: 1005, cap: "ウィ ウェ", opts: ["WHI WHE", "WI  WE"], ow: 1350 }, 1],
  [{ l: 7210, t: 1740, w: 1755, h: 1005, cap: "ファ フォ", opts: ["FWA FWO", "FA  FO"], ow: 1350 }, 1],
  [{ l: 255, t: 2940, w: 2940, h: 1275, cap: "ジャ ジュ ジェ ジョ", opts: ["ZYA ZYU ZYE ZYO", "JA  JU  JE  JO", "JYA JYU JYE JYO"], ow: 2535 }, 1],
  [{ l: 6345, t: 2940, w: 1770, h: 1275, cap: "フィ フェ", opts: ["FWI FWE", "FI  FE", "FYI FYE"], ow: 1335 }, 1],
];

type Key = "ji" | "fu" | "xn" | "sha" | "ca" | "cha" | "who";

/** 選べる枠 (見出しは赤) と、設定のどの項目か */
const PICK: [Box, Key][] = [
  [{ l: 1530, t: 540, w: 1170, h: 1005, cap: "ジ", opts: ["ZI", "JI"], ow: 855 }, "ji"],
  [{ l: 5355, t: 540, w: 1170, h: 1005, cap: "フ", opts: ["HU", "FU"], ow: 855 }, "fu"],
  [{ l: 6630, t: 540, w: 1170, h: 1005, cap: "ン", opts: ["NN", "XN"], ow: 855 }, "xn"],
  [{ l: 255, t: 1740, w: 2940, h: 1005, cap: "シャ シュ シェ ショ", opts: ["SYA SYU SYE SYO", "SHA SHU SHE SHO"], ow: 2535 }, "sha"],
  [{ l: 3300, t: 1740, w: 1950, h: 1005, cap: "カ ク コ", opts: ["KA KU KO", "CA CU CO"], ow: 1590 }, "ca"],
  [{ l: 3300, t: 2940, w: 2940, h: 1275, cap: "チャ チュ チェ チョ", opts: ["TYA TYU TYE TYO", "CHA CHU CHE CHO", "CYA CYU CYE CYO"], ow: 2500 }, "cha"],
  [{ l: 8220, t: 2940, w: 1320, h: 1275, cap: "ウォ", opts: ["WHO", "ULO", "UXO"], ow: 855 }, "who"],
];

const RED = "#c00000";
const NAVY = "#000080";
/** 表記の書体: ＭＳ ゴシック 11.25pt 太字 */
const OPT = { fontSize: "11.25pt", fontWeight: 700, whiteSpace: "pre" } as const;

/** 表記の縦位置 (シャ行の SYA だけ 360) */
const optTop = (b: Box, i: number) => (b.cap.startsWith("シャ") && i === 0 ? 360 : 330 + 270 * i);

export function Romaji() {
  const s = useScreen<RomajiView>();
  const ref = useFit(s?.look.zoom);
  const v = s?.body;
  const { draft, setDraft, submit } = useDraft(v ? { romaji: v.romaji, upper: v.upper } : undefined);
  const caseOf = (t: string) => (draft?.upper ? t : t.toLowerCase());
  const get = (k: Key) => Number(draft?.romaji[k] ?? 0);
  const set = (k: Key, i: number) => {
    if (!draft) return;
    const cur = draft.romaji[k];
    setDraft({ ...draft, romaji: { ...draft.romaji, [k]: typeof cur === "boolean" ? i === 1 : i } });
  };
  const frame = (b: Box, selectable: boolean, body: (i: number) => { checked: boolean; disabled?: boolean; c?: string; on?: () => void }) => (
    <Frame l={b.l} t={b.t} w={b.w} h={b.h} caption={b.cap} capColor={selectable ? RED : "#000"} capCls="g" capPt={12}>
      {b.opts.map((o, i) => {
        const x = body(i);
        return (
          <Choice l={240} t={optTop(b, i)} w={b.ow} h={225} type="radio" cls="g" style={{ ...OPT, color: fg(x.c) }} checked={x.checked} disabled={x.disabled} onChange={() => x.on?.()}>
            {caseOf(o)}
          </Choice>
        );
      })}
    </Frame>
  );
  return (
    <div ref={ref} class="screen sub form" style={{ width: tw(9840), height: tw(5715) }}>
      {draft && (
        <>
          <Text l={360} t={240} cls="g" pt={9} c="#0000c0" style={{ fontWeight: 700 }}>
            下に掲げるカナ（28個）は、表示されるローマ字に係わりなく、いずれの入力も可能です。
          </Text>
          {FIXED.map(([b, on]) => frame(b, false, (i) => ({ checked: i === on, disabled: i !== on, c: i === on ? NAVY : undefined })))}
          {PICK.map(([b, k]) => frame(b, true, (i) => ({ checked: get(k) === i, on: () => set(k, i) })))}
          {/* Shape1 の太枠の中に 大文字 / 小文字 */}
          <div class="shape-box" style={box(8055, 660, 1470, 870)} />
          {["大文字", "小文字"].map((l, i) => (
            <Choice l={8280} t={840 + 265 * i} w={1005} h={300} type="radio" cls="g" style={{ fontSize: "9.75pt", fontWeight: 700 }} checked={draft.upper === (i === 0)} onChange={() => setDraft({ ...draft, upper: i === 0 })}>
              {l}
            </Choice>
          ))}
          <Text l={240} t={4440} w={9315} h={465} cls="g wrap" pt={9} c={RED}>
            「ジ」「フ」「ン」「シャシュシェショ」「カクコ」「チャチュチェチョ」「ウォ」については表示する文字を選択してください。
          </Text>
          <Text l={1920} t={4635} w={4185} h={225} cls="g" pt={9} c={NAVY}>
            その他のカナの表示は青色のローマ字に固定です。
          </Text>
          <Text l={300} t={4980} w={6825} h={420} cls="g wrap" pt={9}>
            「ン」に関しては、続く文字が 子音の N と Y の時および母音の時に NN (XN)、通常は N で表示されます。小さいカナは「ウォ」の「ォ」以外単独では打ちません。
          </Text>
          <OkCancel ok={[7350, 5040]} cancel={[8550, 5040]} onOk={() => submit(draft, (d) => d)} />
        </>
      )}
    </div>
  );
}
