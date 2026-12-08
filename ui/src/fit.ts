// 窓の中に見えている大きさを、画面の要素の大きさに合わせる。
// 指定した窓の大きさのうち、タイトルバーやメニューバーに取られる分は OS や版で違うので、実際に測って足りない分を伝える

import { api } from "./api";

/** el がちょうど収まるよう窓の大きさを直す。zoom は WebView の拡大率 */
export function fitTo(el: HTMLElement | null, zoom = 1) {
  if (!el) return;
  // 窓の大きさが変わりきってから測る
  setTimeout(() => {
    const dw = el.offsetWidth - window.innerWidth;
    const dh = el.offsetHeight - window.innerHeight;
    if (Math.abs(dw) >= 1 || Math.abs(dh) >= 1) api.fitWindow(dw * zoom, dh * zoom);
  }, 120);
}
