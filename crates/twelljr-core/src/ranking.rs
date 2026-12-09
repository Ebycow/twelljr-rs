//! TOP 15 RANKING (FormT) の表。FormT.Form_Load (FormEvent6) と proc_559EEC の移植:
//!   * 上段 … タイム順 15 件。名前欄は新記録ダイアログのメモ (空なら達成時刻 hh:mm:ss)
//!   * 下段 … TOP Lap 10 (+ Possible = 1〜8 位の合計とそのレベル) / Top・Worst・First Speed 10
//!   * 右下の数字 (Label12) … 基本常用語は 512000 − 最高タイム(ms)×2、他は 256000 − 最高タイム(ms)

use crate::records::{MissFilter, Store, TrialRecord};
use crate::stats::{Font, level, level_font, vb_fixed};
use crate::words::Mode;
use serde::{Deserialize, Serialize};

/// 下段の表示 (Label4(1) の Caption)
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum LapView {
    #[default]
    TopLap,
    TopSpeed,
    WorstSpeed,
    FirstSpeed,
}

impl LapView {
    pub fn title(self) -> &'static str {
        match self {
            LapView::TopLap => "TOP Lap 10",
            LapView::TopSpeed => "Top Speed 10",
            LapView::WorstSpeed => "Worst Speed 10",
            LapView::FirstSpeed => "First Speed 10",
        }
    }
    pub fn next(self) -> Self {
        match self {
            LapView::TopLap => LapView::TopSpeed,
            LapView::TopSpeed => LapView::WorstSpeed,
            LapView::WorstSpeed => LapView::FirstSpeed,
            LapView::FirstSpeed => LapView::TopLap,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Row {
    pub name: String,
    pub time: f64,
    pub laps: Vec<f64>,
    pub misses: u32,
    pub date: String,
}

/// 下段の値 (上位 10 件) と、そのうち今回の記録の位置 (m88(101..105).m8(7))
#[derive(Clone, Debug, Default, Serialize)]
pub struct Ten {
    pub v: Vec<f64>,
    pub new: Option<usize>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Table {
    pub rows: Vec<Row>,
    /// 今回の記録の行 (g_630048)
    pub new_row: Option<usize>,
    pub laps: Vec<f64>,
    pub top_speed: Ten,
    pub worst_speed: Ten,
    pub first: Ten,
}

fn ms(t: f64) -> i64 {
    (t * 1000.0).round() as i64
}

impl Table {
    pub fn new(store: &Store, mode: Mode, from_trial: bool) -> Table {
        let newest = store.completed(mode).next_back().map(|r| r.date).filter(|_| from_trial);
        let top = store.top(mode, 15, MissFilter::All);
        let new_row = newest.and_then(|d| top.iter().position(|r| r.date == d));
        let rows = top
            .iter()
            .map(|r| Row {
                name: if r.memo.is_empty() { r.date.format("%H:%M:%S").to_string() } else { r.memo.clone() },
                time: crate::stats::round_ms(r.time.unwrap_or(0.0)),
                laps: r.laps.iter().map(|&l| crate::stats::round_ms(l)).collect(),
                misses: r.misses,
                date: format!("{}{}", r.date.format("%y.%m.%d"), if r.backspace { " *" } else { "" }),
            })
            .collect();
        let ten = |f: &dyn Fn(&TrialRecord) -> Option<f64>, desc: bool| {
            let mut v: Vec<(f64, bool)> =
                store.completed(mode).filter_map(|r| f(r).map(|x| (x, Some(r.date) == newest))).collect();
            v.sort_by(|a, b| if desc { b.0.partial_cmp(&a.0).unwrap() } else { a.0.partial_cmp(&b.0).unwrap() });
            v.truncate(10);
            Ten { new: v.iter().position(|x| x.1), v: v.into_iter().map(|x| x.0).collect() }
        };
        Table {
            rows,
            new_row,
            laps: store.top_laps(mode, 10),
            top_speed: ten(&|r| r.speeds().map(|s| s.0), true),
            worst_speed: ten(&|r| r.speeds().map(|s| s.1), true),
            first: ten(&|r| r.first(), false),
        }
    }

    /// 下段の Caption (レベル表示でないとき)。Label2 の同順位判定にも使う
    pub fn lap_caption(&self, view: LapView, i: usize) -> String {
        let (v, f): (&[f64], fn(f64) -> String) = match view {
            LapView::TopLap => (&self.laps, |x| if x > 99.0 { "-    ".into() } else { format!("{x:.3}") }),
            LapView::TopSpeed => (&self.top_speed.v, |x| if x == 0.0 { "-    ".into() } else { vb_fixed(x, 1) }),
            LapView::WorstSpeed => (&self.worst_speed.v, |x| if x == 0.0 { "-    ".into() } else { vb_fixed(x, 1) }),
            LapView::FirstSpeed => {
                (&self.first.v, |x| if x == 999.0 || x == 0.0 { "-    ".into() } else { format!("{x:.3}") })
            }
        };
        v.get(i).map(|&x| f(x)).unwrap_or_else(|| "-    ".into())
    }

    /// F3: 下段のレベル表示 (Caption, フォント)
    pub fn lap_level(&self, view: LapView, i: usize) -> Option<(String, Font)> {
        let (v, lap) = match view {
            LapView::TopLap => (self.laps.get(i).copied(), true),
            LapView::TopSpeed => (self.top_speed.v.get(i).copied(), false),
            LapView::WorstSpeed => (self.worst_speed.v.get(i).copied(), false),
            LapView::FirstSpeed => return None,
        };
        let Some(v) = v.filter(|&v| v > 0.0 && (!lap || v <= 99.0)) else {
            return Some(("-".into(), Font::PGothic));
        };
        // ラップは 8 倍、スピード (打/分) は 400 打にかかる秒数
        let t = if lap { v * 8.0 } else { 24000.0 / v };
        Some((level(t).to_string(), level_font(t)))
    }

    /// TOP Lap 10 のうち今回のラップを赤にする (Form_Load 0CFC〜: 同じ値は 1 回だけ使う)
    pub fn lap_red(&self) -> [bool; 10] {
        let mut red = [false; 10];
        if let Some(r) = self.new_row.and_then(|i| self.rows.get(i)) {
            for &l in &r.laps {
                if let Some(i) = (0..self.laps.len().min(10)).find(|&i| !red[i] && self.laps[i] == l) {
                    red[i] = true;
                }
            }
        }
        red
    }

    /// 達成可能タイム (Possible = TOP Lap 1〜8 位の合計)
    pub fn possible(&self) -> Option<f64> {
        (self.laps.len() >= 8).then(|| self.laps[..8].iter().sum())
    }

    /// Label12
    pub fn score(&self, mode: Mode) -> i64 {
        let Some(best) = self.rows.first().map(|r| ms(r.time)) else { return 0 };
        let v = if mode == Mode::Kihon { 512000 - best * 2 } else { 256000 - best };
        v.max(0)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    pub fn table(laps: Vec<f64>, rows: Vec<(f64, Vec<f64>)>, new_row: Option<usize>) -> Table {
        Table {
            rows: rows
                .into_iter()
                .map(|(time, laps)| Row { name: String::new(), time, laps, misses: 0, date: String::new() })
                .collect(),
            new_row,
            laps,
            top_speed: Ten::default(),
            worst_speed: Ten::default(),
            first: Ten::default(),
        }
    }

    /// 架空の記録で式を確かめる: Possible = TOP Lap 1〜8 位の合計 47.091 (XG)、
    /// Label12 = 512000 - 52000 × 2 = 408000
    #[test]
    pub fn possible_and_score() {
        let top = vec![5.512, 5.604, 5.733, 5.801, 5.948, 6.077, 6.150, 6.266, 6.301, 6.389];
        let mine = vec![5.948, 6.512, 6.301, 6.805, 6.150, 6.623, 7.104, 6.557];
        let t = table(top, vec![(52.0, mine)], Some(0));
        let p = t.possible().unwrap();
        assert_eq!(format!("{p:.3}"), "47.091");
        assert_eq!(level(p), "XG");
        assert_eq!(t.score(Mode::Kihon), 408000);
        // 今回のラップ 5.948 / 6.150 / 6.301 が赤
        let red = t.lap_red();
        let idx: Vec<usize> = (0..10).filter(|&i| red[i]).collect();
        assert_eq!(idx, vec![4, 6, 8]);
    }

    /// 記録が 1 件だけのとき (63.417): 基本常用語は 2 倍
    #[test]
    pub fn score_first_record() {
        let t = table(vec![], vec![(63.417, vec![])], None);
        assert_eq!(t.score(Mode::Kihon), 385166);
        assert_eq!(t.score(Mode::Katakana), 256000 - 63417);
    }

    #[test]
    pub fn same_value_marked_once() {
        let t = table(vec![5.0, 5.0, 6.0], vec![(50.0, vec![5.0, 7.0])], Some(0));
        assert_eq!(&t.lap_red()[..3], &[true, false, false]);
    }
}
