// 記録詳細 (FormD: クライアント 9840×5715 twips)。集計は twelljr-core の detail::Data、配置は egui 版 detail.rs と同じ。
//
// キー操作は Form_KeyDown (FormEvent15): R = リプレイ, F1 = 表示切替, F3 = 平均の単位, F4 = 安定度,
// F5 = 100 位より下の順位を全完走記録から数える (proc_52B86C), F6 = 補足データ, F7 = 予想タイム切替。
// F8 = 右上の枠を e-typing 換算 (スコア・レベル・WPM・正確率) に切り替える (移植版だけ。etyping.ts)。
// Enter / Space で閉じる (FormD には Cancel ボタンも KeyCode 27 の処理もないので Esc では閉じない)。
// 語句やローマ字のクリックによる強調は GW / BW / lblMojinarabi_MouseDown、
// トップ/ワーストスピードの 20 打は lblRekidaiT/W・Label22/23、マウスが外れたら戻すのは Frame*_DragOver (MouseMove)。

import { useEffect, useRef, useState } from "preact/hooks";
import { api, type DeepRank, type DetailData, type DetailView } from "../../api";
import { box, LEN, tw } from "../../main/logic";
import { closeWindow, Frame, localXY, level, levelClass, Num, TipLayer, useFit, useScreen, vbFixed, WLine } from "../common";
import { Graph } from "./Graph";
import { Meter } from "./Meter";
import { etyping } from "./etyping";
import { fg as ink } from "../../skins/ink";

/** 文字の強調: pick = 黄色 (語句・遅いローマ字), white = 白 (20 打・グラフの位置) */
export type Mark = { kind: "none" } | { kind: "pick"; idx: Set<number> } | { kind: "white"; idx: Set<number> };
const NO_MARK: Mark = { kind: "none" };

/** リプレイの進み具合: 打った文字数と経過 ms */
export type ReplayAt = { n: number; e: number } | null;

export function Detail() {
  const s = useScreen<DetailView>();
  const ref = useFit(s?.look.zoom);
  const v = s?.body;
  return (
    <div ref={ref} class="screen sub detail" style={{ width: tw(9840), height: tw(5715) }}>
      {v && (v.data ? <Body v={v} d={v.data} /> : <Empty />)}
      <TipLayer />
    </div>
  );
}

/** まだ記録がない (移植版だけ。Esc でも閉じる) */
function Empty() {
  useEffect(() => {
    const h = (e: KeyboardEvent) => {
      if (e.key === "Enter" || e.key === "Escape") closeWindow();
    };
    window.addEventListener("keydown", h);
    return () => window.removeEventListener("keydown", h);
  }, []);
  return (
    <>
      <div class="pg" style={{ ...box(360, 240, 8000, 300), fontSize: "9pt" }}>
        まだ記録がありません。
      </div>
      <button class="btn default" style={box(8700, 5040, 825, 375)} tabIndex={-1} onClick={closeWindow}>
        OK
      </button>
    </>
  );
}

/** 位置 i の文字が属する語・音の位置をすべて */
const where = (arr: number[], k: number) => new Set(arr.flatMap((x, i) => (x === k ? [i] : [])));

