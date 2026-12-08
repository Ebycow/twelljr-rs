//! 参考指標一覧 (frmReference — メイン画面の F12) の計算。
//!
//! 元の Form_Load (frmReference.Form_FormEvent6) どおりに、前回・最高・1-4 ミス最高・ノーミス最高・
//! Possible・Best Lap・初速・最高速度・最低速度と、TOP100 のうち換算スコアが最も高い記録 (Place N) を並べる。
//!
//! * Adjust = (初速 10 位 − Time / 400) × 14 (予想されるタイムロスの調整)
//! * Convert = 60 × (400 − ミス)³ / 160000 / (Time + Adjust)
//! * Best Lap は 8 倍、最高・最低速度は 24000 / 打/分 を Time として計算し、Adjust の表示はそれぞれ 1/8・1/20
//! * Convert の最大値 (前回・最高・1-4 ミス・ノーミス・Place の行だけで比べる) に下線

use crate::records::{MissFilter, Store};
use crate::stats::{Font, level, level_font, round_ms, vb_fixed};
use crate::words::Mode;
use serde::Serialize;

/// 1 行分の表示 (Label91〜96 の Caption)。None の欄は表示しない (Visible = False)
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Row {
    pub time: Option<String>,
    pub speed: Option<String>,
    pub lv: Option<(String, Font)>,
    pub convert: Option<String>,
    pub ms: Option<String>,
    pub adjust: Option<String>,
    /// Convert に下線 (最大値)
    pub best: bool,
}

/// 表示する内容。rows の添字は元の Label9x の Index (9 = LastTime, 0 = Best, …, 8 = Place)
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Reference {
    pub rows: [Row; 10],
    /// Label90(11) の Caption ("Place N")
    pub place: String,
    /// 初速 10 位 (Label1 の式に出す)
    pub first10: f64,
}

/// "@@@@" (右寄せ 4 文字)
fn at4(s: &str) -> String {
    format!("{s:>4}")
}

/// 計算に使う値 (元の Single と同じく ms に丸めたタイム)
pub struct Calc {
    pub first10: f64,
}

impl Calc {
    pub fn adjust(&self, t: f64) -> f64 {
        14.0 * self.first10 - 14.0 * t / 400.0
    }
    pub fn convert(&self, t: f64, misses: u32) -> f64 {
        let ok = 400.0 - misses.min(400) as f64;
        60.0 * ok.powi(3) / 160000.0 / (t + self.adjust(t))
    }
    /// 記録 1 件の行 (LastTime / Best / Miss 4-1 / No Miss / Place)
    pub fn record(&self, t: f64, misses: u32) -> (Row, f64) {
        let conv = self.convert(t, misses);
        let row = Row {
            time: Some(format!("{}s", vb_fixed(t, 3))),
            speed: Some(format!("{}s/m", vb_fixed(24000.0 / t, 1))),
            lv: Some((level(t).to_string(), level_font(t))),
            convert: Some(format!("{}pt", vb_fixed(conv, 1))),
            ms: Some(misses.to_string()),
            adjust: Some(format!("({}s)", at4(&vb_fixed(self.adjust(t), 1)))),
            best: false,
        };
        (row, conv)
    }
}

pub fn dash_row() -> Row {
    let d = || Some("-   ".to_string());
    Row { time: d(), speed: d(), lv: Some(("-".into(), Font::Gothic)), convert: d(), ms: Some("-".into()), adjust: d(), best: false }
}

