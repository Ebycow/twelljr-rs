// Web 版のページの背景 (画面の外)。id は設定 (Settings::page_bg) に残るので変えない。
// "" は配色に合わせる。"#rrggbb" は自分で選んだ単色、"#rrggbb:#rrggbb" は自分で選んだ 2 色のグラデーション、
// "image" はファイル選択で選んだ画像 (画像そのものは pageImage.ts が IndexedDB に置く)

import { isDark, isHex, mix } from "./color";
import { ensurePageImage, pageImageDark, pageImageUrl } from "./pageImage";

export interface Backdrop {
  id: string;
  name: string;
  group: string;
  /** CSS の background (重ねる層をカンマで区切る) */
  bg: string;
  /** background-size (模様の繰り返しの大きさ) */
  size?: string;
  /** 下の注意書きを白で書くか */
  dark: boolean;
}

export const BACKDROP_GROUPS = ["単色", "グラデーション", "模様"] as const;

/** 自分で選んだ画像の id と、一覧での組 */
export const IMAGE_ID = "image";
export const IMAGE_GROUP = "画像";

const solid = (id: string, name: string, c: string): Backdrop => ({ id, name, group: "単色", bg: c, dark: isDark(c) });
const grad = (id: string, name: string, bg: string, dark: boolean): Backdrop => ({ id, name, group: "グラデーション", bg, dark });
const pat = (id: string, name: string, bg: string, size: string, dark: boolean): Backdrop => ({ id, name, group: "模様", bg, size, dark });