function Body({ v, d }: { v: DetailView; d: DetailData }) {
  const [mark, setMark] = useState<Mark>(NO_MARK);
  const [cursor, setCursor] = useState<number | null>(null);
  const [replay, setReplay] = useState<number | null>(null);
  const [at, setAt] = useState<ReplayAt>(null);
  const [ended, setEnded] = useState(false);
  const [f7, setF7] = useState(0);
  const [deep, setDeep] = useState<DeepRank | null>(null);
  // F8: e-typing 換算。記録が替わってもそのまま
  const [et, setEt] = useState(false);

  // 記録が替わったら表示の状態を戻す
  const key = `${v.title}|${d.time}|${d.misses}|${d.total_loss}`;
  useEffect(() => {
    setMark(NO_MARK);
    setCursor(null);
    setReplay(null);
    setAt(null);
    setEnded(false);
    setF7(0);
    setDeep(null);
  }, [key]);

  // リプレイ (Timer2)
  useEffect(() => {
    if (replay == null) return;
    let id = 0;
    const loop = () => {
      const e = performance.now() - replay;
      if (e > d.cum[LEN - 1]) {
        setReplay(null);
        setAt(null);
        setEnded(true);
        return;
      }
      let n = 0;
      while (n < LEN && d.cum[n] < e) n++;
      setAt({ n, e });
      id = requestAnimationFrame(loop);
    };
    id = requestAnimationFrame(loop);
    return () => cancelAnimationFrame(id);
  }, [replay, d]);
  const replaying = replay != null;

  const toggleReplay = () => {
    if (replaying) {
      // キャンセル (proc_51818C の後半)
      setReplay(null);
      setAt(null);
      setEnded(false);
    } else {
      setReplay(performance.now());
      setAt({ n: 0, e: 0 });
      setMark(NO_MARK);
      setCursor(null);
    }
  };

  // キー (Form_KeyDown)
  const st = { replaying, deep, f7, et, v, d };
  const stRef = useRef(st);
  stRef.current = st;
  useEffect(() => {
    const h = (e: KeyboardEvent) => {
      const { replaying, deep, f7, et, v, d } = stRef.current;
      const k = e.key;
      if (/^F\d+$/.test(k) || k === " ") e.preventDefault();
      if (e.repeat && (k === "Enter" || k === " ")) return;
      if (k === "r" || k === "R") toggleReplayRef.current();
      else if (k === "F1") api.detailToggle("view");
      else if (k === "F3") api.detailToggle("perKey");
      else if (k === "F4") api.detailToggle("stability");
      // F5: リプレイ中でなく、順位が「- 位」のときだけ (外部リプレイは手元の記録と比べないので F5 / F6 は効かない)
      else if (k === "F5" && !replaying && !v.external && d.rank == null && deep == null) api.detailDeepRank().then(setDeep);
      else if (k === "F6" && !replaying && v.canHeavy) api.detailHeavy();
      else if (k === "F7" && !replaying) {
        setF7((f7 + 1) % 3);
        setEnded(false);
      } else if (k === "F8") setEt(!et);
      else if (k === "Enter" || k === " ") closeWindow();
    };
    window.addEventListener("keydown", h);
    return () => window.removeEventListener("keydown", h);
  }, []);
  const toggleReplayRef = useRef(toggleReplay);
  toggleReplayRef.current = toggleReplay;

  // 強調の操作 (リプレイ中は受けない)
  const pick = (idx: Set<number>) => !replaying && setMark({ kind: "pick", idx });
  const clickChar = (i: number) => {
    if (replaying) return;
    // proc_50F54C で戻してから、19 打目以降ならグラフのカーソルを出す
    if (i < 19) {
      setMark(NO_MARK);
      setCursor(null);
    } else {
      setMark({ kind: "white", idx: new Set([i]) });
      setCursor(i);
    }
  };
  const clickSpeed = (top: boolean) => {
    if (replaying) return;
    const a = top ? d.top_at : d.worst_at;
    const idx = new Set(mark.kind === "white" ? mark.idx : []);
    for (let i = a; i < a + 20; i++) idx.add(i);
    setMark({ kind: "white", idx });
    setCursor(a + 19);
  };
  const hover = (i: number | null) => {
    setCursor(i);
    setMark(i == null ? NO_MARK : { kind: "white", idx: new Set([i]) });
  };

  // フレームや背景の上にマウスが来たら元の色に戻す (Frame2〜5・Form の MouseMove)。
  // 文字の並び (Form_MouseMove の除外範囲)・グラフの上・押せるものの上は除く
  const onMove = (e: MouseEvent) => {
    if (replaying || (mark.kind === "none" && cursor == null)) return;
    if ((e.target as Element).closest(".hot")) return;
    const [px, py] = localXY(e, e.currentTarget as Element);
    const [x, y] = [px * 15, py * 15];
    const inside = (l: number, t: number, w: number, h: number) => x >= l && x < l + w && y >= t && y < t + h;
    if (inside(330, 240, 8295, 1920)) return;
    if (v.view === 1 && inside(330 + 215, 2340 + 300, 6660, 1690)) return;
    setMark(NO_MARK);
    setCursor(null);
  };

  return (
    <div class="layer" onMouseMove={onMove}>
      <Chars v={v} d={d} mark={mark} at={at} onClick={clickChar} />
      <Laps d={d} at={at} />
      {v.view === 0 ? <Words v={v} d={d} pick={pick} /> : null}
      {v.view === 1 ? <Graph v={v} d={d} at={at} f7={f7} cursor={cursor} onHover={hover} /> : null}
      {v.view === 2 ? <Meter v={v} d={d} at={at} ended={ended} /> : null}
      <Speeds d={d} onClick={clickSpeed} />
      <Summary v={v} d={d} at={at} deep={deep} f7={f7} et={et} />
      <button class="btn hot" style={box(6540, 5040, 870, 375)} tabIndex={-1} onClick={toggleReplay}>
        {replaying ? "ｷｬﾝｾﾙ" : "Replay"}
      </button>
      <button class="btn default hot" style={box(8700, 5040, 825, 375)} tabIndex={-1} onClick={closeWindow}>
        OK
      </button>
    </div>
  );
}

