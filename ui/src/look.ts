// スキン (部品の形)・配色・ページの背景・フォント設定を <html> に当てる。
// 形とフォントはクラス (styles/ の CSS)、配色と背景は CSS 変数 (skins/ で作る)

import { useEffect, useState } from "preact/hooks";
import type { Skin } from "./api";
import { findBackdrop } from "./skins/backdrops";
import { onPageImage, pageImageVersion } from "./skins/pageImage";
import { findPalette, paletteVars } from "./skins/palettes";

export interface LookArgs {
  skin: Skin;
  fontSet: number;
  palette?: string;
  pageBg?: string;
}

const SKINS: Skin[] = ["Modern", "Classic", "Flat", "Emboss"];
let last = "";
let lastLook: LookArgs | null = null;
let version = 0;
const subs = new Set<(v: number) => void>();

export function applyLook(look: LookArgs) {
  const key = JSON.stringify([look.skin, look.fontSet, look.palette ?? "", look.pageBg ?? "", pageImageVersion()]);
  lastLook = look;
  if (key === last) return;
  last = key;
  const root = document.documentElement;
  const c = root.classList;
  // フラット・エンボスはモダンの上に重ねる (skin-modern も付ける)
  for (const s of SKINS) c.toggle(`skin-${s.toLowerCase()}`, s === look.skin || (s === "Modern" && look.skin !== "Classic"));
  for (const i of [0, 1, 2]) c.toggle(`font-set-${i}`, i === look.fontSet);
  const vars = paletteVars(findPalette(look.palette ?? "", look.skin));
  for (const [k, v] of Object.entries(vars)) root.style.setProperty(k, v);
  root.style.colorScheme = vars["--scheme"];
  // 明るい配色と暗い配色で形の CSS を分けたいとき用 (エンボスの光と影など)
  c.toggle("scheme-dark", vars["--scheme"] === "dark");
  // ページの背景 (Web 版だけ見える)。配色に合わせるときは配色のページの色
  const b = findBackdrop(look.pageBg ?? "");
  root.style.setProperty("--page-bg", b ? b.bg : vars["--page"]);
  root.style.setProperty("--page-size", b?.size ?? "auto");
  root.style.setProperty("--page-note", b ? (b.dark ? "rgb(255 255 255 / 85%)" : "#333333") : vars["--page-ink"]);
  version++;
  for (const f of subs) f(version);
}

// 自分で選んだ画像が読めた・変わったら当て直す (背景に使っていなくても、スキンの設定の見本を描き直すため)
onPageImage(() => {
  if (lastLook) applyLook(lastLook);
});

/** 配色が変わるたびに変わる数 (canvas に描く画面が描き直すのに使う) */
export function useLookVersion(): number {
  const [v, set] = useState(version);
  useEffect(() => {
    subs.add(set);
    return () => void subs.delete(set);
  }, []);
  return v;
}
