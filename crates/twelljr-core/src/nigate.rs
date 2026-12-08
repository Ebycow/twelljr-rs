//! 苦手語句のデータ (Poor*.log) とリストの計算 (frmMain.proc_51D7FC / frmNigate.proc_5256D4)。
//!
//!   * 語ごとに最近 10 回の「秒/打」と「ミスによるタイムロス 秒/打」を持つ (0 番が最新)
//!   * 区切りが 399 打目までにある語だけを数える (400 打目で途中切れした末尾の語は使わない)
//!   * 更新は先に全語の履歴を 1 つずらし (同じ語が 2 回出ればその語は 2 回ずれる)、
//!     そのあと 0 番 = (0 番の旧値 + 語の打鍵時間 ms の合計) / 打鍵数 / 1000。0 番は消さずに足し込む (原版どおり)
//!   * リストは 0 番が 0 でない語の平均が「1 位の記録 / 400 + 閾値」より遅い語。遅い順に最大 100 語

use crate::engine::LEN;
use crate::kana::Stats;
use crate::records::TrialRecord;
use crate::settings::RomajiPrefs;
use crate::words::Mode;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 語ごとに持つ回数
pub const HIST: usize = 10;
/// 苦手語句の閾値の既定値 (g_6300A0)
pub const DEFAULT_THRESHOLD: f32 = 0.15;
/// 1 語を続けて打つ回数
pub const TIMES: usize = 10;
/// リストの最大数
pub const LIST_MAX: usize = 100;
// ---------------------------------------------------------------------------
// データ (Poor*.log)
// ---------------------------------------------------------------------------

/// 1 語ぶんの記録 (Poor*.log の 1 レコード)
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Poor {
    /// 秒/打 (0 番が最新)
    pub t: [f32; HIST],
    /// ミスによるタイムロス 秒/打
    pub loss: [f32; HIST],
}

/// 区切りが 399 打目までにある語: (語番号, 開始位置, 打鍵数)
fn complete_words(r: &TrialRecord) -> Vec<(usize, usize, usize)> {
    let text: Vec<char> = r.text.chars().collect();
    let mut out = Vec::new();
    let mut s = 0usize;
    for w in &r.words {
        let n = w.romaji.chars().count();
        if n == 0 || s + n > LEN - 1 {
            break;
        }
        // 出題が残っていれば区切りの位置を確かめる (合わなければそこで打ち切る)
        if text.len() == LEN && text[s + n] != '_' {
            break;
        }
        out.push((w.word, s, n));
        s += n + 1;
    }
    out
}

/// 完走した記録で語ごとの履歴を更新する (frmMain.proc_51D7FC)
pub fn update(poor: &mut HashMap<usize, Poor>, r: &TrialRecord) {
    if !r.completed() {
        return;
    }
    let spans = complete_words(r);
    for &(w, _, _) in &spans {
        let e = poor.entry(w).or_default();
        e.t.copy_within(0..HIST - 1, 1);
        e.loss.copy_within(0..HIST - 1, 1);
    }
    let losses = r.losses();
    for &(w, s, n) in &spans {
        let e = poor.get_mut(&w).unwrap();
        let mut t = e.t[0];
        for p in s..s + n {
            t += r.key_ms.get(p).copied().unwrap_or(0) as f32;
        }
        e.t[0] = (t as f64 / n as f64 / 1000.0) as f32;
    }
    for &(w, s, n) in &spans {
        let e = poor.get_mut(&w).unwrap();
        let mut l = e.loss[0];
        for &v in &losses[s..s + n] {
            if v > 0.0 {
                l += v as f32;
            }
        }
        e.loss[0] = (l as f64 / n as f64 / 1000.0) as f32;
    }
}

/// 完走した記録 (古い順) から履歴を作り直す (Poor*.log を持たない古いデータ用)
pub fn rebuild<'a>(trials: impl Iterator<Item = &'a TrialRecord>) -> HashMap<usize, Poor> {
    let mut poor = HashMap::new();
    for r in trials {
        update(&mut poor, r);
    }
    poor
}