/** 上段: 400 文字 (Label1)。速く/遅く打った語句の背景、ミスは赤、リプレイ中は打った文字を白に */
function Chars({ v, d, mark, at, onClick }: { v: DetailView; d: DetailData; mark: Mark; at: ReplayAt; onClick: (i: number) => void }) {
  const fast = new Set(d.good.map((g) => g[0]));
  const slow = new Set(d.bad.map((b) => b[0]));
  const cells = [];
  for (let i = 0; i < LEN; i++) {
    const c = d.ch[i];
    const missed = d.loss[i] > 0;
    let bg: string | undefined;
    let fg: string;
    if (at) {
      fg = i < at.n ? (missed ? "var(--d-red)" : "var(--paper)") : ink(v.modeColor)!;
    } else {
      if (mark.kind !== "none" && mark.idx.has(i)) bg = mark.kind === "pick" ? "var(--d-pick)" : "var(--paper)";
      else if (fast.has(d.word[i])) bg = "var(--d-fast)";
      else if (slow.has(d.word[i])) bg = "var(--d-slow)";
      fg = missed ? "var(--d-red)" : c === "_" ? "var(--d-sep)" : ink(v.modeColor)!;
    }
    const lo = d.loss[i] < 0 ? "" : `(${(d.loss[i] / 1000).toFixed(3)})`;
    cells.push(
      <div
        class="g center d-ch"
        style={{ ...box(360 + 165 * (i % 50), 240 + 240 * Math.floor(i / 50), 180, 225), background: bg, color: fg }}
        data-tip={at ? undefined : `${(d.ms[i] / 1000).toFixed(3)}${lo}秒`}
        onClick={() => onClick(i)}
      >
        {v.upper ? c.toUpperCase() : c}
      </div>,
    );
  }
  return (
    <>
      {cells}
      {Array.from({ length: 8 }, (_, row) => (
        <div class="d-rule" style={{ left: tw(330), top: tw(465 + 240 * row), width: tw(8280) }} />
      ))}
    </>
  );
}

/** ラップと歴代順位 (lblRekidai: 10 位まで青、ベスト平均より速ければ "+"、どちらもなければ最速ラップに "*") */
function Laps({ d, at }: { d: DetailData; at: ReplayAt }) {
  const shown = at ? Math.min(Math.floor(at.n / 50), 8) : 8;
  return (
    <>
      {d.laps.map((l, i) => (
        <>
          <Num b={box(8955, 240 + 240 * i, 585, 240)} v={i < shown ? l.toFixed(3) : ""} />
          <div class="pg right" style={{ ...box(8745, 270 + 240 * i, 180, 180), fontSize: "9pt", color: d.lap_mark[i][1] ? "var(--d-blue)" : "var(--ink)" }}>
            {d.lap_mark[i][0]}
          </div>
        </>
      ))}
    </>
  );
}

