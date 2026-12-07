//! 苦手語句練習 (frmNigate) と苦手語句設定 (frmNigaSettei)。
//!
//! データは frmMain.proc_51D7FC (完走時に Poor*.log を更新する処理) の移植:
//!   * 語ごとに最近 10 回の「秒/打」と「ミスによるタイムロス 秒/打」を持つ (0 番が最新)
//!   * 区切りが 399 打目までにある語だけを数える (400 打目で途中切れした末尾の語は使わない)
//!   * 更新は先に全語の履歴を 1 つずらし (同じ語が 2 回出ればその語は 2 回ずれる)、
//!     そのあと 0 番 = (0 番の旧値 + 語の打鍵時間 ms の合計) / 打鍵数 / 1000。0 番は消さずに足し込む (原版どおり)
//!   * ロスは位置ごとのミスロス (> 0 のみ) を同様に足し込む
//!
//! リスト (frmNigate.proc_5256D4):
//!   * 0 番が 0 でない語について、先頭から 0 でない回数ぶんの平均を出す
//!   * 平均 > 1 位の記録 / 400 + 閾値 (g_6300A0、既定 0.15 秒) の語が苦手語句。総数を出し、平均の遅い順に最大 100 語
//!
//! 練習 (List2_Click / Form_KeyPress / Timer1_Timer):
//!   * 選んだ語を 10 回、区切り "_" を挟んで打つ。判定はメイン画面と同じ (ミス制限・ラップなし)
//!   * 制限時間 = Val(Format(1 位 / 400, "#0.000")) × (ローマ字の長さ + 1) × 10。かなの枠が時間とともに落ちる
//!   * 最後の "_" まで打てたら克服: その語の 10 回分を 0 にしてリストから消す。通常の記録には何も残さない

