//! アプリ本体: 状態管理と入力処理。描画は classic.rs (メイン画面) と views.rs (各ウィンドウ)。

use crate::classic::{CLIENT_H, CLIENT_W, FlowBox, Skin, face};
use crate::engine::{EngineOpts, KeyIn, Outcome, State, Trial};
use crate::records::{MissFilter, Store, TrialRecord};
use crate::settings::Settings;
use crate::words::{Mode, WordDb};
use eframe::egui::{self, Color32, Key};
use rand::SeedableRng;
use rand::rngs::StdRng;
use std::path::PathBuf;
use std::time::{Duration, Instant};

pub const RED: Color32 = Color32::from_rgb(230, 0, 0);
pub const GRAY: Color32 = Color32::from_rgb(128, 128, 128);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Idle,
    Countdown,
    Running,
    Done,
}

#[derive(Default)]
pub struct Windows {
    pub top15: bool,
    pub detail: bool,
    pub overall: bool,
    pub daily: bool,
    pub history: bool,
    pub sessions: bool,
    /// 苦手語句練習 (frmNigate)
    pub nigate: bool,
    /// 苦手語句設定 (frmNigaSettei)
    pub nigate_settei: bool,
    pub kana: bool,
    /// 参考指標一覧 (frmReference)
    pub reference: bool,
    /// 補足データ (frmHeavy)
    pub heavy: bool,
    pub settings: bool,
    /// 経過タイム等表示設定 (frmKeikaTime)
    pub keika: bool,
    /// 目標インジケーター設定 (frmIndicator)
    pub indicator: bool,
    /// ミス制限設定 (frmMiss)
    pub miss: bool,
    /// ローマ字表示設定 (frmSetting)
    pub romaji: bool,
    pub about: bool,
}

/// 右クリックメニュー (別窓) の項目
#[derive(Clone)]
enum MenuAct {
    Abort,
    Once(bool),
    Quit,
    Toggle,
    Reset,
    Mode(Mode),
    Target(crate::settings::Target),
    Top15,
    Top99,
    Detail(crate::detail::Kind),
    Sougou,
    Daily,
    Zoom(f32),
}