/** [F1] 0: 得意語句 (Frame2(0))・苦手語句 (Frame2(1))・遅いローマ字 (Frame3) */
function Words({ v, d, pick }: { v: DetailView; d: DetailData; pick: (idx: Set<number>) => void }) {
  const name = (w: number) => [...(d.disp[w] ?? "")].slice(0, 5).join("");
  return (
    <>
      <Frame l={330} t={2340} w={2445} h={2550} caption="[F1] : 表示切替">
        <div class="pg s9" style={box(435, 240, 720, 180)}>
          得意語句
        </div>
        <div class="pg s9" style={box(1650, 240, 585, 180)}>
          ﾀｲﾑ/打
        </div>
        <WLine l={180} t={465} w={2100} />
        {d.good.map(([w, t], j) => (
          <>
            <div class="g s9 center hot" style={{ ...box(225, 555 + 240 * j, 1185, 195), background: "var(--d-fast)", color: v.modeColor }} onClick={() => pick(where(d.word, w))}>
              {name(w)}
            </div>
            <div class="pg s9 right" style={box(1530, 555 + 240 * j, 720, 195)}>
              {vbFixed(t, 3)} 秒
            </div>
          </>
        ))}
      </Frame>
      <Frame l={3000} t={2340} w={3315} h={2550}>
        <div class="pg s9" style={box(435, 240, 720, 180)}>
          苦手語句
        </div>
        <div class="pg s9" style={box(1680, 240, 585, 180)}>
          ﾀｲﾑ/打
        </div>
        <div class="pg s9 maroon" style={box(2550, 240, 495, 180)}>
          ﾛｽ/打
        </div>
        <WLine l={180} t={465} w={2940} />
        {d.bad.map(([w, t, l], j) => (
          <>
            <div class="g s9 center hot" style={{ ...box(225, 555 + 240 * j, 1195, 195), background: "var(--d-slow)", color: v.modeColor }} onClick={() => pick(where(d.word, w))}>
              {name(w)}
            </div>
            <div class="pg s9 right" style={box(1560, 555 + 240 * j, 720, 195)}>
              {vbFixed(t, 3)} 秒
            </div>
            <div class="pg s9 right pre maroon" style={box(2430, 555 + 240 * j, 690, 195)}>
              {l === 0 ? "-     " : `${vbFixed(l, 3)} 秒`}
            </div>
          </>
        ))}
      </Frame>
      <Frame l={6540} t={2340} w={870} h={2550}>
        {["遅い", "ロー", "マ字"].map((s, j) => (
          <div class="g s9" style={box(255, 240 + 180 * j, 420, 180)}>
            {s}
          </div>
        ))}
        <WLine l={210} t={855} w={450} />
        {d.slow.slice(0, 6).map(([sy, t, k], j) => (
          <div class="g center maroon hot" style={{ ...box(240, 975 + 240 * j, 420, 195), fontSize: "9.75pt" }} data-tip={`${t.toFixed(3)} 秒`} onClick={() => pick(where(d.syl, k))}>
            {sy}
          </div>
        ))}
      </Frame>
    </>
  );
}

/** Frame4: ワースト/トップスピード (連続 20 打の最遅・最速)。押すとその 20 打を白くする */
function Speeds({ d, onClick }: { d: DetailData; onClick: (top: boolean) => void }) {
  const rk = (k: number | null) => (k == null ? "" : `${k}`);
  const item = (l: number, w: number, text: string, cls: string, top: boolean | null) => (
    <div class={`pg s9 ${cls} ${top != null ? "hot" : ""}`} style={box(l, 225, w, 180)} onClick={top != null ? () => onClick(top) : undefined}>
      {text}
    </div>
  );
  return (
    <Frame l={330} t={4905} w={5985} h={525}>
      {item(270, 1065, "ﾜｰｽﾄｽﾋﾟｰﾄﾞ", "", false)}
      {item(1245, 240, rk(d.rank_worst), "center blue", false)}
      {item(2070, 570, "打/分", "right", false)}
      {item(2940, 180, "～", "", null)}
      {item(3480, 990, "ﾄｯﾌﾟｽﾋﾟｰﾄﾞ", "", true)}
      {item(4365, 240, rk(d.rank_top), "center blue", true)}
      {item(5190, 570, "打/分", "right", true)}
      <Num b={box(1485, 195, 585, 240)} v={d.worst.toFixed(1)} class="hot" onClick={() => onClick(false)} />
      <Num b={box(4605, 195, 585, 240)} v={d.top.toFixed(1)} class="hot" onClick={() => onClick(true)} />
    </Frame>
  );
}