use crate::classic::{face, px, romaji_color, Al, P};
use crate::detail::frame_c;
use crate::engine::{EngineOpts, KeyIn, Trial, LEN};
use crate::fonts::{GOTHIC, PGOTHIC};
use crate::history::ListState;
use crate::kana::Stats;
use crate::records::{MissFilter, TrialRecord};
use crate::settings::RomajiPrefs;
use crate::stats::vb_fixed;
use crate::words::Mode;
use eframe::egui::{self, Color32, FontFamily, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Instant;

/// 語ごとに持つ回数
pub const HIST: usize = 10;
/// 苦手語句の閾値の既定値 (g_6300A0)
pub const DEFAULT_THRESHOLD: f32 = 0.15;
/// 1 語を続けて打つ回数
const TIMES: usize = 10;
/// リストの最大数
const LIST_MAX: usize = 100;

const CLIENT_W: f32 = 9840.0 / 15.0;
const CLIENT_H: f32 = 5715.0 / 15.0;
const SETTEI_W: f32 = 4575.0 / 15.0;
const SETTEI_H: f32 = 2850.0 / 15.0;
/// 設定ダイアログの窓の幅。macOS では幅 350px 未満の別窓が描画されないので、
/// 窓だけ広げて元の大きさ (305px) の中身を左右中央に置く
const SETTEI_WIN_W: f32 = 352.0;

/// VB の色 (&H00BBGGRR)
const fn bgr(v: u32) -> Color32 {
    Color32::from_rgb((v & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, ((v >> 16) & 0xFF) as u8)
}
const NAVY: Color32 = bgr(0x800000);
const MAROON: Color32 = bgr(0x000080);
const RED: Color32 = bgr(255);
/// Label1 (&H00400000)
const DARK_NAVY: Color32 = bgr(0x400000);
/// Label17 (&H00404040)
const DARK_GRAY: Color32 = bgr(0x404040);
/// ローマ字の区切り "_" (14737632)
const SEP_GRAY: Color32 = bgr(14737632);
const WHITE: Color32 = Color32::WHITE;
const BLACK: Color32 = Color32::BLACK;

const MSG_SELECT: &str = "リストから練習する語句を選択してください。";
const MSG_NO_DATA: &str = "データが不足しています。";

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
fn romaji_label(i: usize, m: Mode, p: &RomajiPrefs) -> &'static str {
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
fn timeout_message(pos: usize, total: usize) -> &'static str {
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

// ---------------------------------------------------------------------------
// 練習画面 (frmNigate)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum Focus {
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
    /// スタートした時刻 (Command1_Click)。None はスタート前
    t0: Option<Instant>,
    /// Timer1.Enabled
    running: bool,
}

struct Data {
    mode: Mode,
    /// 1 位の記録 (秒、m316(0).m4)
    best: f64,
    entries: Vec<Entry>,
    items: Vec<String>,
    /// 苦手語句総数 (m308)
    count: usize,
    list: ListState,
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
    /// Picture1.Top (fraRen 内の twips)
    top: f32,
    run: Option<Run>,
    top10: Vec<String>,
}

#[derive(Default)]
pub struct State {
    pos: Option<Pos2>,
    data: Option<Data>,
}

impl State {
    pub fn open(&mut self) {
        *self = State::default();
    }
}

/// ウィンドウのタイトル
fn title(m: Mode) -> String {
    let name = match m {
        Mode::Kanji => "漢\u{3000}字",
        _ => m.name(),
    };
    format!("タイプウェル国語Ｒ 〔 {name} 〕 苦手語句練習")
}

fn now_ms(t0: Instant) -> f64 {
    (t0.elapsed().as_secs_f64() * 1000.0).round()
}

impl Data {
    /// Form_Load
    fn load(app: &crate::app::App) -> Data {
        let mode = app.mode;
        let best = app.store.best(mode, MissFilter::All).unwrap_or(0.0);
        let now = vb_fixed(best / 400.0, 3);
        let target = now.parse().unwrap_or(0.0);
        let top10 = top10(&Stats::from_store(&app.store, mode), mode, &app.settings.romaji);
        let mut d = Data {
            mode,
            best,
            entries: vec![],
            items: vec![],
            count: 0,
            list: ListState::default(),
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
            top: 360.0,
            run: None,
            top10,
        };
        d.rebuild(app);
        d
    }

    /// リストを作り直す (proc_5256D4)
    fn rebuild(&mut self, app: &crate::app::App) {
        let (count, entries) = weak_list(app.store.poor(self.mode), self.best, app.settings.weak_threshold);
        let words = app.db.words(self.mode);
        self.items = entries.iter().map(|e| words[e.word].display.clone()).collect();
        self.entries = entries;
        self.count = count;
        self.list = ListState::default();
        self.run = None;
        self.selected = false;
        self.top = 360.0;
        if count == 0 {
            self.label1 = MSG_NO_DATA;
        }
    }

    /// 語を選ぶ (List2_Click)
    fn select(&mut self, i: usize, app: &crate::app::App) {
        let Some(e) = self.entries.get(i).cloned() else { return };
        self.cur = i;
        self.list.sel = Some(i);
        self.list.reveal(i, LIST_ROWS);
        let w = &app.db.words(self.mode)[e.word];
        let prefs = &app.settings.romaji;
        let opts = EngineOpts { miss_limit: 1_000_000, backspace_mode: app.settings.backspace_mode };
        let trial = Trial::repeat_word(self.mode, opts, w, e.word, prefs, TIMES);
        let total = trial.exp.iter().position(|&c| c == '\0').unwrap_or(1) - 1;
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
        self.top = 360.0;
        self.run = Some(Run { trial, limit, total, t0: None, running: false });
    }

    /// Command1_Click
    fn start(&mut self) {
        if !self.start_on {
            return;
        }
        if let Some(r) = &mut self.run {
            r.t0 = Some(Instant::now());
            r.running = true;
        }
        self.start_on = false;
        // 使えなくなったスタートから次のボタン (リトライも使えないので ｷｬﾝｾﾙ) へ移る
        self.focus = Focus::Cancel;
    }

    /// Timer1_Timer: かなの枠を落とし、線を越えたら時間切れ
    fn tick(&mut self) {
        let Some(r) = &mut self.run else { return };
        let (true, Some(t0)) = (r.running, r.t0) else { return };
        let el = now_ms(t0) / 1000.0;
        let top = (el / r.limit * 2520.0 + 360.0) as f32;
        if top > 2865.0 {
            self.top = 2880.0;
            r.running = false;
            // proc_50EAF4
            self.comment = timeout_message(r.trial.pos, r.total);
            self.comment_red = true;
            self.retry_on = true;
            self.focus = Focus::Retry;
        } else {
            self.top = top;
        }
    }

    fn running(&self) -> bool {
        self.run.as_ref().is_some_and(|r| r.running)
    }

    /// 1 打鍵 (Form_KeyPress)。(克服したか, ミスしたか)
    fn key(&mut self, k: KeyIn) -> (bool, bool) {
        let Some(r) = &mut self.run else { return (false, false) };
        let (true, Some(t0)) = (r.running, r.t0) else { return (false, false) };
        let (before, misses) = (r.trial.pos, r.trial.misses);
        r.trial.key(k, now_ms(t0));
        // 最後の区切りを打つと次の文字がなくなる
        let done = r.trial.pos > before && r.trial.exp[r.trial.pos] == '\0';
        (done, r.trial.misses > misses)
    }

    /// 克服 (KeyPress の loc_1783 / proc_511590)
    fn overcome(&mut self, app: &mut crate::app::App) {
        if let Some(r) = &mut self.run {
            r.running = false;
        }
        self.comment = "克服！リストから削除しました。";
        self.comment_red = true;
        if let Some(e) = self.entries.get(self.cur) {
            app.store.clear_poor(self.mode, e.word);
        }
        self.rebuild(app);
        self.cur = 0;
    }
}

/// List2 の見える行数 (高さ 4350 twips、MS ゴシック 9.75pt)
const LIST_ROWS: usize = 22;

enum Act {
    None,
    Close,
    Select(usize),
    Start,
    Retry,
}

pub fn show(app: &mut crate::app::App, ctx: &egui::Context) {
    if !app.windows.nigate {
        return;
    }
    if app.view.nigate.data.as_ref().is_none_or(|d| d.mode != app.mode) {
        app.view.nigate.data = Some(Data::load(app));
    }
    // 原版はメイン画面と同じ位置に開く
    if app.view.nigate.pos.is_none() {
        app.view.nigate.pos = ctx.input(|i| i.viewport().outer_rect.map(|r| r.min));
    }
    let mode = app.mode;
    let mut builder = egui::ViewportBuilder::default()
        .with_title(title(mode))
        .with_inner_size([CLIENT_W, CLIENT_H])
        .with_resizable(false)
        .with_maximize_button(false)
        .with_minimize_button(false)
        .with_active(true);
    if let Some(p) = app.view.nigate.pos {
        builder = builder.with_position(p);
    }
    let mut act = Act::None;
    let mut overcome = false;
    let mut missed_any = false;
    ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("twelljr-nigate"), builder, |ui, _class| {
        if ui.input(|i| i.viewport().close_requested()) {
            act = Act::Close;
        }
        let d = app.view.nigate.data.as_mut().unwrap();
        // キー (Form_KeyDown / Form_KeyPress / ボタンの KeyPress)
        for ev in ui.input(|i| i.events.clone()) {
            match ev {
                egui::Event::Text(s) => {
                    for c in s.chars() {
                        if d.running() {
                            let (done, missed) = d.key(KeyIn::Char(c));
                            overcome |= done;
                            // frmNigate の KeyPress も g_630092 = 0 なら rtcBeep
                            missed_any |= missed;
                        } else if c == ' ' && d.focus == Focus::Start && d.start_on {
                            act = Act::Start;
                        }
                        // ｷｬﾝｾﾙ・リトライの上のスペースは捨てる (Command2/3 の KeyPress)
                    }
                }
                egui::Event::Key { key, pressed: true, repeat, .. } => match key {
                    egui::Key::Backspace if d.running() => {
                        missed_any |= d.key(KeyIn::Backspace).1;
                    }
                    egui::Key::Escape if !d.items.is_empty() => act = Act::Select(d.cur),
                    egui::Key::F1 if d.cur == 0 && !d.items.is_empty() => act = Act::Select(0),
                    egui::Key::F1 if d.cur > 0 => act = Act::Select(d.cur - 1),
                    egui::Key::F2 if d.cur + 1 < d.items.len() => act = Act::Select(d.cur + 1),
                    egui::Key::Enter if !repeat && !d.running() => {
                        act = match d.focus {
                            Focus::Start if d.start_on => Act::Start,
                            Focus::Retry if d.retry_on => Act::Retry,
                            Focus::Cancel => Act::Close,
                            _ => Act::None,
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
            if overcome {
                break;
            }
        }
        d.tick();
        if d.running() {
            ui.ctx().request_repaint();
        }
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(face())).show(ui, |ui| {
            let a = body(d, ui);
            if !matches!(a, Act::None) {
                act = a;
            }
        });
    });
    app.miss_beep(missed_any);
    if overcome {
        let mut d = app.view.nigate.data.take().unwrap();
        d.overcome(app);
        app.view.nigate.data = Some(d);
    }
    if matches!(act, Act::Close) {
        app.windows.nigate = false;
        return;
    }
    let Some(mut d) = app.view.nigate.data.take() else { return };
    match act {
        Act::Select(i) => d.select(i, app),
        // Command3_Click: 今の行を選び直す
        Act::Retry => {
            let i = d.cur;
            d.select(i, app);
        }
        Act::Start => d.start(),
        Act::None | Act::Close => {}
    }
    app.view.nigate.data = Some(d);
}

/// 折り返すラベル
fn wrap(g: &P, r: Rect, s: &str, fam: &str, pt: f32, c: Color32) {
    let font = FontId::new(pt * 96.0 / 72.0, FontFamily::Name(fam.into()));
    let galley = g.p.layout(s.to_string(), font, c, r.width());
    g.p.galley(r.min, galley, c);
}

fn body(d: &mut Data, ui: &mut egui::Ui) -> Act {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(CLIENT_W, CLIENT_H), Sense::hover());
    let painter = ui.painter_at(rect);
    let g = P { p: &painter, o: rect.min };
    g.fill(rect, face());
    let mut act = Act::None;
    let mode_color = romaji_color(d.mode);
    let t = |x: f32, y: f32, w: f32, h: f32| g.r(x, y, w, h);

    // ---- Frame2 苦手語句リスト ----
    let f2 = t(240.0, 270.0, 2775.0, 5175.0);
    frame_c(&g, f2, Some("苦手語句リスト"), BLACK);
    ui.interact(f2, ui.scope_id().with("frame2"), Sense::hover())
        .on_hover_text("[Esc]でやり直し、[F1]でひとつ上を選択、[F2]でひとつ下を選択できます。");
    g.text(t(840.0, 570.0, 1830.0, 180.0), "< 苦手順 (最大100個) >", PGOTHIC, 9.0, NAVY, Al::L, false);
    let out = crate::history::listbox(ui, &g, t(480.0, 810.0, 2295.0, 4350.0), &d.items, GOTHIC, 9.75, &mut d.list, false, "nigate");
    if out.changed
        && let Some(i) = d.list.sel
    {
        act = Act::Select(i);
    }

    // ---- Label1 ----
    g.text(t(3300.0, 315.0, 3300.0, 180.0), d.label1, PGOTHIC, 9.0, DARK_NAVY, Al::L, false);

    // ---- fraRen 苦手語句練習 ----
    let (fx, fy) = (3240.0, 720.0);
    frame_c(&g, t(fx, fy, 3375.0, 4095.0), Some("苦手語句練習"), BLACK);
    // Label17 と Line1 (枠の下に隠れる軽量コントロール)
    g.text(t(fx + 1890.0, fy + 3000.0, 1185.0, 180.0), "Time Limit Line", PGOTHIC, 9.0, DARK_GRAY, Al::L, false);
    let ly = g.o.y + px(fy + 3270.0) + 0.5;
    g.p.line_segment([Pos2::new(g.o.x + px(fx + 255.0), ly), Pos2::new(g.o.x + px(fx + 3120.0), ly)], Stroke::new(1.0, BLACK));
    let run = d.run.as_ref();
    // Picture1 (かな)
    let p1 = t(fx + 240.0, fy + d.top, 2880.0, 375.0);
    g.sunken(p1, WHITE);
    let o1 = p1.min + Vec2::splat(2.0);
    if let Some(r) = run {
        let tr = &r.trial;
        let missed = tr.cur_missed;
        for i in 0..10usize {
            let Some(s) = tr.kana.get(tr.kpos + i) else { break };
            let c = if i == 0 && missed {
                RED
            } else if s == "_" {
                face()
            } else {
                BLACK
            };
            let lr = Rect::from_min_size(o1 + Vec2::new((90.0 + 270.0 * i as f32) / 15.0, 3.0), Vec2::new(17.0, 17.0));
            g.text(lr, s, PGOTHIC, 12.0, c, Al::L, false);
        }
    }
    // Picture2 (ローマ字)
    let p2 = t(fx + 240.0, fy + 3480.0, 2895.0, 375.0);
    let bg = if d.selected { face() } else { mode_color };
    g.fill(p2, bg);
    g.p.rect_stroke(p2, 0.0, Stroke::new(1.0, BLACK), egui::StrokeKind::Inside);
    if let Some(r) = run {
        let tr = &r.trial;
        let o2 = p2.min + Vec2::splat(1.0);
        for i in 0..16usize {
            let p = tr.pos + i;
            let ch = tr.exp.get(p).copied().unwrap_or('\0');
            if ch == '\0' {
                break;
            }
            let c = if i == 0 && tr.cur_missed {
                RED
            } else if ch == '_' {
                SEP_GRAY
            } else {
                mode_color
            };
            let lr = Rect::from_min_size(o2 + Vec2::new((120.0 + 165.0 * i as f32) / 15.0, 3.0), Vec2::new(10.0, 17.0));
            g.text(lr, &ch.to_string(), GOTHIC, 12.0, c, Al::L, false);
        }
    }

    // ---- 右上: スピード ----
    for (x, y, w, white) in [
        (6840.0, 315.0, 1320.0, false),
        (8160.0, 315.0, 1380.0, true),
        (6840.0, 720.0, 1320.0, false),
        (8160.0, 720.0, 1380.0, true),
        (6840.0, 1080.0, 1320.0, false),
        (8160.0, 1080.0, 1380.0, true),
    ] {
        g.sunken(t(x, y, w, 375.0), if white { WHITE } else { face() });
    }
    g.text(t(7020.0, 420.0, 975.0, 180.0), "目標スピード", PGOTHIC, 9.0, NAVY, Al::L, false);
    g.text(t(7020.0, 825.0, 975.0, 180.0), "今のスピード", PGOTHIC, 9.0, NAVY, Al::L, false);
    g.text(t(7050.0, 1185.0, 975.0, 180.0), "タイム ロス", PGOTHIC, 9.0, MAROON, Al::L, false);
    g.text(t(8370.0, 390.0, 525.0, 225.0), &d.now, PGOTHIC, 11.25, BLACK, Al::R, false);
    g.text(t(8370.0, 795.0, 525.0, 225.0), &d.moku, PGOTHIC, 11.25, BLACK, Al::R, false);
    g.text(t(8370.0, 1155.0, 525.0, 255.0), &d.miss, PGOTHIC, 11.25, BLACK, Al::R, false);
    for y in [420.0, 825.0, 1185.0] {
        g.text(t(8970.0, y, 450.0, 180.0), "秒/打", PGOTHIC, 9.0, BLACK, Al::L, false);
    }
    g.text(t(8160.0, 1635.0, 855.0, 180.0), "サンプル数", PGOTHIC, 9.0, NAVY, Al::L, false);
    let r12 = t(9135.0, 1560.0, 405.0, 300.0);
    g.sunken(r12, WHITE);
    g.text(r12.shrink2(Vec2::new(2.0, 2.0)), &d.samples, PGOTHIC, 11.25, BLACK, Al::R, false);
    wrap(
        &g,
        t(6870.0, 1980.0, 2775.0, 570.0),
        "選択した苦手語句10個を制限時間内に打ち終わると、その語句は苦手リストから削除されます。",
        GOTHIC,
        9.0,
        BLACK,
    );
    g.text(t(7620.0, 2700.0, 1080.0, 180.0), "苦手語句総数", PGOTHIC, 9.0, NAVY, Al::L, false);
    let r0 = t(8865.0, 2625.0, 675.0, 300.0);
    g.sunken(r0, WHITE);
    g.text(r0.shrink2(Vec2::new(2.0, 2.0)), &d.count.to_string(), PGOTHIC, 11.25, BLACK, Al::R, false);

    // ---- Frame4 コメント ----
    frame_c(&g, t(6840.0, 3000.0, 2730.0, 615.0), Some("コメント"), BLACK);
    g.text(t(7050.0, 3285.0, 2340.0, 180.0), d.comment, PGOTHIC, 9.0, if d.comment_red { RED } else { BLACK }, Al::L, false);

    // ---- Frame3 注意すべきローマ字 ----
    frame_c(&g, t(6840.0, 3765.0, 2730.0, 1050.0), Some("注意すべきローマ字"), BLACK);
    for (i, s) in d.top10.iter().enumerate() {
        let x = 6840.0 + 195.0 + 480.0 * (i % 5) as f32;
        let y = 3765.0 + if i < 5 { 300.0 } else { 645.0 };
        g.text(t(x, y, 420.0, 225.0), s, GOTHIC, 11.25, MAROON, Al::C, false);
    }

    // ---- 下段 ----
    if crate::kana::button(ui, &g, t(3240.0, 5055.0, 975.0, 375.0), "スタート", d.start_on, d.focus == Focus::Start) {
        act = Act::Start;
    }
    g.sunken(t(4440.0, 5055.0, 945.0, 375.0), face());
    g.text(t(4560.0, 5160.0, 720.0, 180.0), "制限時間", PGOTHIC, 9.0, NAVY, Al::L, false);
    g.sunken(t(5385.0, 5055.0, 1215.0, 375.0), WHITE);
    g.text(t(5535.0, 5130.0, 765.0, 225.0), &d.limit, PGOTHIC, 11.25, BLACK, Al::L, false);
    g.text(t(6330.0, 5160.0, 195.0, 195.0), "秒", PGOTHIC, 9.75, BLACK, Al::L, false);
    if crate::kana::button(ui, &g, t(6840.0, 5055.0, 975.0, 375.0), "リトライ", d.retry_on, d.focus == Focus::Retry) {
        act = Act::Retry;
    }
    if crate::kana::button(ui, &g, t(8550.0, 5055.0, 975.0, 375.0), "ｷｬﾝｾﾙ", true, d.focus == Focus::Cancel) {
        act = Act::Close;
    }
    act
}

// ---------------------------------------------------------------------------
// 苦手語句設定 (frmNigaSettei)
// ---------------------------------------------------------------------------

const MSG_RANGE: &str = "0.01秒 ～ 0.50秒（小数点第２位まで）の間で設定してください。";
const MSG_NUMBER: &str = "数値を入れてください。";

#[derive(Default)]
pub struct Settei {
    text: String,
    /// Label2 を赤で出しているときのメッセージ
    err: Option<&'static str>,
    pos: Option<Pos2>,
    /// 開いた直後 (Text1 にフォーカスを置き、カーソルを末尾へ)
    fresh: bool,
}

impl Settei {
    /// Form_Load: Text1 = CStr(g_6300A0)
    pub fn open(&mut self, threshold: f32) {
        *self = Settei { text: format!("{threshold}"), fresh: true, ..Default::default() };
    }
}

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

pub fn show_settei(app: &mut crate::app::App, ctx: &egui::Context) {
    if !app.windows.nigate_settei {
        return;
    }
    let st = &mut app.view.settei;
    if st.pos.is_none() {
        st.pos = ctx.input(|i| i.viewport().outer_rect.map(|r| r.min + Vec2::new(4600.0 / 15.0, 60.0)));
    }
    let mut builder = egui::ViewportBuilder::default()
        .with_title("苦手語句設定")
        .with_inner_size([SETTEI_WIN_W.max(SETTEI_W), SETTEI_H])
        .with_resizable(false)
        .with_maximize_button(false)
        .with_minimize_button(false)
        .with_active(true);
    if let Some(p) = st.pos {
        builder = builder.with_position(p);
    }
    // None = 開いたまま、Some(None) = 閉じる、Some(Some(v)) = 値を決めて閉じる
    let mut done: Option<Option<f32>> = None;
    ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("twelljr-nigasettei"), builder, |ui, _class| {
        if ui.input(|i| i.viewport().close_requested()) {
            done = Some(None);
        }
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(face())).show(ui, |ui| {
            if let Some(r) = settei_body(st, ui) {
                done = Some(r);
            }
        });
    });
    if let Some(r) = done {
        if let Some(v) = r {
            app.settings.weak_threshold = v;
            app.save_settings();
        }
        app.windows.nigate_settei = false;
    }
}

