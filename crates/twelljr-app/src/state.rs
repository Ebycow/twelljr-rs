//! メイン画面の状態と練習の流れ。egui 版の app.rs から描画を除いたもの。
//!
//! 打鍵の時刻は画面 (WebView) の KeyboardEvent.timeStamp から GO 基準のミリ秒にして受け取る。
//! 壁時計 (完走時の時計の確認) と中断時の経過はこちらで測る。

use crate::win::Win;
use rand::SeedableRng;
use rand::rngs::StdRng;
use serde::Serialize;
use std::collections::BTreeSet;
use std::path::PathBuf;
use web_time::{Instant, SystemTime};
use twelljr_core::detail::Kind;
use twelljr_core::engine::{EngineOpts, KeyIn, Outcome, State as TrialState, Trial};
use twelljr_core::practice::{self, Finish};
use twelljr_core::records::{MissFilter, Store, TrialRecord};
use twelljr_core::settings::{Settings, Skin, Target};
use twelljr_core::stats::{self, Font};
use twelljr_core::words::{Mode, WordDb};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Idle,
    Countdown,
    Running,
    Done,
}

/// メイン画面の上に出す小さな窓 (原版の MsgBox・frmKeikoku・frmDialog・frmDialog2)
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Dialog {
    /// MsgBox (keikoku = false) と、中断の警告 frmKeikoku (赤字)
    Message { text: String, keikoku: bool },
    /// 完走後の順位 (frmDialog)
    Rank { rank: usize, tie: Option<usize>, diff: (f64, f64), memo: String, memo_enabled: bool, warn: bool },
    /// コンパクトモードの完走後の 1 行の成績 (frmDialog2)
    Rank2 { title: String, rank: String, time: String, level: String, level_font: Font, misses: String },
}

/// 練習中に変わらない部分 (スタート時に 1 回だけ送る)
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrialText {
    /// 打つローマ字 400 字 ('_' は語の区切り)
    pub exp: String,
    /// かな欄の文字 (最大 264)
    pub kana: Vec<String>,
    /// 青字の語のかな
    pub kana_blue: Vec<bool>,
    /// ここから先のかなは届かない (灰色)
    pub reachable_kana: usize,
}

/// 打鍵のたびに変わる部分
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrialNow {
    pub pos: usize,
    pub kpos: usize,
    pub misses: u32,
    pub cur_missed: bool,
    pub laps: [Option<f64>; 8],
    pub waiting_bs: bool,
    pub next_char: Option<char>,
    pub done: bool,
    /// 完走したときだけ: ミスしたかな・ローマ字 (赤で出す)
    pub kana_missed: Option<Vec<bool>>,
    pub romaji_missed: Option<Vec<bool>>,
    /// 今回の打鍵でミスした (音は鳴らし済み)
    pub missed: bool,
}

/// 完走した記録の表示 (Level 欄など)
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResultView {
    pub time: f64,
    pub level: String,
    pub level_font: Font,
}

/// メイン画面に出すものすべて
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MainView {
    pub mode: Mode,
    pub mode_name: &'static str,
    pub mode_color: String,
    pub phase: Phase,
    pub countdown: u32,
    pub uppercase: bool,
    pub flow_box: bool,
    pub hide_elapsed: bool,
    pub hide_laps: bool,
    pub hide_misses: bool,
    /// 完走直後の結果表示の間だけ、隠す設定の欄も見せる
    pub reveal: bool,
    pub compact: bool,
    /// 文字・画面サイズ (WebView の拡大率)
    pub zoom: f32,
    /// Web 版の画面の大きさの決め方と、固定するときの幅 (Settings::web_fit / web_width)
    pub web_fit: u8,
    pub web_width: u32,
    pub skin: Skin,
    /// 配色・Web 版のページの背景 (Settings::palette / page_bg)
    pub palette: String,
    pub page_bg: String,
    pub font_set: u8,
    pub key_guide: bool,
    pub key_guide_miss_only: bool,
    pub ahead_step: f64,
    pub behind_step: f64,
    /// 目標タイム合計 (秒)。計測中・完走後はスタート時の値
    pub target_secs: Option<f64>,
    pub target_caption: Option<String>,
    pub target_tooltip: Option<String>,
    pub text: Option<TrialText>,
    pub now: Option<TrialNow>,
    pub result: Option<ResultView>,
    /// 終了・中断後に Time 欄に残す値
    pub shown_time: f64,
    pub dialog: Option<Dialog>,
    /// 別窓が開いていて、メイン画面のキー操作を受けない
    pub modal: bool,
    pub version: &'static str,
}

