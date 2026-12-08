// 記録詳細のグラフ・速度メーターで位置ごとに引く値 (twelljr-core detail::Data のメソッドと同じ式)

import type { DetailData } from "../../api";

export const range = (d: DetailData) => Math.max(d.top - d.worst, 1e-6);
/** 平均の速さ (打/分) */
export const avgSpeed = (d: DetailData) => 24000 / d.time;
const win20 = (d: DetailData, i: number) => (i === 19 ? d.cum[19] : d.cum[i] - d.cum[i - 20]);
/** i 打目までの 20 打の速さ (打/分) */
export const inst = (d: DetailData, i: number) => 1_200_000 / Math.max(win20(d, i), 1);
/** 20 打の 400 打換算のタイム (レベル判定用) */
export const instTime = (d: DetailData, i: number) => win20(d, i) * 0.02;
/** i 打目までの平均の速さ (打/分) */
export const avg = (d: DetailData, i: number) => (60000 * (i + 1)) / Math.max(d.cum[i], 1);
export const avgTime = (d: DetailData, i: number) => (d.cum[i] * 0.4) / (i + 1);
