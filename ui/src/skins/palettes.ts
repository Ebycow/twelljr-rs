// 配色 (Tauri 版・Web 版)。地の色・差し色などの少しの色から、画面で使う CSS 変数をすべて作る。
// id は設定 (Settings::palette) に残るので変えない。"" は形ごとの既定 (クラシックは classic、ほかは modern)。
// "custom:#地の色:#差し色" は「自分で選ぶ」で作った配色

import { isDark, isHex, mix, onColor } from "./color";

export interface Palette {
  id: string;
  name: string;
  group: string;
  /** 画面の地の色 */
  face: string;
  /** 差し色 (選んだ行・既定のボタン・メニュー) */
  accent: string;
  /** 白い欄 (数値・かな欄・一覧) の色。なければ地の色から作る */
  paper?: string;
  /** 文字の色。なければ地の色の明暗で黒か白 */
  ink?: string;
  /** Web 版のページの背景 (背景を「配色に合わせる」にしたとき) */
  page?: string;
  /** 文字の色を 1 色にそろえる (端末風など)。ミスの赤だけは残す */
  mono?: boolean;
  /** 作った変数を上書きする (名前は -- を付けない) */
  over?: Record<string, string>;
}

export const GROUPS = ["定番", "パステル", "和の色", "自然", "ダーク", "レトロ", "ビビッド", "くっきり"] as const;

type Opt = Omit<Palette, "id" | "name" | "group" | "face" | "accent">;
const P = (group: string) => (id: string, name: string, face: string, accent: string, o: Opt = {}): Palette => ({ id, name, group, face, accent, ...o });

const std = P("定番");
const pastel = P("パステル");
const wa = P("和の色");
const nat = P("自然");
const dark = P("ダーク");
const retro = P("レトロ");
const vivid = P("ビビッド");
const hc = P("くっきり");

