//! 苦手語句練習 (frmNigate) の進行。egui 版 (twelljr-egui の nigate.rs) の Data を画面に依らない形にしたもの。
//!
//! * リスト (proc_5256D4): 苦手語句の総数と、平均の遅い順に最大 100 語
//! * 練習 (List2_Click / Form_KeyPress / Timer1_Timer): 選んだ語を 10 回。打鍵の時刻は画面側がスタートからの ms で送る
//! * 制限時間 = Val(Format(1 位 / 400, "#0.000")) × (ローマ字の長さ + 1) × 10。かなの枠 (Picture1) が時間とともに落ち、
//!   線 (Top 2865 twips) を越えたら時間切れ。落ちる様子は画面側が描き、時間切れは打鍵と tick の時刻でここが決める
//! * 最後の "_" まで打てたら克服: その語の 10 回分を 0 にしてリストから消す。通常の記録には何も残さない

use crate::state::Core;
use serde::Serialize;
use serde_json::{Value, json};
use twelljr_core::engine::{EngineOpts, KeyIn, Trial};
use twelljr_core::kana::Stats;
use twelljr_core::nigate::{Entry, TIMES, timeout_message, top10, weak_list};
use twelljr_core::records::MissFilter;
use twelljr_core::stats::vb_fixed;
use twelljr_core::words::Mode;

const MSG_SELECT: &str = "リストから練習する語句を選択してください。";
const MSG_NO_DATA: &str = "データが不足しています。";
/// Picture1.Top (fraRen の中の twips): 始めと時間切れ
const TOP0: f64 = 360.0;
const TOP_OUT: f64 = 2880.0;
/// これを越えたら時間切れ
const TOP_LINE: f64 = 2865.0;
/// 落ちる距離 (制限時間で TOP0 からこれだけ)
const FALL: f64 = 2520.0;

/// フォーカスのあるボタン (Enter で押される)
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Focus {
    /// ｷｬﾝｾﾙ (開いた直後・打っている間)
    #[default]
    Cancel,
    Start,
    Retry,
}

struct Run {
    trial: Trial,
    /// 制限時間 (秒、m464)
    limit: f64,
    /// 最後の区切りの位置 (m552)
    total: usize,
    /// スタートを押した
    started: bool,
    /// Timer1.Enabled
    running: bool,
}

pub struct Nigate {
    pub mode: Mode,
    /// 1 位の記録 (秒、m316(0).m4)
    best: f64,
    entries: Vec<Entry>,
    items: Vec<String>,
    /// 苦手語句総数 (m308)
    count: usize,
    /// 選んでいる行 (m296)
    cur: usize,
    label1: &'static str,
    /// 目標スピード (lblNow) と、その値 (m52)
    now: String,
    target: f64,
    moku: String,
    miss: String,
    limit: String,
    samples: String,
    comment: &'static str,
    comment_red: bool,
    start_on: bool,
    retry_on: bool,
    focus: Focus,
    /// 語を選んだ後 (ローマ字欄が灰色になる)
    selected: bool,
    /// Picture1.Top (fraRen の中の twips)。落ちている間は最後に確かめた時刻の位置
    top: f64,
    run: Option<Run>,
    top10: Vec<String>,
}

impl Nigate {
    /// Form_Load
    pub fn load(c: &Core) -> Nigate {
        let mode = c.mode;
        let best = c.store.best(mode, MissFilter::All).unwrap_or(0.0);
        let now = vb_fixed(best / 400.0, 3);
        let target = now.parse().unwrap_or(0.0);
        let mut n = Nigate {
            mode,
            best,
            entries: vec![],
            items: vec![],
            count: 0,
            cur: 0,
            label1: MSG_SELECT,
            now,
            target,
            moku: "- ".into(),
            miss: "- ".into(),
            limit: "- ".into(),
            samples: "- ".into(),
            comment: "単語選択後スペースでスタート",
            comment_red: false,
            start_on: false,
            retry_on: false,
            focus: Focus::Cancel,
            selected: false,
            top: TOP0,
            run: None,
            top10: top10(&Stats::from_store(&c.store, mode), mode, &c.settings.romaji),
        };
        n.rebuild(c);
        n
    }

    /// リストを作り直す (proc_5256D4)
    fn rebuild(&mut self, c: &Core) {
        let (count, entries) = weak_list(c.store.poor(self.mode), self.best, c.settings.weak_threshold);
        let words = c.db.words(self.mode);
        self.items = entries.iter().map(|e| words[e.word].display.clone()).collect();
        self.entries = entries;
        self.count = count;
        self.run = None;
        self.selected = false;
        self.top = TOP0;
        if count == 0 {
            self.label1 = MSG_NO_DATA;
        }
    }

    /// 語を選ぶ (List2_Click)。リトライ (Command3_Click) も今の行を選び直す
    fn select(&mut self, i: usize, c: &Core) {
        let Some(e) = self.entries.get(i).cloned() else { return };
        self.cur = i;
        let w = &c.db.words(self.mode)[e.word];
        let prefs = &c.settings.romaji;
        let opts = EngineOpts { miss_limit: 1_000_000, backspace_mode: c.settings.backspace_mode };
        let trial = Trial::repeat_word(self.mode, opts, w, e.word, prefs, TIMES);
        let total = trial.exp.iter().position(|&ch| ch == '\0').unwrap_or(1) - 1;
        let raw_len = w.romaji_for(prefs.cha).chars().count();
        let limit = self.target * (raw_len + 1) as f64 * TIMES as f64;
        self.limit = vb_fixed(limit, 3);
        self.moku = vb_fixed(e.avg as f64, 3);
        self.miss = vb_fixed(e.loss as f64, 3);
        self.samples = e.n.to_string();
        self.comment = "スペースでスタート";
        self.comment_red = false;
        self.retry_on = false;
        self.start_on = true;
        self.focus = Focus::Start;
        self.selected = true;
        self.top = TOP0;
        self.run = Some(Run { trial, limit, total, started: false, running: false });
    }