/// リストの 1 語 (m132 / m160 / m188)
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub word: usize,
    /// 平均 秒/打
    pub avg: f32,
    /// 平均タイムロス 秒/打
    pub loss: f32,
    /// サンプル数 (0 でない回数)
    pub n: usize,
}

fn entry(word: usize, p: &Poor) -> Entry {
    let n = p.t.iter().take_while(|&&v| v != 0.0).count();
    let (mut s, mut l) = (0f32, 0f32);
    for i in 0..n {
        s += p.t[i];
        if p.loss[i] > 0.0 {
            l += p.loss[i];
        }
    }
    Entry { word, avg: s / n as f32, loss: l / n as f32, n }
}

/// 苦手語句の総数と、遅い順の最大 100 語 (proc_5256D4)。`best` は 1 位の記録 (秒)
pub fn weak_list(poor: &HashMap<usize, Poor>, best: f64, threshold: f32) -> (usize, Vec<Entry>) {
    let limit = (best / 400.0) as f32 + threshold;
    let mut all: Vec<Entry> = poor.iter().filter(|(_, p)| p.t[0] > 0.0).map(|(&w, p)| entry(w, p)).collect();
    let count = all.iter().filter(|e| e.avg > limit).count();
    // 最大値を先頭から探して取り除く (同じ値は語番号の小さい方が先)
    all.sort_by(|a, b| b.avg.total_cmp(&a.avg).then(a.word.cmp(&b.word)));
    all.truncate(count.min(LIST_MAX));
    (count, all)
}

// ---------------------------------------------------------------------------
// 注意すべきローマ字 (Form_Load の後半)
// ---------------------------------------------------------------------------

/// カナ番号の表示 (lblMojinarabi)。原版の表のまま (58/59 が ze/zo、79 がモード 0・2 で tyo など)
pub fn romaji_label(i: usize, m: Mode, p: &RomajiPrefs) -> &'static str {
    const BASE: [&str; 70] = [
        "a", "i", "u", "e", "o", "ka", "ki", "ku", "ke", "ko", "sa", "si", "su", "se", "so", "ta", "ti", "tu", "te", "to",
        "na", "ni", "nu", "ne", "no", "ha", "hi", "hu", "he", "ho", "ma", "mi", "mu", "me", "mo", "ya", "yu", "yo", "wa", "n",
        "ra", "ri", "ru", "re", "ro", "ga", "gi", "gu", "ge", "go", "za", "zi", "zu", "ze", "zo", "da", "di", "du", "ze", "zo",
        "ba", "bi", "bu", "be", "bo", "pa", "pi", "pu", "pe", "po",
    ];
    let mi = m.index();
    let sha = |a: &'static str, b: &'static str| if p.sha { b } else { a };
    let cha = |a: &'static str, b: &'static str, c: &'static str| match p.cha {
        0 => a,
        1 => b,
        _ => c,
    };
    match i {
        27 => if p.fu { "fu" } else { "hu" },
        51 => if p.ji { "ji" } else { "zi" },
        0..=69 => BASE[i],
        70 => match mi {
            0 => "kyo",
            1 => "kya",
            _ => "kyu",
        },
        71 => if mi <= 1 { sha("sya", "sha") } else { "kyo" },
        72 => if mi <= 1 { sha("syu", "shu") } else { sha("sya", "sha") },
        73 => if mi <= 1 { sha("syo", "sho") } else { sha("syu", "shu") },
        74 => if mi <= 1 { "ja" } else { sha("syo", "sho") },
        75 => if mi == 1 { cha("tya", "cha", "cya") } else { "ju" },
        76 => if mi == 1 { "thi" } else { "jo" },
        77 => match mi {
            0 => cha("tya", "cha", "cya"),
            1 => "dhi",
            2 => cha("tyu", "chu", "cyu"),
            _ => cha("tyo", "cho", "cyo"),
        },
        78 => match mi {
            0 | 2 => cha("tyo", "cho", "cyo"),
            1 => "fa",
            _ => "ryo",
        },
        _ => match mi {
            0 | 2 => "tyo",
            1 => "fi",
            _ => "wo",
        },
    }
}