/// 打鍵の返事 (デスクトップ版の key コマンドと Web 版の key が返す形)
#[derive(Clone, Debug, Serialize)]
pub struct KeyReply {
    /// 続いているときは打鍵で変わった分だけ
    pub now: Option<TrialNow>,
    /// 終わったときは画面の全部
    pub view: Option<MainView>,
}

/// 1 打鍵の結果 ([`Core::press`])
pub enum Press {
    /// 続いている。打鍵で変わった分 (キーのガイドにも送る)
    Continue(Option<TrialNow>),
    /// 終わった。呼んだ側が後始末 (メニュー・別窓) をしてから画面の全部を返す
    Ended,
}

/// 状態を変えたあとに画面の外でしてほしいこと
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    None,
    Open(Win),
    /// その窓を閉じる (F5 で TOP15 を閉じるなど)
    Close(Win),
    /// 前の窓を閉じて次の窓を開く (TOP15 の OK で記録詳細へ進むなど)。Web 版は履歴を積まずに切り替える
    Replace(Win, Win),
    /// 右クリックメニューを F11 で開く
    ContextMenu,
    Quit,
}

pub struct Core {
    pub db: WordDb,
    pub settings: Settings,
    pub store: Store,
    rng: StdRng,
    pub mode: Mode,
    pub trial: Option<Trial>,
    pub phase: Phase,
    /// GO の時刻 (中断までの秒数に使う) と壁時計 (原版 m576 = VB の Timer)
    go: Option<Instant>,
    go_wall: Option<SystemTime>,
    pub dialog: Option<Dialog>,
    /// 「終了します。」などの OK で終了する
    quit_on_ok: bool,
    /// 前回入力したメモ (g_630078)。次の順位ダイアログの入力欄に入れておく
    last_memo: String,
    pub result: Option<TrialRecord>,
    /// 記録詳細に出す記録と、その種類
    pub detail: Option<TrialRecord>,
    pub detail_kind: Kind,
    /// 記録詳細の集計 (views::detail が記録ごとに作る)
    pub detail_cache: Option<(crate::views::DetailKey, twelljr_core::detail::Data)>,
    /// コマンドラインで外部リプレイを開いた。記録詳細を閉じたら終了する (FormD.Form_Unload: g_630130 があれば End)
    external_exit: bool,
    shown_time: f64,
    /// 実行中・完了直後のトライアルに適用された目標タイム合計 (秒、m192 * 8 相当)
    trial_target_secs: Option<f64>,
    /// 右クリックメニューの「あと１回で終了」(m572)
    pub once: bool,
    reveal: bool,
    /// 「あと１回で終了」で完走した。結果の画面を閉じたら「終了します。」を出す
    quit_pending: bool,
    /// frmDialog2 を閉じたら前回のメモを付ける (15 位以内)
    rank2_keep: bool,
    /// 開いている別窓。開いている間はメイン画面のキー操作を受けない (egui 版の is_modal と同じ)
    pub open_windows: BTreeSet<Win>,
    /// 初回起動 (settings.json がない) ならローマ字表示設定を開く
    pub first_run: bool,
    /// 今回の記録が TOP15 に入った直後に TOP15 を開いた (g_63004A = 0)。今回の行を赤くし、OK で記録詳細へ進む
    pub top15_from_trial: bool,
    /// 総合成績の F2 (m52): 0 = 通常, 1 = ミス１％以内, 2 = ノーミス。開くたびに通常から
    pub sougou_view: u8,
    /// 日別練習履歴: 開いている日のファイルとその行、種目 (0 = 全種目)。開くたびに今日の完走のファイルから
    pub history: Option<(twelljr_core::history::DayFile, Vec<twelljr_core::history::Line>)>,
    pub history_filter: usize,
    /// 月別起動履歴で開いている月 (年, 月)。開くたびに今月から
    pub boot_month: (i32, u32),
    /// 補足データ: 開いたときの記録詳細の記録から作る。データ取得のあとは got
    pub heavy: Option<Heavy>,
    /// 苦手語句練習 (開いているあいだだけ)
    pub nigate: Option<crate::nigate::Nigate>,
    /// カナ別成績の集計 (開いているあいだだけ。モードが変われば作り直す)
    pub kana_stats: Option<(twelljr_core::words::Mode, twelljr_core::kana::Stats)>,
    data_dir: PathBuf,
    shut: bool,
    /// 戻す前に確かめたバックアップの中身 (その他の設定で ZIP を選んでから「置き換える」まで)
    pub(crate) restore_pending: Option<twelljr_core::backup::Files>,
}

/// 補足データ (frmHeavy) の中身
pub struct Heavy {
    pub title: String,
    pub mode: twelljr_core::words::Mode,
    pub left: twelljr_core::heavy::Left,
    pub got: Option<twelljr_core::heavy::Got>,
}

