// メイン画面の上に出す小さな窓: MsgBox / frmKeikoku、完走後の順位 (frmDialog)、コンパクトモードの成績 (frmDialog2)。
// 原版は別窓だが、どれもメイン画面の中に収まる大きさなので、画面の中に重ねて出す (開くのが速く、スキンも効く)

import { useEffect, useRef, useState } from "preact/hooks";
import { api, type Dialog, type MainView } from "../api";
import { BAND_H } from "./Compact";
import { box, tw } from "./logic";
import { session } from "./session";
import { fg } from "../skins/ink";

export function Dialogs({ v }: { v: MainView }) {
  const d = v.dialog;
  if (!d) return null;
  switch (d.kind) {
    case "message":
      return <Message d={d} compact={v.compact} />;
    case "rank":
      return <Rank d={d} key={`${v.mode}-${v.shownTime}`} />;
    case "rank2":
      return <Rank2 d={d} />;
  }
}

/** Enter で閉じる (OK ボタンはスペースでは押せない: Command1_KeyPress) */
function useEnter(f: () => void, deps: unknown[]) {
  useEffect(() => {
    const h = (e: KeyboardEvent) => {
      if (e.isComposing) return;
      if (e.key === "Enter" && !e.repeat) {
        e.preventDefault();
        f();
      } else if (e.key === " " && !(e.target instanceof HTMLInputElement)) {
        e.preventDefault();
      }
    };
    window.addEventListener("keydown", h);
    return () => window.removeEventListener("keydown", h);
  }, deps);
}

function Message({ d, compact }: { d: Extract<Dialog, { kind: "message" }>; compact: boolean }) {
  const close = () => session.call(api.closeMessage);
  useEnter(close, []);
  if (compact) {
    // コンパクトモードは窓が低いので、帯にして重ねる
    return (
      <div class="veil">
        <div class="msg-bar">
          <span class={`pg ${d.keikoku ? "keikoku" : ""}`}>{d.text}</span>
          <button class="btn default" tabIndex={-1} onClick={close}>
            OK
          </button>
        </div>
      </div>
    );
  }
  if (d.keikoku) {
    // frmKeikoku: クライアント 4305×1320 twips、Label1 @240,240、OK (Command1) @1620,720 1095×375
    return (
      <div class="veil">
        <div class="dlg center-dlg" style={{ width: tw(4305) }}>
          <div class="dlg-title">タイプウェル国語Ｒ</div>
          <div class="dlg-body" style={{ height: tw(1320) }}>
            <div class="pg keikoku" style={{ ...box(240, 240, 3900, 300), fontSize: "9.75pt" }}>
              {d.text}
            </div>
            <button class="btn default" style={box(1620, 720, 1095, 375)} tabIndex={-1} onClick={close}>
              OK
            </button>
          </div>
        </div>
      </div>
    );
  }
  return (
    <div class="veil">
      <div class="dlg center-dlg msgbox">
        <div class="dlg-title">タイプウェル国語Ｒ</div>
        <div class="dlg-body flow-body">
          <div class="pg msg-text">{d.text}</div>
          <button class="btn default msg-ok" tabIndex={-1} onClick={close}>
            OK
          </button>
        </div>
      </div>
    </div>
  );
}

/** QBColor(n) */
const QB = ["#000000", "#000080", "#008000", "#008080", "#800000", "#800080", "#808000", "#c0c0c0", "#808080", "#0000ff", "#00ff00", "#00ffff", "#ff0000", "#ff00ff", "#ffff00", "#ffffff"];