/// カナ別の平均 (通常) の遅い順 10 個。値がなくなったら "-"
pub fn top10(s: &Stats, m: Mode, p: &RomajiPrefs) -> Vec<String> {
    let mut v: Vec<f64> = s.kana.iter().map(|c| c.normal).collect();
    let mut at = 0usize;
    (0..10)
        .map(|_| {
            let mut max = 0.0;
            for (k, &x) in v.iter().enumerate() {
                if max < x {
                    max = x;
                    at = k;
                }
            }
            v[at] = 0.0;
            if max == 0.0 { "-".to_string() } else { romaji_label(at, m, p).to_string() }
        })
        .collect()
}

/// 時間切れのメッセージ (proc_50EAF4)。`pos` は打てた位置、`total` は最後の区切りの位置
pub fn timeout_message(pos: usize, total: usize) -> &'static str {
    let (p, t) = (pos as f64, total as f64);
    if p < t * 7.0 / 10.0 {
        "話になりません"
    } else if p < t * 8.0 / 10.0 {
        "練習が足りません"
    } else if p < t * 9.0 / 10.0 {
        "この調子で練習してください"
    } else {
        "もう少しで克服です"
    }
}
pub const MSG_RANGE: &str = "0.01秒 ～ 0.50秒（小数点第２位まで）の間で設定してください。";
pub const MSG_NUMBER: &str = "数値を入れてください。";
/// OK のときの判定 (proc_512450)。Len > 4・Len < 1・0.01 未満・0.5 超は範囲外、数値でなければ「数値を…」
pub fn validate(s: &str) -> Result<f32, &'static str> {
    // VB の数値変換に通らない文字列 (NaN・inf は Rust だけが受け付ける) は「数値を…」
    let Some(v) = s.trim().parse::<f64>().ok().filter(|v| v.is_finite()) else { return Err(MSG_NUMBER) };
    let n = s.chars().count();
    if !(1..=4).contains(&n) || !(0.01..=0.5).contains(&v) {
        return Err(MSG_RANGE);
    }
    Ok(v as f32)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{EngineOpts, KeyIn, Trial};
    use crate::records::WordHit;

    /// 語の並び (語番号, ローマ字) から完走記録を作る。打鍵時間は ms(位置)
    fn rec(words: &[(usize, &str)], ms: impl Fn(usize) -> u32, loss: impl Fn(usize) -> i32) -> TrialRecord {
        let mut text = String::new();
        let mut hits = Vec::new();
        for &(w, r) in words {
            let start = text.chars().count();
            if start >= LEN {
                break;
            }
            let take: String = r.chars().take(LEN - start).collect();
            text.push_str(&take);
            hits.push(WordHit {
                word: w,
                start: start as u16,
                display: String::new(),
                romaji: take,
                time: 0.0,
                keys: 0,
                missed: false,
            });
            text.push('_');
        }
        let text: String = text.chars().take(LEN).collect();
        assert_eq!(text.chars().count(), LEN);
        TrialRecord {
            mode: Mode::Kihon,
            date: chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap().and_hms_opt(0, 0, 0).unwrap(),
            time: Some(100.0),
            laps: vec![12.5; 8],
            misses: 0,
            backspace: false,
            key_ms: (0..LEN).map(&ms).collect(),
            words: hits,
            miss_chars: vec![],
            replay: vec![],
            text,
            kana: vec![],
            memo: String::new(),
            pat: String::new(),
            loss_ms: (0..LEN).map(&loss).collect(),
            miss_limit: None,
            abort_secs: None,
            rank_at: None,
            zy_skip: None,
        }
    }

    /// 10 文字の語 1 個と 9 文字の語 39 個 (区切り込みで 401 打)。最後の語は区切りが 401 打目なので数えない
    fn forty() -> Vec<(usize, &'static str)> {
        (0..40).map(|i| (i, if i == 0 { "abcdefghij" } else { "abcdefghi" })).collect()
    }

    /// 0 番の旧値に ms を 1 打ずつ足して (Single)、打鍵数と 1000 で割る
    fn acc(old: f32, ms: &[u32]) -> f32 {
        let mut t = old;
        for &m in ms {
            t += m as f32;
        }
        (t as f64 / ms.len() as f64 / 1000.0) as f32
    }

    #[test]
    fn update_skips_word_whose_separator_is_at_400() {
        let r = rec(&forty(), |_| 200, |_| -1);
        let mut poor = HashMap::new();
        update(&mut poor, &r);
        assert_eq!(poor.len(), 39);
        assert!(!poor.contains_key(&39));
        assert_eq!(poor[&0].t[0], 0.2);
        assert_eq!(poor[&0].loss[0], 0.0);
    }

    #[test]
    fn update_adds_onto_old_newest_value() {
        // 2 回目は 0 番の旧値 (0.2) を合計に足し込んでから割る (原版の配列の使い方)
        let r = rec(&forty(), |_| 200, |p| if p == 1 { 90 } else if p == 2 { 0 } else { -1 });
        let mut poor = HashMap::new();
        update(&mut poor, &r);
        assert_eq!(poor[&0].loss[0], (90.0f64 / 10.0 / 1000.0) as f32);
        update(&mut poor, &r);
        let e = &poor[&0];
        assert_eq!(e.t[1], 0.2);
        assert_eq!(e.t[0], acc(0.2, &[200; 10]));
        assert_eq!(e.t[2], 0.0);
    }

    #[test]
    fn repeated_word_shifts_twice() {
        let mut words = forty();
        words[1].0 = 0;
        let r = rec(&words, |p| if p < 10 { 100 } else { 300 }, |_| -1);
        let mut poor = HashMap::new();
        poor.insert(0, Poor { t: [0.5; HIST], loss: [0.0; HIST] });
        update(&mut poor, &r);
        let e = &poor[&0];
        // 2 回ずれる: [0]=[1]=[2]=旧 0 番、[3] 以降は旧 1 番〜
        assert_eq!(e.t[2], 0.5);
        assert_eq!(e.t[9], 0.5);
        // 1 つ目 (100ms) で 0 番を作り、2 つ目 (300ms) はそれに足し込む
        let a = acc(0.5, &[100; 10]);
        assert_eq!(e.t[0], acc(a, &[300; 9]));
    }

    #[test]
    fn aborted_records_are_ignored() {
        let mut r = rec(&forty(), |_| 200, |_| -1);
        r.time = None;
        let mut poor = HashMap::new();
        update(&mut poor, &r);
        assert!(poor.is_empty());
    }

    #[test]
    fn list_uses_best_and_threshold() {
        let mut poor = HashMap::new();
        let mut p = |w: usize, vals: &[f32]| {
            let mut e = Poor::default();
            e.t[..vals.len()].copy_from_slice(vals);
            e.loss[0] = -0.5;
            e.loss[1] = 0.25;
            poor.insert(w, e);
        };
        p(5, &[0.4, 0.2]); // 0.3
        p(3, &[0.5]); // 0.5
        p(7, &[0.5]); // 0.5 (同じ値は語番号の小さい 3 が先)
        p(9, &[0.25, 0.25, 0.0, 0.9]); // 0.25 (途中の 0 まで)
        p(1, &[0.0, 0.9]); // 0 番が 0 は数えない
        // 1 位 100 秒 → 0.25 + 0.15 = 0.4 より遅い語
        let (count, list) = weak_list(&poor, 100.0, 0.15);
        assert_eq!(count, 2);
        assert_eq!(list.iter().map(|e| e.word).collect::<Vec<_>>(), vec![3, 7]);
        assert_eq!(list[0].n, 1);
        // 閾値を下げると 0.3 の語も入る。ロスは正の値だけ足して回数で割る
        let (count, list) = weak_list(&poor, 100.0, 0.01);
        assert_eq!(count, 3);
        assert_eq!(list[2].word, 5);
        assert_eq!(list[2].loss, 0.125);
        assert_eq!(list[2].n, 2);
    }

    #[test]
    fn list_is_capped_at_100() {
        let poor: HashMap<usize, Poor> =
            (0..150).map(|w| (w, Poor { t: [1.0 + w as f32 / 1000.0; HIST], loss: [0.0; HIST] })).collect();
        let (count, list) = weak_list(&poor, 100.0, 0.15);
        assert_eq!(count, 150);
        assert_eq!(list.len(), 100);
        assert_eq!(list[0].word, 149);
    }

    #[test]
    fn settei_validation() {
        assert_eq!(validate("0.15"), Ok(0.15));
        assert_eq!(validate("0.5"), Ok(0.5));
        assert_eq!(validate(".01"), Ok(0.01));
        assert_eq!(validate("0.51"), Err(MSG_RANGE));
        assert_eq!(validate("0.001"), Err(MSG_RANGE));
        assert_eq!(validate("0"), Err(MSG_RANGE));
        assert_eq!(validate("abc"), Err(MSG_NUMBER));
        assert_eq!(validate("NaN"), Err(MSG_NUMBER));
        assert_eq!(validate(""), Err(MSG_NUMBER));
        assert_eq!(format!("{}", DEFAULT_THRESHOLD), "0.15");
    }

    #[test]
    fn timeout_messages() {
        assert_eq!(timeout_message(69, 100), "話になりません");
        assert_eq!(timeout_message(70, 100), "練習が足りません");
        assert_eq!(timeout_message(85, 100), "この調子で練習してください");
        assert_eq!(timeout_message(90, 100), "もう少しで克服です");
    }

    #[test]
    fn romaji_labels_follow_prefs_and_quirks() {
        let mut p = RomajiPrefs::default();
        assert_eq!(romaji_label(11, Mode::Kihon, &p), "si");
        assert_eq!(romaji_label(58, Mode::Kihon, &p), "ze");
        assert_eq!(romaji_label(79, Mode::Kihon, &p), "tyo");
        assert_eq!(romaji_label(74, Mode::Katakana, &p), "ja");
        assert_eq!(romaji_label(74, Mode::Kanji, &p), "syo");
        p.sha = true;
        p.cha = 2;
        p.fu = true;
        p.ji = true;
        assert_eq!(romaji_label(74, Mode::Kanji, &p), "sho");
        assert_eq!(romaji_label(77, Mode::Kanji, &p), "cyu");
        assert_eq!(romaji_label(75, Mode::Katakana, &p), "cya");
        assert_eq!(romaji_label(27, Mode::Kihon, &p), "fu");
        assert_eq!(romaji_label(51, Mode::Kihon, &p), "ji");
        assert_eq!(romaji_label(16, Mode::Kihon, &p), "ti");
    }

    #[test]
    fn top10_picks_slowest_then_dashes() {
        use crate::kana::Cell;
        let mut kana = vec![Cell::default(); crate::kana::KANA_N];
        kana[5].normal = 0.3;
        kana[0].normal = 0.5;
        kana[39].normal = 0.4;
        let s = Stats { kana, vowel: vec![Cell::default(); 5], row: vec![Cell::default(); 15] };
        let v = top10(&s, Mode::Kihon, &RomajiPrefs::default());
        assert_eq!(&v[..4], &["a", "n", "ka", "-"]);
        assert_eq!(v[9], "-");
    }

    #[test]
    fn practice_trial_finishes_after_last_separator() {
        let db = crate::words::WordDb::load();
        let words = db.words(Mode::Kihon);
        let (idx, w) = words.iter().enumerate().find(|(_, w)| w.romaji.chars().all(|c| c.is_ascii_lowercase())).unwrap();
        let prefs = RomajiPrefs::default();
        let opts = EngineOpts { miss_limit: 1_000_000, backspace_mode: false };
        let mut t = Trial::repeat_word(Mode::Kihon, opts, w, idx, &prefs, TIMES);
        let total = t.exp.iter().position(|&c| c == '\0').unwrap() - 1;
        assert_eq!(t.exp[total], '_');
        assert_eq!(t.kana.iter().filter(|k| *k == "_").count(), TIMES);
        let mut now = 0.0;
        while t.exp[t.pos] != '\0' {
            now += 100.0;
            let c = if t.exp[t.pos] == '_' { ' ' } else { t.exp[t.pos] };
            t.key(KeyIn::Char(c), now);
            assert!(t.is_running());
        }
        assert_eq!(t.pos, total + 1);
        assert!(t.laps.iter().all(|l| l.is_none()));
    }
}
