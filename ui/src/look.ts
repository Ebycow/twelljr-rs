// スキンとフォント設定を <html> のクラスにする。色・枠・書体は styles/ の CSS 変数で決まる

import type { Skin } from "./api";

export function applyLook(skin: Skin, fontSet: number) {
  const c = document.documentElement.classList;
  c.toggle("skin-modern", skin === "Modern");
  c.toggle("skin-classic", skin === "Classic");
  for (const i of [0, 1, 2]) c.toggle(`font-set-${i}`, i === fontSet);
}
