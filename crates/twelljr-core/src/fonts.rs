//! フォント設定 (mnuFont) の選択肢と、その書体が OS にあるか。
//! 書体の読み込み方は画面ごとに違う (egui はファイルを読み、Tauri は CSS の font-family で指定する) ので、ここには置かない。

use std::path::PathBuf;

/// フォント設定 (mnuFontA): 0 = ゴシック、1 = 明朝、2 = UI Gothic。
/// 原版は g_6300EC(1) (ＭＳ Ｐゴシック 系) と g_6300EC(2) (ＭＳ ゴシック 系) を組で切り替える
pub const FONT_SETS: [&str; 3] = ["ゴシック(G)", "明朝(M)", "UI Gothic(U)"];

/// Tauri 版・Web 版のフォント設定の選択肢。書体を同梱するので OS に関係なくどれも選べる。
/// 2 は MS UI Gothic の代わりに丸ゴシック (Zen Maru Gothic) にする (ui/src/styles/base.css)
pub const BUNDLED_FONT_SETS: [&str; 3] = ["ゴシック(G)", "明朝(M)", "丸ゴシック(U)"];

/// 明朝・UI Gothic の書体ファイルの候補 (パス, ttc 内の番号)。
/// `fixed` = ＭＳ ゴシック 系 (等幅)、false = ＭＳ Ｐゴシック 系 (プロポーショナル)。set 0 (ゴシック) は空
pub fn set_candidates(fixed: bool, set: u8) -> Vec<(PathBuf, u32)> {
    let win = |f: &str| PathBuf::from(format!("C:\\Windows\\Fonts\\{f}"));
    match set {
        1 => {
            let mut v = vec![(win("msmincho.ttc"), if fixed { 0 } else { 1 })]; // ＭＳ 明朝 / ＭＳ Ｐ明朝
            v.push((PathBuf::from("/System/Library/Fonts/ヒラギノ明朝 ProN.ttc"), 0));
            for p in [
                if fixed { "/usr/share/fonts/opentype/ipafont-mincho/ipam.ttf" } else { "/usr/share/fonts/opentype/ipafont-mincho/ipamp.ttf" },
                "/usr/share/fonts/opentype/noto/NotoSerifCJK-Regular.ttc",
                "/usr/share/fonts/noto-cjk/NotoSerifCJK-Regular.ttc",
            ] {
                v.push((PathBuf::from(p), 0));
            }
            v
        }
        2 => vec![(win("msgothic.ttc"), 1)], // MS UI Gothic (Windows だけ)
        _ => vec![],
    }
}

/// そのフォント設定の書体が OS にあるか (原版も Screen.Fonts にあるものだけメニューを有効にする)
pub fn available(set: u8) -> bool {
    set == 0 || [true, false].iter().all(|&k| set_candidates(k, set).iter().any(|(p, _)| p.exists()))
}