export const BACKDROPS: Backdrop[] = [
  solid("white", "白", "#ffffff"),
  solid("smoke", "薄い灰", "#e6e7ea"),
  solid("gray", "灰", "#9a9ca1"),
  solid("graphite", "濃い灰", "#4a4c52"),
  solid("black", "黒", "#0b0b0c"),
  solid("navy", "紺", "#14213d"),
  solid("indigo", "藍", "#264d73"),
  solid("blue", "青", "#2f6fde"),
  solid("sky", "水色", "#a9d6f5"),
  solid("teal", "青緑", "#008080"),
  solid("green", "緑", "#2e8b57"),
  solid("lime", "若草", "#b5e08b"),
  solid("mintcream", "ミント", "#c8f0dc"),
  solid("yellow", "黄", "#ffe066"),
  solid("cream", "クリーム", "#f6ecd2"),
  solid("beige", "ベージュ", "#dccbb0"),
  solid("orange", "橙", "#f59e42"),
  solid("red", "赤", "#c8283c"),
  solid("pink", "ピンク", "#f7b6cf"),
  solid("rose", "ローズ", "#d94f7c"),
  solid("purple", "紫", "#6c4ab6"),
  solid("lilac", "藤色", "#c9b6e8"),
  solid("brown", "茶", "#6b4a2b"),
  solid("olive", "オリーブ", "#7a7a3a"),
  // 暗めのもの (鮮やかさを抑え、画面が浮いて見える)
  solid("sumi", "墨", "#1c1c1e"),
  solid("nibi", "鈍色", "#3b3d40"),
  solid("kachi", "褐色", "#1e2433"),
  solid("tetsu", "鉄色", "#1f3333"),
  solid("fukamidori", "深緑", "#16291f"),
  solid("enji", "臙脂", "#3d1418"),
  solid("ebicha", "葡萄茶", "#3a1f2b"),
  solid("kogecha", "焦茶", "#2a1d15"),

  grad("asayake", "朝焼け", "linear-gradient(160deg, #ffd1a9 0%, #ff9a8b 45%, #a18cd1 100%)", false),
  grad("yuyake", "夕焼け", "linear-gradient(180deg, #2b1055 0%, #d53369 55%, #ffb347 100%)", true),
  grad("yoake", "夜明け", "linear-gradient(180deg, #0f2027 0%, #2c5364 60%, #f8b88b 100%)", true),
  grad("umi", "海", "linear-gradient(180deg, #a1e3ff 0%, #2b86c5 55%, #0b3d6e 100%)", true),
  grad("aozora", "青空", "linear-gradient(180deg, #4facfe 0%, #b9e6ff 70%, #ffffff 100%)", false),
  grad("mori", "森", "linear-gradient(160deg, #134e5e 0%, #71b280 100%)", true),
  grad("aurora", "オーロラ", "radial-gradient(ellipse at 20% 10%, #3ef2c0 0%, transparent 45%), radial-gradient(ellipse at 80% 20%, #8a5cff 0%, transparent 50%), linear-gradient(180deg, #06142e 0%, #0b2a4a 100%)", true),
  grad("sakura", "桜", "linear-gradient(135deg, #fff0f5 0%, #ffc2d6 50%, #f78fb3 100%)", false),
  grad("niji", "虹", "linear-gradient(120deg, #ff8a8a, #ffc26b, #fff27a, #8ef0a0, #7ac8ff, #b48bff)", false),
  grad("uchu", "宇宙", "radial-gradient(ellipse at 70% 30%, #3a1c71 0%, transparent 55%), radial-gradient(ellipse at 20% 80%, #0f4c75 0%, transparent 50%), #05010f", true),
  grad("bara", "薔薇", "linear-gradient(135deg, #42032c 0%, #d10363 60%, #ff7aa2 100%)", true),
  grad("kankitsu", "柑橘", "linear-gradient(135deg, #fff35c 0%, #ffb347 50%, #ff7b39 100%)", false),
  grad("koori", "氷", "linear-gradient(135deg, #e0f7ff 0%, #a6e1fa 50%, #6fb7e8 100%)", false),
  grad("honoo", "炎", "linear-gradient(0deg, #ff4e00 0%, #ec9f05 60%, #2b0a00 100%)", true),
  grad("budou", "葡萄", "linear-gradient(160deg, #2a0845 0%, #6441a5 100%)", true),
  grad("sabaku", "砂漠", "linear-gradient(180deg, #f6d365 0%, #fda085 100%)", false),
  grad("setsugen", "雪原", "linear-gradient(180deg, #dfe9f3 0%, #ffffff 100%)", false),
  grad("shinkai", "深海", "linear-gradient(180deg, #0f3a5f 0%, #020b1a 100%)", true),
  grad("lemonade", "レモネード", "linear-gradient(135deg, #fdfcbf 0%, #d4fc79 50%, #96e6a1 100%)", false),
  grad("tasogare", "黄昏", "linear-gradient(180deg, #355c7d 0%, #6c5b7b 50%, #c06c84 100%)", true),
  // 暗めのもの (鮮やかさを抑え、画面が浮いて見える)
  grad("yozora", "夜空", "linear-gradient(180deg, #0b1229 0%, #1d2b4f 100%)", true),
  grad("tsukiyo", "月夜", "radial-gradient(circle at 78% 18%, #4a5878 0%, transparent 28%), linear-gradient(180deg, #0b1020 0%, #18213a 100%)", true),
  grad("mayonaka", "真夜中", "radial-gradient(ellipse at 50% 0%, #1e2a44 0%, #07090f 75%)", true),
  grad("yoi", "宵", "linear-gradient(180deg, #1b1530 0%, #3b2846 100%)", true),
  grad("yozakura", "夜桜", "linear-gradient(160deg, #1a1022 0%, #4a2238 100%)", true),
  grad("yorunomori", "夜の森", "linear-gradient(180deg, #0c1a14 0%, #23402f 100%)", true),
  grad("kokutan", "黒檀", "linear-gradient(135deg, #1a1a1a 0%, #2e2a27 100%)", true),
  grad("nokoribi", "残り火", "radial-gradient(ellipse at 50% 110%, #5a1e0c 0%, transparent 60%), #120806", true),
  grad("kokuban", "黒板", "radial-gradient(ellipse at 50% 40%, #2c4136 0%, #1b2a23 100%)", true),

  pat("mizutama", "水玉", "radial-gradient(circle, #ffffff 22%, transparent 23%) 0 0, radial-gradient(circle, #ffffff 22%, transparent 23%) 16px 16px, #ff9fb8", "32px 32px", false),
  pat("kotsubu", "小つぶ", "radial-gradient(circle, rgb(0 0 0 / 14%) 1.2px, transparent 1.6px), #f4f1ea", "12px 12px", false),
  pat("stripe", "ストライプ", "repeating-linear-gradient(90deg, #cfe6ff 0 14px, #ffffff 14px 28px)", "auto", false),
  pat("naname", "ななめ縞", "repeating-linear-gradient(45deg, #ffd85c 0 12px, #2b2b2b 12px 24px)", "auto", true),
  pat("yokojima", "横じま", "repeating-linear-gradient(0deg, #1d3557 0 10px, #e63946 10px 20px, #f1faee 20px 30px)", "auto", true),
  pat("koshi", "格子", "linear-gradient(rgb(255 255 255 / 25%) 2px, transparent 2px), linear-gradient(90deg, rgb(255 255 255 / 25%) 2px, transparent 2px), #2b4b65", "28px 28px", true),
  pat("hougan", "方眼紙", "linear-gradient(#bfe0c8 1px, transparent 1px), linear-gradient(90deg, #bfe0c8 1px, transparent 1px), #fbfff9", "16px 16px", false),
  pat("ichimatsu", "市松", "conic-gradient(#2c6e49 25%, #e9f5db 0 50%, #2c6e49 0 75%, #e9f5db 0)", "40px 40px", true),
  pat("gingham", "ギンガム", "linear-gradient(90deg, rgb(220 40 60 / 45%) 50%, transparent 50%), linear-gradient(rgb(220 40 60 / 45%) 50%, transparent 50%), #ffffff", "24px 24px", false),
  pat("note", "ノート", "linear-gradient(transparent 27px, #a8c8f0 28px), #fffef8", "100% 28px", false),
  pat("seigaiha", "青海波", "radial-gradient(circle at 50% 100%, #1d4e89 0 6px, #ffffff 6px 9px, #1d4e89 9px 13px, #ffffff 13px 16px, #1d4e89 16px 20px, transparent 20px), radial-gradient(circle at 0 50%, #1d4e89 0 6px, #ffffff 6px 9px, #1d4e89 9px 13px, #ffffff 13px 16px, #1d4e89 16px 20px, transparent 20px), radial-gradient(circle at 100% 50%, #1d4e89 0 6px, #ffffff 6px 9px, #1d4e89 9px 13px, #ffffff 13px 16px, #1d4e89 16px 20px, transparent 20px), #1d4e89", "40px 40px", true),
  pat("hoshi", "星くず", "radial-gradient(1.5px 1.5px at 20px 30px, #ffffff, transparent), radial-gradient(1px 1px at 80px 70px, #ffffff, transparent), radial-gradient(1.5px 1.5px at 130px 20px, #ffe9a8, transparent), radial-gradient(1px 1px at 160px 120px, #ffffff, transparent), radial-gradient(1px 1px at 50px 150px, #cfe3ff, transparent), #0b1026", "180px 180px", true),
  pat("uroko", "鱗", "linear-gradient(135deg, #c9a227 25%, transparent 25%) -16px 0, linear-gradient(225deg, #c9a227 25%, transparent 25%) -16px 0, linear-gradient(315deg, #c9a227 25%, transparent 25%), linear-gradient(45deg, #c9a227 25%, transparent 25%), #fff6d8", "32px 32px", false),
  pat("dia", "ダイヤ", "linear-gradient(135deg, #6c4ab6 25%, transparent 25%) -12px 0, linear-gradient(225deg, #6c4ab6 25%, transparent 25%) -12px 0, linear-gradient(315deg, #6c4ab6 25%, transparent 25%), linear-gradient(45deg, #6c4ab6 25%, transparent 25%), #8d72e1", "24px 24px", true),
  pat("zigzag", "ジグザグ", "linear-gradient(135deg, #ffb703 25%, transparent 25%) -14px 0, linear-gradient(225deg, #ffb703 25%, transparent 25%) -14px 0, linear-gradient(315deg, #023047 25%, transparent 25%), linear-gradient(45deg, #023047 25%, transparent 25%), #219ebc", "28px 28px", true),
  pat("kiji", "木目", "repeating-linear-gradient(90deg, #8b5a2b 0 3px, #9c6a37 3px 9px, #a87440 9px 12px, #94612f 12px 20px)", "auto", true),
  pat("tatami", "畳", "repeating-linear-gradient(90deg, rgb(0 0 0 / 5%) 0 1px, transparent 1px 4px), linear-gradient(#cfd59a, #bcc483)", "auto", false),
  // 暗めのもの (鮮やかさを抑え、画面が浮いて見える)
  pat("yami-mizutama", "暗い水玉", "radial-gradient(circle, rgb(255 255 255 / 9%) 22%, transparent 23%) 0 0, radial-gradient(circle, rgb(255 255 255 / 9%) 22%, transparent 23%) 16px 16px, #1c1f26", "32px 32px", true),
  pat("yami-hougan", "暗い方眼", "linear-gradient(rgb(255 255 255 / 6%) 1px, transparent 1px), linear-gradient(90deg, rgb(255 255 255 / 6%) 1px, transparent 1px), #15181d", "16px 16px", true),
  pat("yami-stripe", "暗い縦縞", "repeating-linear-gradient(90deg, #1d2027 0 14px, #252932 14px 28px)", "auto", true),
  pat("yami-naname", "暗いななめ縞", "repeating-linear-gradient(45deg, #1a1c22 0 10px, #22252d 10px 20px)", "auto", true),
  pat("yami-ichimatsu", "暗い市松", "conic-gradient(#1e2128 25%, #282c35 0 50%, #1e2128 0 75%, #282c35 0)", "40px 40px", true),
  pat("carbon", "カーボン", "linear-gradient(27deg, #151515 5px, transparent 5px) 0 5px, linear-gradient(207deg, #151515 5px, transparent 5px) 10px 0, linear-gradient(27deg, #222222 5px, transparent 5px) 0 10px, linear-gradient(207deg, #222222 5px, transparent 5px) 10px 5px, linear-gradient(90deg, #1b1b1b 10px, transparent 10px), linear-gradient(#1d1d1d 25%, #1a1a1a 25%, #1a1a1a 50%, transparent 50%, transparent 75%, #242424 75%, #242424), #131313", "20px 20px", true),
];

const BY_ID = new Map(BACKDROPS.map((b) => [b.id, b]));

/** 設定の値から背景を引く。"" (配色に合わせる) や知らない id は null */
export function findBackdrop(id: string): Backdrop | null {
  if (id === IMAGE_ID) {
    // 読み終わったら pageImage が知らせるので、それまでは配色のページの色
    void ensurePageImage();
    const u = pageImageUrl();
    const bg = u ? `url("${u}") center / cover no-repeat, var(--page)` : "var(--page)";
    return { id, name: "自分で選んだ画像", group: IMAGE_GROUP, bg, size: "cover", dark: u ? pageImageDark() : false };
  }
  const m = /^(#[0-9a-fA-F]{6})(?::(#[0-9a-fA-F]{6}))?$/.exec(id);
  if (m) {
    const [a, b] = [m[1], m[2]];
    if (!b) return { id, name: "自分で選んだ色", group: "", bg: a, dark: isDark(a) };
    return { id, name: "自分で選んだグラデーション", group: "", bg: `linear-gradient(160deg, ${a} 0%, ${b} 100%)`, dark: isDark(mix(a, b, 0.5)) };
  }
  return BY_ID.get(id) ?? null;
}

export { isHex };
