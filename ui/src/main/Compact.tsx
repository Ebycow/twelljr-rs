// コンパクトモード (frmMain の g_6300D0(103) = 1)。[F2] か右クリックメニューで切り替える。
// 配置は frmMain.proc_5586D0 (表示サイズ 4) と、原版を Wine で動かして撮った画面から (twips)。
// メニューバーを隠し、クライアントを 5400×1065 にする。Picture1 の下端 (555) より上は白

import { api, type MainView } from "../api";
import { box, kanaColor, LEN, MAX_KANA, romajiChar, tw } from "./logic";
import { Indicator, KanaGlyph } from "./parts";
import { session, useFrame } from "./session";
import { fg } from "../skins/ink";

/** Picture1 の下端。ここより上は白 (frmDialog2 もこの高さで上に重なる) */
export const BAND_H = 555;

export function Compact({ v }: { v: MainView }) {
  const t = v.text;
  const n = v.now;
  const done = !!n?.done;
  const readyOn = v.phase === "idle";
  return (
    <div class="screen compact" style={{ width: tw(5400), height: tw(1065) }}>
      <div class="band" style={box(0, 0, 5400, BAND_H)} />
      {/* 流れる文字 (Picture1 / lblBig)。コンパクトモードでは待機中も出したまま */}
      <div class="sunken white flow" style={box(90, 90, 5220, 465)}>
        <div class="flow-inner">
          {Array.from({ length: 15 }, (_, j) => {
            const k = (n?.kpos ?? 0) - 3 + j;
            const cur = j === 3;
            const col = t && n && !done && k >= 0 && k < Math.min(t.kana.length, MAX_KANA) ? kanaColor(t, n, k, false) : null;
            return (
              <div
                class={`g center big k-${col ?? "none"} ${cur ? "bold cur" : ""}`}
                style={{ left: tw(120 + 330 * j), top: tw(30), width: tw(330), height: tw(345) }}
              >
                {j === 0 ? <CountdownDigit v={v} /> : null}
                {col ? <KanaGlyph s={t!.kana[k]} /> : ""}
              </div>
            );
          })}
        </div>
      </div>

      <button class="btn ready small" style={box(90, 675, 825, 300)} disabled={!readyOn} tabIndex={-1} onClick={() => session.call(api.start)}>
        ready
      </button>
      <CompactElapsed v={v} />
      <MissPeek v={v} />

      {/* ラップのマス (speSuii)。終えたラップは黒 */}
      {Array.from({ length: 8 }, (_, k) => (
        <div class={`lap-square ${n?.laps[k] != null ? "on" : ""}`} style={box(2910 + 300 * k, 675, 285, 90)} />
      ))}
      <div class="compact-ind">
        <Indicator v={v} cell={(i) => box(2310 + 150 * i, 825, 135, 150)} />
      </div>
    </div>
  );
}

/** カウントダウンの数字は lblBig(0) に出す (Timer2) */
function CountdownDigit({ v }: { v: MainView }) {
  const counting = v.phase === "countdown" && !session.running;
  useFrame(counting);
  if (!counting) return null;
  const n = Math.ceil(session.countdownLeft());
  return n >= 1 && n <= 3 ? <>{n}</> : null;
}

/** 経過タイム (KeikaTime: 左寄せ・細字)。隠す設定は通常モードと同じく結果表示の間だけ解く */
function CompactElapsed({ v }: { v: MainView }) {
  const running = v.phase === "running" || session.running;
  useFrame(running && !v.dialog);
  const hide = v.hideElapsed && !v.reveal;
  const s = running ? `${session.elapsed().toFixed(1)} ` : v.shownTime === 0 ? " 0.0 " : `${v.shownTime.toFixed(1)} `;
  return (
    <div class={`sunken ${hide ? "face" : "white"}`} style={box(1020, 675, 825, 300)}>
      {!hide && (
        <span class="pg pre compact-time" style={{ fontSize: "11.25pt" }}>
          {s}
        </span>
      )}
    </div>
  );
}

/** ミスしたとき、打つべき文字の前後 4 文字のローマ字 (lblBack の上に lblMoji(m60 − 1 〜 m60 + 2) を出す) */
function MissPeek({ v }: { v: MainView }) {
  const t = v.text;
  const n = v.now;
  if (!t || !n || v.phase !== "running" || !n.curMissed) return null;
  const cells = [];
  // 打つべき文字は 2 マス目。1 打目なら 1 マス目は空
  for (let i = Math.max(n.pos - 1, 0); i < Math.min(n.pos + 3, LEN); i++) {
    const k = i + 1 - n.pos;
    const cls = i < n.pos ? "r-typed" : i === n.pos ? "r-miss" : "r-todo";
    cells.push(
      <div class={`g center pre romaji ${cls}`} style={{ ...box(1020 + 60 + 180 * k, 675 + 30, 180, 240), color: i > n.pos ? fg(v.modeColor) : undefined }}>
        {romajiChar(t.exp[i], v.uppercase, i === n.pos)}
      </div>,
    );
  }
  return (
    <>
      <div class="sunken white" style={box(1020, 675, 825, 300)} />
      {cells}
    </>
  );
}