impl Core {
    pub fn new(data_dir: PathBuf) -> Self {
        let first_run = !twelljr_core::vfs::exists(&data_dir.join("settings.json"));
        let settings = Settings::load(&data_dir);
        let store = Store::open(data_dir.clone());
        Core {
            db: WordDb::load(),
            mode: settings.last_mode,
            settings,
            store,
            rng: StdRng::from_os_rng(),
            trial: None,
            phase: Phase::Idle,
            go: None,
            go_wall: None,
            dialog: None,
            quit_on_ok: false,
            last_memo: String::new(),
            result: None,
            detail: None,
            detail_kind: Kind::Auto,
            detail_cache: None,
            external_exit: false,
            shown_time: 0.0,
            trial_target_secs: None,
            once: false,
            reveal: false,
            quit_pending: false,
            rank2_keep: false,
            open_windows: BTreeSet::new(),
            first_run,
            top15_from_trial: false,
            sougou_view: 0,
            history: None,
            history_filter: 0,
            boot_month: (2000, 1),
            heavy: None,
            kana_stats: None,
            nigate: None,
            data_dir,
            shut: false,
            restore_pending: None,
        }
    }

    pub fn busy(&self) -> bool {
        matches!(self.phase, Phase::Running | Phase::Countdown)
    }

    pub fn is_modal(&self) -> bool {
        self.dialog.is_some() || !self.open_windows.is_empty()
    }

    pub fn save_settings(&mut self) {
        self.settings.last_mode = self.mode;
        self.settings.save(&self.data_dir);
    }

    pub fn title(&self) -> String {
        format!("タイプウェル国語Ｒ\u{3000}〔 {} 〕", self.mode.name())
    }

    pub fn message(&mut self, text: impl Into<String>, keikoku: bool) {
        self.dialog = Some(Dialog::Message { text: text.into(), keikoku });
    }

    pub fn set_mode(&mut self, m: Mode) {
        if self.busy() {
            self.abort();
        }
        self.mode = m;
        self.reset_screen();
        self.save_settings();
    }

    pub fn set_target(&mut self, t: Target) {
        self.settings.set_target(self.mode, t);
        self.reset_screen();
        self.save_settings();
    }

    /// 現在モードに条件に合う完走記録があるか (結果表示メニューの有効・無効と同じ条件)
    pub fn has_record(&self, f: MissFilter) -> bool {
        !self.store.top(self.mode, 1, f).is_empty()
    }

    /// 現在モードの目標タイム合計 (秒、m196 * 8)。自己ベスト系は最新の 1 位記録から毎回算出する
    pub fn current_target_secs(&self) -> Option<f64> {
        let best = self.store.best(self.mode, MissFilter::All);
        self.settings.target(self.mode).target_secs(best)
    }

    /// やり直し (Esc): 画面を READY に戻す
    pub fn reset_screen(&mut self) {
        self.phase = Phase::Idle;
        self.trial = None;
        self.result = None;
        self.shown_time = 0.0;
        self.trial_target_secs = None;
    }

    /// READY (スペース・Enter・ボタン)。待機中で、ほかの窓が出ていないときだけ
    pub fn start(&mut self) -> bool {
        if !matches!(self.phase, Phase::Idle | Phase::Done) || self.is_modal() {
            return false;
        }
        let opts = EngineOpts { miss_limit: self.settings.miss_limit, backspace_mode: self.settings.backspace_mode };
        self.trial = Some(Trial::generate(&self.db, self.mode, &self.settings.romaji, opts, &mut self.rng, None));
        self.phase = Phase::Countdown;
        self.dialog = None;
        self.result = None;
        self.shown_time = 0.0;
        self.trial_target_secs = self.current_target_secs();
        true
    }

    /// カウントダウンが終わった (画面がこの瞬間を GO として打鍵の時刻を測る)
    pub fn go(&mut self) {
        if self.phase != Phase::Countdown {
            return;
        }
        self.go = Some(Instant::now());
        self.go_wall = Some(SystemTime::now());
        self.phase = Phase::Running;
    }

    fn elapsed_secs(&self) -> f64 {
        self.go.map_or(0.0, |g| (g.elapsed().as_secs_f64() * 1000.0).round() / 1000.0)
    }

    pub fn abort(&mut self) {
        if self.phase == Phase::Countdown {
            self.reset_screen();
            return;
        }
        if let Some(t) = &mut self.trial {
            t.abort();
        }
        self.finish_trial(None);
    }

