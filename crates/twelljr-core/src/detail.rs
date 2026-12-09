//! 記録詳細 (FormD) の計算。FormD.Form_Load (FormEvent6) の移植:
//!   * 速く打った語句 / 遅く打った語句 … 語ごとの 秒/打 の小さい順・大きい順 8 語
//!   * ﾛｽ/打 … 語のミスロス (m4800) の合計 / 打数
//!   * 遅いローマ字 … 母音か「ん」で区切った音ごとの 秒/打 の大きい順
//!   * タイムロス … m4800 (最後にミスした時刻 − 直前の正打時刻) の合計
//!   * トップ/ワーストスピード … 連続 20 打の最速・最遅 (打/分)
//!   * 前半/後半最速ペース維持 … 19〜199 打目 / 200〜399 打目で累計ペースが最速の点から 400 打を予想
//!   * 安定度 (F4) … Label14 / Label43 / Label44
//!   * F5 … 100 位より下の順位を全完走記録から数える (proc_52B86C)

use crate::engine::LEN;
use crate::records::{MissFilter, Store, TrialRecord};
use crate::stats::level;
use crate::words::Mode;
use serde::{Deserialize, Serialize};

/// 語番号・音番号の「なし」(元ソフトの 400)
pub const NONE: usize = 400;
/// タイトルの種類 (g_6300C8)
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Kind {
    /// 一回ごとの自動表示・TOP15 から
    #[default]
    Auto,
    Last,
    Best,
    FewMiss,
    NoMiss,
    /// 外部リプレイファイル (原版の Dtld*.log) の最高記録。手元の記録とは比べない
    External,
}

impl Kind {
    pub fn title(self, m: Mode) -> String {
        let k = match self {
            Kind::Auto => "記録詳細",
            Kind::Last => "前回の記録詳細",
            Kind::Best => "最高記録詳細",
            Kind::FewMiss => "1-4ミス最高記録詳細",
            Kind::NoMiss => "ノーミス最高記録詳細",
            // frmMain.proc_5B2CB4 (FormD.Form_Load): "最高記録詳細 〔 基本常用語 〕 - 外部リプレイファイル"
            Kind::External => return format!("最高記録詳細 〔 {} 〕 - 外部リプレイファイル", m.label()),
        };
        format!("{k} 〔 {} 〕", m.label())
    }
}

/// 速く打った語句 (水色) / 遅く打った語句 (ピンク)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum WordSpeed {
    Fast,
    Slow,
}

/// Form_Load で計算する値
#[derive(Clone, Debug, Serialize)]
pub struct Data {
    pub mode: Mode,
    /// m0: ローマ字 1 文字ずつ
    pub ch: Vec<char>,
    /// m1600: 1 打ごとの ms
    pub ms: Vec<f64>,
    /// m3200: 位置 → 語番号 (区切りは NONE)
    pub word: Vec<usize>,
    /// m4800: ミスロス ms (> 0 でミス)
    pub loss: Vec<f64>,
    pub time: f64,
    pub laps: Vec<f64>,
    pub misses: u32,
    /// m8040: 語の表示
    pub disp: Vec<String>,
    /// m364: 累計 ms
    pub cum: Vec<f64>,
    pub good: Vec<(usize, f64)>,
    pub bad: Vec<(usize, f64, f64)>,
    /// (表示, 秒/打, 音番号)
    pub slow: Vec<(String, f64, usize)>,
    /// m308: 位置 → 音番号
    pub syl: Vec<usize>,
    pub total_loss: f64,
    pub top: f64,
    pub worst: f64,
    pub top_at: usize,
    pub worst_at: usize,
    /// lblRekidai: (表示, 青)
    pub lap_mark: Vec<(String, bool)>,
    pub rank: Option<usize>,
    pub rank_top: Option<usize>,
    pub rank_worst: Option<usize>,
    pub rank_first: Option<usize>,
    /// m556 / m572 / m588
    pub pred: [String; 3],
    pub front_at: usize,
    pub back_at: usize,
    /// Label14 / Label43 / Label44
    pub stab: [String; 3],
}

