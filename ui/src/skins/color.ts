// 配色の計算に使う小さな色の道具 (#rrggbb だけを扱う)

export type Rgb = [number, number, number];

export function parse(hex: string): Rgb {
  let h = hex.replace("#", "");
  if (h.length === 3) h = [...h].map((c) => c + c).join("");
  const n = parseInt(h.slice(0, 6), 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

export function hex([r, g, b]: Rgb): string {
  const c = (v: number) => Math.round(Math.min(255, Math.max(0, v))).toString(16).padStart(2, "0");
  return `#${c(r)}${c(g)}${c(b)}`;
}

/** a を t、b を 1 - t の割合で混ぜる */
export function mix(a: string, b: string, t: number): string {
  const x = parse(a);
  const y = parse(b);
  return hex([0, 1, 2].map((i) => x[i] * t + y[i] * (1 - t)) as Rgb);
}

/** 相対輝度 (0 = 黒, 1 = 白) */
export function luminance(c: string): number {
  const f = (v: number) => {
    const s = v / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  };
  const [r, g, b] = parse(c);
  return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b);
}

/** 暗い色か (白い文字のほうが読みやすいか) */
export function isDark(c: string): boolean {
  return luminance(c) < 0.32;
}

/** c の上に載せる文字の色 (白か黒) */
export function onColor(c: string): string {
  return isDark(c) ? "#ffffff" : "#000000";
}

export const isHex = (s: string) => /^#[0-9a-fA-F]{6}$/.test(s);