    /// 1 打鍵。`ms` は GO からのミリ秒。練習が終わったら true
    pub fn key(&mut self, k: KeyIn, ms: f64) -> (bool, bool) {
        if self.phase != Phase::Running {
            return (false, false);
        }
        let Some(t) = &mut self.trial else { return (false, false) };
        let before = t.misses;
        let o = t.key(k, ms.max(0.0).round());
        let missed = t.misses > before;
        // ミスの音 (KeyPress: g_630092 = 0 なら rtcBeep)。BackSpace 待ちの誤打鍵やミス制限で中断する打鍵でも鳴る。
        // ほかの打鍵はタイプ音 (移植版で足したもの。ミスの音を出さない設定なら、ミスした打鍵でも鳴らす)
        if missed && self.settings.miss_beep {
            twelljr_core::shell::beep(self.settings.miss_sound, self.settings.miss_tone());
        } else {
            twelljr_core::shell::click(self.settings.type_sound, self.settings.type_tone());
        }
        // ラップの音 (移植版で足したもの)。8 つ目のラップは打ち終わり (Finished) になる
        if matches!(o, Outcome::Lap(_) | Outcome::Finished) {
            twelljr_core::shell::lap(self.settings.lap_sound, self.settings.lap_tone());
        }
        let ended = matches!(o, Outcome::Finished | Outcome::Aborted(_));
        if ended {
            self.finish_trial(Some(ms));
        }
        (ended, missed)
    }

    /// 画面から届いた 1 打鍵。ch = None は BackSpace、ms は GO からのミリ秒
    pub fn press(&mut self, ch: Option<char>, ms: f64) -> Press {
        let k = ch.map_or(KeyIn::Backspace, KeyIn::Char);
        let (ended, missed) = self.key(k, ms);
        if ended { Press::Ended } else { Press::Continue(self.now_view(missed)) }
    }

    /// Timer1: 400 秒を超えたら中断
    pub fn tick(&mut self, ms: f64) -> bool {
        if self.phase != Phase::Running {
            return false;
        }
        let Some(t) = &mut self.trial else { return false };
        if matches!(t.tick(ms), Outcome::Aborted(_)) {
            self.finish_trial(Some(ms));
            return true;
        }
        false
    }

    fn finish_trial(&mut self, ms: Option<f64>) {
        let Some(t) = &self.trial else { return };
        self.shown_time = ms.map_or_else(|| self.elapsed_secs(), |m| m / 1000.0);
        let wall = self.go_wall.and_then(|w| w.elapsed().ok()).map(|d| d.as_secs_f64());
        match practice::finish(&mut self.store, &self.settings, t, self.shown_time, wall) {
            Finish::Running => return,
            Finish::Done { rec, rank } => {
                let rec = *rec;
                let time = rec.time.unwrap_or(0.0);
                self.shown_time = time;
                self.result = Some(rec.clone());
                self.detail = Some(rec);
                self.detail_kind = Kind::Auto;
                self.reveal = true;
                // あと１回で終了 (完走の処理がすべて終わってから「終了します。」)
                if self.once {
                    self.quit_pending = true;
                }
                if self.settings.compact {
                    // コンパクトモードはメモを入れず、frmDialog2 だけを出す (proc_543D18)
                    let misses = self.trial.as_ref().map_or(0, |t| t.misses);
                    let rt = stats::round_ms(time);
                    self.rank2_keep = rank.memo_enabled();
                    self.dialog = Some(Dialog::Rank2 {
                        title: format!("{}\u{3000}成績", self.mode.label()),
                        rank: practice::rank2_text(rank.rank, rank.tie),
                        time: practice::time2_text(time),
                        level: stats::level(rt).to_string(),
                        level_font: stats::level_font(time),
                        misses: practice::miss2_text(misses),
                    });
                } else {
                    self.dialog = Some(Dialog::Rank {
                        rank: rank.rank,
                        tie: rank.tie,
                        diff: rank.diff,
                        memo: self.last_memo.clone(),
                        memo_enabled: rank.memo_enabled(),
                        warn: false,
                    });
                }
            }
            other => {
                self.reset_screen();
                self.go = None;
                if let Some((msg, keikoku)) = other.message() {
                    self.message(msg, keikoku);
                }
                return;
            }
        }
        self.phase = Phase::Done;
        self.go = None;
    }

    /// MsgBox / frmKeikoku の OK。終了するなら true
    pub fn close_message(&mut self) -> bool {
        if !matches!(self.dialog, Some(Dialog::Message { .. })) {
            return false;
        }
        self.dialog = None;
        let quit = std::mem::take(&mut self.quit_on_ok);
        if !quit {
            self.after_result();
        }
        quit
    }

