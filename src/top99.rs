//! トップ99 のテキスト出力 (frmMain.proc_5B2CB4)。
//!
//! 原版は `JRTOP99\{KHJY,KTKN,KNJ,KTWZ}TP99.txt` (日付単位なら `{KHJY..}yymmdd.txt`) へ
//! 次の 3 表とフッターを書き出し、ShellExecute で開く:
//!
//! 1. タイムランキング: 各ラップのタイム + ラップ別レベル (ラップ×8 のレベル)。1 位の平均ラップより速いラップに `^`
//! 2. 打鍵速度ランキング: 全体 `24000 / タイム` と各ラップ `3000 / ラップ` (打/分)。レベルと `^` は 1 と同じ
//! 3. 参考記録: ラップ傾向 (☆ 最速 / ● 最遅)、上位 7Lap・中位 6Lap・下位 7Lap 換算タイムとレベル、安定度
//!
//! 最後に 99 記録のラップごとの合計の順 (☆ ②〜⑦ ●)・平均安定度・ミス平均を 1 行出す。
//! 原版は CP932 だが、macOS / Linux でもそのまま読めるよう UTF-8 (改行 CRLF) で書く。
//! 桁揃えは全角 = 2 桁の等幅表示で原版と同じになる。

use crate::history::stable_pct;
use crate::records::TrialRecord;
use crate::stats::{self, level, vb_fixed};
use crate::words::Mode;
use chrono::NaiveDate;
use std::path::{Path, PathBuf};

/// 出力見出しのモード名 (漢字は 0x44A6EC の「漢　字」)
fn title(m: Mode) -> &'static str {
    match m {
        Mode::Kihon => "基本常用語",
        Mode::Katakana => "カタカナ語",
        Mode::Kanji => "漢\u{3000}字",
        Mode::Kotowaza => "慣用句・ことわざ",
    }
}

/// 出力先 (フォルダ JRTOP99 は無ければ作る)
pub fn path(dir: &Path, m: Mode, by_date: Option<NaiveDate>) -> PathBuf {
    let name = match by_date {
        None => format!("{}TP99.txt", m.file_key()),
        Some(d) => format!("{}{}.txt", m.file_key(), d.format("%y%m%d")),
    };
    dir.join("JRTOP99").join(name)
}

/// 1 記録分の値 (原版の TOP100 ログ var_9C の m4 / ラップ / m40 / m44)
struct Row {
    time: f64,
    laps: [f64; 8],
    misses: u32,
    /// 達成日 `yy.mm.dd` (BackSpace 方式は ` *` 付き)
    date: String,
}

impl Row {
    fn new(r: &TrialRecord) -> Self {
        let mut laps = [0.0; 8];
        for (k, l) in r.laps.iter().take(8).enumerate() {
            laps[k] = stats::round_ms(*l);
        }
        let mut date = r.date.format("%y.%m.%d").to_string();
        if r.backspace {
            date += " *";
        }
        Row { time: stats::round_ms(r.time.unwrap_or(0.0)), laps, misses: r.misses, date }
    }
}

/// ラップ k の印 + レベル (`"^" & Format(Lv, "@@")` か `" " & Format(Lv, "@@")`)
fn lap_mark(best: f64, lap: f64) -> String {
    let mark = if best / 8.0 > lap { '^' } else { ' ' };
    format!("{mark}{:>2}", level(lap * 8.0))
}

/// 同タイムは同順位 (var_32C)
fn ranks(rows: &[Row]) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::with_capacity(rows.len());
    for (i, r) in rows.iter().enumerate() {
        let same = i > 0 && stats::ms(rows[i - 1].time) == stats::ms(r.time);
        out.push(if same { out[i - 1] } else { i + 1 });
    }
    out
}

/// 最小の位置 (同値は先のもの)
fn argmin(v: &[f64]) -> usize {
    let mut k = 0;
    for i in 1..v.len() {
        if v[i] < v[k] {
            k = i;
        }
    }
    k
}

fn argmax(v: &[f64]) -> usize {
    let mut k = 0;
    for i in 1..v.len() {
        if v[i] > v[k] {
            k = i;
        }
    }
    k
}

/// 安定度の数値 (var_254。表示が 0.000 に切られる場合も元の値を平均に使う)
fn stable_val(r: &Row) -> f64 {
    let avg = r.time / 8.0;
    let dev = r.laps.iter().map(|l| (l - avg).abs()).fold(0.0, f64::max);
    vb_fixed(100.0 * (avg - dev) / avg, 3).parse().unwrap_or(0.0)
}