fn settei_body(st: &mut Settei, ui: &mut egui::Ui) -> Option<Option<f32>> {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(SETTEI_WIN_W.max(SETTEI_W), SETTEI_H), Sense::hover());
    let painter = ui.painter_at(rect);
    let g = P { p: &painter, o: rect.min + Vec2::new(((rect.width() - SETTEI_W) / 2.0).floor(), 0.0) };
    g.fill(rect, face());
    wrap(&g, g.r(285.0, 240.0, 4095.0, 375.0), "１位の記録の秒/打に対して、何秒遅い語句を苦手語句とするかを設定します。", GOTHIC, 9.0, BLACK);
    frame_c(&g, g.r(240.0, 720.0, 4095.0, 1335.0), None, BLACK);
    let (msg, c) = match st.err {
        Some(m) => (m, RED),
        None => (MSG_RANGE, NAVY),
    };
    wrap(&g, g.r(600.0, 1080.0, 3495.0, 375.0), msg, GOTHIC, 9.0, c);
    g.text(g.r(600.0, 1575.0, 2295.0, 255.0), "デフォルトは 0.15秒です。", GOTHIC, 9.0, BLACK, Al::L, false);
    g.text(g.r(3840.0, 1575.0, 180.0, 180.0), "秒", PGOTHIC, 9.0, BLACK, Al::L, false);

    // Text1
    let tr = g.r(3000.0, 1530.0, 735.0, 270.0);
    g.sunken(tr, WHITE);
    let font = FontId::new(9.0 * 96.0 / 72.0, FontFamily::Name(PGOTHIC.into()));
    let te = egui::TextEdit::singleline(&mut st.text)
        .frame(egui::Frame::NONE)
        .font(font)
        .text_color(BLACK)
        .margin(Vec2::ZERO);
    let inner = Rect::from_min_max(tr.min + Vec2::new(4.0, 3.0), tr.max - Vec2::new(3.0, 2.0));
    let out = egui::TextEdit::show(te, &mut ui.new_child(egui::UiBuilder::new().max_rect(inner)));
    let mut refocus = st.fresh;
    st.fresh = false;

    let ok = crate::detail::button(ui, &g, g.r(2040.0, 2280.0, 975.0, 375.0), "OK", false).clicked();
    let cancel = crate::detail::button(ui, &g, g.r(3240.0, 2280.0, 975.0, 375.0), "ｷｬﾝｾﾙ", false).clicked();
    let (enter, esc) = ui.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Escape)));
    let mut result = None;
    if ok || enter {
        match validate(&st.text) {
            Ok(v) => result = Some(Some(v)),
            Err(m) => {
                st.err = Some(m);
                st.text.clear();
                refocus = true;
            }
        }
    }
    if cancel || esc {
        result = Some(None);
    }
    if refocus {
        out.response.request_focus();
        let mut state = out.state;
        let end = egui::text::CCursor::new(st.text.chars().count());
        state.cursor.set_char_range(Some(egui::text::CCursorRange::one(end)));
        state.store(ui.ctx(), out.response.id);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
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