    /// 順位ダイアログ (frmDialog) を閉じる。memo = None は × で閉じた (Form_Unload: g_630078 を更新しない)。
    /// メモが半角 12 文字を超えていたら注意を出して閉じない (warn を立てて Effect::None)
    pub fn close_rank(&mut self, memo: Option<String>) -> Effect {
        let Some(Dialog::Rank { memo_enabled, warn, .. }) = &mut self.dialog else { return Effect::None };
        let top15 = *memo_enabled;
        if let Some(m) = &memo
            && top15
            && practice::memo_len(m) > practice::MEMO_MAX
        {
            *warn = true;
            return Effect::None;
        }
        self.dialog = None;
        self.reveal = false;
        // 閉じたら、TOP15・記録詳細を出す前に待機画面へ戻す (proc_543D18 → proc_557108)
        self.reset_screen();
        let memo = match memo {
            Some(m) => {
                self.last_memo = m.clone();
                m
            }
            None => self.last_memo.clone(),
        };
        let eff = if top15 {
            self.store.set_last_memo(self.mode, &memo);
            if let Some(r) = &mut self.detail {
                r.memo = memo;
            }
            self.top15_from_trial = true;
            Effect::Open(Win::Top15)
        } else if self.settings.show_detail {
            Effect::Open(Win::Detail)
        } else {
            Effect::None
        };
        if eff == Effect::None {
            self.after_result();
        }
        eff
    }

    /// frmDialog2 を閉じる: 15 位以内は前回のメモをそのまま付け、待機画面に戻す (TOP15 も記録詳細も出さない)
    pub fn close_rank2(&mut self) {
        let Some(Dialog::Rank2 { .. }) = &self.dialog else { return };
        let keep = self.rank2_keep;
        self.dialog = None;
        self.reveal = false;
        if keep {
            self.store.set_last_memo(self.mode, &self.last_memo);
            if let Some(r) = &mut self.detail {
                r.memo = self.last_memo.clone();
            }
        }
        self.reset_screen();
        self.after_result();
    }

    /// 結果の画面をすべて閉じたあと: 「あと１回で終了」なら「終了します。」
    pub fn after_result(&mut self) {
        if self.quit_pending && !self.is_modal() {
            self.quit_pending = false;
            self.quit_on_ok = true;
            self.message("終了します。", false);
        }
    }

    /// 通常モード ⇔ コンパクトモード (frmMain.proc_51C018)。待機中だけ
    pub fn toggle_compact(&mut self) {
        if self.busy() {
            return;
        }
        self.settings.compact = !self.settings.compact;
        self.reset_screen();
        self.save_settings();
    }

    /// トップ99 をテキストに書き出して開く (原版はメッセージを出さない)
    pub fn export_top99(&mut self) {
        match self.store.export_top99(self.mode, self.settings.top99_by_date) {
            Ok(p) => twelljr_core::shell::open(&p),
            Err(e) => self.message(format!("トップ99 の出力に失敗しました: {e}"), false),
        }
    }

    /// 記録詳細に出す記録を選ぶ (前回 / 最高 / 1-4ミス最高 / ノーミス最高)
    pub fn pick_detail(&mut self, k: Kind) -> Effect {
        let rec = match k {
            Kind::Auto | Kind::Last => self.store.modes.get(&self.mode).and_then(|d| d.trials.iter().rev().find(|r| r.completed()).cloned()),
            Kind::Best => self.store.top(self.mode, 1, MissFilter::All).first().map(|r| (*r).clone()),
            Kind::FewMiss => self.store.top(self.mode, 1, MissFilter::OneToFour).first().map(|r| (*r).clone()),
            Kind::NoMiss => self.store.top(self.mode, 1, MissFilter::NoMiss).first().map(|r| (*r).clone()),
            Kind::External => self.detail.clone(),
        };
        self.detail = rec;
        self.detail_kind = k;
        Effect::Open(Win::Detail)
    }

    /// 苦手語句練習 (mnuRenshuu_Click: 計測中ならやり直してから開く)
    pub fn open_nigate(&mut self) -> Effect {
        if self.busy() {
            self.abort();
        }
        Effect::Open(Win::Nigate)
    }

    /// 参考指標一覧 (F12)。前回の記録がないか、初速が 10 位まで埋まっていなければ何もしない
    pub fn open_reference(&self) -> Effect {
        if twelljr_core::reference::Reference::new(&self.store, self.mode).is_some() { Effect::Open(Win::Reference) } else { Effect::None }
    }

