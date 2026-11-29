//! 記録の保存と集計。保存形式は元ソフトのログとは互換ではなく JSON。

use crate::engine::{State, Trial, LEN};
use crate::stats;
use crate::words::Mode;
use chrono::{Local, NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WordHit {
    pub word: usize,
    /// 出題中のローマ字開始位置
    #[serde(default)]
    pub start: u16,
    pub display: String,
    pub romaji: String,
    /// この語の打鍵時間合計 (秒)
    pub time: f64,
    pub keys: u16,
    pub missed: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TrialRecord {
    pub mode: Mode,
    pub date: NaiveDateTime,
    /// 完了時は合計タイム。中断時は None
    pub time: Option<f64>,
    pub laps: Vec<f64>,
    pub misses: u32,
    pub backspace: bool,
    /// 1 打ごとの所要 ms (400 個。中断時は途中まで)
    pub key_ms: Vec<u32>,
    pub words: Vec<WordHit>,
    /// (位置, 期待した文字, 打った文字)
    pub miss_chars: Vec<(u16, char, char)>,
    /// リプレイ用: (GO からの ms, 文字, 0=正打 1=読み飛ばし 2=ミス)
    #[serde(default)]
    pub replay: Vec<(u32, char, u8)>,
    /// 出題ローマ字 (リプレイ表示用)
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub kana: Vec<String>,
    /// 新記録時のメモ (空なら記録達成時刻を表示)
    #[serde(default)]
    pub memo: String,
    /// 出題のパターン文字 (g_630028。記録詳細の「遅いローマ字」で「ん」の判定に使う)
    #[serde(default)]
    pub pat: String,
    /// 位置ごとのミスロス ms (m4800 = 最後にミスした時刻 − 直前の正打時刻)。ミスなしは -1
    #[serde(default)]
    pub loss_ms: Vec<i32>,
    /// 練習したときのミス制限 (古い記録は None)
    #[serde(default)]
    pub miss_limit: Option<u32>,
    /// 中断した記録の、スタートから中断までの秒数 (日別練習履歴の Escape 一覧に出す)
    #[serde(default)]
    pub abort_secs: Option<f64>,
}

impl TrialRecord {
    pub fn from_trial(t: &Trial, backspace: bool) -> Self {
        let d = t.key_durations();
        let mut words = Vec::new();
        for (si, s) in t.slots.iter().enumerate() {
            if s.start >= LEN || s.len == 0 {
                continue;
            }
            let mut time = 0.0;
            let mut keys = 0u16;
            for p in s.start..(s.start + s.len).min(t.pos) {
                if t.word_slot[p] == Some(si) {
                    time += d[p];
                    keys += 1;
                }
            }
            // 中断した記録では、1 打も打てずにミスした語も残す (どの語で中断したか分かるように)
            let at_abort = t.state != State::Finished && (s.start..s.start + s.len).contains(&t.pos);
            if keys == 0 && !at_abort {
                continue;
            }
            let romaji: String = (s.start..(s.start + s.len).min(LEN)).map(|p| t.exp[p]).collect();
            let missed = t.miss_log.iter().any(|m| t.word_slot[m.pos] == Some(si));
            words.push(WordHit { word: s.word, start: s.start as u16, display: s.display.clone(), romaji, time, keys, missed });
        }
        TrialRecord {
            mode: t.mode,
            date: Local::now().naive_local(),
            time: t.total(),
            laps: t.laps.iter().flatten().copied().collect(),
            misses: t.misses,
            backspace,
            key_ms: d.iter().map(|x| (x * 1000.0).round() as u32).collect(),
            words,
            miss_chars: t.miss_log.iter().map(|m| (m.pos as u16, m.expected, m.typed)).collect(),
            replay: t
                .key_log
                .iter()
                .map(|k| {
                    (k.t.max(0.0) as u32, k.ch, match k.kind {
                        crate::engine::KeyKind::Correct => 0,
                        crate::engine::KeyKind::Ignored => 1,
                        crate::engine::KeyKind::Miss => 2,
                    })
                })
                .collect(),
            text: t.exp[..LEN].iter().collect(),
            kana: t.kana.clone(),
            memo: String::new(),
            pat: t.pat[..LEN].iter().collect(),
            loss_ms: (0..LEN)
                .map(|p| t.t_miss[p].map_or(-1, |m| (m - t.t_ok[p]).round() as i32))
                .collect(),
            miss_limit: Some(t.opts.miss_limit),
            abort_secs: None,
        }
    }

    /// 位置ごとのミスロス (ms)。古い記録はリプレイ用ログから復元する
    pub fn losses(&self) -> Vec<f64> {
        if self.loss_ms.len() == LEN {
            return self.loss_ms.iter().map(|&v| v as f64).collect();
        }
        let mut out = vec![-1.0; LEN];
        let (mut pos, mut last_ok) = (0usize, 0.0f64);
        for &(t, _, kind) in &self.replay {
            match kind {
                0 => {
                    pos += 1;
                    last_ok = t as f64;
                }
                2 if pos < LEN => out[pos] = t as f64 - last_ok,
                _ => {}
            }
        }
        out
    }

    /// 位置 i の文字が「ん」か (パターン '1' / '2')。古い記録は次の文字から推定する
    pub fn is_n_kana(&self, text: &[char], i: usize) -> bool {
        if text.get(i) != Some(&'n') {
            return false;
        }
        if let Some(p) = self.pat.chars().nth(i).filter(|_| self.pat.chars().count() == LEN) {
            return matches!(p, '1' | '2');
        }
        !matches!(text.get(i + 1), Some('a' | 'i' | 'u' | 'e' | 'o' | 'y'))
    }

    pub fn completed(&self) -> bool {
        self.time.is_some()
    }

    pub fn durations(&self) -> Vec<f64> {
        self.key_ms.iter().map(|&m| m as f64 / 1000.0).collect()
    }

    /// 初速: 1 打目までの時間 (元ソフト proc_53BCC8 と同様に 0ms は 0.001 秒扱い)
    pub fn first(&self) -> Option<f64> {
        self.key_ms.first().map(|&m| m.max(1) as f64 / 1000.0)
    }

    /// (最高速度, 最低速度) 打/分
    pub fn speeds(&self) -> Option<(f64, f64)> {
        stats::speed_window(&self.durations(), 20)
    }

}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Session {
    pub start: NaiveDateTime,
    pub end: NaiveDateTime,
    pub trials: u32,
    pub completed: u32,
    /// 完走した回のタイムの合計 (元の g_630118「打切時間」)
    #[serde(default)]
    pub done_secs: f64,
    /// 中断した回の、スタートから中断までの秒数の合計 (g_630120「Esc時間」)
    #[serde(default)]
    pub esc_secs: f64,
    /// 中断した記録を保存する設定だったか。false なら Esc 回数は「-」(mnuEscN)
    #[serde(default)]
    pub esc_saved: bool,
}

/// 苦手語句判定用: 語ごとに最近 10 回分 (秒/打, ミス)
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct WordStats {
    pub recent: VecDeque<(f32, bool)>,
}

#[derive(Default, Serialize, Deserialize)]
pub struct ModeData {
    pub trials: Vec<TrialRecord>,
    #[serde(default)]
    pub word_stats: HashMap<usize, WordStats>,
    /// ミスで中断した記録 (本家にない追加機能)。ミス傾向を各自で分析できるよう trials とは別に持つ
    #[serde(default)]
    pub miss_aborts: Vec<TrialRecord>,
}

pub struct Store {
    dir: PathBuf,
    pub modes: BTreeMap<Mode, ModeData>,
    pub sessions: Vec<Session>,
    pub current_session: Session,
}

fn read_json<T: for<'de> Deserialize<'de> + Default>(p: &Path) -> T {
    std::fs::read_to_string(p).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn write_json<T: Serialize>(p: &Path, v: &T) {
    let tmp = p.with_extension("tmp");
    if let Ok(s) = serde_json::to_string(v)
        && std::fs::write(&tmp, s).is_ok()
    {
        let _ = std::fs::rename(&tmp, p);
    }
}

impl Store {
    pub fn open(dir: PathBuf) -> Self {
        let _ = std::fs::create_dir_all(&dir);
        let mut modes = BTreeMap::new();
        for m in Mode::ALL {
            modes.insert(m, read_json(&dir.join(format!("records_{}.json", m.file_key()))));
        }
        let sessions = read_json(&dir.join("sessions.json"));
        let now = Local::now().naive_local();
        Store {
            dir,
            modes,
            sessions,
            current_session: Session { start: now, end: now, ..Default::default() },
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn add(&mut self, rec: TrialRecord, weak_keep: bool) {
        let m = rec.mode;
        let data = self.modes.get_mut(&m).unwrap();
        if rec.completed() || weak_keep {
            for w in rec.words.iter().filter(|w| w.keys > 0) {
                let e = data.word_stats.entry(w.word).or_default();
                e.recent.push_back(((w.time / w.keys as f64) as f32, w.missed));
                while e.recent.len() > 10 {
                    e.recent.pop_front();
                }
            }
        }
        self.current_session.trials += 1;
        if let Some(t) = rec.time {
            self.current_session.completed += 1;
            self.current_session.done_secs += t;
        } else if let Some(e) = rec.abort_secs {
            self.current_session.esc_secs += e;
        }
        data.trials.push(rec);
        write_json(&self.dir.join(format!("records_{}.json", m.file_key())), data);
        self.save_session();
    }

    /// ミスで中断した記録を専用のリストに残す (練習回数・苦手語句の集計には入れない)
    pub fn add_miss_abort(&mut self, rec: TrialRecord) {
        let m = rec.mode;
        let data = self.modes.get_mut(&m).unwrap();
        data.miss_aborts.push(rec);
        write_json(&self.dir.join(format!("records_{}.json", m.file_key())), data);
    }

    /// 直前に追加した記録にメモを付ける
    pub fn set_last_memo(&mut self, m: Mode, memo: &str) {
        let data = self.modes.get_mut(&m).unwrap();
        if let Some(r) = data.trials.last_mut() {
            r.memo = memo.to_string();
        }
        write_json(&self.dir.join(format!("records_{}.json", m.file_key())), data);
    }

    pub fn save_session(&mut self) {
        self.current_session.end = Local::now().naive_local();
        let mut all = self.sessions.clone();
        all.push(self.current_session.clone());
        write_json(&self.dir.join("sessions.json"), &all);
    }

    pub fn completed(&self, m: Mode) -> impl DoubleEndedIterator<Item = &TrialRecord> {
        self.modes[&m].trials.iter().filter(|t| t.completed())
    }

    /// タイム順の上位 n 件 (filter: ミス条件)。同 ms は古い記録を先にする (元ソフトと同じ)
    pub fn top(&self, m: Mode, n: usize, filter: MissFilter) -> Vec<&TrialRecord> {
        let mut v: Vec<&TrialRecord> = self.completed(m).filter(|r| filter.accept(r)).collect();
        v.sort_by_key(|r| stats::ms(r.time.unwrap()));
        v.truncate(n);
        v
    }

    pub fn best(&self, m: Mode, filter: MissFilter) -> Option<f64> {
        self.top(m, 1, filter).first().and_then(|r| r.time).map(stats::round_ms)
    }

    /// ラップの上位 n
    pub fn top_laps(&self, m: Mode, n: usize) -> Vec<f64> {
        let mut v: Vec<f64> = self.completed(m).flat_map(|r| r.laps.iter().map(|&l| stats::round_ms(l))).collect();
        v.sort_by_key(|&l| stats::ms(l));
        v.truncate(n);
        v
    }

    pub fn top_by<F: Fn(&TrialRecord) -> Option<f64>>(&self, m: Mode, n: usize, f: F, desc: bool) -> Vec<f64> {
        let mut v: Vec<f64> = self.completed(m).filter_map(&f).collect();
        v.sort_by(|a, b| if desc { b.partial_cmp(a).unwrap() } else { a.partial_cmp(b).unwrap() });
        v.truncate(n);
        v
    }

    /// 日ごとの (最高タイム, 完了回数, その日に自己記録を更新したか)。元ソフト Past.log と同じく完走のみ集計
    pub fn daily(&self, m: Mode) -> Vec<(NaiveDate, Option<f64>, usize, bool)> {
        let mut days: BTreeMap<NaiveDate, (f64, usize)> = BTreeMap::new();
        for r in self.completed(m) {
            let t = stats::round_ms(r.time.unwrap());
            let e = days.entry(r.date.date()).or_insert((f64::INFINITY, 0));
            e.1 += 1;
            if stats::ms(t) < stats::ms(e.0) {
                e.0 = t;
            }
        }
        let mut best_ms = i64::MAX;
        days.into_iter()
            .map(|(d, (b, n))| {
                let b_ms = stats::ms(b);
                let rec = b_ms < best_ms;
                if rec {
                    best_ms = b_ms;
                }
                (d, Some(b), n, rec)
            })
            .collect()
    }

    /// 苦手語句: (語番号, 表示, 平均 秒/打, ミス回数, 回数)
    pub fn weak_words(&self, m: Mode, ratio: f64, miss_n: u32) -> Vec<(usize, f64, u32, usize)> {
        let data = &self.modes[&m];
        let all: Vec<f64> = data.word_stats.values().flat_map(|w| w.recent.iter().map(|x| x.0 as f64)).collect();
        if all.is_empty() {
            return vec![];
        }
        let mean = all.iter().sum::<f64>() / all.len() as f64;
        let mut v: Vec<(usize, f64, u32, usize)> = data
            .word_stats
            .iter()
            .filter_map(|(&w, s)| {
                let n = s.recent.len();
                let avg = s.recent.iter().map(|x| x.0 as f64).sum::<f64>() / n as f64;
                let miss = s.recent.iter().filter(|x| x.1).count() as u32;
                if avg > mean * ratio || miss >= miss_n { Some((w, avg, miss, n)) } else { None }
            })
            .collect();
        v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        v
    }

    pub fn export_top99(&self, m: Mode, by_date: bool) -> std::io::Result<PathBuf> {
        let dir = self.dir.join("JR TOP99");
        std::fs::create_dir_all(&dir)?;
        let fname = if by_date {
            format!("TOP99_{}_{}.txt", m.file_key(), Local::now().format("%y%m%d"))
        } else {
            format!("TOP99_{}.txt", m.file_key())
        };
        let path = dir.join(fname);
        let mut s = format!("国語Ｒ{} TOP99\r\n\r\n", m.name());
        s += " No.    Time  Lv   Miss  Lap1   Lap2   Lap3   Lap4   Lap5   Lap6   Lap7   Lap8   Date\r\n";
        let mut prev_ms = None;
        let mut rank = 0usize;
        for (i, r) in self.top(m, 99, MissFilter::All).iter().enumerate() {
            let t = stats::round_ms(r.time.unwrap());
            let t_ms = stats::ms(t);
            if prev_ms != Some(t_ms) {
                rank = i + 1;
                prev_ms = Some(t_ms);
            }
            s += &format!(
                "{:>3}  {:>7.3}  {:<3} {:>4}  {}  {}{}\r\n",
                rank,
                t,
                stats::level(t),
                r.misses,
                r.laps.iter().map(|l| format!("{:>6.3}", stats::round_ms(*l))).collect::<Vec<_>>().join(" "),
                r.date.format("%Y/%m/%d %H:%M"),
                if r.backspace { " *" } else { "" }
            );
        }
        std::fs::write(&path, s)?;
        Ok(path)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MissFilter {
    All,
    /// 1〜4 ミス (記録詳細の「１-４ミス最高記録詳細」: proc_543D18 の 0 < misses <= 4)
    OneToFour,
    /// ミス 1% 以内 (総合成績の「ミス１％以内」: ノーミスと 1〜4 ミスの速い方 = 0 <= misses <= 4)
    WithinOnePercent,
    NoMiss,
}

impl MissFilter {
    pub fn accept(self, r: &TrialRecord) -> bool {
        match self {
            MissFilter::All => true,
            MissFilter::OneToFour => (1..=4).contains(&r.misses),
            MissFilter::WithinOnePercent => r.misses <= 4,
            MissFilter::NoMiss => r.misses == 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dummy(misses: u32) -> TrialRecord {
        TrialRecord {
            mode: Mode::Kihon,
            date: Local::now().naive_local(),
            time: Some(50.0),
            laps: vec![6.25; 8],
            misses,
            backspace: false,
            key_ms: vec![],
            words: vec![],
            miss_chars: vec![],
            replay: vec![],
            text: String::new(),
            kana: vec![],
            memo: String::new(),
            pat: String::new(),
            loss_ms: vec![],
            miss_limit: None,
            abort_secs: None,
        }
    }

    #[test]
    fn first_clamps_zero_ms_to_one_ms() {
        let mut r = dummy(0);
        r.key_ms = vec![0, 100];
        assert_eq!(r.first(), Some(0.001));
        r.key_ms = vec![125, 100];
        assert_eq!(r.first(), Some(0.125));
    }

    #[test]
    fn miss_filters_match_original() {
        assert!(!MissFilter::OneToFour.accept(&dummy(0)));
        assert!(MissFilter::OneToFour.accept(&dummy(1)));
        assert!(MissFilter::OneToFour.accept(&dummy(4)));
        assert!(!MissFilter::OneToFour.accept(&dummy(5)));
        assert!(MissFilter::WithinOnePercent.accept(&dummy(0)));
        assert!(MissFilter::WithinOnePercent.accept(&dummy(4)));
        assert!(!MissFilter::WithinOnePercent.accept(&dummy(5)));
        assert!(MissFilter::NoMiss.accept(&dummy(0)));
        assert!(!MissFilter::NoMiss.accept(&dummy(1)));
    }
}