/// TOP99 の本文。`top` はタイム順 (同タイムは古い順) の上位記録
pub fn render(m: Mode, top: &[&TrialRecord]) -> String {
    // 10 秒未満・999 秒超の記録に当たったらそこで打ち切る (空き枠の判定)
    let rows: Vec<Row> =
        top.iter().take(99).map(|r| Row::new(r)).take_while(|r| (10.0..=999.0).contains(&r.time)).collect();
    let best = rows.first().map_or(0.0, |r| r.time);
    let rank = ranks(&rows);
    let name = title(m);
    let head = "順    記録\u{3000}      Lap1      Lap2      Lap3      Lap4      Lap5      Lap6      Lap7      Lap8    Ms   達成日";
    let mut out: Vec<String> = Vec::new();

    // 第 1 表: タイムランキング
    out.push(format!("{name}\u{3000}タイムランキング（１位の速度を超えるラップに[^]印を表示）"));
    out.push(head.into());
    for (i, r) in rows.iter().enumerate() {
        let mut s = format!("{:>2} {:>7}{:>3}  ", rank[i], vb_fixed(r.time, 3), level(r.time));
        for (k, &l) in r.laps.iter().enumerate() {
            if k > 0 {
                s.push(' ');
            }
            s += &format!("{:>6}{}", vb_fixed(l, 3), lap_mark(best, l));
        }
        s += &format!("  {:>2}  {}", r.misses, r.date);
        out.push(s);
    }

    // 第 2 表: 打鍵速度ランキング
    out.push(String::new());
    out.push(format!("{name}\u{3000}打鍵速度ランキング"));
    out.push(head.into());
    for (i, r) in rows.iter().enumerate() {
        let mut s = format!("{:>2}  {:>6} {:>2}  ", rank[i], vb_fixed(24000.0 / r.time, 1), level(r.time));
        for (k, &l) in r.laps.iter().enumerate() {
            if k > 0 {
                s.push(' ');
            }
            s += &format!("{:>6}{}", vb_fixed(3000.0 / l, 1), lap_mark(best, l));
        }
        s += &format!("  {:>2}  {}", r.misses, r.date);
        out.push(s);
    }

    // 第 3 表: 参考記録 (順位は同タイムでも通し番号)
    out.push(String::new());
    out.push(format!("{name}\u{3000}参考記録\u{3000}☆:BestLap ●:WorstLap"));
    out.push("順    記録\u{3000}   １２３４５６７８  上位 7Lap  中位 6Lap  下位 7Lap\u{3000}安定度".into());
    for (i, r) in rows.iter().enumerate() {
        let sum: f64 = r.laps.iter().sum();
        let (worst, fast) = (argmax(&r.laps), argmin(&r.laps));
        let upper = (sum - r.laps[worst]) / 7.0 * 8.0;
        let lower = (sum - r.laps[fast]) / 7.0 * 8.0;
        let middle = (sum - r.laps[worst] - r.laps[fast]) / 6.0 * 8.0;
        let mut pat: Vec<char> = vec!['○'; 8];
        pat[fast] = '☆';
        pat[worst] = '●';
        out.push(format!(
            "{:>2} {:>7}{:>3}  {} {:>7}{:>3} {:>7}{:>3} {:>7}{:>3}{:>8}%",
            i + 1,
            vb_fixed(r.time, 3),
            level(r.time),
            pat.iter().collect::<String>(),
            vb_fixed(upper, 3),
            level(upper),
            vb_fixed(middle, 3),
            level(middle),
            vb_fixed(lower, 3),
            level(lower),
            stable_pct(r.time, &r.laps),
        ));
    }

    // フッター: ラップごとの合計の速い順 ☆ ②〜⑦ ●、平均安定度、ミス平均
    if !rows.is_empty() {
        let n = rows.len() as f64;
        let mut sums = [0.0f64; 8];
        for r in &rows {
            for (s, l) in sums.iter_mut().zip(r.laps) {
                *s += l;
            }
        }
        let mut pat = ['\u{3000}'; 8];
        for mark in ['☆', '②', '③', '④', '⑤', '⑥', '⑦', '●'] {
            let k = argmin(&sums);
            pat[k] = mark;
            sums[k] = 9999.0 * n;
        }
        let stable = rows.iter().map(stable_val).sum::<f64>() / n;
        let miss = rows.iter().map(|r| r.misses as f64).sum::<f64>() / n;
        out.push(String::new());
        out.push(format!(
            "全体 \u{3000}\u{3000}\u{3000}\u{3000}\u{3000}{}\u{3000} \u{3000}\u{3000}\u{3000}\u{3000}                  \u{3000}\u{3000}{:>8}%\u{3000}\u{3000}ミス平均{:>5}回",
            pat.iter().collect::<String>(),
            vb_fixed(stable, 3),
            vb_fixed(miss, 1),
        ));
    }

    out.iter().map(|l| format!("{l}\r\n")).collect()
}