    /// 打鍵以外のキー (frmMain の KeyDown・メニューのショートカット)。
    /// `key` は KeyboardEvent.key (英字は小文字にしてある)
    pub fn hotkey(&mut self, key: &str, ctrl: bool, shift: bool, repeat: bool) -> Effect {
        let busy = self.busy();
        let modal = self.is_modal();
        let compact = self.settings.compact;
        let idle = matches!(self.phase, Phase::Idle | Phase::Done);
        match key {
            " " if idle && !modal => {
                self.start();
            }
            "Enter" if !repeat && idle && !modal => {
                self.start();
            }
            "Escape" if busy => self.abort(),
            "Escape" if !modal => self.reset_screen(),
            // 単独の F2 はコンパクトモードの切替 (ready ボタンの KeyDown: KeyCode 113 で Ctrl でない)
            "F2" if !ctrl && !busy && !modal => self.toggle_compact(),
            // Ctrl+F1〜F4 で練習モード。通常モードはメニューのショートカットなので計測中も効き、
            // コンパクトモードは ready ボタンの KeyDown なので待機中だけ。単独の F1 / F3 / F4 は Rust 版で足したもの (待機中だけ)
            "F1" | "F2" | "F3" | "F4" if !modal && ((ctrl && !compact) || !busy) => {
                let m = match key {
                    "F1" => Mode::Kihon,
                    "F2" => Mode::Katakana,
                    "F3" => Mode::Kanji,
                    _ => Mode::Kotowaza,
                };
                self.set_mode(m);
            }
            // 結果表示メニューのショートカット。メニューが無効 (記録なし) のときはショートカットも効かない
            "F5" if !self.has_record(MissFilter::All) => {}
            "F5" if !busy && !modal && ctrl => self.export_top99(),
            "F5" if !busy && !modal => return Effect::Open(Win::Top15),
            "F5" if !busy && self.open_windows.contains(&Win::Top15) => return Effect::Close(Win::Top15),
            "F6" if !busy && !modal => return Effect::Open(Win::Sougou),
            // コンパクトモードのキーは F7 (練習実績) だけで、日別練習履歴・月別起動履歴・苦手語句練習は開けない
            "F7" | "n" if (ctrl || shift) && compact => {}
            "F7" if (ctrl || shift) && self.settings.is_smallest() => {}
            "F7" if !busy && !modal && ctrl => return Effect::Open(Win::History),
            "F7" if !busy && !modal && shift => return Effect::Open(Win::Sessions),
            "F7" if !busy && !modal => return Effect::Open(Win::Daily),
            "n" if !busy && ctrl && !modal => return self.open_nigate(),
            "F12" if !busy && !modal => return self.open_reference(),
            // F11 (と Apps キー): 右クリックメニュー (frmMain.Start_KeyDown の 93 / 122)
            "F11" | "ContextMenu" if !busy && !modal => return Effect::ContextMenu,
            "s" | "b" | "f" | "o" if !busy && ctrl && !modal => {
                let (k, f) = match key {
                    "s" => (Kind::Last, MissFilter::All),
                    "b" => (Kind::Best, MissFilter::All),
                    "f" => (Kind::FewMiss, MissFilter::OneToFour),
                    _ => (Kind::NoMiss, MissFilter::NoMiss),
                };
                if self.has_record(f) {
                    return self.pick_detail(k);
                }
            }
            _ => {}
        }
        Effect::None
    }

    /// 右クリックメニューの「00時間 00分 経過(J)」(mnuTimea のキャプション: 起動してからの時間)
    pub fn elapsed_caption(&self) -> String {
        let secs = (chrono::Local::now().naive_local() - self.store.current_session.start).num_seconds().max(0);
        format!("{:02}時間 {:02}分 経過(J)", secs / 3600, secs / 60 % 60)
    }

    /// 別窓を開いた・閉じた
    pub fn window_opened(&mut self, w: Win) {
        if !self.open_windows.insert(w) {
            return;
        }
        match w {
            Win::Sougou => self.sougou_view = 0,
            // Form_Load: 今日のファイルを読み、種目と並び順を前回の設定にする
            Win::History => {
                let today = chrono::Local::now().date_naive();
                self.load_day_file(twelljr_core::history::DayFile { date: today, escape: false });
                self.history_filter = if self.settings.history_all { 0 } else { self.mode.index() + 1 };
            }
            // Form_Load: 当月の JR起動ログ\yymmBoot.txt がなければ空で作り、いちばん新しい月を開く
            Win::Sessions => {
                use twelljr_core::vfs;
                let today = chrono::Local::now().date_naive();
                let dir = self.store.dir().join("JR起動ログ");
                let path = dir.join(format!("{}Boot.txt", today.format("%y%m")));
                if !vfs::exists(&path) && vfs::create_dir_all(&dir).is_ok() {
                    let _ = vfs::write(&path, b"");
                }
                self.boot_month = twelljr_core::history::boot_months(&self.store, today)[0];
            }
            Win::Nigate => self.nigate = Some(crate::nigate::Nigate::load(self)),
            // frmHeavy.Form_Load: 記録詳細の記録の左側だけ。データ取得は押してから
            Win::Heavy => {
                self.heavy = self.detail.as_ref().map(|r| Heavy {
                    title: format!("{} 補足データ", self.detail_kind.title(r.mode)),
                    mode: r.mode,
                    left: twelljr_core::heavy::Left::new(r),
                    got: None,
                });
            }
            _ => {}
        }
    }

