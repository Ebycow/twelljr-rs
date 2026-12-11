// 苦手語句練習 (frmNigate: クライアント 9840×5715 twips)。配置は原版の forms.txt のまま。
// 進行は twelljr-app の nigate.rs (Core.nigate)。この画面は打鍵の時刻 (スタートからの ms) を測って送り、
// かなの枠 (Picture1) が制限時間で落ちる様子を描く。時間切れは Core が打鍵と tick の時刻で決める
//
// キー: 打っている間は文字・BackSpace を送る。Space / Enter はフォーカスのあるボタン (スタート・リトライ・ｷｬﾝｾﾙ)、
// Esc は今の語をやり直し、F1 / F2 はひとつ上 / 下の語

import { useEffect, useRef, useState } from "preact/hooks";
import { api } from "../api";
import { box, tw } from "../main/logic";
import { closeWindow, Frame, Text, TipLayer, useFit, useScreen } from "./common";
import { ListBox, type ListSel } from "./history/parts";
import { bg, fg } from "../skins/ink";

interface NigateView {
  title: string;
  modeColor: string;
  items: string[];
  count: number;
  cur: number;
  label1: string;
  now: string;
  moku: string;
  miss: string;
  limit: string;
  limitSecs: number;
  samples: string;
  comment: string;
  commentRed: boolean;
  startOn: boolean;
  retryOn: boolean;
  focus: "cancel" | "start" | "retry";
  selected: boolean;
  running: boolean;
  top: number;
  kana: string[];
  romaji: string;
  curMissed: boolean;
  top10: string[];
}

const NAVY = "#000080";
const MAROON = "#800000";
const RED = "#ff0000";
/** Label1 (&H00400000)・Label17 (&H00404040)・ローマ字の区切り "_" (14737632) */
const DARK_NAVY = "#000040";
const DARK_GRAY = "#404040";
const SEP_GRAY = "#e0e0e0";
/** fraRen (苦手語句練習の枠) の位置 */
const FX = 3240;
const FY = 720;
/** List2 の見える行数 (高さ 4350 twips、ＭＳ ゴシック 9.75pt) */
const LIST_ROWS = 22;

/** Picture1 の Top (制限時間で 360 から 2520 落ちる) */
const fallTop = (ms: number, limit: number) => (ms / 1000 / limit) * 2520 + 360;

