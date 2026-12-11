// このソフトについて (移植版だけの画面。原版の配置はないので 6600×3000 twips で作った)。
// 版・非公式の移植であること・データの保存先を出す。中身は twelljr-app views.rs

import { box, tw } from "../../main/logic";
import { closeWindow, Text, useCloseKeys, useFit, useScreen, WLine } from "../common";

interface AboutView {
  title: string;
  version: string;
  /** 短いハッシュ。git の外でビルドしたときは空 */
  commit: string;
  dir: string;
}

export function About() {
  const s = useScreen<AboutView>();
  const ref = useFit(s?.look.zoom);
  const v = s?.body;
  useCloseKeys(closeWindow, ["Escape"]);
  return (
    <div ref={ref} class="screen sub form" style={{ width: tw(6600), height: tw(3000) }}>
      {v && (
        <>
          <Text l={240} t={240} pt={14} style={{ fontWeight: 700 }}>
            TWellJR for Rust
          </Text>
          <Text l={3240} t={330} pt={10}>
            ver {v.version}
          </Text>
          <Text l={240} t={720} w={6120} h={480} cls="pg wrap" pt={9} style={{ lineHeight: 1.4 }}>
            タイプウェル国語Ｒ ver2.2.3 (坂口 友樹 / GANGAS) の動作を解析して作り直した、非公式の移植版です。
          </Text>
          <Text l={240} t={1260} w={6120} h={480} cls="pg wrap" pt={9} style={{ lineHeight: 1.4 }}>
            語句データと判定ロジックは元のソフトから取り出したものです。全国ランキング機能は省いています。
          </Text>
          <WLine l={240} t={1830} w={6120} />
          <Text l={240} t={1950} pt={9} c="#555">
            データの保存先
          </Text>
          {v.commit && (
            <Text l={3240} t={1950} w={3120} pt={9} c="#555" style={{ textAlign: "right" }}>
              コミット {v.commit}
            </Text>
          )}
          <Text l={240} t={2190} w={4920} h={540} cls="pg wrap sel" pt={9} c="#555" style={{ lineHeight: 1.3, wordBreak: "break-all" }}>
            {v.dir}
          </Text>
          <button class="btn" style={box(5385, 2385, 975, 375)} tabIndex={-1} onClick={closeWindow}>
            OK
          </button>
        </>
      )}
    </div>
  );
}