impl Data {
    /// external: 外部リプレイ。歴代のラップ・スピード・初速の順位と予想タイムの順位は出さない
    /// (FormD.Form_Load は g_630130 が空のときだけ TimeXXX.log を読んで比べる)
    pub fn new(r: &TrialRecord, store: &Store, upper: bool, external: bool) -> Option<Data> {
        let time = r.time?;
        let ch: Vec<char> = r.text.chars().collect();
        if ch.len() < LEN || r.key_ms.len() < LEN || r.laps.len() < 8 {
            return None;
        }
        let ms: Vec<f64> = r.key_ms[..LEN].iter().map(|&v| v as f64).collect();
        let loss = r.losses();

        // 語番号: 区切り "_" で分けた k 番目の語
        let mut word = vec![NONE; LEN];
        let mut k = 0;
        for i in 0..LEN {
            if ch[i] == '_' {
                if i > 0 && ch[i - 1] != '_' {
                    k += 1;
                }
            } else {
                word[i] = k;
            }
        }
        let disp: Vec<String> = r.words.iter().map(|w| w.display.clone()).collect();

        // 秒/打 とロス/打 (最後の区切りより後ろの途中の語は対象外)
        let mut last = None;
        for i in 0..=200 {
            if word[399 - i] == NONE {
                last = Some(word[398 - i]).filter(|&w| w != NONE);
                break;
            }
        }
        let nw = last.map_or(0, |l| l + 1);
        let mut bc = vec![0.0f64; nw];
        let mut lo = vec![0.0f64; nw];
        for w in 0..nw {
            let idx: Vec<usize> = (0..LEN).filter(|&i| word[i] == w).collect();
            let n = idx.len().max(1) as f64;
            bc[w] = idx.iter().map(|&i| ms[i]).fold(0.0, |a, x| a + x) / n / 1000.0;
            lo[w] = idx.iter().map(|&i| loss[i]).filter(|&x| x > 0.0).fold(0.0, |a, x| a + x) / n / 1000.0;
        }
        let mut good = Vec::new();
        for _ in 0..8 {
            let mut best = 99.0;
            let mut pick = None;
            for (w, &v) in bc.iter().enumerate() {
                if v < best {
                    best = v;
                    pick = Some(w);
                }
            }
            let Some(w) = pick else { break };
            good.push((w, bc[w]));
            bc[w] = 99.0;
        }
        let mut bad = Vec::new();
        for _ in 0..8 {
            let mut worst = 0.0;
            let mut pick = None;
            for (w, &v) in bc.iter().enumerate() {
                if v > worst && v < 99.0 {
                    worst = v;
                    pick = Some(w);
                }
            }
            let Some(w) = pick else { break };
            bad.push((w, bc[w], lo[w]));
            bc[w] = 99.0;
        }

        // 遅いローマ字: 母音か「ん」までを 1 音とする
        let mut d = vec![0.0f64; LEN + 1];
        let mut f = vec![String::new(); LEN + 1];
        let mut syl = vec![NONE; LEN];
        let (mut k, mut cnt) = (0usize, 0usize);
        for i in 0..LEN {
            let c = ch[i];
            if c != '_' && c != '-' {
                d[k] += ms[i];
                f[k].push(c);
                cnt += 1;
                syl[i] = k;
            }
            if r.is_n_kana(&ch, i) || matches!(c, 'a' | 'i' | 'u' | 'e' | 'o') {
                d[k] = d[k] / cnt.max(1) as f64 / 1000.0;
                k += 1;
                cnt = 0;
            }
        }
        if !matches!(f[k].as_str(), "a" | "i" | "u" | "e" | "o") {
            d[k] = 0.0;
        }
        let mut slow = Vec::new();
        for _ in 0..8 {
            let mut m = 0.0;
            let mut pick = None;
            for (j, &v) in d.iter().enumerate().take(LEN) {
                if v > m && v < 99999.0 {
                    m = v;
                    pick = Some(j);
                }
            }
            let Some(j) = pick else { break };
            let s = if upper { f[j].to_ascii_uppercase() } else { f[j].clone() };
            slow.push((s, d[j], j));
            d[j] = 99999.0;
        }

        let total_loss = loss.iter().filter(|&&x| x > 0.0).fold(0.0, |a, x| a + x) / 1000.0;

        // 累計 (m364)。最後は合計タイム
        let mut cum = vec![0.0; LEN];
        let mut acc = 0.0;
        for i in 0..LEN {
            acc += ms[i];
            cum[i] = acc;
        }
        cum[LEN - 1] = (time * 1000.0).round();

        // 連続 20 打
        let mut s: f64 = ms[..20].iter().sum();
        let (mut lo_s, mut hi_s, mut top_at, mut worst_at) = (s, s, 0, 0);
        for i in 20..LEN {
            s += ms[i] - ms[i - 20];
            if lo_s > s {
                lo_s = s;
                top_at = i - 19;
            }
            if hi_s < s {
                hi_s = s;
                worst_at = i - 19;
            }
        }
        let top = 1_200_000.0 / lo_s.max(1.0);
        let worst = 1_200_000.0 / hi_s.max(1.0);

        // 順位 (TimeXXX.log の上位 100。空きは 999.9 なので件数 + 1 位になる)
        let times: Vec<i64> = if external {
            Vec::new()
        } else {
            store.top(r.mode, 100, MissFilter::All).iter().filter_map(|x| x.time).map(crate::stats::ms).collect()
        };
        let rank_in = |x: f64| -> Option<usize> {
            let x_ms = crate::stats::ms(x);
            times
                .iter()
                .position(|&t| x_ms <= t)
                .map(|i| i + 1)
                .or(if times.len() < 100 && !external { Some(times.len() + 1) } else { None })
        };
        let pos10 = |list: &[f64], v: f64| list.iter().position(|x| *x == v).map(|i| i + 1);
        let pos10_ms = |list: &[f64], v: f64| {
            let v_ms = crate::stats::ms(v);
            list.iter().position(|&x| crate::stats::ms(x) == v_ms).map(|i| i + 1)
        };

        // ラップの歴代順位 (10 位まで青)、ベスト平均より速ければ "+"、どちらもなければ最速ラップに "*"
        let laps: Vec<f64> = r.laps[..8].iter().map(|&l| crate::stats::round_ms(l)).collect();
        let top_laps = if external { Vec::new() } else { store.top_laps(r.mode, 10) };
        let mut lap_mark: Vec<(String, bool)> =
            laps.iter().map(|l| pos10_ms(&top_laps, *l).map_or((String::new(), false), |k| (k.to_string(), true))).collect();
        let mut any = lap_mark.iter().any(|m| m.1);
        if let Some(&best_ms) = times.first() {
            let best = best_ms as f64 / 1000.0;
            for (i, l) in laps.iter().enumerate() {
                if best / 8.0 > *l && lap_mark[i].0.is_empty() {
                    lap_mark[i] = ("+".into(), false);
                    any = true;
                }
            }
        }
        if !any && !external {
            let mut m = 0;
            for i in 1..8 {
                if laps[i] < laps[m] {
                    m = i;
                }
            }
            lap_mark[m] = ("*".into(), false);
        }
        let (sp_top, sp_worst) = r.speeds().unwrap_or((top, worst));
        let top10 = |f: &dyn Fn(&TrialRecord) -> Option<f64>, desc: bool| if external { Vec::new() } else { store.top_by(r.mode, 10, f, desc) };
        let rank_top = pos10(&top10(&|x| x.speeds().map(|s| s.0), true), sp_top);
        let rank_worst = pos10(&top10(&|x| x.speeds().map(|s| s.1), true), sp_worst);
        let rank_first = r.first().and_then(|v| pos10(&top10(&|x| x.first(), false), v));

        // 予想タイム (Label17 の 3 通り)
        let pred_str = |x: f64| {
            let rk = rank_in(x).map_or("  -".to_string(), |k| format!("{k:>3}"));
            format!("{:.3}秒 {:>2}{}", x, level(x), rk)
        };
        let mut front_at = 19;
        let mut m = f64::INFINITY;
        for i in 19..=199 {
            if cum[i] / (i as f64) < m {
                m = cum[i] / i as f64;
                front_at = i;
            }
        }
        let mut back_at = 200;
        let mut m = f64::INFINITY;
        for i in 200..LEN {
            if cum[i] / (i as f64) < m {
                m = cum[i] / i as f64;
                back_at = i;
            }
        }
        let round3 = |x: f64| (x * 1000.0).round() / 1000.0;
        let pred = [
            pred_str(time - total_loss),
            pred_str(round3(cum[front_at] * 0.4 / (front_at + 1) as f64)),
            pred_str(round3(cum[back_at] * 0.4 / (back_at + 1) as f64)),
        ];

        // 安定度
        let pct = |num: f64, den: f64| if num <= 0.0 { "0.0%".to_string() } else { format!("{:.1}%", 100.0 * num / den) };
        let avg_lap = time / 8.0;
        let mut dev = (laps[0] - avg_lap).abs();
        for l in &laps[1..] {
            dev = dev.max((l - avg_lap).abs());
        }
        let avg_sp = 24000.0 / time;
        let stab = [
            pct(avg_lap - dev, avg_lap),
            pct(avg_sp - (top - avg_sp).abs(), avg_sp),
            format!("{:.1}%", 100.0 * worst / avg_sp),
        ];

        Some(Data {
            mode: r.mode,
            ch,
            ms,
            word,
            loss,
            time,
            laps,
            misses: r.misses,
            disp,
            cum,
            good,
            bad,
            slow,
            syl,
            total_loss,
            top,
            worst,
            top_at,
            worst_at,
            lap_mark,
            rank: times.iter().position(|&t| t == crate::stats::ms(time)).map(|i| i + 1),
            rank_top,
            rank_worst,
            rank_first,
            pred,
            front_at,
            back_at,
            stab,
        })
    }