    /// Command1_Click
    fn start(&mut self) {
        if !self.start_on {
            return;
        }
        if let Some(r) = &mut self.run {
            r.started = true;
            r.running = true;
        }
        self.start_on = false;
        // 使えなくなったスタートから次のボタン (リトライも使えないので ｷｬﾝｾﾙ) へ移る
        self.focus = Focus::Cancel;
    }

    /// Timer1_Timer: スタートから `ms` のときの枠の位置。線を越えたら時間切れ (proc_50EAF4)
    fn tick(&mut self, ms: f64) {
        let Some(r) = &mut self.run else { return };
        if !r.running {
            return;
        }
        let top = ms / 1000.0 / r.limit * FALL + TOP0;
        if top > TOP_LINE {
            self.top = TOP_OUT;
            r.running = false;
            self.comment = timeout_message(r.trial.pos, r.total);
            self.comment_red = true;
            self.retry_on = true;
            self.focus = Focus::Retry;
        } else {
            self.top = top;
        }
    }

    /// 1 打鍵 (Form_KeyPress)。(克服したか, ミスしたか)
    fn key(&mut self, k: KeyIn, ms: f64) -> (bool, bool) {
        self.tick(ms);
        let Some(r) = &mut self.run else { return (false, false) };
        if !r.running {
            return (false, false);
        }
        let (before, misses) = (r.trial.pos, r.trial.misses);
        r.trial.key(k, ms.max(0.0).round());
        // 最後の区切りを打つと次の文字がなくなる
        let done = r.trial.pos > before && r.trial.exp[r.trial.pos] == '\0';
        (done, r.trial.misses > misses)
    }

    /// 画面へ送る中身
    pub fn view(&self, title: String, mode_color: String) -> Value {
        let run = self.run.as_ref();
        // Picture1 (かな 10 個) と Picture2 (ローマ字 16 字)
        let kana: Vec<&str> = run.map_or(vec![], |r| r.trial.kana.iter().skip(r.trial.kpos).take(10).map(|s| s.as_str()).collect());
        let romaji: String = run.map_or(String::new(), |r| r.trial.exp.iter().skip(r.trial.pos).take(16).take_while(|&&ch| ch != '\0').collect());
        json!({
            "title": title,
            "modeColor": mode_color,
            "items": self.items,
            "count": self.count,
            "cur": self.cur,
            "label1": self.label1,
            "now": self.now,
            "moku": self.moku,
            "miss": self.miss,
            "limit": self.limit,
            "limitSecs": run.map_or(0.0, |r| r.limit),
            "samples": self.samples,
            "comment": self.comment,
            "commentRed": self.comment_red,
            "startOn": self.start_on,
            "retryOn": self.retry_on,
            "focus": self.focus,
            "selected": self.selected,
            "running": run.is_some_and(|r| r.running),
            "top": self.top,
            "kana": kana,
            "romaji": romaji,
            "curMissed": run.is_some_and(|r| r.trial.cur_missed),
            "top10": self.top10,
        })
    }
}

impl Core {
    /// 苦手語句練習の操作 (views::act から)。what: select (行) / retry / start / key ({ch, ms}) / tick (ms)
    pub fn nigate_act(&mut self, what: &str, arg: &Value) {
        let Some(mut n) = self.nigate.take() else { return };
        match what {
            "select" => n.select(arg.as_u64().unwrap_or(0) as usize, self),
            "retry" => {
                let i = n.cur;
                n.select(i, self);
            }
            "start" => n.start(),
            "tick" => n.tick(arg.as_f64().unwrap_or(0.0)),
            "key" => {
                let ms = arg["ms"].as_f64().unwrap_or(0.0);
                let k = match arg["ch"].as_str().and_then(|s| s.chars().next()) {
                    Some(ch) => KeyIn::Char(ch),
                    None => KeyIn::Backspace,
                };
                let (done, missed) = n.key(k, ms);
                // frmNigate の KeyPress も g_630092 = 0 なら rtcBeep。ほかの打鍵はタイプ音
                if missed && self.settings.miss_beep {
                    twelljr_core::shell::beep(self.settings.miss_sound, self.settings.miss_tone());
                } else {
                    twelljr_core::shell::click(self.settings.type_sound, self.settings.type_tone());
                }
                // 克服 (KeyPress の loc_1783 / proc_511590)
                if done {
                    if let Some(r) = &mut n.run {
                        r.running = false;
                    }
                    n.comment = "克服！リストから削除しました。";
                    n.comment_red = true;
                    if let Some(e) = n.entries.get(n.cur) {
                        self.store.clear_poor(n.mode, e.word);
                    }
                    n.rebuild(self);
                    n.cur = 0;
                }
            }
            _ => {}
        }
        self.nigate = Some(n);
    }
}