/// 書き出して OS の既定アプリで開く
pub fn export(dir: &Path, m: Mode, top: &[&TrialRecord], by_date: Option<NaiveDate>) -> std::io::Result<PathBuf> {
    let p = path(dir, m, by_date);
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    // 読み取り専用なら外す (rtcSetFileAttr(..., 0))
    if let Ok(meta) = std::fs::metadata(&p) {
        let mut perm = meta.permissions();
        if perm.readonly() {
            #[allow(clippy::permissions_set_readonly_false)]
            perm.set_readonly(false);
            let _ = std::fs::set_permissions(&p, perm);
        }
    }
    std::fs::write(&p, render(m, top))?;
    crate::shell::open(&p);
    Ok(p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDateTime;

    fn rec(time: f64, laps: [f64; 8], misses: u32, bs: bool) -> TrialRecord {
        TrialRecord {
            mode: Mode::Kihon,
            date: NaiveDateTime::parse_from_str("2026-12-03 10:00:00", "%Y-%m-%d %H:%M:%S").unwrap(),
            time: Some(time),
            laps: laps.to_vec(),
            misses,
            backspace: bs,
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
            rank_at: None,
            zy_skip: None,
        }
    }

    #[test]
    fn paths_follow_original_names() {
        let d = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
        assert_eq!(path(Path::new("x"), Mode::Kihon, None), Path::new("x/JRTOP99/KHJYTP99.txt"));
        assert_eq!(path(Path::new("x"), Mode::Kanji, Some(d)), Path::new("x/JRTOP99/KNJ261203.txt"));
    }

    #[test]
    fn renders_three_tables_and_footer() {
        let a = rec(50.0, [6.0, 6.5, 6.25, 6.25, 6.0, 6.25, 6.5, 6.25], 2, false);
        let b = rec(50.0, [6.25; 8], 0, true);
        let c = rec(56.0, [7.5, 7.0, 7.0, 7.0, 7.0, 7.0, 6.5, 7.0], 5, false);
        let s = render(Mode::Kanji, &[&a, &b, &c]);
        let lines: Vec<&str> = s.split("\r\n").collect();
        assert_eq!(lines[0], "漢\u{3000}字\u{3000}タイムランキング（１位の速度を超えるラップに[^]印を表示）");
        assert_eq!(
            lines[2],
            " 1  50.000 XI   6.000^XH  6.500 XJ  6.250 XI  6.250 XI  6.000^XH  6.250 XI  6.500 XJ  6.250 XI   2  26.12.03"
        );
        // 同タイムは同順位、BS 方式は " *"
        assert!(lines[3].starts_with(" 1  50.000 XI   6.250 XI"), "{}", lines[3]);
        assert!(lines[3].ends_with("   0  26.12.03 *"), "{}", lines[3]);
        assert!(lines[4].starts_with(" 3  56.000 SA   7.500 SC"), "{}", lines[4]);
        assert_eq!(lines[5], "");
        assert_eq!(lines[6], "漢\u{3000}字\u{3000}打鍵速度ランキング");
        assert_eq!(
            lines[8],
            " 1   480.0 XI   500.0^XH  461.5 XJ  480.0 XI  480.0 XI  500.0^XH  480.0 XI  461.5 XJ  480.0 XI   2  26.12.03"
        );
        assert_eq!(lines[12], "漢\u{3000}字\u{3000}参考記録\u{3000}☆:BestLap ●:WorstLap");
        // 上位 7Lap = (50 - 6.5) / 7 * 8、中位 6Lap = (50 - 6.5 - 6.0) / 6 * 8、下位 7Lap = (50 - 6.0) / 7 * 8
        assert_eq!(lines[14], " 1  50.000 XI  ☆●○○○○○○  49.714 XH  50.000 XI  50.286 XI  96.000%");
        assert_eq!(lines[15], " 2  50.000 XI  ●○○○○○○○  50.000 XI  50.000 XI  50.000 XI 100.000%");
        assert_eq!(lines[16], " 3  56.000 SA  ●○○○○○☆○  55.429 SS  56.000 SA  56.571 SA  92.857%");
        assert_eq!(lines[17], "");
        // ラップ合計: 19.75, 19.75, 19.5, 19.5, 19.25, 19.5, 19.25, 19.5 → ☆=5, ②=7, ③=3, ④=4, ⑤=6, ⑥=8, ⑦=1, ●=2
        assert!(lines[18].starts_with("全体 \u{3000}\u{3000}\u{3000}\u{3000}\u{3000}⑦●③④☆⑤②⑥\u{3000}"), "{}", lines[18]);
        assert!(lines[18].ends_with("  96.286%\u{3000}\u{3000}ミス平均  2.3回"), "{}", lines[18]);
    }

    #[test]
    fn stops_at_out_of_range_time() {
        let a = rec(50.0, [6.25; 8], 0, false);
        let z = rec(9.0, [1.125; 8], 0, false);
        let s = render(Mode::Kihon, &[&a, &z]);
        assert!(!s.contains(" 9.000"));
    }
}
