//! 総合成績 (frmSougou) の計算。frmSougou.proc_58263C / proc_584A70 / proc_511398 の移植:
//!   * 各モードの成績 … 通常 = TOP15 の 1 位、ミス１％以内 = ノーミス最高と 1-4 ミス最高の速い方、
//!     ノーミス = ノーミス最高。タイムが 0 か 256 秒超なら「-」でポイント 0
//!   * ポイント … 基本常用語 (256000 − タイム(ms)) × 2、他のモードは 256000 − タイム(ms)
//!   * 総合レベル … (基本×2 + カタカナ + 漢字 + ことわざ) / 5 秒のレベル (4 モードとも記録があるとき)
//!   * 上のレベルまであと … レベルごとの閾値 − 合計ポイント (+1)。▼ はレベルの幅の中の位置
//!   * Machine / Genius / Professional / Amateur … 合計が 110 万 / 100 万 / 90 万を超えるか

use crate::records::{MissFilter, Store};
use crate::stats::level;
use crate::words::Mode;
use serde::Serialize;

/// 総合レベルの表 (proc_584A70): (レベル, 左 = 一つ上, 右 = 一つ下, 一つ上に上がるポイント, レベルの幅)
pub const BANDS: [(&str, &str, &str, i64, i64); 44] = [
    ("ZA", "ZS", "ZB", 1230000, 10000),
    ("ZB", "ZA", "ZC", 1220000, 10000),
    ("ZC", "ZB", "ZD", 1210000, 10000),
    ("ZD", "ZC", "ZE", 1200000, 10000),
    ("ZE", "ZD", "ZF", 1190000, 10000),
    ("ZF", "ZE", "ZG", 1180000, 10000),
    ("ZG", "ZF", "ZH", 1170000, 10000),
    ("ZH", "ZG", "ZI", 1160000, 10000),
    ("ZI", "ZH", "ZJ", 1150000, 10000),
    ("ZJ", "ZI", "XX", 1140000, 10000),
    ("XX", "ZJ", "XS", 1130000, 10000),
    ("XS", "XX", "XA", 1120000, 10000),
    ("XA", "XS", "XB", 1110000, 10000),
    ("XB", "XA", "XC", 1100000, 10000),
    ("XC", "XB", "XD", 1090000, 10000),
    ("XD", "XC", "XE", 1080000, 10000),
    ("XE", "XD", "XF", 1070000, 10000),
    ("XF", "XE", "XG", 1060000, 10000),
    ("XG", "XF", "XH", 1050000, 10000),
    ("XH", "XG", "XI", 1040000, 10000),
    ("XI", "XH", "XJ", 1030000, 10000),
    ("XJ", "XI", "SS", 1020000, 10000),
    ("SS", "XJ", "SA", 1010000, 10000),
    ("SA", "SS", "SB", 1000000, 10000),
    ("SB", "SA", "SC", 990000, 10000),
    ("SC", "SB", "SD", 980000, 10000),
    ("SD", "SC", "SE", 970000, 10000),
    ("SE", "SD", "SF", 960000, 10000),
    ("SF", "SE", "SG", 950000, 10000),
    ("SG", "SF", "SH", 940000, 10000),
    ("SH", "SG", "SI", 930000, 10000),
    ("SI", "SH", "SJ", 920000, 10000),
    ("SJ", "SI", "A", 910000, 10000),
    ("A", "SJ", "B", 900000, 20000),
    ("B", "A", "C", 880000, 30000),
    ("C", "B", "D", 850000, 40000),
    ("D", "C", "E", 810000, 50000),
    ("E", "D", "F", 760000, 60000),
    ("F", "E", "G", 700000, 70000),
    ("G", "F", "H", 630000, 80000),
    ("H", "G", "I", 550000, 90000),
    ("I", "H", "J", 460000, 100000),
    ("J", "I", "-", 360000, 110000),
    // 「-」(J 未満) は ▼ と左の枠を出さず、あと何ポイントかだけ (+1 しない)
    ("-", "J", "-", 250000, 0),
];
/// 1 モードぶん
#[derive(Clone, Debug, Serialize)]
pub struct Cell {
    pub time: Option<f64>,
    pub date: String,
    /// lblPoint (None = 「- 」, Some(0) = ちょうど 256.000 秒で「0」)
    pub point: Option<i64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Summary {
    pub cells: Vec<Cell>,
    pub total: i64,
    /// Label13: 4 つの日付のうち最も新しいもの (文字列比較)
    pub latest: String,
    /// 4 モードとも記録があるときの総合レベル
    pub level: Option<&'static str>,
}

use crate::stats::{ms, round_ms};

impl Summary {
    pub fn new(store: &Store, view: u8) -> Summary {
        let filter = match view {
            0 => MissFilter::All,
            1 => MissFilter::WithinOnePercent,
            _ => MissFilter::NoMiss,
        };
        let mut cells = Vec::new();
        for m in Mode::ALL {
            let r = store.top(m, 1, filter).first().copied();
            let time = r.and_then(|r| r.time).map(round_ms);
            let date = r.map_or("-".to_string(), |r| {
                // 通常は TOP15 の日付 (BackSpace 方式なら " *" 付き)、他は記録詳細の日付
                let star = view == 0 && r.backspace;
                format!("{}{}", r.date.format("%y.%m.%d"), if star { " *" } else { "" })
            });
            let point = match time.map(ms) {
                Some(t_ms) if t_ms > 0 && t_ms <= 256_000 => {
                    let p = 256_000 - t_ms;
                    Some(if m == Mode::Kihon { p * 2 } else { p })
                }
                _ => None,
            };
            cells.push(Cell { time, date, point });
        }
        let total: i64 = cells.iter().filter_map(|c| c.point).sum();
        let latest = cells.iter().map(|c| c.date.clone()).max().unwrap_or_default();
        let level = if cells.iter().all(|c| c.point.is_some_and(|p| p > 0)) {
            Some(level((1_280_000 - total) as f64 / 5000.0))
        } else {
            None
        };
        Summary { cells, total, latest, level }
    }

