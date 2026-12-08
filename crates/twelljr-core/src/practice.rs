//! 1 回の練習を終えたときの処理 (順位・保存・時計の確認)。画面に依らないので egui 版と Tauri 版で共通にする。

use crate::engine::{AbortReason, State, Trial};
use crate::history::{DayFile, write_day_file};
use crate::records::{Store, TrialRecord};
use crate::settings::Settings;
use crate::words::Mode;

/// 完走したときの順位 (frmMain.proc_543D18)
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
pub struct Rank {
    /// g_630048 (0 始まり)。同タイムは前の記録の後ろに入る。100 = 100 位以内に入らず
    pub rank: usize,
    /// 同タイムのときの表示順位 (g_630048 − g_630049 + 1)
    pub tie: Option<usize>,
    /// (1 位との差, 15 位との差) 秒。記録がなければ 0
    pub diff: (f64, f64),
}

impl Rank {
    /// メモを入力できる (15 位以内)
    pub fn memo_enabled(&self) -> bool {
        self.rank < 15
    }
}

/// `time` 秒の記録が、今までの完走記録の中で何位か (記録を足す前に呼ぶ)
pub fn rank_of(store: &Store, mode: Mode, time: f64) -> Rank {
    let ms = |t: f64| (t * 1000.0).round() as i64;
    let mut prev: Vec<i64> = store.completed(mode).filter_map(|r| r.time).map(ms).collect();
    prev.sort();
    let me = ms(time);
    let rank = prev.iter().filter(|&&t| t <= me).count();
    let tie = (rank > 0 && prev[rank - 1] == me).then(|| prev.iter().position(|&t| t == me).unwrap() + 1);
    let diff = |i: usize| prev.get(i).map_or(0.0, |&t| (me - t) as f64 / 1000.0);
    Rank { rank: rank.min(100), tie, diff: (diff(0), diff(14)) }
}

/// 完走時の時計の不整合判定 (frmMain.proc_5286BC: Abs(Timer 経過 − 合計) > 0.5 And 合計 < 36)
pub fn clock_mismatch(wall_secs: f64, total_secs: f64) -> bool {
    (wall_secs - total_secs).abs() > 0.5 && total_secs < 36.0
}

/// 練習を終えた結果
#[derive(Clone, Debug)]
pub enum Finish {
    /// 完走して保存した。rec は保存した記録 (順位も入っている)
    Done { rec: Box<TrialRecord>, rank: Rank },
    /// 計測時計と壁時計がずれていたので保存しなかった
    ClockMismatch,
    /// 中断した (User 以外は警告を出す)
    Aborted(AbortReason),
    /// まだ計測中
    Running,
}

impl Finish {
    /// 中断・保存失敗のときに出すメッセージと、それが frmKeikoku (赤字の警告) か
    pub fn message(&self) -> Option<(String, bool)> {
        match self {
            Finish::ClockMismatch => Some(("動作が不安定になっています。記録の保存に失敗しました。".into(), false)),
            Finish::Aborted(AbortReason::User) => None,
            Finish::Aborted(r) => Some((r.message(), true)),
            _ => None,
        }
    }
}

/// 練習を終えたときの保存 (frmMain の完走処理 proc_543D18 と中断の保存 proc_52C9B0)。
/// `elapsed_secs` はスタートから今までの秒数、`wall_secs` は GO からの壁時計の秒数 (分からなければ None)
pub fn finish(store: &mut Store, settings: &Settings, t: &Trial, elapsed_secs: f64, wall_secs: Option<f64>) -> Finish {
    let mut rec = TrialRecord::from_trial(t, settings.backspace_mode);
    store.current_session.esc_saved = settings.save_aborted;
    match t.state {
        State::Running => Finish::Running,
        State::Finished => {
            let time = rec.time.unwrap();
            // 計測時計の合計と壁時計の経過が 0.5 秒を超えてずれ、しかも 36 秒未満なら記録を保存しない
            if wall_secs.is_some_and(|w| clock_mismatch(w, time)) {
                return Finish::ClockMismatch;
            }
            let rank = rank_of(store, t.mode, time);
            // 保存時点の順位 (frmMain: m324(0).m8844 = g_630048 または g_630048 − g_630049)
            rec.rank_at = Some(rank.tie.map_or(rank.rank, |k| k - 1).min(100) as u16);
            let day = DayFile { date: rec.date.date(), escape: false };
            store.add(rec.clone());
            write_day_file(store, day);
            Finish::Done { rec: Box::new(rec), rank }
        }
        State::Aborted(r) => {
            if settings.save_miss_aborts && matches!(r, AbortReason::Miss | AbortReason::MissLimit(_) | AbortReason::TooManyMisses) {
                store.add_miss_abort(rec.clone());
            }
            // 1 ラップ 99.9 秒超えの中断だけは原版でも Esc 記録に残らない
            if settings.save_aborted && r != AbortReason::LapTooSlow {
                // 中断までの秒数 (元の Esc 時間 = timeGetTime − スタート時刻)
                rec.abort_secs = Some(elapsed_secs);
                let day = DayFile { date: rec.date.date(), escape: true };
                store.add(rec);
                write_day_file(store, day);
            }
            Finish::Aborted(r)
        }
    }
}

/// メモ欄の長さ (StrConv(vbFromUnicode) 後の LenB): 半角英数・半角カナは 1、他は 2
pub fn memo_len(s: &str) -> usize {
    s.chars().map(|c| if c.is_ascii() || ('\u{FF61}'..='\u{FF9F}').contains(&c) { 1 } else { 2 }).sum()
}

/// メモに入れられる長さ (半角換算)
pub const MEMO_MAX: usize = 12;

/// コンパクトモードの完了ダイアログ (frmDialog2) の lbl1: 「新記録！」/「    N 位」/「100 位外」(Format "@@@@@" で右寄せ 5 桁)
pub fn rank2_text(rank: usize, tie: Option<usize>) -> String {
    match rank {
        0 => "新記録！".to_string(),
        r if r < 100 => format!("{:>5} 位", tie.unwrap_or(r + 1)),
        _ => "100 位外".to_string(),
    }
}

/// frmDialog2 の lbl2: "Time:" & Format(Format(time, "#0.000"), "@@@@@@@") & "s"
pub fn time2_text(time: f64) -> String {
    format!("Time:{:>7}s", format!("{time:.3}"))
}

/// frmDialog2 の lbl4: "Ms:" & Format(misses, "@@")
pub fn miss2_text(misses: u32) -> String {
    format!("Ms:{misses:>2}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_mismatch_threshold() {
        assert!(clock_mismatch(30.6, 30.0));
        assert!(!clock_mismatch(30.5, 30.0));
        // 36 秒以上は見ない
        assert!(!clock_mismatch(40.0, 36.0));
    }

    #[test]
    fn half_width_length() {
        assert_eq!(memo_len("abcdefghijkl"), 12);
        assert_eq!(memo_len("あいう"), 6);
        assert_eq!(memo_len("ｱｲｳ"), 3);
    }

    #[test]
    fn dialog2_texts() {
        assert_eq!(rank2_text(0, None), "新記録！");
        assert_eq!(time2_text(52.4), "Time: 52.400s");
        assert_eq!(miss2_text(3), "Ms: 3");
        assert_eq!(rank2_text(2, None), "    3 位");
        assert_eq!(rank2_text(4, Some(3)), "    3 位");
        assert_eq!(rank2_text(100, None), "100 位外");
        assert_eq!(time2_text(152.4), "Time:152.400s");
    }
}