    /// 別窓が閉じた。コマンドラインの外部リプレイを開いた記録詳細なら終了する
    pub fn window_closed(&mut self, w: Win) -> Effect {
        self.open_windows.remove(&w);
        if w == Win::Heavy {
            self.heavy = None;
        }
        if w == Win::Kana {
            self.kana_stats = None;
        }
        if w == Win::Nigate {
            self.nigate = None;
        }
        if w == Win::Top15 {
            self.top15_from_trial = false;
        }
        if w == Win::Detail && std::mem::take(&mut self.external_exit) {
            return Effect::Quit;
        }
        self.after_result();
        Effect::None
    }

    /// 外部リプレイファイル (原版の Dtld*.log) を記録詳細で開く (frmMain.Form_Load の最後: コマンドラインのファイル)。
    /// from_cli: コマンドラインで渡された。記録詳細を閉じたら終了し、読めなければ OK で終了する (原版どおり)。
    /// ファイル名が Dtld*.log でなければ何もしない
    pub fn open_external(&mut self, path: &std::path::Path, from_cli: bool) -> Effect {
        if twelljr_core::dtld::mode_of(path).is_none() {
            return Effect::None;
        }
        if self.busy() {
            self.abort();
        }
        match twelljr_core::dtld::load(path) {
            Some(rec) => {
                self.detail = Some(rec);
                self.detail_kind = Kind::External;
                self.external_exit = from_cli;
                Effect::Open(Win::Detail)
            }
            None => {
                self.message("ファイルを読み込めませんでした。", false);
                self.quit_on_ok = from_cli;
                Effect::None
            }
        }
    }

    /// コマンドライン・ドロップで渡されたファイル。2 つ以上なら「参照できるファイルはひとつだけです。」
    pub fn open_files(&mut self, paths: &[PathBuf], from_cli: bool) -> Effect {
        // 結果のダイアログを出している間は受けない
        if self.dialog.is_some() {
            return Effect::None;
        }
        match paths {
            [] => Effect::None,
            [p] => self.open_external(p, from_cli),
            _ => {
                self.message("参照できるファイルはひとつだけです。", false);
                Effect::None
            }
        }
    }

    /// 記録詳細のキー (Form_KeyDown): F1 表示切替・F3 平均の単位・F4 安定度。設定に残す
    pub fn detail_toggle(&mut self, what: &str) {
        let s = &mut self.settings;
        match what {
            "view" => s.detail_view = (s.detail_view + 1) % 3,
            "perKey" => s.detail_per_key = !s.detail_per_key,
            "stability" => s.detail_stability = !s.detail_stability,
            _ => return,
        }
        self.save_settings();
    }

    /// 記録詳細の F5: 100 位より下の順位を全完走記録から数える (proc_52B86C)。外部リプレイでは数えない
    pub fn detail_deep_rank(&self) -> Option<twelljr_core::detail::DeepRank> {
        let r = self.detail.as_ref()?;
        if self.detail_kind == Kind::External {
            return None;
        }
        Some(twelljr_core::detail::deep_rank(&self.store, r.mode, r.time?))
    }

    /// 日別練習履歴でファイルを開く。元と同じ形式で JR全履歴 にも書き出す
    pub fn load_day_file(&mut self, f: twelljr_core::history::DayFile) {
        use twelljr_core::history::{Line, write_day_file};
        let lines = write_day_file(&self.store, f).iter().map(|s| Line::parse(s)).collect();
        self.history = Some((f, lines));
    }

    /// TOP15 の OK (FormT.Command1_Click): 今回の記録から開いたときは記録詳細へ進む
    pub fn top15_ok(&mut self) -> Effect {
        if self.top15_from_trial && self.settings.show_detail && self.detail.is_some() {
            self.detail_kind = Kind::Auto;
            Effect::Replace(Win::Top15, Win::Detail)
        } else {
            Effect::Close(Win::Top15)
        }
    }

    /// 補足データの「データ取得」(Command1_Click): 全完走記録を集める
    pub fn heavy_fetch(&mut self) {
        use twelljr_core::heavy::{Got, Lists};
        if let Some(h) = &mut self.heavy
            && h.got.is_none()
        {
            h.got = Some(Got::new(&h.left, Lists::new(&self.store, h.mode)));
        }
    }

