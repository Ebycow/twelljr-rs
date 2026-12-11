// 画面のコードに書いた原版の色 (VB の色) を、配色の CSS 変数に読み替える。
// 白地の画面のために決めた色なので、暗い配色でもそのまま読めるよう、よく使う色は配色ごとの色にする

const FG: Record<string, string> = {
  "#000": "var(--ink)",
  "#000000": "var(--ink)",
  "#404040": "var(--ink-2)",
  "#555": "var(--ink-note)",
  "#808080": "var(--mute)",
  "#a0a0a0": "var(--dim)",
  "#000040": "var(--frame-cap)",
  "#000080": "var(--c-navy)",
  "#800000": "var(--c-maroon)",
  "#ff0000": "var(--c-red)",
  "#c00000": "var(--c-red2)",
  "#0000ff": "var(--c-blue)",
  "#0000c0": "var(--blue-word)",
  "#400040": "var(--c-plum)",
  "#0a3761": "var(--c-class)",
};

const BG: Record<string, string> = {
  "#fff": "var(--paper)",
  "#ffffff": "var(--paper)",
  "#e0e0e0": "var(--d-sep)",
  "#f0f0f0": "var(--face)",
};

/**
 * 白地の上の文字の色。決まった色は配色の変数にし、ほかの色 (種目の色など) は暗い配色では文字の色に寄せる。
 * 白 (#fff) は色の付いた帯の上の文字なのでそのまま
 */
export function fg(c: string | undefined): string | undefined {
  if (!c || !c.startsWith("#")) return c;
  const k = c.toLowerCase();
  if (k === "#fff" || k === "#ffffff") return c;
  return FG[k] ?? `color-mix(in srgb, ${c} var(--text-keep), var(--ink))`;
}

/** 欄の地の色。白は欄の色、淡い色 (速い語・遅い語など) は暗い配色では欄の色に寄せる */
export function bg(c: string | undefined): string | undefined {
  if (!c || !c.startsWith("#")) return c;
  return BG[c.toLowerCase()] ?? `color-mix(in srgb, ${c} var(--tint-keep), var(--paper))`;
}

/** canvas に描くときの変数の値 */
export function cssVar(name: string): string {
  return getComputedStyle(document.documentElement).getPropertyValue(name).trim();
}

/** CSS の色 (変数・color-mix を含む) を canvas で使える色にする */
export function resolve(css: string | undefined): string {
  const probe = document.createElement("span");
  probe.style.color = css ?? "";
  document.body.appendChild(probe);
  const c = getComputedStyle(probe).color;
  probe.remove();
  return c;
}
