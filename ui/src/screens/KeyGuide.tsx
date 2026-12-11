// キーのガイド (KeyGuid: クライアント 4620×1665 twips)。次に打つキー (と BackSpace 待ちの BS) を赤くする。
// キーの位置・大きさ・指別の色は forms.txt の Key(0〜51) のまま (twips)。egui 版 views.rs の key_guide と同じ。
//
// デスクトップ版はフォーカスを取らない別窓 (練習中も開いたまま)。開いたときの中身は "screen"、打鍵ごとの次のキーは "trial-now" で届く。
// Web 版はメイン画面の下に KeyBoard を並べる (backend/web/index.tsx)。

import { useEffect, useState } from "preact/hooks";
import { onTrialNow, type TrialNow } from "../api";
import { box, tw } from "../main/logic";
import { useFit, useScreen } from "./common";
import { bg } from "../skins/ink";

export interface KeyGuideView {
  title: string;
  missOnly: boolean;
  next: string | null;
  needBs: boolean;
}

/** 打鍵ごとの知らせから、点けるキーを決める (Form_KeyPress: ミスだけガイドなら、ミスしたときだけ) */
export function guideOf(now: TrialNow | null, missOnly: boolean): { next: string | null; needBs: boolean } {
  if (!now || now.done) return { next: null, needBs: false };
  const needBs = now.waitingBs;
  const show = !missOnly || now.curMissed || needBs;
  return { next: show ? now.nextChar : null, needBs };
}

export function KeyGuide() {
  const s = useScreen<KeyGuideView>();
  const ref = useFit(s?.look.zoom);
  const [live, setLive] = useState<{ next: string | null; needBs: boolean } | null>(null);
  const missOnly = s?.body.missOnly ?? false;
  // 開いたとき・状態が変わったとき ("screen") はそちらを使い、打鍵ごとの "trial-now" で上書きする
  useEffect(() => setLive(null), [s]);
  useEffect(() => {
    const un = onTrialNow((n) => setLive(guideOf(n, missOnly)));
    return () => {
      un.then((f) => f());
    };
  }, [missOnly]);
  const g = live ?? s?.body ?? { next: null, needBs: false };
  return (
    <div ref={ref} class="screen sub key-guide" style={{ width: tw(4620), height: tw(1665) }}>
      <KeyBoard next={g.next} needBs={g.needBs} />
    </div>
  );
}

/** 指別の色 (VB の &H00BBGGRR から) */
const C = ["#f3f0ba", "#c1f1a7", "#91e1cd", "#89bad3", "#deaef4", "#ffc080", "#efb6a7", "#fcadce"];

/** (キー, 表示, 左, 上, 幅, 色)。キー "\u0001" = 左 Shift, "\u0002" = 右 Shift, "\b" = BS。色 null はボタンの地の色 */
type Key = [string, string, number, number, number, string | null];

const KEYS: Key[] = (() => {
  const keys: Key[] = [];
  const fingerNum = [0, 1, 2, 3, 3, 4, 4, 5, 6, 7, 7, 7, 7];
  [..."1234567890-^\\"].forEach((c, i) => keys.push([c, c, 240 + 300 * i, 120, 255, C[fingerNum[i]]]));
  const fingerRow = [0, 1, 2, 3, 3, 4, 4, 5, 6, 7, 7, 7];
  [..."qwertyuiop@["].forEach((c, i) => keys.push([c, c.toUpperCase(), 360 + 300 * i, 420, 255, C[fingerRow[i]]]));
  [..."asdfghjkl;:]"].forEach((c, i) => keys.push([c, c.toUpperCase(), 480 + 300 * i, 720, 255, C[fingerRow[i]]]));
  // Key(47) は「ろ」(\_) のキーで表示なし
  [..."zxcvbnm,./\u0000"].forEach((c, i) => keys.push([c, c === "\u0000" ? "" : c.toUpperCase(), 600 + 300 * i, 1020, 255, C[fingerRow[i]]]));
  keys.push(["\u0001", "", 120, 1020, 435, null]); // 左 Shift (Key 48)
  keys.push(["\u0002", "", 3900, 1020, 435, null]); // 右 Shift (Key 49)
  keys.push([" ", "", 1800, 1320, 855, null]); // スペース (Key 50)
  keys.push(["\b", "BS", 4140, 120, 360, "#ffffff"]); // Key 51
  return keys;
})();

/** キーボードの絵。next = 打つ文字 ('_' は区切り = スペース)、needBs = BS も点ける */
export function KeyBoard({ next, needBs }: { next: string | null; needBs: boolean }) {
  let n = next === "_" ? " " : next;
  // Module1.proc_52F7B4: 大文字・$・' は反対の手の Shift も点ける (左手の文字は右 Shift = Key 49)
  let shift: string | null = null;
  if (n && /^[A-Z]$/.test(n)) {
    shift = "HIJKLMNOPUY".includes(n) ? "\u0001" : "\u0002";
    n = n.toLowerCase();
  } else if (n === "$") {
    [n, shift] = ["4", "\u0002"];
  } else if (n === "'") {
    [n, shift] = ["7", "\u0001"];
  }
  return (
    <div class="layer kb">
      {KEYS.map(([c, label, x, y, w, col]) => {
        const hit = c === "\b" ? needBs : c === "\u0001" || c === "\u0002" ? shift === c : n === c;
        return (
          <div class={`pg kb-key ${hit ? "hit" : ""}`} style={{ ...box(x, y, w, 255), background: hit ? undefined : bg(col ?? undefined) }}>
            {label}
          </div>
        );
      })}
    </div>
  );
}