    /// 補足データの数字キー (Form_KeyDown): 右側を N 位 (0〜8) か上位 99 の平均 (99) にする
    pub fn heavy_compare(&mut self, n: usize) {
        if let Some(g) = self.heavy.as_mut().and_then(|h| h.got.as_mut())
            && (n < 9 || n == 99)
        {
            g.compare(n, false);
        }
    }

    /// 記録詳細の F6: 補足データ (frmHeavy) を開く。日別履歴が 30 日分以上・完走 100 回以上のとき
    pub fn detail_heavy(&self) -> Effect {
        match &self.detail {
            Some(r) if self.detail_kind != Kind::External && twelljr_core::heavy::can_open(&self.store, r.mode) => Effect::Open(Win::Heavy),
            _ => Effect::None,
        }
    }

    /// 終了の処理 (frmMain.Form_Unload)。計測中なら中断として数え、起動ログとセッションを書く。2 回目からは何もしない
    pub fn shut_down(&mut self, window_pos: Option<[f32; 2]>) {
        if std::mem::replace(&mut self.shut, true) {
            return;
        }
        if self.busy() {
            self.abort();
        }
        if window_pos.is_some() {
            self.settings.window_pos = window_pos;
        }
        self.store.shut_down(self.settings.save_aborted);
        self.save_settings();
    }

    fn trial_now(&self, missed: bool) -> Option<TrialNow> {
        let t = self.trial.as_ref()?;
        let done = t.state == TrialState::Finished;
        Some(TrialNow {
            pos: t.pos,
            kpos: t.kpos,
            misses: t.misses,
            cur_missed: t.cur_missed,
            laps: t.laps,
            waiting_bs: t.waiting_backspace(),
            next_char: t.next_char(),
            done,
            kana_missed: done.then(|| t.kana_missed.clone()),
            romaji_missed: done.then(|| t.t_miss.iter().map(|m| m.is_some()).collect()),
            missed,
        })
    }

    /// 打鍵のあとに送る分
    pub fn now_view(&self, missed: bool) -> Option<TrialNow> {
        self.trial_now(missed)
    }

    pub fn view(&self) -> MainView {
        let s = &self.settings;
        let target = s.target(self.mode);
        let running = matches!(self.phase, Phase::Running | Phase::Done) && self.trial.is_some();
        let target_secs = if running || self.phase == Phase::Countdown { self.trial_target_secs } else { self.current_target_secs() };
        let text = self.trial.as_ref().map(|t| TrialText {
            exp: t.exp.iter().collect(),
            kana: t.kana.iter().take(twelljr_core::engine::MAX_KANA).cloned().collect(),
            kana_blue: t.kana_blue.iter().take(twelljr_core::engine::MAX_KANA).copied().collect(),
            reachable_kana: t.reachable_kana,
        });
        let result = self.result.as_ref().and_then(|r| r.time).map(|time| {
            let rt = stats::round_ms(time);
            ResultView { time, level: stats::level(rt).to_string(), level_font: stats::level_font(rt) }
        });
        MainView {
            mode: self.mode,
            mode_name: self.mode.name(),
            mode_color: romaji_color(self.mode),
            phase: self.phase,
            countdown: s.countdown,
            uppercase: s.uppercase,
            flow_box: s.flow_box,
            hide_elapsed: s.hide_elapsed,
            hide_laps: s.hide_laps,
            hide_misses: s.hide_misses,
            reveal: self.reveal,
            compact: s.compact,
            zoom: s.zoom.clamp(0.9, 3.0),
            web_fit: s.web_fit,
            web_width: s.web_width,
            skin: s.skin,
            palette: s.palette.clone(),
            page_bg: s.page_bg.clone(),
            font_set: s.font_set,
            key_guide: s.key_guide,
            key_guide_miss_only: s.key_guide_miss_only,
            ahead_step: s.indicator_ahead_step,
            behind_step: s.indicator_behind_step,
            target_secs,
            target_caption: target_secs.and(target.caption()),
            target_tooltip: target_secs.map(|t| target.tooltip(t)),
            text,
            now: self.trial_now(false),
            result,
            shown_time: self.shown_time,
            dialog: self.dialog.clone(),
            modal: !self.open_windows.is_empty(),
            version: env!("TWELLJR_VERSION"),
        }
    }
}

/// ローマ字の色 (proc_557108 で g_6300AC にモードごとの色を入れている。値は BGR)
pub fn romaji_color(m: Mode) -> String {
    let bgr: u32 = match m {
        Mode::Kihon => 8388608,
        Mode::Katakana => 6371082,
        Mode::Kanji => 4866048,
        Mode::Kotowaza => 5767458,
    };
    format!("#{:02x}{:02x}{:02x}", bgr & 0xFF, (bgr >> 8) & 0xFF, (bgr >> 16) & 0xFF)
}