/** Timer3: 50ms ごとに点を 2 つ打つ (1 位のとき、両脇に色の変わる点の斜線 ＼＼ と ／／) */
function dotsAt(ticks: number): Map<string, [number, number, string]> {
  const dots = new Map<string, [number, number, string]>();
  let m56 = 0;
  let m60 = 0;
  let m64 = 0;
  for (let i = 0; i < ticks; i++) {
    m56 += 30;
    if (m56 === 210) {
      m56 = 0;
      m60 += 60;
      m64 = ({ 9: 12, 10: 13, 11: 14, 12: 15, 13: 9, 14: 10 } as Record<number, number>)[m64] ?? 11;
    }
    if (m60 === 240) m60 = 0;
    const c = QB[m64 & 15];
    const y = 930 - m56;
    for (const x of [765 - m56 - m60, 2370 + m56 + m60]) dots.set(`${x},${y}`, [x, y, c]);
  }
  return dots;
}

/**
 * 完了後の順位ダイアログ (frmDialog: クライアント 6000×1845 twips)。順位によって 4 通りに変わる:
 * 1 位「新記録樹立！」・2〜15 位「N位にランクイン！」・16〜100 位「N位でした。」・圏外「100位以内に入らず」。
 * メモ欄には前回のメモが入っている。打ち終わりの指の滑りで文字が入らないよう、クリックするまでフォーカスを入れない
 */