pub struct App {
    pub db: WordDb,
    pub settings: Settings,
    pub store: Store,
    rng: StdRng,
    pub mode: Mode,
    pub trial: Option<Trial>,
    pub phase: Phase,
    countdown_start: Option<Instant>,
    go: Option<Instant>,
    /// GO 時点の壁時計 (原版 m576 = VB の Timer 関数)。完走時に計測時計とのずれを調べる
    go_wall: Option<std::time::SystemTime>,
    /// 中断メッセージ (frmKeikoku) と MsgBox
    pub message: Option<String>,
    /// message が frmKeikoku (中断の警告。文字が赤) なら true、MsgBox なら false
    message_keikoku: bool,
    /// 完了後の順位ダイアログ (frmDialog)
    pub rank_dialog: Option<crate::dialog::RankDialog>,
    /// コンパクトモードの完了ダイアログ (frmDialog2)
    pub rank_dialog2: Option<crate::compact::Dialog2>,
    /// 前回入力したメモ (g_630078)。次のダイアログの入力欄に入れておく
    last_memo: String,
    pub result: Option<TrialRecord>,
    pub detail: Option<TrialRecord>,
    pub windows: Windows,
    pub font_paths: Vec<PathBuf>,
    data_dir: PathBuf,
    pub flow: FlowBox,
    /// 終了・中断後に Time 欄に残す値
    pub shown_time: f64,
    /// 実行中・完了直後のトライアルに適用された目標タイム合計 (秒、m192 * 8 相当)
    pub trial_target_secs: Option<f64>,
    pub view: crate::views::ViewState,
    /// 今の窓の大きさを決めたときの (拡大率, コンパクトモード)
    applied_zoom: (f32, bool),
    /// 右クリックメニューの「あと１回で終了」(m572)
    pub once: bool,
    /// 完走後、順位ダイアログを出している間だけ、隠す設定の経過タイム・ラップ・ミス数を見せる
    /// (frmMain.proc_543D18 の最初で文字色を戻し、ダイアログを閉じたあとの proc_557108 で ButtonFace 色にしてまた隠す)
    pub reveal: bool,
    /// 「あと１回で終了」で完走した。結果の画面を閉じたら「終了します。」を出す
    quit_pending: bool,
    /// 「終了します。」の OK で終了する
    quit_on_ok: bool,
    /// F11 で右クリックメニューを開く
    open_ctx_menu: bool,
    /// 確認用 (TWELLJR_OPEN=menu): 起動 1 秒後に右クリックメニューを開く
    debug_menu: bool,
    /// 右クリックメニューを開いている位置
    ctx_menu_at: Option<egui::Pos2>,
    /// コンパクトモードの右クリックメニュー (別窓)
    ctx_popup: Option<crate::popup::PopupMenu>,
    /// 確認用 (TWELLJR_AUTOTYPE=ミリ秒): 計測中に正しいキーを自動で打つ間隔
    autotype: Option<f64>,
    autotype_next: f64,
    /// コマンドラインで外部リプレイを開いた。記録詳細を閉じたら終了する (FormD.Form_Unload: g_630130 があれば End)
    external_exit: bool,
    /// スタートしたので、マウスがローマ字欄の上にあれば退かす (frmMain.Start_Click の SetCursorPos)
    move_cursor: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, data_dir: PathBuf) -> Self {
        cc.egui_ctx.set_theme(egui::Theme::Light);
        // 初回起動 (原版は ComJR.twl がなく m528 = 0) ならローマ字表示設定を開く
        let first_run = !data_dir.join("settings.json").exists();
        let settings = Settings::load(&data_dir);
        let font_paths = crate::fonts::install(&cc.egui_ctx, &data_dir, settings.font_set);
        apply_skin(&cc.egui_ctx, settings.skin);
        let store = Store::open(data_dir.clone());
        // 確認用: TWELLJR_OPEN=daily,history,sessions,top15,overall,kana で起動時にその画面を開く
        let mut windows = Windows { romaji: first_run, ..Default::default() };
        for w in std::env::var("TWELLJR_OPEN").unwrap_or_default().split(',') {
            match w.trim() {
                "daily" => windows.daily = true,
                "keika" => windows.keika = true,
                "indicator" => windows.indicator = true,
                "miss" => windows.miss = true,
                "romaji" => windows.romaji = true,
                "history" => windows.history = true,
                "sessions" => windows.sessions = true,
                "top15" => windows.top15 = true,
                "overall" => windows.overall = true,
                "kana" => windows.kana = true,
                "nigate" => windows.nigate = true,
                "settei" => windows.nigate_settei = true,
                "reference" => windows.reference = true,
                _ => {}
            }
        }
        let mut app = App {
            db: WordDb::load(),
            mode: settings.last_mode,
            settings,
            store,
            rng: StdRng::from_os_rng(),
            trial: None,
            phase: Phase::Idle,
            countdown_start: None,
            go: None,
            go_wall: None,
            message_keikoku: false,
            message: None,
            rank_dialog: None,
            rank_dialog2: None,
            last_memo: String::new(),
            result: None,
            detail: None,
            windows,
            font_paths,
            data_dir,
            flow: FlowBox::default(),
            shown_time: 0.0,
            trial_target_secs: None,
            view: Default::default(),
            applied_zoom: (0.0, false),
            once: false,
            reveal: false,
            quit_pending: false,
            quit_on_ok: false,
            open_ctx_menu: false,
            debug_menu: false,
            ctx_menu_at: None,
            ctx_popup: None,
            autotype: std::env::var("TWELLJR_AUTOTYPE").ok().and_then(|v| v.parse().ok()),
            autotype_next: 0.0,
            external_exit: false,
            move_cursor: false,
        };
        if app.windows.nigate_settei {
            app.open_nigate_settei();
        }
        if app.windows.reference {
            app.open_reference();
        }
        if std::env::var("TWELLJR_OPEN").is_ok_and(|v| v.split(',').any(|w| w.trim() == "heavy")) {
            app.open_detail(crate::detail::Kind::Last);
            if let Some(r) = app.detail.clone() {
                let title = app.view.detail.kind.title(r.mode);
                app.view.heavy.open(&r, &title);
                app.view.heavy.fetch(&app.store, r.mode);
                app.windows.heavy = true;
            }
        }
        // 確認用: TWELLJR_OPEN=keikoku で中断の警告 (frmKeikoku) を出す
        if std::env::var("TWELLJR_OPEN").is_ok_and(|v| v.split(',').any(|w| w.trim() == "keikoku")) {
            app.message = Some(crate::engine::AbortReason::TooManyMisses.message());
            app.message_keikoku = true;
        }
        // 確認用: TWELLJR_OPEN=dialog2 でコンパクトモードの完了ダイアログ (frmDialog2) を出す
        if std::env::var("TWELLJR_OPEN").is_ok_and(|v| v.split(',').any(|w| w.trim() == "dialog2")) {
            app.rank_dialog2 = Some(crate::compact::Dialog2::new(2, None, 52.4, 3, app.mode));
        }
        app.debug_menu = std::env::var("TWELLJR_OPEN").is_ok_and(|v| v.split(',').any(|w| w.trim() == "menu"));
        app
    }

    /// 外部リプレイファイルを記録詳細で開く (frmMain.Form_Load の最後: コマンドラインのファイル)。
    /// from_cli: コマンドラインで渡された。記録詳細を閉じたら、読めなければ OK で終了する (原版どおり)。
    /// ファイル名が Dtld*.log でなければ何もしない
    pub fn open_external(&mut self, path: &std::path::Path, from_cli: bool) {
        if crate::dtld::mode_of(path).is_none() {
            return;
        }
        if self.busy() {
            self.abort();
        }
        match crate::dtld::load(path) {
            Some(rec) => {
                self.detail = Some(rec);
                self.view.detail.kind = crate::detail::Kind::External;
                self.windows.detail = true;
                self.external_exit = from_cli;
            }
            None => {
                self.message = Some("ファイルを読み込めませんでした。".to_string());
                self.message_keikoku = false;
                self.quit_on_ok = from_cli;
            }
        }
    }

    /// コマンドライン・ドロップで渡されたファイル。2 つ以上なら「参照できるファイルはひとつだけです。」
    pub fn open_files(&mut self, paths: &[std::path::PathBuf], from_cli: bool) {
        match paths {
            [] => {}
            [p] => self.open_external(p, from_cli),
            _ => {
                self.message = Some("参照できるファイルはひとつだけです。".to_string());
                self.message_keikoku = false;
            }
        }
    }

    /// ヘルプの ReadMe (frmMain.mnuReadMe_Click): 実行ファイルの隣の ReadMe.txt を既定のアプリで開く。
    /// macOS の .app では Contents/Resources、ポータブルでなければデータフォルダも探す
    pub fn open_readme(&mut self) {
        let mut dirs = Vec::new();
        if let Ok(exe) = std::env::current_exe()
            && let Some(d) = exe.parent()
        {
            dirs.push(d.to_path_buf());
            dirs.push(d.join("../Resources"));
        }
        dirs.push(self.data_dir.clone());
        match dirs.iter().map(|d| d.join("ReadMe.txt")).find(|p| p.is_file()) {
            Some(p) => crate::shell::open(&p),
            None => {
                self.message = Some("ReadMe.txtが見つかりません。".to_string());
                self.message_keikoku = false;
            }
        }
    }

    pub fn save_settings(&mut self) {
        self.settings.last_mode = self.mode;
        if let Ok(s) = serde_json::to_string_pretty(&self.settings) {
            let _ = std::fs::write(self.data_dir.join("settings.json"), s);
        }
    }

    pub fn busy(&self) -> bool {
        matches!(self.phase, Phase::Running | Phase::Countdown)
    }

    pub fn set_mode(&mut self, m: Mode) {
        if self.busy() {
            self.abort();
        }
        self.mode = m;
        self.reset_screen();
        self.save_settings();
    }

    /// 記録詳細を開く (前回 / 最高 / 1-4ミス最高 / ノーミス最高)
    pub fn open_detail(&mut self, k: crate::detail::Kind) {
        use crate::detail::Kind;
        let rec = match k {
            Kind::Auto | Kind::Last => self.store.modes[&self.mode].trials.iter().rev().find(|r| r.completed()).cloned(),
            Kind::Best => self.store.top(self.mode, 1, crate::records::MissFilter::All).first().map(|r| (*r).clone()),
            Kind::FewMiss => self.store.top(self.mode, 1, crate::records::MissFilter::OneToFour).first().map(|r| (*r).clone()),
            Kind::NoMiss => self.store.top(self.mode, 1, crate::records::MissFilter::NoMiss).first().map(|r| (*r).clone()),
            Kind::External => self.detail.clone(),
        };
        self.detail = rec;
        self.view.detail.kind = k;
        self.windows.detail = true;
    }

    /// TOP15 (FormT) を開く。from_trial = 今回の記録が TOP15 に入った直後 (g_63004A = 0)
    pub fn open_top15(&mut self, from_trial: bool) {
        self.view.top.open(from_trial);
        self.windows.top15 = true;
    }

    /// 総合成績 (frmSougou) を開く。開くたびに「通常」から
    pub fn open_sougou(&mut self) {
        self.view.sougou.open();
        self.windows.overall = true;
    }

    /// 苦手語句練習 (frmMain.mnuRenshuu_Click: 計測中ならやり直してから開く)
    pub fn open_nigate(&mut self) {
        if self.busy() {
            self.abort();
        }
        self.view.nigate.open();
        self.windows.nigate = true;
    }

    /// 苦手語句設定 (frmMain.mnuNigateSettei_Click)
    pub fn open_nigate_settei(&mut self) {
        self.view.settei.open(self.settings.weak_threshold);
        self.windows.nigate_settei = true;
    }

    /// 現在モードに条件に合う完走記録があるか (結果表示メニューの有効・無効と同じ条件)
    pub fn has_record(&self, f: MissFilter) -> bool {
        !self.store.top(self.mode, 1, f).is_empty()
    }

    /// 参考指標一覧 (frmMain の F12)。前回の記録がないか、初速が 10 位まで埋まっていなければ何もしない
    pub fn open_reference(&mut self) {
        self.windows.reference = self.view.reference.open(&self.store, self.mode);
    }

    /// トップ99 をテキストに書き出す
    pub fn export_top99(&mut self) {
        // 原版は書き出したファイルを開くだけで、メッセージは出さない
        if let Err(e) = self.store.export_top99(self.mode, self.settings.top99_by_date) {
            self.view.info = Some(format!("トップ99 の出力に失敗しました: {e}"));
        }
    }

    /// 現在モードの目標タイム合計 (秒、m196 * 8)。自己ベスト系は最新の 1 位記録から毎回算出する
    pub fn current_target_secs(&self) -> Option<f64> {
        let best = self.store.best(self.mode, crate::records::MissFilter::All);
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

    pub fn start(&mut self) {
        self.move_cursor = true;
        let opts = EngineOpts { miss_limit: self.settings.miss_limit, backspace_mode: self.settings.backspace_mode };
        self.trial = Some(Trial::generate(&self.db, self.mode, &self.settings.romaji, opts, &mut self.rng, None));
        self.phase = Phase::Countdown;
        self.countdown_start = Some(Instant::now());
        self.message = None;
        self.result = None;
        self.shown_time = 0.0;
        self.trial_target_secs = self.current_target_secs();
        self.flow.reset();
    }

    pub fn countdown_left(&self) -> f64 {
        self.countdown_start
            .map(|c| self.settings.countdown as f64 - c.elapsed().as_secs_f64())
            .unwrap_or(0.0)
    }

    fn now_ms(&self) -> f64 {
        // 元ソフト (WINMM!timeGetTime) と同じくミリ秒整数で計測する
        self.go.map(|g| (g.elapsed().as_secs_f64() * 1000.0).round()).unwrap_or(0.0)
    }

    pub fn elapsed_secs(&self) -> f64 {
        self.now_ms() / 1000.0
    }

    pub fn abort(&mut self) {
        if self.phase == Phase::Countdown {
            self.reset_screen();
            return;
        }
        if let Some(t) = &mut self.trial {
            t.abort();
        }
        self.finish_trial();
    }

    fn finish_trial(&mut self) {
        let Some(t) = &self.trial else { return };
        self.shown_time = self.elapsed_secs();
        let mut rec = TrialRecord::from_trial(t, self.settings.backspace_mode);
        self.store.current_session.esc_saved = self.settings.save_aborted;
        match t.state {
            State::Finished => {
                let time = rec.time.unwrap();
                // 時計の不整合 (proc_5286BC): 計測時計の合計と壁時計の経過が 0.5 秒を超えてずれ、
                // しかも 36 秒未満なら記録を保存しない
                let wall = self.go_wall.and_then(|w| w.elapsed().ok()).map(|d| d.as_secs_f64());
                if wall.is_some_and(|w| clock_mismatch(w, time)) {
                    self.reset_screen();
                    self.go = None;
                    self.message = Some("動作が不安定になっています。記録の保存に失敗しました。".to_string());
                    self.message_keikoku = false;
                    return;
                }
                // 順位 (frmMain.proc_543D18): 同タイムは前の記録の後ろに入る
                let ms = |t: f64| (t * 1000.0).round() as i64;
                let mut prev: Vec<i64> = self.store.completed(self.mode).filter_map(|r| r.time).map(ms).collect();
                prev.sort();
                let me = ms(time);
                let rank = prev.iter().filter(|&&t| t <= me).count();
                let tie = (rank > 0 && prev[rank - 1] == me).then(|| prev.iter().position(|&t| t == me).unwrap() + 1);
                // 1 位・15 位との差 (16 位以下のとき)
                let diff = |i: usize| prev.get(i).map_or(0.0, |&t| (me - t) as f64 / 1000.0);
                let diff = (diff(0), diff(14));
                self.shown_time = time;
                // 保存時点の順位 (frmMain: m324(0).m8844 = g_630048 または g_630048 − g_630049)
                rec.rank_at = Some(tie.map_or(rank, |k| k - 1).min(100) as u16);
                let day = crate::history::DayFile { date: rec.date.date(), escape: false };
                self.store.add(rec.clone());
                crate::history::write_day_file(&self.store, day);
                self.result = Some(rec.clone());
                self.detail = Some(rec);
                self.view.detail.kind = crate::detail::Kind::Auto;
                // 15 位以内: メモ入力 → TOP15 → 記録詳細。それ以外: 順位表示 → 記録詳細
                let rank = rank.min(100);
                self.reveal = true;
                // あと１回で終了 (完走の処理がすべて終わってから「終了します。」)
                if self.once {
                    self.quit_pending = true;
                }
                if self.settings.compact {
                    // コンパクトモードはメモを入れず、frmDialog2 だけを出す (proc_543D18)
                    self.rank_dialog2 = Some(crate::compact::Dialog2::new(rank, tie, time, self.trial.as_ref().map_or(0, |t| t.misses), self.mode));
                } else {
                    self.rank_dialog = Some(crate::dialog::RankDialog::new(rank, tie, diff, self.last_memo.clone()));
                }
            }
            State::Aborted(r) => {
                use crate::engine::AbortReason as A;
                if self.settings.save_miss_aborts && matches!(r, A::Miss | A::MissLimit(_) | A::TooManyMisses) {
                    self.store.add_miss_abort(rec.clone());
                }
                // 1 ラップ 99.9 秒超えの中断だけは原版でも Esc 記録に残らない
                if self.settings.save_aborted && r != A::LapTooSlow {
                    // 中断までの秒数 (元の Esc 時間 = timeGetTime − スタート時刻)
                    rec.abort_secs = Some(self.shown_time);
                    let day = crate::history::DayFile { date: rec.date.date(), escape: true };
                    self.store.add(rec);
                    crate::history::write_day_file(&self.store, day);
                }
                self.reset_screen();
                self.go = None;
                if r != crate::engine::AbortReason::User {
                    self.message = Some(r.message());
                    self.message_keikoku = true;
                }
                return;
            }
            State::Running => {}
        }
        self.phase = Phase::Done;
        self.go = None;
    }

    /// ミスの音 (frmMain の KeyPress: g_630092 = 0 なら rtcBeep)。
    /// BackSpace 待ち中の誤打鍵や、ミス制限を超えて中断する打鍵でも鳴る
    pub fn miss_beep(&self, missed: bool) {
        if missed && self.settings.miss_beep {
            crate::shell::beep();
        }
    }

    fn handle_outcome(&mut self, o: Outcome) {
        if matches!(o, Outcome::Finished | Outcome::Aborted(_)) {
            self.finish_trial();
        }
    }

    fn is_modal(&self) -> bool {
        self.message.is_some()
            || self.rank_dialog.is_some()
            || self.rank_dialog2.is_some()
            || self.view.info.is_some()
            || self.windows.settings
            || self.windows.keika
            || self.windows.indicator
            || self.windows.miss
            || self.windows.romaji
            || self.windows.detail
            || self.windows.top15
            || self.windows.overall
            || self.windows.daily
            || self.windows.history
            || self.windows.sessions
            || self.windows.nigate
            || self.windows.nigate_settei
            || self.windows.kana
            || self.windows.reference
            || self.windows.heavy
            || self.windows.about
    }

    fn input(&mut self, ctx: &egui::Context) {
        let events = ctx.input(|i| i.events.clone());
        for ev in events {
            match ev {
                egui::Event::Text(s) => {
                    for c in s.chars() {
                        match self.phase {
                            Phase::Running => {
                                let now = self.now_ms();
                                if let Some(t) = &mut self.trial {
                                    let before = t.misses;
                                    let o = t.key(KeyIn::Char(c), now);
                                    let missed = t.misses > before;
                                    self.miss_beep(missed);
                                    self.handle_outcome(o);
                                }
                            }
                            Phase::Idle | Phase::Done if c == ' ' && !self.is_modal() => self.start(),
                            _ => {}
                        }
                    }
                }
                egui::Event::Key { key, pressed: true, modifiers, repeat, .. } => match key {
                    Key::Backspace if self.phase == Phase::Running => {
                        let now = self.now_ms();
                        if let Some(t) = &mut self.trial {
                            let before = t.misses;
                            let o = t.key(KeyIn::Backspace, now);
                            let missed = t.misses > before;
                            self.miss_beep(missed);
                            self.handle_outcome(o);
                        }
                    }
                    Key::Enter if !repeat && matches!(self.phase, Phase::Idle | Phase::Done) && !self.is_modal() => self.start(),
                    Key::Escape if self.busy() => self.abort(),
                    Key::Escape if !self.is_modal() => self.reset_screen(),
                    // 単独の F2 はコンパクトモードの切替 (ready ボタンの KeyDown: KeyCode 113 で Shift が Ctrl でない)
                    Key::F2 if !modifiers.ctrl && !self.busy() && !self.is_modal() => self.toggle_compact(),
                    // Ctrl+F1〜F4 で練習モード。通常モードはメニューのショートカットなので計測中も効き、
                    // コンパクトモードは ready ボタンの KeyDown なので待機中だけ。
                    // 単独の F1 / F3 / F4 は Rust 版で足したもの (待機中だけ)
                    Key::F1 | Key::F2 | Key::F3 | Key::F4
                        if !self.is_modal() && ((modifiers.ctrl && !self.settings.compact) || !self.busy()) =>
                    {
                        let m = match key {
                            Key::F1 => Mode::Kihon,
                            Key::F2 => Mode::Katakana,
                            Key::F3 => Mode::Kanji,
                            _ => Mode::Kotowaza,
                        };
                        self.set_mode(m);
                    }
                    // 結果表示メニューのショートカット (frmMain のメニュー定義の Shortcut)。
                    // メニューが無効 (記録なし) のときはショートカットも効かない
                    Key::F5 if !self.has_record(MissFilter::All) && !self.windows.top15 => {}
                    Key::F5 if !self.busy() && !self.is_modal() && modifiers.ctrl => self.export_top99(),
                    Key::F5 if !self.busy() && (!self.is_modal() || self.windows.top15) => {
                        if self.windows.top15 {
                            self.windows.top15 = false;
                        } else {
                            self.open_top15(false);
                        }
                    }
                    Key::F6 if !self.busy() && !self.is_modal() => self.open_sougou(),
                    // コンパクトモードのキーは F7 (練習実績) だけで、日別練習履歴・月別起動履歴・苦手語句練習は開けない
                    Key::F7 | Key::N if (modifiers.ctrl || modifiers.shift) && self.settings.compact => {}
                    Key::F7 if (modifiers.ctrl || modifiers.shift) && self.settings.is_smallest() => {}
                    Key::F7 if !self.busy() && !self.is_modal() && modifiers.ctrl => self.windows.history = true,
                    Key::F7 if !self.busy() && !self.is_modal() && modifiers.shift => self.windows.sessions = true,
                    Key::F7 if !self.busy() && !self.is_modal() => self.windows.daily = true,
                    Key::N if !self.busy() && modifiers.ctrl && !self.is_modal() => self.open_nigate(),
                    Key::F12 if !self.busy() && !self.is_modal() => self.open_reference(),
                    // F11 (と Apps キー): 右クリックメニュー (frmMain.Start_KeyDown の 93 / 122)
                    Key::F11 if !self.busy() && !self.is_modal() => self.open_ctx_menu = true,
                    Key::S | Key::B | Key::F | Key::O if !self.busy() && modifiers.ctrl && !self.is_modal() => {
                        use crate::detail::Kind;
                        let (k, f) = match key {
                            Key::S => (Kind::Last, MissFilter::All),
                            Key::B => (Kind::Best, MissFilter::All),
                            Key::F => (Kind::FewMiss, MissFilter::OneToFour),
                            _ => (Kind::NoMiss, MissFilter::NoMiss),
                        };
                        if self.has_record(f) {
                            self.open_detail(k);
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        }
    }

    fn update_clock(&mut self) {
        match self.phase {
            Phase::Countdown => {
                if self.countdown_left() <= 0.0 {
                    // GO: この瞬間から計測 (Timer2)
                    self.go = Some(Instant::now());
                    self.go_wall = Some(std::time::SystemTime::now());
                    self.phase = Phase::Running;
                }
            }
            Phase::Running => {
                let now = self.now_ms();
                if let Some(t) = &mut self.trial {
                    let mut o = t.tick(now);
                    // 確認用 (TWELLJR_AUTOTYPE=ミリ秒): 正しいキーをその間隔で自動で打つ
                    if let Some(step) = self.autotype {
                        self.autotype_next = self.autotype_next.max(now - 1000.0);
                        while t.is_running()
                            && now >= self.autotype_next
                            && let Some(c) = t.next_char()
                        {
                            self.autotype_next += step;
                            // 語の区切り ('_') はスペースで打つ
                            o = t.key(KeyIn::Char(if c == '_' { ' ' } else { c }), now);
                        }
                    }
                    self.handle_outcome(o);
                }
            }
            _ => {}
        }
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        if let Some(msg) = self.message.clone() {
            let mut close = false;
            let keikoku = self.message_keikoku;
            egui::Window::new("タイプウェル国語Ｒ")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .show(ctx, |ui| {
                    if keikoku {
                        // frmKeikoku: クライアント 4305×1320 twips、Label1 @240,240、OK (Command1) @1620,720 1095×375
                        let (rect, _) = ui.allocate_exact_size(egui::vec2(4305.0 / 15.0, 1320.0 / 15.0), egui::Sense::hover());
                        let fid = egui::FontId::new(9.75 * 96.0 / 72.0, egui::FontFamily::Name(crate::fonts::PGOTHIC.into()));
                        ui.painter().text(rect.min + egui::vec2(16.0, 16.0), egui::Align2::LEFT_TOP, &msg, fid, egui::Color32::from_rgb(0xC0, 0, 0));
                        let ok = egui::Rect::from_min_size(rect.min + egui::vec2(1620.0 / 15.0, 720.0 / 15.0), egui::vec2(1095.0 / 15.0, 375.0 / 15.0));
                        if ui.put(ok, egui::Button::new("OK")).clicked() || ui.input(|i| i.key_pressed(Key::Enter)) {
                            close = true;
                        }
                        return;
                    }
                    ui.add_space(8.0);
                    // frmKeikoku の Label1: ＭＳ Ｐゴシック 9.75pt、ForeColor &H000000C0 (赤)
                    let text = egui::RichText::new(&msg).size(9.75 * 96.0 / 72.0).family(egui::FontFamily::Name(crate::fonts::PGOTHIC.into()));
                    ui.label(if self.message_keikoku { text.color(egui::Color32::from_rgb(0xC0, 0, 0)) } else { text });
                    ui.add_space(8.0);
                    ui.vertical_centered(|ui| {
                        if ui.button("   OK   ").clicked() || ui.input(|i| i.key_pressed(Key::Enter)) {
                            close = true;
                        }
                    });
                });
            if close {
                self.message = None;
                self.message_keikoku = false;
                if self.quit_on_ok {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
        // 隠す設定のラベルを見せるのは順位ダイアログの間だけ (閉じたら proc_557108 で設定どおりに戻る)
        if self.reveal && self.rank_dialog.is_none() && self.rank_dialog2.is_none() {
            self.reveal = false;
        }
        if self.quit_pending && !self.is_modal() {
            self.quit_pending = false;
            self.quit_on_ok = true;
            self.message = Some("終了します。".to_string());
            self.message_keikoku = false;
        }
        // frmDialog2 を閉じたら、15 位以内は前回のメモをそのまま付け、待機画面に戻す (TOP15 も記録詳細も出さない)
        if let Some(d) = &mut self.rank_dialog2
            && crate::compact::show_dialog2(d, ctx)
        {
            let keep = d.memo_kept();
            self.rank_dialog2 = None;
            if keep {
                self.store.set_last_memo(self.mode, &self.last_memo);
                if let Some(r) = &mut self.detail {
                    r.memo = self.last_memo.clone();
                }
            }
            self.reset_screen();
        }
        if let Some(d) = &mut self.rank_dialog
            && let Some(opt_memo) = crate::dialog::show(d, ctx)
        {
            let top15 = d.memo_enabled();
            self.rank_dialog = None;
            // 順位ダイアログを閉じたら、TOP15・記録詳細を出す前に待機画面へ戻す
            // (proc_543D18: frmDialog の Show 1 から戻ったあと proc_557108 を呼んでから FormT / FormD を Show する)
            self.reset_screen();
            let memo = match opt_memo {
                Some(m) => {
                    self.last_memo = m.clone();
                    m
                }
                None => self.last_memo.clone(),
            };
            if top15 {
                self.store.set_last_memo(self.mode, &memo);
                if let Some(r) = &mut self.detail {
                    r.memo = memo;
                }
                self.open_top15(true);
            } else if self.settings.show_detail {
                self.windows.detail = true;
            }
        }
    }

    /// 右クリックメニュー (mnuTimea)。通常モードの計測中は出さない (frmMain の MouseUp: Start が無効なら何もしない)。
    /// コンパクトモードの計測中は「やり直し」だけのメニュー (mnuEscape) を出す。
    /// コンパクトモードは窓が低くて egui のポップアップでは切れるので、別窓のメニュー (popup.rs) にする
    fn context_menu(&mut self, bg: &egui::Response) {
        let compact = self.settings.compact;
        let can = (!self.busy() || compact) && !self.is_modal();
        // 確認用: 起動 1 秒後に 1 回だけ F11 と同じく開く
        if self.debug_menu && self.store.current_session.start + chrono::Duration::seconds(1) < chrono::Local::now().naive_local() {
            self.debug_menu = false;
            self.open_ctx_menu = true;
        }
        if self.debug_menu {
            bg.ctx.request_repaint_after(Duration::from_millis(100));
        }
        if !can {
            self.ctx_menu_at = None;
        } else if bg.secondary_clicked() {
            // マウスなら指した位置
            self.ctx_menu_at = bg.interact_pointer_pos();
            self.ctx_popup = None;
        } else if self.open_ctx_menu && !self.busy() {
            // F11 なら流れる文字の枠のあたり (元は通常モードは Label1(0)、コンパクトモードは Picture1 の左上)
            self.ctx_menu_at =
                Some(if compact { bg.rect.min + egui::vec2(6.0, 6.0) } else { bg.rect.center() - egui::vec2(bg.rect.width() * 0.3, 0.0) });
            self.ctx_popup = None;
        } else if bg.clicked() || (compact && bg.ctx.input(|i| i.key_pressed(egui::Key::Escape))) {
            self.ctx_menu_at = None;
        }
        self.open_ctx_menu = false;
        let Some(at) = self.ctx_menu_at else {
            self.ctx_popup = None;
            return;
        };
        if compact {
            let entries = self.compact_menu();
            let origin = bg.ctx.input(|i| i.viewport().inner_rect).map_or(egui::Pos2::ZERO, |r| r.min);
            let st = self.ctx_popup.get_or_insert_with(|| crate::popup::PopupMenu::new(origin + at.to_vec2()));
            if let Some(act) = crate::popup::show(&bg.ctx, st, &entries) {
                self.ctx_menu_at = None;
                self.ctx_popup = None;
                if let Some(act) = act {
                    self.menu_act(act, &bg.ctx);
                }
            }
            return;
        }
        let mut open = true;
        // 起動してからの時間 ("00時間 00分 経過")
        let check = |on: bool, s: &str| format!("{}{}", if on { "✔ " } else { "    " }, s);
        egui::Popup::menu(bg).open_bool(&mut open).at_position(at).show(|ui| {
            ui.menu_button(self.elapsed_caption(), |ui| {
                if ui.button(check(!self.once, "練習続行(C)")).clicked() {
                    self.once = false;
                    ui.close();
                }
                if ui.button(check(self.once, "あと１回で終了(O)")).clicked() {
                    self.once = true;
                    ui.close();
                }
                ui.separator();
                if ui.button("    終了(X)").clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            ui.separator();
            // mnuNormal: キャプションはモードで変わる (Form_MouseUp / Start_KeyDown)
            if ui.button("コンパクトモード(C)        F2").clicked() {
                self.toggle_compact();
                ui.close();
            }
        });
        if !open {
            self.ctx_menu_at = None;
        }
    }

    /// mnuTimea のキャプション: 起動してからの時間
    fn elapsed_caption(&self) -> String {
        let secs = (chrono::Local::now().naive_local() - self.store.current_session.start).num_seconds().max(0);
        format!("{:02}時間 {:02}分 経過(J)", secs / 3600, secs / 60 % 60)
    }

    /// コンパクトモードの右クリックメニュー。計測中は mnuEscape (やり直し) だけ。
    /// 待機中は mnuTimea に、コンパクトモードでだけ出る項目 (proc_5586D0 で mnucc〜mnuSizeP を Visible にする) を足したもの
    fn compact_menu(&self) -> Vec<crate::popup::Entry<MenuAct>> {
        use crate::detail::Kind;
        use crate::popup::Entry;
        use crate::settings::Target;
        if self.busy() {
            // mnuYarinaoshiP_Click: 計測中なら中断として数えてから待機画面へ
            return vec![Entry::item("やり直し", "Esc", MenuAct::Abort)];
        }
        let has_best = self.store.best(self.mode, MissFilter::All).is_some();
        let cur = self.settings.target(self.mode);
        let has_any = self.has_record(MissFilter::All);
        let modes = [
            (Mode::Kihon, "基本常用語(1)", "Ctrl+F1"),
            (Mode::Katakana, "カタカナ語(2)", "Ctrl+F2"),
            (Mode::Kanji, "漢　字(3)", "Ctrl+F3"),
            (Mode::Kotowaza, "慣用句・ことわざ(4)", "Ctrl+F4"),
        ];
        // レベル目標はなく、なしと自己ベスト系だけ (mnuNashiP / mnuJikoshinP 〜 mnuJikoshin20P)
        let targets = [
            (Target::None, "なし(N)", true),
            (Target::Best, "自己ベスト(K)", has_best),
            (Target::BestMinus05, "ベスト(-)0.5秒(1)", has_best),
            (Target::BestMinus10, "ベスト(-)1.0秒(2)", has_best),
            (Target::BestMinus20, "ベスト(-)2.0秒(3)", has_best),
        ];
        let details = [
            ("前回の記録詳細(S)", "Ctrl+S", Kind::Last, MissFilter::All),
            ("最高記録詳細(B)", "Ctrl+B", Kind::Best, MissFilter::All),
            ("１-４ミス最高記録詳細(F)", "Ctrl+F", Kind::FewMiss, MissFilter::OneToFour),
            ("ノーミス最高記録詳細(O)", "Ctrl+O", Kind::NoMiss, MissFilter::NoMiss),
        ];
        let mut results = vec![
            Entry::item("トップ15(T)...", "F5", MenuAct::Top15).enabled(has_any),
            Entry::item("トップ99(Q)", "Ctrl+F5", MenuAct::Top99).enabled(has_any),
            Entry::Sep,
        ];
        results.extend(details.into_iter().map(|(l, k, kind, f)| Entry::item(l, k, MenuAct::Detail(kind)).enabled(self.has_record(f))));
        results.extend([Entry::Sep, Entry::item("総合成績(G)", "F6", MenuAct::Sougou), Entry::item("練習実績(R)", "F7", MenuAct::Daily)]);
        vec![
            Entry::sub(
                self.elapsed_caption(),
                vec![
                    Entry::item("練習続行(C)", "", MenuAct::Once(false)).checked(!self.once),
                    Entry::item("あと１回で終了(O)", "", MenuAct::Once(true)).checked(self.once),
                    Entry::Sep,
                    Entry::item("終了(X)", "", MenuAct::Quit),
                ],
            ),
            Entry::Sep,
            // mnuNormal: キャプションはモードで変わる (Form_MouseUp / Start_KeyDown)
            Entry::item("通常モード(N)", "F2", MenuAct::Toggle),
            Entry::item("やり直し", "Esc", MenuAct::Reset),
            Entry::Sep,
            Entry::sub(
                "練習モード(T)",
                modes.into_iter().map(|(m, l, k)| Entry::item(l, k, MenuAct::Mode(m)).checked(self.mode == m)).collect(),
            ),
            Entry::sub(
                "目標設定(M)",
                targets
                    .into_iter()
                    .map(|(t, l, on)| Entry::item(l, "", MenuAct::Target(t.clone())).enabled(on).checked(cur == t))
                    .collect(),
            ),
            Entry::sub("結果表示(K)", results),
            Entry::Sep,
            // mnuPointP(1〜5)。Rust 版で足した 125% などはない
            Entry::sub(
                "文字・画面サイズ設定(S)",
                [(1.357, "最大(G)"), (1.286, "大(L)"), (1.143, "中(M)"), (1.0, "小(S)"), (0.931, "最小(A)")]
                    .into_iter()
                    .map(|(z, l)| Entry::item(l, "", MenuAct::Zoom(z)).checked((self.settings.zoom - z).abs() < 1e-3))
                    .collect(),
            ),
        ]
    }

    fn menu_act(&mut self, act: MenuAct, ctx: &egui::Context) {
        match act {
            MenuAct::Abort => self.abort(),
            MenuAct::Once(on) => self.once = on,
            MenuAct::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            MenuAct::Toggle => self.toggle_compact(),
            MenuAct::Reset => self.reset_screen(),
            MenuAct::Mode(m) => self.set_mode(m),
            MenuAct::Target(t) => {
                self.settings.set_target(self.mode, t);
                self.reset_screen();
                self.save_settings();
            }
            MenuAct::Top15 => self.open_top15(false),
            MenuAct::Top99 => self.export_top99(),
            MenuAct::Detail(k) => self.open_detail(k),
            MenuAct::Sougou => self.open_sougou(),
            MenuAct::Daily => self.windows.daily = true,
            MenuAct::Zoom(z) => {
                self.settings.zoom = z;
                self.save_settings();
            }
        }
    }

    /// スタートしたとき、マウスがローマ字欄 (lblMoji(400): 270,2880 9300×1935 twips) の上にあれば、
    /// 横はそのまま、縦はメイン画面のクライアントの上端へ動かす (frmMain.Start_Click の SetCursorPos)
    fn move_cursor_off(&mut self, ui: &egui::Ui) {
        if !std::mem::take(&mut self.move_cursor) {
            return;
        }
        let o = ui.max_rect().min;
        let area = egui::Rect::from_min_size(o + egui::vec2(270.0 / 15.0, 2880.0 / 15.0), egui::vec2(9300.0 / 15.0, 1935.0 / 15.0));
        if let Some(p) = ui.ctx().input(|i| i.pointer.latest_pos())
            && area.contains(p)
        {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::CursorPosition(egui::pos2(p.x, o.y)));
        }
    }

    fn update_title(&mut self, ctx: &egui::Context) {
        let title = format!("タイプウェル国語Ｒ　〔 {} 〕", self.mode.name());
        if self.view.title != title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.view.title = title;
        }
    }

    fn apply_zoom(&mut self, ctx: &egui::Context) {
        let z = self.settings.zoom.clamp(0.9, 3.0); // 原版の「最小」は 93.1%
        let compact = self.settings.compact;
        // 拡大率はこのフレームの終わりに切り替わる。窓の大きさの指定には egui-winit がその時の拡大率を掛けるので、
        // 切り替わった次のフレームで、拡大率を掛けない大きさを送る (同じフレームで送ると、拡大率を変えたかどうかで
        // 掛かる倍率が変わり、すでに拡大しているときにコンパクトモードへ切り替えると二重に掛かっていた)
        if (ctx.zoom_factor() - z).abs() > 1e-3 {
            ctx.set_zoom_factor(z);
            return;
        }
        if (z - self.applied_zoom.0).abs() > 1e-3 || compact != self.applied_zoom.1 {
            // コンパクトモードはメニューバーを隠す
            let size = if compact {
                egui::vec2(crate::compact::CLIENT_W, crate::compact::CLIENT_H)
            } else {
                egui::vec2(CLIENT_W, CLIENT_H + 24.0)
            };
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
            self.applied_zoom = (z, compact);
        }
    }

    /// 通常モード ⇔ コンパクトモード (frmMain.proc_51C018)。待機中だけ ([F2] は ready ボタンの KeyDown、
    /// 右クリックメニューは待機中だけ出る)
    pub fn toggle_compact(&mut self) {
        if self.busy() {
            return;
        }
        self.settings.compact = !self.settings.compact;
        self.reset_screen();
        self.save_settings();
    }
}

/// スキンを切り替え、メニューやポップアップなど egui の部品の見た目もそれに合わせる
pub fn apply_skin(ctx: &egui::Context, skin: Skin) {
    crate::classic::set_skin(skin);
    ctx.global_style_mut(|s| apply_skin_style(s, skin));
}

fn apply_skin_style(s: &mut egui::Style, skin: Skin) {
    s.visuals = egui::Visuals::light();
    s.visuals.panel_fill = face();
    s.visuals.window_fill = face();
    if skin == Skin::Modern {
        // メニュー・ポップアップ・ボタンを少しだけ今風に (角丸・淡い影・落ち着いた選択色)
        let v = &mut s.visuals;
        v.window_corner_radius = egui::CornerRadius::same(8);
        v.menu_corner_radius = egui::CornerRadius::same(6);
        v.window_stroke = egui::Stroke::new(1.0, crate::classic::LINE);
        v.popup_shadow = egui::epaint::Shadow { offset: [0, 4], blur: 14, spread: 0, color: Color32::from_black_alpha(28) };
        v.window_shadow = egui::epaint::Shadow { offset: [0, 6], blur: 20, spread: 0, color: Color32::from_black_alpha(30) };
        v.selection.bg_fill = Color32::from_rgb(0xD6, 0xE4, 0xFB);
        v.selection.stroke = egui::Stroke::new(1.0, crate::classic::ACCENT);
        v.hyperlink_color = crate::classic::ACCENT;
        for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
            w.corner_radius = egui::CornerRadius::same(4);
        }
        v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, crate::classic::LINE);
        v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0xE6, 0xEA, 0xF0);
        v.widgets.hovered.bg_stroke = egui::Stroke::NONE;
        v.widgets.active.weak_bg_fill = Color32::from_rgb(0xDA, 0xE0, 0xE8);
        v.widgets.open.weak_bg_fill = Color32::from_rgb(0xE6, 0xEA, 0xF0);
    }
    // 元のメニュー・ダイアログ相当の文字サイズ (9pt = 12px)
    for (ts, f) in s.text_styles.iter_mut() {
        if matches!(ts, egui::TextStyle::Body | egui::TextStyle::Button) {
            f.size = 12.5;
        }
    }
    s.spacing.button_padding = egui::vec2(5.0, 1.0);
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.busy() {
            // 計測中は入力欄にフォーカスを渡さない (スペースでボタンが押されないように)
            ctx.memory_mut(|m| {
                if let Some(id) = m.focused() {
                    m.surrender_focus(id);
                }
            });
        }
        self.update_clock();
        self.input(ctx);
        self.update_clock();
        let pos = self.trial.as_ref().map(|t| t.pos).unwrap_or(0);
        let moving = self.phase == Phase::Running && self.flow.update(pos);
        if self.busy() || moving {
            ctx.request_repaint_after(Duration::from_millis(25));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.apply_zoom(&ctx);
        // 終了時に保存する位置 (拡大率 1 の論理座標にしておく)
        if let Some(r) = ctx.input(|i| i.viewport().outer_rect) {
            let z = ctx.zoom_factor();
            self.settings.window_pos = Some([r.min.x * z, r.min.y * z]);
        }
        self.update_title(&ctx);
        if !self.settings.compact {
            egui::Panel::top("menu").show(ui, |ui| {
                crate::views::menu_bar(self, ui);
            });
        }
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(face())).show(ui, |ui| {
            // 背景の右クリック (frmMain の MouseUp: Button = 2)。部品はこの上に重なるので、部品のクリックは部品が受ける
            let bg = ui.interact(ui.max_rect(), ui.scope_id().with("main-bg"), egui::Sense::click());
            let ready = if self.settings.compact {
                self.move_cursor = false;
                self.compact(ui)
            } else {
                // コンパクトモードではマウスを動かさない (Start_Click: g_6300D0(103) = 0 のときだけ)
                self.move_cursor_off(ui);
                self.classic(ui)
            };
            if ready {
                self.start();
            }
            self.context_menu(&bg);
        });
        // ウィンドウに落としたリプレイファイル (原版は実行ファイルへのドロップ = コマンドラインだけ)
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| !p.as_os_str().is_empty()).collect());
        if !dropped.is_empty() && self.message.is_none() && self.rank_dialog.is_none() && self.rank_dialog2.is_none() {
            self.open_files(&dropped, false);
        }
        self.dialogs(&ctx);
        crate::views::windows(self, &ctx);
        if self.external_exit && !self.windows.detail {
            self.external_exit = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn on_exit(&mut self) {
        // 計測中に閉じたら、やり直しと同じく中断として数える (frmMain.Form_Unload: Timer1 が動いていれば proc_52C9B0)
        if self.busy() {
            self.abort();
        }
        self.store.current_session.esc_saved = self.settings.save_aborted;
        self.store.save_session();
        // 元と同じく JR起動ログ\yymmBoot.txt に 1 行足す (失敗しても終了は続ける)
        let s = &self.store.current_session;
        let line = crate::history::boot_line(s, s.done_secs);
        let dir = self.data_dir.join("JR起動ログ");
        if std::fs::create_dir_all(&dir).is_ok() {
            use std::io::Write;
            let path = dir.join(format!("{}Boot.txt", s.end.format("%y%m")));
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
                let _ = write!(f, "{line}\r\n");
            }
        }
        self.save_settings();
    }
}

/// 完走時の時計の不整合判定 (frmMain.proc_5286BC: Abs(Timer 経過 − 合計) > 0.5 And 合計 < 36)
fn clock_mismatch(wall_secs: f64, total_secs: f64) -> bool {
    (wall_secs - total_secs).abs() > 0.5 && total_secs < 36.0
}

#[cfg(test)]
mod tests {
    #[test]
    fn clock_mismatch() {
        assert!(super::clock_mismatch(30.6, 30.0));
        assert!(!super::clock_mismatch(30.5, 30.0));
        // 36 秒以上は見ない
        assert!(!super::clock_mismatch(40.0, 36.0));
    }
}
