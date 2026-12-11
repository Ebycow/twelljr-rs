// 補足データ「For Heavy User」(frmHeavy: クライアント 9840×5760 twips、記録詳細の F6)。配置は原版の forms.txt のまま。
// 左側は記録詳細の記録、「データ取得」で全完走記録と比べる。計算は core の heavy (Left / Got)、状態は twelljr-app の Core.heavy
// キー: 1〜9 = 右側を N 位に、0 = 上位 99 の平均。Enter・Space はデータ取得 (取得後は閉じる)、Esc で閉じる

import { useEffect, useRef } from "preact/hooks";
import { api } from "../api";
import { box, tw } from "../main/logic";
import { closeWindow, fontClass, Text, TipLayer, useFit, useScreen, useShrink } from "./common";
import { bg, fg } from "../skins/ink";

type Font = "gothic" | "pgothic";
type Hi = "red" | "blue" | null;

interface Cells {
  time: string;
  lv: string;
  font: Font;
  speed: string;
}

interface Right {
  c: Cells;
  jun: string;
  red: boolean;
  mark: string | null;
}

interface Got {
  pa: string[];
  ja: string[];
  pb: string[];
  jb: string[];
  paC: Hi[];
  jaC: Hi[];
  pbC: Hi[];
  jbC: Hi[];
  right: Right[];
  rekidai: (string | null)[];
  caption: string;
  total: number;
}

interface HeavyView {
  title: string;
  left: { rows: Cells[]; wo: [string, string] };
  got: Got | null;
}

/** 行の縦位置 (0 = 全, 1〜8 = ラップ, 9・10 = 参) */
const YS = [3360, 600, 930, 1260, 1590, 1920, 2250, 2580, 2910, 3840, 4080];
const HEAD: [number, string][] = [
  [240, "行"],
  [840, "Time"],
  [1590, "Lv"],
  [2160, "Speed"],
  [3150, "％(a)"],
  [3855, "順(a)"],
  [4650, "％(b)"],
  [5355, "順(b)"],
  [7800, "Speed"],
  [8640, "順"],
];
const RED = "#ff0000";
const BLUE = "#0000ff";
const hi = (h: Hi) => (h === "red" ? RED : h === "blue" ? BLUE : undefined);

/** BorderStyle = 1・Appearance = 0 のラベル (1px の平らな枠・白地)。入りきらない文字は縮める (useShrink) */
function Flat(props: { l: number; t: number; w: number; cls?: string; c?: string; align?: "left" | "right" | "center"; v?: string }) {
  const align = props.align ?? "right";
  return (
    <div class="flat clip" style={box(props.l, props.t, props.w, 210)}>
      <span class={`${props.cls ?? "pg"} ${align} fit`} style={{ color: fg(props.c), justifyContent: align === "center" ? "center" : align === "right" ? "flex-end" : "flex-start", whiteSpace: "pre" }}>
        <span>{props.v ?? ""}</span>
      </span>
    </div>
  );
}