impl Reference {
    /// 開けるときだけ Some (frmMain の F12: 前回の記録があり、初速 10 位まで埋まっていること)
    pub fn new(store: &Store, mode: Mode) -> Option<Reference> {
        let last = store.completed(mode).next_back()?;
        let firsts = store.top_by(mode, 10, |r| r.first(), false);
        let first10 = round_ms(*firsts.get(9)?);
        if first10 == 0.0 || first10 >= 999.0 {
            return None;
        }
        let c = Calc { first10 };
        let mut rows: [Row; 10] = Default::default();
        // Convert の最大値は表示と同じく小数第 1 位に丸めた値で比べる
        let shown = |v: f64| vb_fixed(v, 1).parse::<f64>().unwrap_or(0.0);
        let mut max = 0.0f64;
        let mut cand: Vec<(usize, f64)> = Vec::new();

        let rec = |r: &crate::records::TrialRecord| (round_ms(r.time.unwrap_or(0.0)), r.misses);
        // 9: LastTime (DtldXXX.log の 0 番 = 前回)
        let (t, m) = rec(last);
        let (row, conv) = c.record(t, m);
        rows[9] = row;
        cand.push((9, shown(conv)));
        // 0: Best
        let top = store.top(mode, 100, MissFilter::All);
        let (t, m) = rec(top[0]);
        let (row, conv) = c.record(t, m);
        rows[0] = row;
        cand.push((0, shown(conv)));
        // 1: Miss 4-1, 2: No Miss
        for (i, f) in [(1, MissFilter::OneToFour), (2, MissFilter::NoMiss)] {
            match store.top(mode, 1, f).first() {
                Some(r) => {
                    let (t, m) = rec(r);
                    let (row, conv) = c.record(t, m);
                    rows[i] = row;
                    cand.push((i, shown(conv)));
                }
                None => rows[i] = dash_row(),
            }
        }
        // 3: Possible (TOP Lap 1〜8 位の合計。ミスなしとして換算)
        let laps = store.top_laps(mode, 10);
        // t: 換算に使うタイム、shown: Time 欄の値、div: Adjust 欄の割る数
        let lap_row = |t: f64, shown: f64, speed: f64, div: f64| Row {
            time: Some(format!("{}s", vb_fixed(shown, 3))),
            speed: Some(format!("{}s/m", vb_fixed(speed, 1))),
            lv: Some((level(t).to_string(), level_font(t))),
            convert: Some(format!("{}pt", vb_fixed(c.convert(t, 0), 1))),
            ms: None,
            adjust: Some(format!("({}s)", at4(&vb_fixed(c.adjust(t) / div, 1)))),
            best: false,
        };
        let no_data = || Row { ms: None, ..dash_row() };
        rows[3] = if laps.len() >= 8 {
            let p: f64 = laps[..8].iter().sum();
            lap_row(p, p, 24000.0 / p, 1.0)
        } else {
            no_data()
        };
        // 4: Best Lap (1 位のラップを 8 倍して換算。Speed は 3000 / ラップ、Adjust は 1/8)
        rows[4] = match laps.first() {
            Some(&l) => lap_row(l * 8.0, l, 3000.0 / l, 8.0),
            None => no_data(),
        };
        // 5: FstSpeed (初速 1 位のタイムだけ)
        rows[5] = Row { time: Some(format!("{}s", vb_fixed(round_ms(firsts[0]), 3))), ..Default::default() };
        // 6: TopSpeed, 7: WstSpeed (打/分 → 24000 / 打/分 を Time として換算。Time 欄と Adjust 欄は出さない)
        for (i, k) in [(6usize, 0usize), (7, 1)] {
            let v = store.top_by(mode, 1, |r| r.speeds().map(|s| if k == 0 { s.0 } else { s.1 }), true);
            rows[i] = match v.first() {
                Some(&s) if s > 0.0 => {
                    let t = 24000.0 / s;
                    Row {
                        speed: Some(format!("{}s/m", vb_fixed(s, 1))),
                        lv: Some((level(t).to_string(), level_font(t))),
                        convert: Some(format!("{}pt", vb_fixed(c.convert(t, 0), 1))),
                        ..Default::default()
                    }
                }
                _ => Row { speed: Some("-   ".into()), lv: Some(("-".into(), Font::Gothic)), convert: Some("-   ".into()), ..Default::default() },
            };
        }
        // 8: TOP100 のうち換算スコアが最も高い記録 (同じ値なら上位の記録)
        let mut best_i = 0;
        let mut best_v = 0.0;
        for (i, r) in top.iter().enumerate() {
            let (t, m) = rec(r);
            let v = c.convert(t, m);
            if best_v < v {
                best_v = v;
                best_i = i;
            }
        }
        let (t, m) = rec(top[best_i]);
        let (row, conv) = c.record(t, m);
        rows[8] = row;
        cand.push((8, shown(conv)));
        for &(_, v) in &cand {
            max = max.max(v);
        }
        for (i, v) in cand {
            if v == max {
                rows[i].best = true;
            }
        }
        Some(Reference { rows, place: format!("Place {}", best_i + 1), first10 })
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    /// 架空の値で式を確かめる: 初速 10 位 0.500 秒・Time 40.000 秒・2 ミス
    /// Adjust = (0.5 − 0.1) × 14 = 5.6、Convert = 60 × 398³ / 160000 / 45.6 ≈ 518.5
    #[test]
    pub fn adjust_and_convert() {
        let c = Calc { first10: 0.5 };
        assert!((c.adjust(40.0) - 5.6).abs() < 1e-9);
        let (row, _) = c.record(40.0, 2);
        assert_eq!(row.convert.as_deref(), Some("518.5pt"));
        assert_eq!(row.adjust.as_deref(), Some("( 5.6s)"));
        assert_eq!(row.speed.as_deref(), Some("600.0s/m"));
        assert_eq!(row.time.as_deref(), Some("40.000s"));
    }
}
