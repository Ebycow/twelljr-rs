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

/// 連続 20 打の最速・最遅 (打/分)
pub fn speed_window(d: &[f64], n: usize) -> Option<(f64, f64)> {
    if d.len() < n {
        return None;
    }
    let mut s: f64 = d[..n].iter().sum();
    let (mut lo, mut hi) = (s, s);
    for k in n..d.len() {
        s += d[k] - d[k - n];
        lo = lo.min(s);
        hi = hi.max(s);
    }
    Some((n as f64 / lo * 60.0, n as f64 / hi * 60.0))
}

/// ラップの安定度 (0..100)。ばらつきが大きいほど小さくなる。
/// 元ソフトの "Stable" は式が未解析のため、変動係数から近似している。
pub fn stability(laps: &[f64]) -> f64 {
    let n = laps.len() as f64;
    let mean = laps.iter().sum::<f64>() / n;
    let var = laps.iter().map(|l| (l - mean).powi(2)).sum::<f64>() / n;
    (100.0 * (1.0 - var.sqrt() / mean)).clamp(0.0, 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn levels() {
        assert_eq!(level(9.99), "ZS");
        assert_eq!(level(55.999), "SS");
        assert_eq!(level(56.0), "SA");
        assert_eq!(level(75.999), "SJ");
        assert_eq!(level(76.0), "A");
        assert_eq!(level(205.999), "J");
        assert_eq!(level(206.0), "-");
    }
}