export function Heavy() {
  const s = useScreen<HeavyView>();
  const ref = useFit(s?.look.zoom);
  // Speed の "2000.00" は元の ＭＳ Ｐゴシックで枠いっぱい。幅の広い書体では 75% まで縮める
  useShrink(ref, 0.75);
  const v = s?.body;
  const fetched = !!v?.got;
  const fetch = () => api.act("fetch");

  const state = useRef({ fetched });
  state.current = { fetched };
  useEffect(() => {
    const h = (e: KeyboardEvent) => {
      const k = e.key;
      if (k === " ") e.preventDefault();
      if (e.repeat) return;
      // Command1 (TabIndex 0) にフォーカス。取得後は使えなくなり、フォーカスは閉じるへ移る
      if (k === "Enter" || k === " ") {
        if (state.current.fetched) closeWindow();
        else fetch();
      } else if (k === "Escape") closeWindow();
      else if (/^[0-9]$/.test(k) && state.current.fetched) api.act("compare", k === "0" ? 99 : Number(k) - 1);
    };
    window.addEventListener("keydown", h);
    return () => window.removeEventListener("keydown", h);
  }, []);

  return (
    <div ref={ref} class="screen sub form" style={{ width: tw(9840), height: tw(5760) }}>
      {v && (
        <>
          <div class="sunken face" style={box(300, 300, 9255, 4575)}>
            {HEAD.map(([x, t]) => (
              <Text l={x} t={240} pt={9}>
                {t}
              </Text>
            ))}
            <Text l={6360} t={240} cls="g" pt={9}>
              <span data-tip="Press Number">{v.got?.caption ?? "Best Record"}</span>
            </Text>
            <div class="gline" style={box(240, 3690, 8670, 15)} />
            {/* 行の見出し (lblLap) */}
            {YS.map((y, i) => (
              <Text l={i === 0 || i >= 9 ? 240 : 270} t={y + 15} pt={9}>
                {i === 0 ? "全" : i === 9 ? "参" : i === 10 ? "" : String(i)}
              </Text>
            ))}
            <Text l={4545} t={3855} pt={9}>
              {v.left.wo[0]}
            </Text>
            <Text l={4545} t={4095} pt={9}>
              {v.left.wo[1]}
            </Text>
            <Text l={5880} t={3855} pt={9}>
              参
            </Text>
            {/* 左側: いまの記録 */}
            {YS.map((y, i) => {
              const c = v.left.rows[i];
              return (
                <>
                  <Flat l={690} t={y} w={630} v={c.time} />
                  <Flat l={1545} t={y} w={300} v={c.lv} cls={fontClass(c.font)} align="center" />
                  <Flat l={2070} t={y} w={630} v={c.speed} />
                </>
              );
            })}
            {/* ％・順 (0・9・10 行は ％(a)・順(a) の位置に ％(b)・順(b)) */}
            {YS.map((y, i) => {
              const g = v.got;
              const cell = (l: number, w: number, s?: string, h?: Hi) => <Flat l={l} t={y} w={w} cls="g" v={s} c={hi(h ?? null)} />;
              if (i === 0 || i >= 9) return <>{[cell(3015, 600, g?.pb[i], g?.pbC[i]), cell(3810, 450, g?.jb[i], g?.jbC[i])]}</>;
              return <>{[cell(3015, 600, g?.pa[i], g?.paC[i]), cell(3810, 450, g?.ja[i], g?.jaC[i]), cell(4515, 600, g?.pb[i], g?.pbC[i]), cell(5310, 450, g?.jb[i], g?.jbC[i])]}</>;
            })}
            {/* 右側: 比べる記録 (0 行は元から赤字) */}
            {YS.map((y, i) => {
              const r = v.got?.right[i];
              const c = i === 0 || r?.red ? RED : undefined;
              return (
                <>
                  <Flat l={6330} t={y} w={630} v={r?.c.time} c={c} />
                  <Flat l={7185} t={y} w={300} v={r?.c.lv} cls={r?.c.lv ? fontClass(r.c.font) : "g"} align="center" c={c} />
                  <Flat l={7710} t={y} w={630} v={r?.c.speed} c={c} />
                  {i <= 8 && (r?.mark ? <Flat l={8550} t={y} w={345} cls="g" align="left" v={r.mark} c={c} /> : <Flat l={8550} t={y} w={345} cls="g" v={r?.jun} c={c} />)}
                </>
              );
            })}
            {/* lblRekidai: 全の 1 位の平均より速いラップに "+"、なければ最速ラップに "*" */}
            {v.got?.rekidai.map((m, k) =>
              k > 0 && m ? (
                <Text l={2760} t={YS[k] + 15} w={90} cls="pg right" pt={9}>
                  {m}
                </Text>
              ) : null,
            )}
          </div>
          {/* 下段: データ取得・進み具合 (Shape1 が 21 マス)・打切り N 回・閉じる */}
          <button class="btn" style={box(330, 5040, 1215, 375)} tabIndex={-1} disabled={fetched} onClick={fetch}>
            データ取得
          </button>
          {Array.from({ length: 21 }, (_, i) => (
            <div class="heavy-bar" style={{ ...box(1800 + 120 * i, 5100, 105, 255), background: fetched ? fg("#0000c0") : bg("#fff") }} />
          ))}
          <Text l={4920} t={5130} pt={9}>
            打切り
          </Text>
          <div class="sunken white" style={box(5520, 5100, 615, 255)}>
            <span class="pg right" style={{ fontSize: "9pt" }}>
              {v.got ? String(v.got.total) : ""}
            </span>
          </div>
          <Text l={6240} t={5130} pt={9}>
            回
          </Text>
          <button class="btn" style={box(8700, 5040, 825, 375)} tabIndex={-1} onClick={closeWindow}>
            閉じる
          </button>
          <TipLayer />
        </>
      )}
    </div>
  );
}