export function Nigate() {
  const s = useScreen<NigateView>();
  const ref = useFit(s?.look.zoom);
  const v = s?.body;
  const [list, setList] = useState<ListSel>({ sel: null, top: 0 });
  /** スタートした時刻 (performance.now)。打っている間だけ */
  const t0 = useRef<number | null>(null);
  /** 画面側の「打っている」。スタートを送ってから、Core が止まったと返すまで */
  const [live, setLive] = useState(false);
  const acked = useRef(false);
  const timedOut = useRef(false);
  const [, frame] = useState(0);

  // Core への呼び出しは押した順に
  const queue = useRef<Promise<unknown>>(Promise.resolve());
  const send = (what: string, arg?: unknown) => {
    const p = queue.current.then(() => api.act(what, arg));
    queue.current = p.catch((e) => console.error(e));
    return p;
  };

  // 語の一覧が変わったら (克服・開き直し) 選んでいない状態に戻す
  const itemsKey = v?.items.join("\n");
  useEffect(() => setList({ sel: null, top: 0 }), [itemsKey]);
  // Core が止まった (克服・時間切れ・選び直し) ら打つのをやめる
  useEffect(() => {
    if (v && !v.running && acked.current) {
      setLive(false);
      t0.current = null;
    }
  }, [v]);
  // 落ちる様子を描く。線を越えたら時刻を送って時間切れにしてもらう
  useEffect(() => {
    if (!live) return;
    let id = 0;
    const loop = () => {
      const st = t0.current;
      const lim = view.current?.limitSecs ?? 0;
      if (st != null && lim > 0 && !timedOut.current && fallTop(performance.now() - st, lim) > 2865) {
        timedOut.current = true;
        send("tick", Math.round(performance.now() - st));
      }
      frame((n) => n + 1);
      id = requestAnimationFrame(loop);
    };
    id = requestAnimationFrame(loop);
    return () => cancelAnimationFrame(id);
  }, [live]);

  const view = useRef(v);
  view.current = v;
  const liveRef = useRef(live);
  liveRef.current = live;

  /** 行を選ぶ (List2_Click)。見えないところなら見える位置までずらす */
  const select = (i: number) => {
    const cur = view.current;
    if (!cur || i < 0 || i >= cur.items.length) return;
    setList((l) => ({ sel: i, top: i < l.top ? i : i >= l.top + LIST_ROWS ? i + 1 - LIST_ROWS : l.top }));
    setLive(false);
    t0.current = null;
    send("select", i);
  };
  const start = (at: number) => {
    const cur = view.current;
    if (!cur?.startOn || liveRef.current) return;
    t0.current = at;
    acked.current = false;
    timedOut.current = false;
    setLive(true);
    send("start").then(() => (acked.current = true));
  };
  const retry = () => {
    setLive(false);
    t0.current = null;
    send("retry");
  };

  useEffect(() => {
    const h = (e: KeyboardEvent) => {
      const cur = view.current;
      if (!cur || e.isComposing) return;
      const k = e.key;
      const plain = !e.ctrlKey && !e.metaKey && !e.altKey;
      if (k === " " || k === "Backspace" || /^F\d+$/.test(k)) e.preventDefault();
      // 打っている間の文字・BackSpace (Form_KeyPress)
      if (liveRef.current && t0.current != null) {
        // timeStamp が performance.now() の時計でない古い WebView なら、今の時刻を使う
        const at = Math.abs(e.timeStamp - performance.now()) < 60_000 ? e.timeStamp : performance.now();
        const ms = Math.max(0, Math.round(at - t0.current));
        if (plain && k.length === 1) {
          e.preventDefault();
          send("key", { ch: k, ms });
          return;
        }
        if (k === "Backspace") {
          send("key", { ch: null, ms });
          return;
        }
      }
      const n = cur.items.length;
      if (k === "Escape" && n > 0) select(cur.cur);
      else if (k === "F1" && n > 0) select(Math.max(cur.cur - 1, 0));
      else if (k === "F2" && cur.cur + 1 < n) select(cur.cur + 1);
      else if (liveRef.current) return;
      // スタートの上のスペース。ｷｬﾝｾﾙ・リトライの上のスペースは捨てる (Command2/3 の KeyPress)
      else if (k === " " && cur.focus === "start") start(performance.now());
      else if (k === "Enter" && !e.repeat) {
        if (cur.focus === "start") start(performance.now());
        else if (cur.focus === "retry" && cur.retryOn) retry();
        else if (cur.focus === "cancel") closeWindow();
      }
    };
    window.addEventListener("keydown", h);
    return () => window.removeEventListener("keydown", h);
  }, []);

  const W = { width: tw(9840), height: tw(5715) };
  if (!v) return <div ref={ref} class="screen sub form" style={W} />;

  const top = live && t0.current != null && v.limitSecs > 0 ? Math.min(fallTop(performance.now() - t0.current, v.limitSecs), 2880) : v.top;
  const focusCls = (f: NigateView["focus"]) => (v.focus === f && !live ? "btn default" : "btn");
  const sunken = (l: number, t: number, w: number, h: number, white: boolean) => <div class={`sunken ${white ? "white" : "face"}`} style={box(l, t, w, h)} />;

  return (
    <div ref={ref} class="screen sub form" style={W}>
      {/* Frame2 苦手語句リスト (枠の上ではツールチップ) */}
      <div data-tip="[Esc]でやり直し、[F1]でひとつ上を選択、[F2]でひとつ下を選択できます。" style={box(240, 270, 2775, 5175)} />
      <Frame l={240} t={270} w={2775} h={5175} caption="苦手語句リスト" capColor="#000" />
      <Text l={840} t={570} pt={9} c={NAVY}>
        {"< 苦手順 (最大100個) >"}
      </Text>
      <ListBox l={480} t={810} w={2295} h={4350} items={v.items} cls="g" pt={9.75} st={list} set={setList} focused={false} onChange={select} />

      <Text l={3300} t={315} pt={9} c={DARK_NAVY}>
        {v.label1}
      </Text>

      {/* fraRen 苦手語句練習 */}
      <Frame l={FX} t={FY} w={3375} h={4095} caption="苦手語句練習" capColor="#000">
        {/* Label17 と Line1 (落ちてくる枠の下に隠れる) */}
        <Text l={1890} t={3000} pt={9} c={DARK_GRAY}>
          Time Limit Line
        </Text>
        <div class="bline" style={{ ...box(255, 3270, 2865, 15), background: "var(--ink)" }} />
        {/* Picture1 (かな 10 個。"_" は地の色で見えない) */}
        <div class="sunken white" style={box(240, top, 2880, 375)}>
          {v.kana.map((k, i) => (
            <div class="pg" style={{ left: tw(90 + 270 * i), top: "3px", fontSize: "12pt", lineHeight: 1, color: i === 0 && v.curMissed ? fg(RED) : k === "_" ? "var(--face)" : "var(--ink)" }}>
              {k}
            </div>
          ))}
        </div>
        {/* Picture2 (ローマ字 16 字) */}
        <div style={{ ...box(240, 3480, 2895, 375), background: v.selected ? "var(--face)" : fg(v.modeColor), border: "1px solid var(--ink)" }}>
          {[...v.romaji].map((ch, i) => (
            <div class="g romaji" style={{ left: tw(120 + 165 * i), top: "3px", lineHeight: 1, color: i === 0 && v.curMissed ? fg(RED) : ch === "_" ? bg(SEP_GRAY) : fg(v.modeColor) }}>
              {ch}
            </div>
          ))}
        </div>
      </Frame>

      {/* 右上: スピード */}
      {sunken(6840, 315, 1320, 375, false)}
      {sunken(8160, 315, 1380, 375, true)}
      {sunken(6840, 720, 1320, 375, false)}
      {sunken(8160, 720, 1380, 375, true)}
      {sunken(6840, 1080, 1320, 375, false)}
      {sunken(8160, 1080, 1380, 375, true)}
      <Text l={7020} t={420} pt={9} c={NAVY}>
        目標スピード
      </Text>
      <Text l={7020} t={825} pt={9} c={NAVY}>
        今のスピード
      </Text>
      <Text l={7050} t={1185} pt={9} c={MAROON}>
        タイム ロス
      </Text>
      {(
        [
          [390, v.now],
          [795, v.moku],
          [1155, v.miss],
        ] as [number, string][]
      ).map(([y, t]) => (
        <Text l={8370} t={y} w={525} h={225} cls="pg right pre" pt={11.25}>
          {t}
        </Text>
      ))}
      {[420, 825, 1185].map((y) => (
        <Text l={8970} t={y} pt={9}>
          秒/打
        </Text>
      ))}
      <Text l={8160} t={1635} pt={9} c={NAVY}>
        サンプル数
      </Text>
      <div class="sunken white" style={box(9135, 1560, 405, 300)}>
        <span class="pg right pre" style={{ fontSize: "11.25pt" }}>
          {v.samples}
        </span>
      </div>
      <Text l={6870} t={1980} w={2775} h={570} cls="g wrap" pt={9} style={{ lineHeight: 1.25 }}>
        選択した苦手語句10個を制限時間内に打ち終わると、その語句は苦手リストから削除されます。
      </Text>
      <Text l={7620} t={2700} pt={9} c={NAVY}>
        苦手語句総数
      </Text>
      <div class="sunken white" style={box(8865, 2625, 675, 300)}>
        <span class="pg right" style={{ fontSize: "11.25pt" }}>
          {String(v.count)}
        </span>
      </div>

      {/* Frame4 コメント */}
      <Frame l={6840} t={3000} w={2730} h={615} caption="コメント" capColor="#000">
        <Text l={210} t={285} pt={9} c={v.commentRed ? RED : "#000"}>
          {v.comment}
        </Text>
      </Frame>
      {/* Frame3 注意すべきローマ字 */}
      <Frame l={6840} t={3765} w={2730} h={1050} caption="注意すべきローマ字" capColor="#000">
        {v.top10.map((r, i) => (
          <Text l={195 + 480 * (i % 5)} t={i < 5 ? 300 : 645} w={420} h={225} cls="g center" pt={11.25} c={MAROON}>
            {r}
          </Text>
        ))}
      </Frame>

      {/* 下段 */}
      <button class={focusCls("start")} style={box(3240, 5055, 975, 375)} tabIndex={-1} disabled={!v.startOn || live} onClick={() => start(performance.now())}>
        スタート
      </button>
      {sunken(4440, 5055, 945, 375, false)}
      <Text l={4560} t={5160} pt={9} c={NAVY}>
        制限時間
      </Text>
      {sunken(5385, 5055, 1215, 375, true)}
      <Text l={5535} t={5130} pt={11.25}>
        {v.limit}
      </Text>
      <Text l={6330} t={5160} pt={9.75}>
        秒
      </Text>
      <button class={focusCls("retry")} style={box(6840, 5055, 975, 375)} tabIndex={-1} disabled={!v.retryOn} onClick={retry}>
        リトライ
      </button>
      <button class={focusCls("cancel")} style={box(8550, 5055, 975, 375)} tabIndex={-1} onClick={closeWindow}>
        ｷｬﾝｾﾙ
      </button>
      <TipLayer />
    </div>
  );
}