export const PALETTES: Palette[] = [
  // 今までのモダン・クラシックと同じ色 (値を固定する)
  std("modern", "モダン", "#f2f3f5", "#3b6fd8", {
    paper: "#ffffff",
    page: "#d9dce1",
    over: {
      line: "#d0d4da",
      "btn-line": "#c2c7cf",
      "btn-face": "#ffffff",
      "btn-hover": "#f8f9fb",
      "btn-press": "#e4e7eb",
      red: "#e52020",
      ahead: "#255df0",
      behind: "#f7d02c",
      "kana-rule": "#eef0f3",
      "cur-line": "#2b3038",
      "title-bg": "#e8ebf0",
      "title-ink": "#333333",
      "tip-bg": "#ffffff",
      "page-ink": "#444444",
      "menu-bg": "#ffffff",
      "menu-line": "#b8bcc4",
      "menu-hot": "#3b6fd8",
      veil: "rgb(20 24 32 / 6%)",
    },
  }),
  std("classic", "クラシック", "#f0f0f0", "#3399ff", {
    paper: "#ffffff",
    page: "#8f8f8f",
    over: {
      line: "#a0a0a0",
      "btn-line": "#696969",
      "btn-face": "#f0f0f0",
      red: "#ff0000",
      ahead: "#0000ff",
      behind: "#ffff0f",
      "kana-rule": "#e8e8e8",
      "cur-line": "#000000",
      "bevel-hi": "#ffffff",
      "bevel-lo": "#a0a0a0",
      "bevel-dk": "#696969",
      "bevel-xd": "#404040",
      "bar-1": "#0a246a",
      "bar-2": "#a6caf0",
      "tip-bg": "#ffffe1",
      "page-ink": "#ffffff",
      "menu-bg": "#d4d0c8",
      "menu-hot": "#0a246a",
      "window-edge": "#d4d0c8",
    },
  }),
  std("snow", "まっしろ", "#ffffff", "#2f6fde", { page: "#e9ebee" }),
  std("silver", "銀", "#e4e6ea", "#4f6585", { page: "#b9bec7" }),
  std("desk", "懐かしの机", "#d4d0c8", "#0a246a", { paper: "#ffffff", page: "#008080", over: { "menu-bg": "#d4d0c8", "window-edge": "#d4d0c8" } }),
  std("kraft", "生成りの紙", "#f4efe3", "#8a6a3c", { paper: "#fffdf7", ink: "#2b2116", page: "#d8ccb0" }),
  std("sepia", "セピア", "#eadbc4", "#8b5a2b", { paper: "#f7eedf", ink: "#3b2a1a", page: "#b89770" }),

  pastel("sakura", "さくら", "#fdf0f3", "#e0608a", { page: "#f6c9d6" }),
  pastel("momo", "もも", "#fff0ea", "#f07a62", { page: "#ffd3c4" }),
  pastel("lavender", "ラベンダー", "#f3effc", "#8a6ad8", { page: "#d9cdf5" }),
  pastel("sumire", "すみれ", "#efeaf7", "#6b4fb8", { page: "#cbbde8" }),
  pastel("sora", "そら", "#eef6fd", "#3a8ee6", { page: "#bfdcf7" }),
  pastel("mizu", "みずいろ", "#eafafb", "#1a9fac", { page: "#bde9ec" }),
  pastel("mint", "ミント", "#ebf9f2", "#2fae7a", { page: "#bfead4" }),
  pastel("wakaba", "わかば", "#f2f9e6", "#5f9a22", { page: "#d4ebb0" }),
  pastel("lemon", "レモン", "#fffbe0", "#c99a00", { page: "#f7ea9e" }),
  pastel("cream", "クリーム", "#fdf8ec", "#c98a2b", { page: "#f1e2bf" }),
  pastel("apricot", "アプリコット", "#fff3e3", "#ec8a20", { page: "#fbd6a8" }),
  pastel("wataame", "わたあめ", "#f6f0fb", "#e07ab8", { page: "#e8d6f3" }),
  pastel("sherbet", "シャーベット", "#f0fbfa", "#ff7a6a", { page: "#ffd9cf" }),

  wa("ai", "藍", "#e8edf4", "#165e83", { page: "#2b4b65" }),
  wa("asagi", "浅葱", "#e7f4f5", "#00939e", { page: "#7fc4c9" }),
  wa("matcha", "抹茶", "#eef1e2", "#6f7f2f", { page: "#a7b37a" }),
  wa("moegi", "萌黄", "#f1f6e2", "#6f950a", { page: "#c3d88b" }),
  wa("yamabuki", "山吹", "#fdf5e0", "#d99600", { page: "#f5cf6a" }),
  wa("shu", "朱", "#fbefe9", "#d9481f", { page: "#e9a58c" }),
  wa("sakuranezu", "桜鼠", "#f3ebeb", "#a8707a", { page: "#d8c3c5" }),
  wa("fuji", "藤", "#f1eef8", "#7f6fb8", { page: "#c9bfe3" }),
  wa("edomurasaki", "江戸紫", "#f0ebf3", "#745399", { page: "#9f86b8" }),
  wa("wakatake", "若竹", "#eaf6ef", "#3e9a6a", { page: "#9fd1b3" }),
  wa("uguisu", "鶯", "#f0f0e2", "#7d7c30", { page: "#b9b78a" }),
  wa("kinari", "生成り", "#f7f3e8", "#9c7a4a", { page: "#e3d9c2" }),
  wa("nibi", "鈍色", "#e6e6e3", "#5e5e5a", { page: "#9e9e99" }),
  wa("kuchiba", "朽葉", "#f5eddc", "#a4652a", { page: "#c8a274" }),
  wa("sumi", "墨", "#2a2a2a", "#c8a65a", { ink: "#e8e4da", page: "#151515" }),
  wa("tetsukon", "鉄紺", "#1d2a3a", "#6fa3d8", { ink: "#e6edf5", page: "#0f1824" }),
  wa("enji", "臙脂", "#3b1e24", "#e0707f", { ink: "#f5e8ea", page: "#21090e" }),

  nat("forest", "森", "#eaf1e8", "#2f6b3a", { page: "#3f6e48" }),
  nat("sea", "海", "#e8f3f8", "#0f6fa8", { page: "#2b7fae" }),
  nat("beach", "砂浜", "#faf3e3", "#1b93aa", { page: "#eed9a8" }),
  nat("yuyake", "夕焼け", "#fdf0e6", "#e2572b", { page: "#f29b6c" }),
  nat("yuki", "雪", "#f7f9fc", "#5d80ad", { page: "#dfe7f1" }),
  nat("momiji", "紅葉", "#fbefe4", "#c8411e", { page: "#d98552" }),
  nat("koke", "苔", "#eef0e4", "#5a6e2c", { page: "#8a9a5b" }),
  nat("sango", "珊瑚", "#fff1ee", "#f05a4c", { page: "#ffc2b8" }),
  nat("hyoga", "氷河", "#eef7fa", "#2490bc", { page: "#b4dcea" }),
  nat("sabaku", "砂漠", "#f6ecdb", "#b86f30", { page: "#dcb98a" }),
  nat("hoshizora", "星空", "#1b2240", "#ffd166", { ink: "#e9ecf8", page: "#0c1028" }),
  nat("shinrin", "深い森", "#203026", "#9ccc65", { ink: "#e3efe3", page: "#101a13" }),

  dark("dark", "ダーク", "#2b2d31", "#5b8def", { ink: "#e6e6e6", page: "#1e1f22" }),
  dark("shikkoku", "漆黒", "#121212", "#7c9cff", { paper: "#000000", ink: "#e8e8e8", page: "#000000" }),
  dark("midnight", "ミッドナイト", "#1e2235", "#7aa2f7", { ink: "#dfe3f5", page: "#12152a" }),
  dark("shinkai", "深海", "#0f2a33", "#2ec4d6", { ink: "#d8f1f4", page: "#071a20" }),
  dark("yoru-mori", "夜の森", "#1c2a22", "#66c08a", { ink: "#dcebe0", page: "#0f1914" }),
  dark("budou", "葡萄", "#2a1f36", "#b48cf0", { ink: "#ece4f7", page: "#180f22" }),
  dark("wine", "ワイン", "#301a20", "#e36a7d", { ink: "#f3e4e7", page: "#1c0c11" }),
  dark("choco", "チョコ", "#2e221c", "#d99a5b", { ink: "#f1e6dc", page: "#1a120d" }),
  dark("slate", "スレート", "#2c3440", "#8fb3d9", { ink: "#e3e8ee", page: "#1b2129" }),
  dark("sumibi", "炭火", "#333333", "#ff9f43", { ink: "#eeeeee", page: "#222222" }),
  dark("neon", "ネオン", "#16121f", "#ff3ea5", { ink: "#f2e9ff", page: "#0b0812" }),
  dark("cyber", "サイバー", "#0d1b1e", "#00e5ff", { ink: "#d9fbff", page: "#050d0f" }),
  dark("yoi", "宵", "#2a2440", "#ff8fa3", { ink: "#efe9fa", page: "#1a1530" }),

  retro("term-green", "緑の端末", "#0a140a", "#33ff66", { paper: "#000000", ink: "#33ff66", page: "#000000", mono: true }),
  retro("term-amber", "琥珀の端末", "#140d00", "#ffb000", { paper: "#000000", ink: "#ffb000", page: "#000000", mono: true }),
  retro("bluescreen", "青い画面", "#0000aa", "#ffff55", { paper: "#000088", ink: "#ffffff", page: "#000066", mono: true }),
  retro("lcd", "液晶", "#c4cfa1", "#3d4f22", { paper: "#d0dab0", ink: "#2b3a1a", page: "#8b9a6b", mono: true }),
  retro("kokuban", "黒板", "#2f4a3a", "#ffe066", { paper: "#2a4234", ink: "#f2f2ea", page: "#6b4a2b" }),
  retro("whiteboard", "ホワイトボード", "#fafafa", "#d93636", { ink: "#1d2b4f", page: "#b8bec7" }),
  retro("notebook", "ノート", "#fbfbf6", "#3b6fd8", { ink: "#1c2a4a", page: "#d9d4c4" }),
  retro("shinbun", "新聞", "#ece8de", "#444444", { paper: "#f5f2ea", ink: "#1a1a1a", page: "#bdb7a8", mono: true }),
  retro("crt", "ブラウン管", "#101418", "#ff4fd8", { ink: "#b8f5ff", page: "#05070a" }),

  vivid("v-red", "赤", "#ffe1e1", "#e01e37", { page: "#e01e37" }),
  vivid("v-orange", "橙", "#ffe9d6", "#f07000", { page: "#ff7a00" }),
  vivid("v-yellow", "黄", "#fff6c2", "#c79a00", { page: "#ffd400" }),
  vivid("v-green", "緑", "#dcf5dc", "#13a538", { page: "#13a538" }),
  vivid("v-blue", "青", "#dde9ff", "#1f5fff", { page: "#1f5fff" }),
  vivid("v-purple", "紫", "#eee0ff", "#8a2be2", { page: "#8a2be2" }),
  vivid("v-pink", "ピンク", "#ffe0f0", "#f0207f", { page: "#ff2f92" }),
  vivid("v-cyan", "シアン", "#d9f7ff", "#0098c4", { page: "#00b8e6" }),

  hc("hc-white", "白地に黒", "#ffffff", "#000000", { ink: "#000000", page: "#ffffff", over: { line: "#000000", "btn-line": "#000000", red: "#d00000" } }),
  hc("hc-black", "黒地に白", "#000000", "#ffffff", { ink: "#ffffff", paper: "#000000", page: "#000000", over: { line: "#ffffff", "btn-line": "#ffffff" } }),
  hc("hc-yellow", "黒地に黄", "#000000", "#ffff00", { ink: "#ffff00", paper: "#000000", page: "#000000", mono: true, over: { line: "#ffff00", "btn-line": "#ffff00" } }),
  hc("hc-navy", "紺地に白", "#00205b", "#ffd400", { ink: "#ffffff", paper: "#001640", page: "#000c24", over: { line: "#ffffff", "btn-line": "#ffffff" } }),
];

