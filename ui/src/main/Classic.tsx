// 元ソフトと同じ配置のメイン画面 (表示サイズ 4 = 既定)。
// 座標は frmMain.proc_54E110 (サイズ 4 のレイアウト処理) の twips のまま。色・太字の規則は KeyPress / proc_521F0C / Timer2 から

import { memo } from "preact/compat";
import { api, type MainView, type TrialNow, type TrialText } from "../api";
import { box, countdownText, currentWord, kanaColor, LEN, MAX_KANA, romajiChar, secs1, targetMessage, tw } from "./logic";
import { Indicator, KanaGlyph, LapBoxes } from "./parts";
import { session, useFrame } from "./session";
import { fg } from "../skins/ink";

export function Classic({ v }: { v: MainView }) {
  const counting = v.phase === "countdown";
  const t = v.text;
  const n = v.now;
  const done = !!n?.done;
  const showTrial = !!(t && n && !counting);
  // 完走後、順位ダイアログを閉じて待機画面に戻るまで (proc_557108 まで) は押せない
  const readyOn = v.phase === "idle";
  return (
    <div class="screen classic" style={{ width: tw(9840), height: tw(5430) }}>
      {/* 区切り線 (Label5 / Label6) */}
      <div class="etched" style={box(0, 0, 10125, 45)} />
      <div class="etched" style={box(0, 5040, 10005, 45)} />

      <CountdownBox v={v} />
      <button class="btn ready" style={box(1650, 300, 1695, 405)} disabled={!readyOn} tabIndex={-1} onClick={() => session.call(api.start)}>
        READY
      </button>
      {/* モード名 (Label7: proc_557108 でモード色にする) */}
      <div class="g bold center" style={{ ...box((9840 - 4200) / 2, 390, 4200, 240), color: fg(v.modeColor), fontSize: "12pt" }}>
        【 {v.modeName} 】
      </div>
      <div class="g bold" style={{ ...box(7530, 375, 570, 240), fontSize: "12pt" }}>
        Time
      </div>
      <Elapsed v={v} />

      {/* かな欄 (Line / Shape / Label1) */}
      <div class="kana-card" style={box(270, 900, 9315, 1515)} />
      {[0, 1, 2, 3, 4].map((i) => (
        <div class="kana-rule" style={box(300, 945 + 240 * i + 225, 9270, 15)} />
      ))}
      {showTrial && [0, 1, 2, 3, 4, 5].map((r) => <KanaRow key={r} row={r} text={t!} now={n!} done={done} />)}

      {/* インジケーター・Level・Miss */}
      <Indicator v={v} cell={(i) => box(300 + 150 * i, 2580, 135, 150)} />
      <div class="g label-dim" style={{ ...box(7710, 2550, 555, 240), fontSize: "9.75pt" }}>
        Level
      </div>
      <div class="g label-dim" style={{ ...box(8760, 2550, 450, 240), fontSize: "9.75pt" }}>
        Miss
      </div>
      {/* Label10: レベルとフォント (2 文字のレベル = 76 秒未満はゴシック) */}
      <div class={`${v.result?.levelFont === "gothic" ? "g" : "pg"} center`} style={{ ...box(8250, 2535, 420, 240), fontSize: "11.25pt" }}>
        {v.result?.level ?? "-"}
      </div>
      {!(v.hideMisses && !v.reveal) && (
        <div class="pg right pre" style={{ ...box(9120, 2530, 390, 240), fontSize: "11.25pt" }}>
          {" "}
          {n?.misses ?? 0}
        </div>
      )}
      <TargetLabel v={v} />

      {/* ローマ字欄 */}
      {showTrial ? (
        <>
          {[0, 1, 2, 3, 4, 5, 6, 7].map((r) => (
            <RomajiRow key={r} row={r} v={v} text={t!} now={n!} done={done} />
          ))}
          <LapBoxes v={v} box={(i) => box(8850, 2895 + 240 * i, 735, 240)} />
          {v.flowBox && !done && <FlowBox text={t!} now={n!} />}
        </>
      ) : (
        // 待機中はモード色の面 (proc_557108: lblMoji(400).BackColor = g_6300AC)
        <div class="mode-face" style={{ ...box(270, 2880, 9300, 1935), background: v.modeColor }} />
      )}

      {/* バージョン (Label4)。原版は「ver2.2.3 Jan.13.2014」。同じ形で移植版の版とコミット日を出す (twelljr-app の build-version.rs) */}
      <div class="g right version" style={{ ...box(7500, 5160, 1965, 195), fontSize: "9.75pt" }}>
        ver{v.version}
      </div>
    </div>
  );
}

