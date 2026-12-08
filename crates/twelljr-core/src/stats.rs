//! レベル判定・総合成績などの計算。
//! レベル表は Module1.proc_51B39C (タイム → レベル文字列) から。

/// (この秒数未満, レベル)
pub const LEVELS: [(f64, &str); 44] = [
    (10.0, "ZS"),
    (12.0, "ZA"),
    (14.0, "ZB"),
    (16.0, "ZC"),
    (18.0, "ZD"),
    (20.0, "ZE"),
    (22.0, "ZF"),
    (24.0, "ZG"),
    (26.0, "ZH"),
    (28.0, "ZI"),
    (30.0, "ZJ"),
    (32.0, "XX"),
    (34.0, "XS"),
    (36.0, "XA"),
    (38.0, "XB"),
    (40.0, "XC"),
    (42.0, "XD"),
    (44.0, "XE"),
    (46.0, "XF"),
    (48.0, "XG"),
    (50.0, "XH"),
    (52.0, "XI"),
    (54.0, "XJ"),
    (56.0, "SS"),
    (58.0, "SA"),
    (60.0, "SB"),
    (62.0, "SC"),
    (64.0, "SD"),
    (66.0, "SE"),
    (68.0, "SF"),
    (70.0, "SG"),
    (72.0, "SH"),
    (74.0, "SI"),
    (76.0, "SJ"),
    (80.0, "A"),
    (86.0, "B"),
    (94.0, "C"),
    (104.0, "D"),
    (116.0, "E"),
    (130.0, "F"),
    (146.0, "G"),
    (164.0, "H"),
    (184.0, "I"),
    (206.0, "J"),
];

/// 文字の書体 (原版の ＭＳ ゴシック / ＭＳ Ｐゴシック)。どちらに近いフォントを使うかは画面側で決める
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Font {
    #[default]
    Gothic,
    PGothic,
}

/// レベルの書体 (proc_51B39C の g_630044): 2 文字のレベル (76 秒未満) は ＭＳ ゴシック、1 文字と「-」は ＭＳ Ｐゴシック
pub fn level_font(t: f64) -> Font {
    if t < 76.0 { Font::Gothic } else { Font::PGothic }
}

/// 強調の色 (原版の赤 = &H0000FF・青 = &HFF0000)
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Hi {
    Red,
    Blue,
}

/// 秒数を元ソフト (timeGetTime) と同じミリ秒整数へ丸める
pub fn ms(t: f64) -> i64 {
    (t * 1000.0).round() as i64
}

/// 秒数を 1ms 単位に丸める
pub fn round_ms(t: f64) -> f64 {
    ms(t) as f64 / 1000.0
}

/// VB の Format(v, "#0.000") 相当。ちょうど半分は切り上げる (f64 の誤差で 72.4999… になっても 73 にする)
pub fn vb_fixed(v: f64, digits: i32) -> String {
    let k = 10f64.powi(digits);
    let r = (v * k * (1.0 + 1e-12)).round() / k;
    format!("{r:.*}", digits as usize)
}

pub fn level(t: f64) -> &'static str {
    for (lim, name) in LEVELS {
        if t < lim {
            return name;
        }
    }
    "-"
}

/// 目標設定メニューの段階的解放 (frmMain.proc_55312C)。
/// `best` は最高記録の秒数 (0 なら 300 扱い、記録なしは 999.9)。
/// レベル項目は自分のレベルより 2 段以上速いと選べなくなる (J は常に選べる)。
/// 入れ子のサブメニュー (レベル - Z / X / S) は最後の項目 (ZJ / XJ / SJ) と同じ扱い。
pub fn target_locked(name: &str, best: f64) -> bool {
    let t = if best == 0.0 { 300.0 } else { best };
    match LEVELS.iter().position(|(_, n)| *n == name) {
        Some(i) => LEVELS.get(i + 1).is_some_and(|(next, _)| t >= *next),
        None => false,
    }
}

/// 目標設定メニューで、このレベル項目 (またはサブメニュー) の直後に区切り線を出すか
/// (mnuMokuHyouLine*。今の自分のレベルの直前に 1 本だけ出る)
pub fn target_line_after(name: &str, best: f64) -> bool {
    let t = if best == 0.0 { 300.0 } else { best };
    match LEVELS.iter().position(|(_, n)| *n == name) {
        Some(i) if i + 1 < LEVELS.len() => LEVELS[i].0 <= t && t < LEVELS[i + 1].0,
        _ => false,
    }
}

/// 連続 20 打の最速・最遅 (打/分)
pub fn speed_window(d: &[f64], n: usize) -> Option<(f64, f64)> {
    if d.len() < n || n == 0 {
        return None;
    }
    // 打鍵間隔は ms 単位なので整数で足し引きする (f64 の足し引きを繰り返すと誤差が残る)。
    // 20 打が 0ms になることはまずないが、記録詳細 (1200000 / ms.max(1)) と同じく 0 除算は避ける
    let ms: Vec<i64> = d.iter().map(|&x| (x * 1000.0).round() as i64).collect();
    let mut s: i64 = ms[..n].iter().sum();
    let (mut lo, mut hi) = (s, s);
    for k in n..ms.len() {
        s += ms[k] - ms[k - n];
        lo = lo.min(s);
        hi = hi.max(s);
    }
    let per_min = |sum: i64| n as f64 * 60000.0 / sum.max(1) as f64;
    Some((per_min(lo), per_min(hi)))
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    pub fn levels() {
        assert_eq!(level(9.99), "ZS");
        assert_eq!(level(55.999), "SS");
        assert_eq!(level(56.0), "SA");
        assert_eq!(level(75.999), "SJ");
        assert_eq!(level(76.0), "A");
        assert_eq!(level(205.999), "J");
        assert_eq!(level(206.0), "-");
    }
    #[test]
    pub fn target_unlock() {
        // proc_55312C の閾値: ZS は 12 秒以上で無効、A は 86、I は 206、J は無効にならない
        assert!(!target_locked("ZS", 11.999));
        assert!(target_locked("ZS", 12.0));
        assert!(target_locked("XX", 34.0) && !target_locked("XX", 33.9));
        assert!(target_locked("XJ", 56.0)); // レベル - X サブメニュー
        assert!(target_locked("SJ", 80.0) && !target_locked("SJ", 79.9)); // レベル - S
        assert!(target_locked("A", 86.0));
        assert!(target_locked("I", 206.0));
        assert!(!target_locked("J", 999.9));
        // 0 は 300 扱い
        assert!(target_locked("I", 0.0));
        // 区切り線は今のレベルの直前に 1 本
        assert!(target_line_after("ZS", 10.0) && !target_line_after("ZS", 9.9));
        assert!(target_line_after("ZJ", 31.0)); // mnuMokuHyouLineZZ
        assert!(target_line_after("SJ", 79.0)); // mnuMokuHyouLineS
        assert!(target_line_after("I", 200.0));
        assert!(!target_line_after("J", 300.0));
        let n = LEVELS.iter().filter(|(_, l)| target_line_after(l, 65.0)).count();
        assert_eq!(n, 1);
    }
}
