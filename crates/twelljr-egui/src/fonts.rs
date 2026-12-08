//! 日本語フォントの読み込み。フォントは同梱せず、OS のフォントを実行時に探す。
//!
//! 元ソフトは「ＭＳ ゴシック」(ローマ字・流れる文字) と「ＭＳ Ｐゴシック」(かな・数値) を使う。
//! それぞれに近いフォントを OS ごとに探し、egui のフォントファミリー
//! `gothic` / `pgothic` として登録する。
//! 環境変数 TWELLJR_FONT_GOTHIC / TWELLJR_FONT_PGOTHIC で上書きできる (".ttc:番号" で面を指定)。

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const GOTHIC: &str = "gothic";
pub const PGOTHIC: &str = "pgothic";

/// core の書体の区別 (ＭＳ ゴシック / ＭＳ Ｐゴシック) を egui のフォントファミリー名にする
pub fn fam(f: twelljr_core::stats::Font) -> &'static str {
    match f {
        twelljr_core::stats::Font::Gothic => GOTHIC,
        twelljr_core::stats::Font::PGothic => PGOTHIC,
    }
}

/// (パス, ttc 内の番号)
type Cand = (PathBuf, u32);

/// macOS のダウンロード型フォント (BIZ UD ゴシックなど) は AssetsV2 の下にある
fn mac_asset(name: &str) -> Option<PathBuf> {
    let root = Path::new("/System/Library/AssetsV2");
    for d in std::fs::read_dir(root).ok()?.flatten() {
        if !d.file_name().to_string_lossy().contains("Font") {
            continue;
        }
        for a in std::fs::read_dir(d.path()).ok()?.flatten() {
            let p = a.path().join("AssetData").join(name);
            if p.exists() {
                return Some(p);
            }
        }
    }
    None
}

/// フォント設定 (mnuFontA): 0 = ゴシック、1 = 明朝、2 = UI Gothic。
/// 原版は g_6300EC(1) (ＭＳ Ｐゴシック 系) と g_6300EC(2) (ＭＳ ゴシック 系) を組で切り替える
pub const FONT_SETS: [&str; 3] = ["ゴシック(G)", "明朝(M)", "UI Gothic(U)"];

/// 明朝・UI Gothic の候補 (OS に入っているものだけ使う)
fn set_candidates(kind: &str, set: u8) -> Vec<Cand> {
    let win = |f: &str| PathBuf::from(format!("C:\\Windows\\Fonts\\{f}"));
    match set {
        1 => {
            let mut v = vec![(win("msmincho.ttc"), if kind == GOTHIC { 0 } else { 1 })]; // ＭＳ 明朝 / ＭＳ Ｐ明朝
            v.push((PathBuf::from("/System/Library/Fonts/ヒラギノ明朝 ProN.ttc"), 0));
            for p in [
                if kind == GOTHIC { "/usr/share/fonts/opentype/ipafont-mincho/ipam.ttf" } else { "/usr/share/fonts/opentype/ipafont-mincho/ipamp.ttf" },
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
    set == 0 || [GOTHIC, PGOTHIC].iter().all(|k| set_candidates(k, set).iter().any(|(p, _)| p.exists()))
}

fn candidates(kind: &str) -> Vec<Cand> {
    let mut v: Vec<Cand> = Vec::new();
    let env = if kind == GOTHIC { "TWELLJR_FONT_GOTHIC" } else { "TWELLJR_FONT_PGOTHIC" };
    if let Ok(s) = std::env::var(env) {
        let (p, i) = match s.rsplit_once(':') {
            Some((p, i)) if i.chars().all(|c| c.is_ascii_digit()) => (p.to_string(), i.parse().unwrap_or(0)),
            _ => (s.clone(), 0),
        };
        v.push((PathBuf::from(p), i));
    }
    let win = |f: &str| PathBuf::from(format!("C:\\Windows\\Fonts\\{f}"));
    if kind == GOTHIC {
        v.push((win("msgothic.ttc"), 0)); // ＭＳ ゴシック
        if let Some(p) = mac_asset("BIZ_UDGothic.ttc") {
            v.push((p, 0));
        }
        if let Some(p) = mac_asset("OsakaMono.ttf") {
            v.push((p, 0));
        }
        v.push((win("BIZ-UDGothicR.ttc"), 0));
        for p in [
            "/usr/share/fonts/opentype/ipafont-gothic/ipag.ttf",
            "/usr/share/fonts/OTF/ipag.ttf",
            "/usr/share/fonts/truetype/fonts-japanese-gothic.ttf",
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
            "/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc",
        ] {
            v.push((PathBuf::from(p), 0));
        }
    } else {
        v.push((win("msgothic.ttc"), 2)); // ＭＳ Ｐゴシック
        v.push((win("BIZ-UDGothicR.ttc"), 1));
        for p in [
            "/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc",
            "/usr/share/fonts/opentype/ipafont-gothic/ipagp.ttf",
            "/usr/share/fonts/OTF/ipagp.ttf",
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        ] {
            v.push((PathBuf::from(p), 0));
        }
        if let Some(p) = mac_asset("Osaka.ttf") {
            v.push((p, 0));
        }
        v.push((win("meiryo.ttc"), 0));
    }
    v
}

fn load(kind: &str, data_dir: &Path, set: u8) -> Option<(Vec<u8>, u32, PathBuf)> {
    let user = data_dir.join(if kind == GOTHIC { "gothic.ttf" } else { "pgothic.ttf" });
    let mut c = set_candidates(kind, set);
    if set == 0 {
        c.push((user, 0));
    }
    c.extend(candidates(kind));
    for (p, i) in c {
        if let Ok(b) = std::fs::read(&p) {
            return Some((b, i, p));
        }
    }
    None
}

/// 見つかったフォントのパスを返す
pub fn install(ctx: &egui::Context, data_dir: &Path, set: u8) -> Vec<PathBuf> {
    let mut defs = FontDefinitions::default();
    let mut found = Vec::new();
    let mut names = Vec::new();
    for kind in [GOTHIC, PGOTHIC] {
        if let Some((bytes, index, path)) = load(kind, data_dir, set) {
            let mut fd = FontData::from_owned(bytes);
            fd.index = index;
            defs.font_data.insert(kind.into(), Arc::new(fd));
            names.push(kind.to_string());
            found.push(path);
        }
    }
    for kind in [GOTHIC, PGOTHIC] {
        // 自分 → もう一方 → 既定 (欧文・記号)
        let mut chain: Vec<String> = Vec::new();
        if names.iter().any(|n| n == kind) {
            chain.push(kind.into());
        }
        chain.extend(names.iter().filter(|n| *n != kind).cloned());
        chain.extend(defs.families[&FontFamily::Proportional].iter().cloned());
        defs.families.insert(FontFamily::Name(kind.into()), chain);
    }
    // メニューなど egui の部品は、フォント設定に関係なくゴシックのまま (原版のメニューも OS の書体)
    let mut ui_names = names.clone();
    if set != 0 {
        ui_names.clear();
        for kind in [GOTHIC, PGOTHIC] {
            if let Some((bytes, index, _)) = load(kind, data_dir, 0) {
                let mut fd = FontData::from_owned(bytes);
                fd.index = index;
                let key = format!("ui-{kind}");
                defs.font_data.insert(key.clone(), Arc::new(fd));
                ui_names.push(key);
            }
        }
    }
    for fam in [FontFamily::Proportional, FontFamily::Monospace] {
        let list = defs.families.entry(fam).or_default();
        for n in &ui_names {
            list.push(n.clone());
        }
    }
    ctx.set_fonts(defs);
    found
}
