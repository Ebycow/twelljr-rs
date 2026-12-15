// イータイピング (e-typing) の腕試しのスコア・レベルへの換算 (移植版だけの機能。記録詳細の [F8])。
//
// スコア = WPM × 正確率³ (e-typing の式)。e-typing の腕試しは語の区切りでスペースを打たないので、
// 打鍵数は 400 打から区切りのスペースを除いた数にし、区切りにかかった時間は次の語へ移る時間とみなしてタイムに含める。
//   WPM    = 打鍵数 ÷ タイム (秒) × 60
//   正確率 = 打鍵数 ÷ (打鍵数 + ミス数)   (区切りでのミスも数える)
// 表示は小数を切り捨てた整数。
//
// レベル表: E- 〜 Professor は e-typing のヘルプ (help/015.asp) とタイピングチェックのレベル表。
// Professor より上は e-typing が公表していないので、利用者の調べた表 (複数の記事で一致するもの) による。

/** [下限スコア, レベル名] 低い順 */
const LEVELS: [number, string][] = [
  [0, "E-"],
  [22, "E"],
  [39, "E+"],
  [56, "D-"],
  [73, "D"],
  [90, "D+"],
  [107, "C-"],
  [124, "C"],
  [141, "C+"],
  [158, "B-"],
  [175, "B"],
  [192, "B+"],
  [209, "A-"],
  [226, "A"],
  [243, "A+"],
  [260, "S"],
  [277, "Good!"],
  [300, "Fast"],
  [325, "Thunder"],
  [350, "Ninja"],
  [375, "Comet"],
  [400, "Professor"],
  [450, "LaserBeam"],
  [500, "EddieVH"],
  [550, "Meijin"],
  [600, "Rocket"],
  [650, "Tatujin"],
  [700, "Jedi"],
  [750, "Godhand"],
  [800, "Joker"],
];

export interface ETyping {
  score: number;
  level: string;
  /** 打/分 */
  wpm: number;
  /** 0..1 */
  accuracy: number;
  /** スペースを除いた打鍵数 */
  keys: number;
}

/** e-typing のスコアのレベル */
export function etypingLevel(score: number): string {
  let name = LEVELS[0][1];
  for (const [lo, n] of LEVELS) if (score >= lo) name = n;
  return name;
}

/** chars = 400 打の文字 ('_' は語の区切り)、time = タイム (秒)、misses = ミス数 */
export function etyping(chars: string[], time: number, misses: number): ETyping {
  const keys = chars.filter((c) => c !== "_").length;
  const wpm = (keys / Math.max(time, 1e-6)) * 60;
  const accuracy = keys / Math.max(keys + misses, 1);
  const score = Math.floor(wpm * accuracy ** 3 + 1e-9);
  return { score, level: etypingLevel(score), wpm, accuracy, keys };
}