function Rank({ d }: { d: Extract<Dialog, { kind: "rank" }> }) {
  const [memo, setMemo] = useState(d.memo);
  const [t, setT] = useState(0);
  const t0 = useRef(performance.now());
  const input = useRef<HTMLInputElement>(null);
  const ok = () => session.call(() => api.closeRank(memo));
  useEnter(ok, [memo]);
  useEffect(() => {
    if (d.rank >= 15) return;
    const id = setInterval(() => setT(performance.now() - t0.current), 50);
    return () => clearInterval(id);
  }, []);

  // ☆ の色 (Timer1 / Timer2: QBColor 15 ⇔ 1。最初の 1 回目で 15)
  const iv = d.rank === 0 ? 200 : 250;
  const nb = Math.floor(t / iv);
  const star = d.rank >= 15 || nb === 0 ? "#000000" : nb % 2 === 1 ? QB[15] : QB[1];

  let l3: string, l3x: number, starDx: number | null, l1: string | null, l2: string, l12dx: number;
  if (d.rank === 0) [l3, l3x, starDx, l1, l2, l12dx] = ["おめでとうございます", 630, 0, null, "新記録樹立！", -90];
  else if (d.rank < 15)
    [l3, l3x, starDx, l1, l2, l12dx] = d.tie != null ? ["おめでとうございます", 630, 0, `${d.tie}`, "位タイ！！", 360] : ["おめでとうございます", 630, 0, `${d.rank + 1}`, "位にランクイン！", 0];
  else if (d.rank < 100)
    [l3, l3x, starDx, l1, l2, l12dx] = d.tie != null ? ["がんばってください", 720, 90, `${d.tie}`, "位タイでした。", 120] : ["がんばってください", 720, 90, `${d.rank + 1}`, "位でした。", 360];
  else [l3, l3x, starDx, l1, l2, l12dx] = ["残念でした。", 450, null, "100", "位以内に入らず", 60];

  const dots = d.rank === 0 ? [...dotsAt(Math.floor(t / 50)).values()] : [];
  return (
    <div class="veil">
      {/* 元は frmMain の下寄り・左右中央に出す */}
      <div class="dlg" style={{ width: tw(6000), left: `calc(50% - ${tw(3000)})`, top: "168px" }}>
        <div class="dlg-title">タイプウェル国語Ｒ</div>
        <div class="dlg-body" style={{ height: tw(1845) }}>
          {starDx != null ? (
            // 元は ☆ (Left 300 + starDx と 2655 - starDx) と文 (Left l3x) を別々に置くが、文の幅は書体で変わり
            // (同梱の BIZ UDPゴシックは ＭＳ Ｐゴシックより広い) 右の ☆ に重なるので、☆・文・☆ を 2 つの ☆ の真ん中
            // (1627.5) を中心に並べる。starDx は元の ☆ の位置の違いで、真ん中は変わらない
            <div class="pg star-line" style={{ ...box(0, 300, 3255, 300), fontSize: "11.25pt" }}>
              <span style={{ color: fg(star) }}>☆</span>
              <span style={{ color: fg("#0a3761") }}>{l3}</span>
              <span style={{ color: fg(star) }}>☆</span>
            </div>
          ) : (
            <div class="pg" style={{ ...box(l3x, 300, 3000, 300), fontSize: "11.25pt", color: fg("#0a3761") }}>
              {l3}
            </div>
          )}
          {/* Label1 は右寄せ: 数字の右端が Label2 の手前にそろう */}
          {l1 && (
            <div class="pg bold right" style={{ ...box(360 + l12dx, 705, 525, 285), fontSize: "14.25pt", color: fg("#0000c0") }}>
              {l1}
            </div>
          )}
          <div class={`pg ${d.rank === 0 ? "bold" : ""}`} style={{ ...box(960 + l12dx, 735, 3000, 300), fontSize: "12pt", color: fg(d.rank === 0 ? "#000080" : "#000") }}>
            {l2}
          </div>
          {dots.map(([x, y, c]) => (
            <div class="dot" style={{ left: tw(x), top: tw(y), background: c }} />
          ))}

          {d.memoEnabled ? (
            <div class={`g memo-help ${d.warn ? "warn" : ""}`} style={{ ...box(3180, 315, 2565, 720), fontSize: "9pt" }}>
              {d.warn ? "半角12文字以内で入力してください。" : "半角12文字以内で名前（メモ）などを入力してください。何も入力しない場合は記録達成時刻が入ります。"}
            </div>
          ) : (
            <fieldset class="group" style={box(3150, 195, 2565, 840)}>
              {[
                ["１位との差  -", d.diff[0]],
                ["15位との差  -　", d.diff[1]],
              ].map(([cap, val], i) => (
                <>
                  <div class="g pre navy" style={{ ...box(240, 255 + 240 * i, 1400, 180), fontSize: "9pt" }}>
                    {cap}
                  </div>
                  <div class="pg right navy" style={{ ...box(1530, 255 + 240 * i, 810, 180), fontSize: "9pt" }}>
                    {(val as number).toFixed(3)} 秒
                  </div>
                </>
              ))}
            </fieldset>
          )}

          <input
            ref={input}
            class="g memo sunken"
            style={{ ...box(360, 1260, 2415, 300), fontSize: "9.75pt" }}
            value={memo}
            disabled={!d.memoEnabled}
            onInput={(e) => setMemo((e.target as HTMLInputElement).value)}
          />
          <button class="btn default" style={box(4560, 1230, 1095, 375)} tabIndex={-1} onClick={ok}>
            OK
          </button>
        </div>
      </div>
    </div>
  );
}

/**
 * コンパクトモードの完了ダイアログ (frmDialog2: 1 行で順位・タイム・レベル・ミス数)。
 * 元はメイン画面と同じ位置・同じ幅で、高さは Picture1 の下端までの窓。キャプションは「基本常用語　成績」など
 */
function Rank2({ d }: { d: Extract<Dialog, { kind: "rank2" }> }) {
  const close = () => session.call(api.closeRank2);
  useEnter(close, []);
  return (
    <div class="dlg rank2" style={{ left: 0, top: 0, width: tw(5400), height: tw(BAND_H) }} title={d.title}>
      <div class="rank2-row">
        <span class="g bold r2-rank pre">{d.rank}</span>
        <span class="g pre">{d.time}</span>
        <span class={`${d.levelFont === "gothic" ? "g" : "pg"} sunken white r2-level`}>{d.level}</span>
        <span class="g pre r2-miss">{d.misses}</span>
      </div>
      <button class="btn default r2-ok" tabIndex={-1} onClick={close}>
        OK
      </button>
    </div>
  );
}