/** カウントダウン欄 (Label3) */
function CountdownBox({ v }: { v: MainView }) {
  const counting = v.phase === "countdown" && !session.running;
  useFrame(counting);
  let text = "";
  let red = false;
  if (counting) text = countdownText(session.countdownLeft());
  else if (v.phase === "running" || (v.phase === "done" && v.text)) {
    text = " GO!";
    red = true;
  }
  // 元ソフトは先頭の空白で字を右へずらす。同梱の BIZ UDPゴシックは空白が広く (1/3 em)「     1」が欄からはみ出すので、
  // 空白 1 つを 0.25em の余白にする
  const body = text.trimStart();
  const indent = text.length - body.length;
  // GO! は欄の幅をほぼ埋める (BIZ UDPゴシックで 42.6px / 内側 47px) ので、空白でずらさず欄の真ん中に置く
  const go = body === "GO!";
  const place = go ? { left: 0, right: 0, justifyContent: "center" } : { paddingLeft: `${indent * 0.25}em` };
  return (
    <div class="sunken white" style={box(420, 315, 735, 360)}>
      <span class={`pg pre cd ${red ? "red" : ""}`} style={{ fontSize: "15.75pt", ...place }}>
        {body}
      </span>
    </div>
  );
}

/** Time 欄 (KeikaTime)。隠す設定は待機中・カウントダウン中・計測中を通して効き、見せるのは完走直後の結果表示の間だけ */
function Elapsed({ v }: { v: MainView }) {
  const running = v.phase === "running" || session.running;
  useFrame(running && !v.dialog);
  const hide = v.hideElapsed && !v.reveal;
  const secs = running ? session.elapsed() : v.shownTime;
  return (
    <div class={`sunken ${hide ? "face" : "white"}`} style={box(8280, 315, 1155, 360)}>
      {!hide && (
        <span class="pg bold pre right elapsed" style={{ fontSize: "15.75pt" }}>
          {secs1(secs)}
        </span>
      )}
    </div>
  );
}

/** 目標 (Label8) と完走後の結果 (Label9)・BackSpace 待ちの表示 */
function TargetLabel({ v }: { v: MainView }) {
  const r = v.result;
  if (r && v.targetSecs != null) {
    const m = targetMessage(v.targetSecs, r.time);
    // Label9 の下に隠れた Label8 (目標) のツールチップは出たまま
    return (
      <div class={`pg ${m.red ? "red" : ""}`} style={{ ...box(3960, 2550, 3135, 255), fontSize: "9.75pt" }} title={v.targetTooltip ?? undefined}>
        {m.text}
      </div>
    );
  }
  if (v.now?.waitingBs) {
    return (
      <div class="pg red" style={{ ...box(4920, 2550, 2055, 255), fontSize: "9.75pt" }}>
        BackSpace で戻ってください
      </div>
    );
  }
  if (v.targetCaption) {
    return (
      <div class="pg red" style={{ ...box(4920, 2550, 2055, 255), fontSize: "9.75pt" }} title={v.targetTooltip ?? undefined}>
        {v.targetCaption}
      </div>
    );
  }
  return null;
}

const clamp = (x: number, lo: number, hi: number) => Math.min(Math.max(x, lo), hi);

/** かな欄の 1 行 (lblKana 44 個)。打鍵で変わらない行は描き直さない */
const KanaRow = memo(
  function KanaRow({ row, text, now, done }: { row: number; text: TrialText; now: TrialNow; done: boolean }) {
    const cells = [];
    for (let c = 0; c < 44; c++) {
      const k = row * 44 + c;
      if (k >= Math.min(text.kana.length, MAX_KANA)) break;
      const col = kanaColor(text, now, k, done);
      if (!col) continue;
      const s = text.kana[k];
      // 幅 240 (行末だけ 225)・中央寄せ。元ソフトは み・の・ぬ… の 9 字だけ左寄せにしているが、
      // それは ＭＳ Ｐゴシックで幅の広いこれらの字を枠に収めるため。同梱の書体では枠に収まり、左寄せにすると
      // その字だけ左の字に寄って字間がそろわないので、すべて中央寄せにする
      const w = c === 43 ? 225 : 240;
      cells.push(
        <div class={`pg kana center k-${col}`} style={box(300 + 210 * c, 945 + 240 * row, w, 225)}>
          <KanaGlyph s={s} />
        </div>,
      );
    }
    return <>{cells}</>;
  },
  (a, b) => {
    const rel = (p: { now: TrialNow; row: number }) => clamp(p.now.kpos - p.row * 44, -1, 45);
    return a.text === b.text && a.done === b.done && rel(a) === rel(b) && (rel(a) < 0 || rel(a) > 44 || a.now.curMissed === b.now.curMissed) && a.now.kanaMissed === b.now.kanaMissed;
  },
);