/** 右側: タイム・順位・レベル・ミス (Frame1(1)。[F8] で e-typing 換算)、凡例、タイムロス、予想タイム ([F7])、平均 ([F3]) */
function Summary({ v, d, at, deep, f7, et }: { v: DetailView; d: DetailData; at: ReplayAt; deep: DeepRank | null; f7: number; et: boolean }) {
  let jun = "- 位";
  let tip: string | undefined;
  let wide = false;
  if (d.rank != null) jun = `${d.rank} 位`;
  else if (deep === "Overflow") {
    jun = "OverFlow";
    tip = "順位取得不可";
    wide = true;
  } else if (deep) {
    jun = `${deep.Rank.rank} 位`;
    tip = `打切り ${deep.Rank.total} 回`;
    // 4 桁の順位は lblJun を 2 段目の左、lblGrade を 1 段目の右へ動かす
    wide = deep.Rank.index > 999;
  }
  const [junB, lvB] = wide ? [box(120, 585, 735, 195), box(1470, 300, 255, 195)] : [box(1005, 300, 735, 195), box(300, 585, 255, 195)];
  const [cap, col] = f7 === 1 ? ["前半最速ペース維持", "var(--d-front)"] : f7 === 2 ? ["後半最速ペース維持", "var(--d-back)"] : ["ミスなしの場合", "var(--d-navy)"];
  const [avg, unit] = v.perKey ? [(d.time / 400).toFixed(3), "秒/打 [F3]"] : [(400 / d.time).toFixed(2), "打/秒 [F3]"];
  const unitToggle = () => api.detailToggle("perKey");
  return (
    <>
      {et ? (
        <ETypingFrame d={d} />
      ) : (
        <Frame l={7605} t={2340} w={1950} h={930}>
          <Num b={box(180, 270, 705, 240)} v={(at ? at.e / 1000 : d.time).toFixed(3)} />
          <div class="pg s9 navy2" style={box(945, 300, 180, 180)}>
            秒
          </div>
          <div class="pg s9 navy2 right" style={junB} data-tip={tip}>
            {jun}
          </div>
          <div class={`${levelClass(d.time)} s9 navy2 right`} style={lvB}>
            {level(v.levels, d.time)}
          </div>
          <div class="pg s9 right red" style={box(885, 585, 855, 195)}>
            ミス {d.misses} 回
          </div>
        </Frame>
      )}

      <div style={{ ...box(7635, 3435, 180, 195), background: "var(--d-fast)" }} />
      <div class="g s9" style={box(8100, 3435, 1260, 180)}>
        速く打った語句
      </div>
      <div style={{ ...box(7635, 3675, 180, 195), background: "var(--d-slow)" }} />
      <div class="g s9" style={box(8100, 3675, 1260, 180)}>
        遅く打った語句
      </div>
      <div class="sunken face pg s9 center red" style={box(7635, 3900, 195, 210)}>
        M
      </div>
      <div class="g s9" style={box(8100, 3915, 1080, 180)}>
        ミスした文字
      </div>
      <div class="g s9 red" style={box(7635, 4200, 900, 180)}>
        タイムロス
      </div>
      <div class="g s9 red right" style={box(8685, 4200, 825, 195)}>
        {d.total_loss.toFixed(3)}秒
      </div>
      <div class="g s9" style={{ ...box(7635, 4455, 1260, 180), color: ink(col) }}>
        {cap}
      </div>
      <div class="g s9" style={box(7635, 4680, 360, 180)}>
        [F7]
      </div>
      <div class="g s9 right pre" style={{ ...box(8040, 4680, 1470, 195), color: ink(col) }}>
        {d.pred[f7]}
      </div>
      {/* Label21 / Label13 / Label18 のダブルクリックでも単位を切り替える (proc_50DA60) */}
      <div class="pg s9 hot" style={box(7635, 4980, 360, 180)} onDblClick={unitToggle}>
        平均
      </div>
      <div class="g s9 right hot" style={box(7980, 4980, 540, 195)} onDblClick={unitToggle}>
        {avg}
      </div>
      <div class="g s9 hot" style={box(7635, 5190, 900, 180)} onDblClick={unitToggle}>
        {unit}
      </div>
    </>
  );
}

/** [F8] e-typing 換算 (Frame1(1) の代わり)。1 段目にスコアとレベル、2 段目に WPM と正確率 */
function ETypingFrame({ d }: { d: DetailData }) {
  const e = etyping(d.ch, d.time, d.misses);
  const tip = `e-typing 換算: WPM × 正確率³\n打鍵数 ${e.keys} (区切りのスペースを除く)・ミス ${d.misses} 回`;
  return (
    <Frame l={7605} t={2340} w={1950} h={930} caption="e-typing [F8]">
      <Num b={box(180, 270, 525, 240)} v={`${e.score}`} tip={tip} />
      <div class="pg s9 navy2 right" style={box(720, 300, 1020, 195)} data-tip={tip}>
        {e.level}
      </div>
      <div class="pg s9 navy2" style={box(120, 585, 885, 195)}>
        WPM {e.wpm.toFixed(1)}
      </div>
      <div class="pg s9 navy2 right" style={box(1005, 585, 735, 195)}>
        {(Math.floor(e.accuracy * 10000) / 100).toFixed(2)}%
      </div>
    </Frame>
  );
}