    /// 上のレベルまであと何ポイントか (Label8(0) の表示) と、▼ の位置 (0 = 一つ上の線, 1 = 一つ下の線)
    pub fn remaining(&self) -> Option<(&'static (&'static str, &'static str, &'static str, i64, i64), i64, Option<f64>)> {
        let lv = self.level?;
        let b = BANDS.iter().find(|b| b.0 == lv)?;
        let m188 = b.3 - self.total;
        if b.4 == 0 {
            return Some((b, m188, None));
        }
        Some((b, m188 + 1, Some(m188 as f64 / b.4 as f64)))
    }

    /// Label11: 0 = Machine … 3 = Amateur
    pub fn class(&self) -> Option<usize> {
        self.level?;
        Some(if self.total > 1_100_000 {
            0
        } else if self.total > 1_000_000 {
            1
        } else if self.total > 900_000 {
            2
        } else {
            3
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    pub fn summary(times: [Option<f64>; 4]) -> Summary {
        let cells: Vec<Cell> = times
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let t = t.map(round_ms);
                let point = match t.map(ms) {
                    Some(t_ms) if t_ms > 0 && t_ms <= 256_000 => {
                        let p = 256_000 - t_ms;
                        Some(if i == 0 { p * 2 } else { p })
                    }
                    _ => None,
                };
                Cell { time: t, date: "26.11.27".into(), point }
            })
            .collect();
        let total: i64 = cells.iter().filter_map(|c| c.point).sum();
        let level = cells
            .iter()
            .all(|c| c.point.is_some_and(|p| p > 0))
            .then(|| level((1_280_000 - total) as f64 / 5000.0));
        Summary { cells, total, latest: "26.11.27".into(), level }
    }

    /// 架空の記録 (4 モードとも 61.250) で式を確かめる:
    /// 389500 / 194750 ×3、合計 973750、SC、左 SB 右 SD、あと 6251、Professional
    #[test]
    pub fn four_modes() {
        let s = summary([Some(61.25); 4]);
        let p: Vec<Option<i64>> = s.cells.iter().map(|c| c.point).collect();
        assert_eq!(p, [Some(389500), Some(194750), Some(194750), Some(194750)]);
        assert_eq!(s.total, 973750);
        assert_eq!(s.level, Some("SC"));
        let (b, rest, pos) = s.remaining().unwrap();
        assert_eq!((b.1, b.2, rest), ("SB", "SD", 6251));
        // ▼ は SD 寄り (980000 - 973750 = 6250 / 幅 10000)
        assert!((pos.unwrap() - 0.625).abs() < 1e-9);
        assert_eq!(s.class(), Some(2));
    }

    /// サブミリ秒端数 (59.9997 -> 60.000) やちょうど 256.000 秒の境界で矛盾しないこと
    #[test]
    pub fn subms_and_256_boundary() {
        let s = summary([Some(59.9997); 4]);
        assert_eq!(s.total, 980_000);
        assert_eq!(s.level, Some("SC"));
        let (_, rest, pos) = s.remaining().unwrap();
        assert_eq!(rest, 1);
        assert!((pos.unwrap() - 0.0).abs() < 1e-9);

        let s256 = summary([Some(256.0); 4]);
        assert_eq!(s256.cells[0].point, Some(0));
        assert_eq!(s256.level, None);
    }

    /// 1 モードしか記録がないとき: 合計は基本常用語の 2 倍ぶんだけ、総合レベルなし
    #[test]
    pub fn partial() {
        let s = summary([Some(61.25), None, None, None]);
        assert_eq!(s.total, 389500);
        assert_eq!(s.level, None);
        assert_eq!(s.class(), None);
    }

    #[test]
    pub fn bands_are_contiguous() {
        for w in BANDS.windows(2) {
            if w[1].4 > 0 {
                assert_eq!(w[0].3 - w[0].4, w[1].3, "{} → {}", w[0].0, w[1].0);
            }
        }
    }
}