    pub fn range(&self) -> f64 {
        (self.top - self.worst).max(1e-6)
    }
    pub fn avg_speed(&self) -> f64 {
        24000.0 / self.time
    }
    /// i 打目までの 20 打の速さ (打/分)
    pub fn inst(&self, i: usize) -> f64 {
        let w = if i == 19 { self.cum[19] } else { self.cum[i] - self.cum[i - 20] };
        1_200_000.0 / w.max(1.0)
    }
    /// 400 打換算のタイム (レベル判定用)
    pub fn inst_time(&self, i: usize) -> f64 {
        let w = if i == 19 { self.cum[19] } else { self.cum[i] - self.cum[i - 20] };
        w * 0.02
    }
    /// 平均の速さ (打/分)
    pub fn avg(&self, i: usize) -> f64 {
        60000.0 * (i + 1) as f64 / self.cum[i].max(1.0)
    }
    pub fn avg_time(&self, i: usize) -> f64 {
        self.cum[i] * 0.4 / (i + 1) as f64
    }
    /// 速く打った語句・遅く打った語句の背景 (proc_50F54C)
    pub fn base_bg(&self, i: usize) -> Option<WordSpeed> {
        let w = self.word[i];
        if w == NONE {
            return None;
        }
        if self.good.iter().any(|g| g.0 == w) {
            Some(WordSpeed::Fast)
        } else if self.bad.iter().any(|b| b.0 == w) {
            Some(WordSpeed::Slow)
        } else {
            None
        }
    }
    /// 打った文字の数 (リプレイの経過 ms 時点)
    pub fn typed_at(&self, ms: f64) -> usize {
        self.cum.iter().take_while(|&&c| c < ms).count()
    }
}
/// F5 の結果 (FormD.proc_52B86C)
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub enum DeepRank {
    /// 順位と完走回数 (ツールチップ「打切り N 回」)。index は一覧の位置 (999 を超えると表示の位置を入れ替える)
    Rank { rank: usize, index: usize, total: usize },
    /// 一覧 (ListBox) が 32767 件を超えて数えられない
    Overflow,
}

/// 全完走記録のタイムを昇順に並べ、同じタイムの最初の位置 + 1 を順位にする。
/// 同じタイムがなければ、より遅い最初の記録の位置 (0 始まり) をそのまま順位にする (元のまま)
pub fn deep_rank(store: &Store, mode: Mode, time: f64) -> DeepRank {
    let mut v: Vec<i64> = store.completed(mode).filter_map(|r| r.time).map(crate::stats::ms).collect();
    if v.len() > 32767 {
        return DeepRank::Overflow;
    }
    v.sort();
    let me = crate::stats::ms(time);
    let total = v.len();
    for (i, &t) in v.iter().enumerate() {
        if t == me {
            return DeepRank::Rank { rank: i + 1, index: i, total };
        }
        if me < t {
            return DeepRank::Rank { rank: i, index: i, total };
        }
    }
    DeepRank::Rank { rank: total, index: total, total }
}