const BY_ID = new Map(PALETTES.map((p) => [p.id, p]));

/** 設定の値から配色を引く。"" や知らない id は形ごとの既定 */
export function findPalette(id: string, skin: string): Palette {
  const custom = customPalette(id);
  if (custom) return custom;
  return BY_ID.get(id) ?? BY_ID.get(skin === "Classic" ? "classic" : "modern")!;
}

export function customId(face: string, accent: string): string {
  return `custom:${face}:${accent}`;
}

/** "custom:#地の色:#差し色" */
export function customPalette(id: string): Palette | null {
  const m = /^custom:(#[0-9a-fA-F]{6}):(#[0-9a-fA-F]{6})$/.exec(id);
  if (!m) return null;
  return { id, name: "自分で選んだ色", group: "", face: m[1], accent: m[2] };
}

/** 白地なら 1、暗い地ではその分だけ地の色に寄せる色 (ミス・紺などの文字) */
const LIGHT_TEXT = {
  "c-red": "#ff0000",
  "c-red2": "#c00000",
  "c-navy": "#000080",
  "c-maroon": "#800000",
  "c-blue": "#0000ff",
  "c-plum": "#400040",
  "c-class": "#0a3761",
  "blue-word": "#0000c0",
};
const DARK_TEXT = {
  "c-red": "#ff6b6b",
  "c-red2": "#ff7a7a",
  "c-navy": "#a5b4ff",
  "c-maroon": "#ff9d9d",
  "c-blue": "#82a8ff",
  "c-plum": "#e3a8e3",
  "c-class": "#9cc4ee",
  "blue-word": "#8ab4ff",
};

/** 配色から CSS 変数 (名前は -- 付き) をすべて作る */
export function paletteVars(p: Palette): Record<string, string> {
  const face = p.face;
  const dk = isDark(face);
  const ink = p.ink ?? (dk ? "#e8e8e8" : "#000000");
  const paper = p.paper ?? (dk ? mix(face, "#000000", 0.7) : mix(face, "#ffffff", 0.25));
  const accent = p.accent;
  const btnFace = dk ? mix(ink, face, 0.08) : paper;
  const text = p.mono
    ? Object.fromEntries(Object.keys(LIGHT_TEXT).map((k) => [k, k.startsWith("c-red") ? (dk ? "#ff5555" : "#d00000") : mix(accent, ink, 0.5)]))
    : dk
      ? DARK_TEXT
      : LIGHT_TEXT;
  const tint = (c: string) => (dk ? mix(c, paper, 0.28) : c);
  const page = p.page ?? (dk ? mix(face, "#000000", 0.6) : mix(ink, face, 0.12));
  const v: Record<string, string> = {
    face,
    paper,
    ink,
    "ink-text": ink,
    "ink-2": mix(ink, face, 0.75),
    "ink-note": mix(ink, face, 0.67),
    mute: mix(ink, face, 0.5),
    dim: mix(ink, face, 0.37),
    line: mix(ink, face, dk ? 0.24 : 0.16),
    "btn-line": mix(ink, face, dk ? 0.32 : 0.22),
    "btn-face": btnFace,
    "btn-hover": mix(ink, btnFace, dk ? 0.07 : 0.03),
    "btn-press": mix(ink, btnFace, 0.1),
    accent,
    "accent-ink": onColor(accent),
    "bevel-hi": dk ? mix(ink, face, 0.3) : mix("#ffffff", face, 0.85),
    "bevel-lo": dk ? mix("#000000", face, 0.35) : mix("#000000", face, 0.33),
    "bevel-dk": dk ? mix("#000000", face, 0.55) : mix("#000000", face, 0.56),
    "bevel-xd": dk ? mix("#000000", face, 0.75) : mix("#000000", face, 0.73),
    "bar-1": mix(accent, "#000000", 0.55),
    "bar-2": mix(accent, "#ffffff", 0.45),
    "bar-ink": "#ffffff",
    red: dk ? "#ff5a5a" : "#e52020",
    ahead: dk ? "#4d7dff" : "#255df0",
    behind: "#f7d02c",
    "typed-kana": mix(ink, paper, 0.25),
    "typed-romaji": mix(ink, paper, 0.5),
    unreach: mix(ink, paper, 0.5),
    "kana-rule": mix(ink, paper, dk ? 0.12 : 0.07),
    "cur-line": mix(ink, paper, 0.82),
    ...text,
    "frame-cap": p.mono ? ink : mix(accent, ink, dk ? 0.25 : 0.22),
    "d-fast": tint("#c7e1fe"),
    "d-slow": tint("#fed7f0"),
    "d-pick": tint("#ffffc0"),
    "d-sep": mix(ink, paper, 0.12),
    "d-red": text["c-red"],
    "d-blue": text["c-blue"],
    "d-navy": text["c-navy"],
    "d-maroon": text["c-maroon"],
    "d-front": "#8080ff",
    "d-back": "#ff00ff",
    "tint-keep": dk ? "28%" : "100%",
    "text-keep": dk ? "40%" : "100%",
    "tip-bg": dk ? mix(accent, paper, 0.12) : mix("#ffffe1", paper, 0.6),
    "tip-ink": ink,
    "title-bg": mix(ink, face, 0.06),
    "title-ink": mix(ink, face, 0.85),
    "kb-face": mix(ink, paper, 0.06),
    "kb-line": mix(ink, paper, 0.57),
    "menu-bg": paper,
    "menu-ink": ink,
    "menu-line": mix(ink, paper, 0.28),
    "menu-hot": accent,
    "menu-hot-ink": onColor(accent),
    "window-edge": mix(ink, face, 0.2),
    shadow: dk ? "rgb(0 0 0 / 45%)" : "rgb(0 0 0 / 18%)",
    veil: dk ? "rgb(0 0 0 / 25%)" : "rgb(20 24 32 / 6%)",
    page,
    "page-ink": isDark(page) ? "rgb(255 255 255 / 85%)" : "#444444",
    scheme: dk ? "dark" : "light",
  };
  for (const [k, val] of Object.entries(p.over ?? {})) v[k] = val;
  // 上書きした差し色・ページに合わせて、その上の文字を作り直す
  if (p.over?.["menu-hot"] && !p.over["menu-hot-ink"]) v["menu-hot-ink"] = onColor(p.over["menu-hot"]);
  return Object.fromEntries(Object.entries(v).map(([k, val]) => [`--${k}`, val]));
}

/** 並べて見せる見本の 4 色 (地・欄・差し色・文字) */
export function swatch(p: Palette): [string, string, string, string] {
  const v = paletteVars(p);
  return [v["--face"], v["--paper"], v["--accent"], v["--ink"]];
}

export { isHex };