/** ローマ字欄の 1 行 (lblMoji 50 個) */
const RomajiRow = memo(
  function RomajiRow({ row, v, text, now, done }: { row: number; v: MainView; text: TrialText; now: TrialNow; done: boolean }) {
    const flow = v.flowBox && !done;
    const moved = now.pos >= 200;
    // 流れる文字の枠の下に隠れるマス
    const rowHidden = flow && (moved ? row >= 1 && row < 4 : row >= 4 && row < 7);
    const [ws, we] = currentWord(text.exp, now.pos);
    const cells = [];
    for (let c = 0; c < 50; c++) {
      const i = row * 50 + c;
      if (i >= LEN) break;
      if (rowHidden && c >= 11 && c <= 44) continue;
      const ch = text.exp[i];
      const missed = !!now.romajiMissed?.[i];
      const curMiss = i === now.pos && now.curMissed && !done;
      const cls = i < now.pos ? (done && missed ? "r-miss" : "r-typed") : curMiss ? "r-miss" : "r-todo";
      const bold = !done && i >= ws && i < we;
      cells.push(
        <div class={`g center pre romaji ${cls} ${bold ? "bold" : ""}`} style={box(270 + 165 * c, 2895 + 240 * row, 180, 240)}>
          {romajiChar(ch, v.uppercase, curMiss)}
        </div>,
      );
    }
    return (
      <div class="layer" style={{ color: fg(v.modeColor) }}>
        {cells}
      </div>
    );
  },
  (a, b) => {
    const rel = (p: { now: TrialNow; row: number }) => clamp(p.now.pos - p.row * 50, -1, 51);
    const word = (p: { now: TrialNow; text: TrialText; row: number }) => {
      const [s, e] = currentWord(p.text.exp, p.now.pos);
      return `${clamp(s - p.row * 50, -1, 51)},${clamp(e - p.row * 50, -1, 51)}`;
    };
    const near = (p: { now: TrialNow; row: number }) => rel(p) >= 0 && rel(p) <= 50;
    return (
      a.text === b.text &&
      a.done === b.done &&
      a.v.uppercase === b.v.uppercase &&
      a.v.flowBox === b.v.flowBox &&
      a.v.modeColor === b.v.modeColor &&
      rel(a) === rel(b) &&
      word(a) === word(b) &&
      (a.now.pos >= 200) === (b.now.pos >= 200) &&
      (!near(a) || a.now.curMissed === b.now.curMissed) &&
      a.now.romajiMissed === b.now.romajiMissed
    );
  },
);

/** 流れる文字 (Picture1 / lblBig)。200 打を過ぎると枠の Top が 3990 → 3270 へ 50ms ごとに 90 ずつ上がる (Timer1) */
function FlowBox({ text, now }: { text: TrialText; now: TrialNow }) {
  const moving = now.pos > 199;
  const top = flowTop(moving);
  useFrame(moving && top > 3270);
  const cells = [];
  for (let j = 0; j < 15; j++) {
    const k = now.kpos - 3 + j;
    const cur = j === 3;
    const style = { left: tw(120 + 330 * j), top: tw(30), width: tw(330), height: tw(345) };
    const col = k >= 0 && k < Math.min(text.kana.length, MAX_KANA) ? kanaColor(text, now, k, false) : null;
    cells.push(
      <div class={`g center big k-${col ?? "none"} ${cur ? "bold cur" : ""}`} style={style}>
        {col ? <KanaGlyph s={text.kana[k]} /> : ""}
      </div>,
    );
  }
  return (
    <div class="sunken white flow" style={box(2280, top, 5220, 465)}>
      <div class="flow-inner">{cells}</div>
    </div>
  );
}

let flowStart = 0;
function flowTop(moving: boolean): number {
  if (!moving) {
    flowStart = 0;
    return 3990;
  }
  if (!flowStart) flowStart = performance.now();
  const steps = Math.floor((performance.now() - flowStart) / 50);
  return Math.max(3990 - 90 * steps, 3270);
}
