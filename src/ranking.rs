//! TOP 15 RANKING (FormT)。元ソフトと同じ配置で別ウィンドウに描く (ClientSize 9840x5715 twips)。
//!
//! 表示内容は FormT.Form_Load (FormEvent6) と proc_559EEC の移植:
//!   * 上段 … タイム順 15 件。同タイムは同順位 (lblJuni)。名前欄は新記録ダイアログのメモ
//!     (空なら達成時刻 hh:mm:ss)。ラップのうち TOP Lap 10 に入っているものは下線
//!   * 今回の記録 (g_630048, g_63004A = 0 のときだけ) は赤。Timer1 (100ms) で
//!     列ごとに白 → 赤と塗り直すアニメーションをする
//!   * 下段 … TOP Lap 10 (+ Possible = 1〜8 位の合計とそのレベル)。今回のラップは赤
//!   * 右下の数字 (Label12) … 基本常用語は 512000 − 最高タイム(ms)×2、他は 256000 − 最高タイム(ms)
//!
//! キー操作は Form_KeyDown (FormEvent15):
//!   * F1 (proc_513AF8) … タイム ⇔ スピード (24000 / タイム)、ラップ ⇔ レベル (ラップ×8 のレベル)
//!   * F2 (proc_53896C) … 下段を TOP Lap 10 → Top Speed 10 → Worst Speed 10 → First Speed 10 と切替
//!   * F3 (proc_52C0D8 / proc_528ED4) … 下段をレベル表示 (First Speed 10 では無効)
//!
//! OK (Command1_Click) で閉じ、今回の記録から開いたときは記録詳細へ進む。

use crate::classic::{Al, face, P, romaji_color};
use crate::detail::{button, frame, level_font};
use crate::fonts::{GOTHIC, PGOTHIC};
use crate::records::{MissFilter, Store, TrialRecord};
use crate::stats::{level, vb_fixed};
use crate::words::Mode;
use chrono::NaiveDateTime;
use eframe::egui::{self, Color32, FontFamily, FontId, Rect, Sense, Stroke, Vec2};
use std::time::{Duration, Instant};

pub const CLIENT_W: f32 = 9840.0 / 15.0;
pub const CLIENT_H: f32 = 5715.0 / 15.0;

/// VB の色 (&H00BBGGRR)
const fn bgr(v: u32) -> Color32 {
    Color32::from_rgb((v & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, ((v >> 16) & 0xFF) as u8)
}
const RED: Color32 = bgr(255);
/// lblMiss の ForeColor
const MAROON: Color32 = bgr(0x80);
/// Label10 / Label11 (Possible)
const POSSIBLE: Color32 = bgr(0x400040);
/// Label12
const SCORE: Color32 = bgr(0x400000);

/// 下段の表示 (Label4(1) の Caption)
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LapView {
    #[default]
    TopLap,
    TopSpeed,
    WorstSpeed,
    FirstSpeed,
}

impl LapView {
    fn title(self) -> &'static str {
        match self {
            LapView::TopLap => "TOP Lap 10",
            LapView::TopSpeed => "Top Speed 10",
            LapView::WorstSpeed => "Worst Speed 10",
            LapView::FirstSpeed => "First Speed 10",
        }
    }
    fn next(self) -> Self {
        match self {
            LapView::TopLap => LapView::TopSpeed,
            LapView::TopSpeed => LapView::WorstSpeed,
            LapView::WorstSpeed => LapView::FirstSpeed,
            LapView::FirstSpeed => LapView::TopLap,
        }
    }
}

#[derive(Default)]
pub struct State {
    /// g_63004A = 0: 今回の記録を TOP15 に入れた直後に開いた (OK で記録詳細へ進む)
    pub from_trial: bool,
    /// m132: F1 (タイム → スピード、ラップ → レベル)
    speed: bool,
    lap_view: LapView,
    /// m164: F3 (下段をレベル表示)
    level: bool,
    /// Timer1 の開始時刻
    anim: Option<Instant>,
    cache: Option<(Key, Table)>,
}

impl State {
    /// フォームを読み込み直す (元は開くたびに Load される)
    pub fn open(&mut self, from_trial: bool) {
        *self = State { from_trial, anim: from_trial.then(Instant::now), ..Default::default() };
    }
}

type Key = (Mode, usize, Option<NaiveDateTime>, String);

struct Row {
    name: String,
    time: f64,
    laps: Vec<f64>,
    misses: u32,
    date: String,
}

/// 下段の値 (上位 10 件) と、そのうち今回の記録の位置 (m88(101..105).m8(7))
#[derive(Default)]
struct Ten {
    v: Vec<f64>,
    new: Option<usize>,
}

struct Table {
    rows: Vec<Row>,
    /// 今回の記録の行 (g_630048)
    new_row: Option<usize>,
    laps: Vec<f64>,
    top_speed: Ten,
    worst_speed: Ten,
    first: Ten,
}

fn ms(t: f64) -> i64 {
    (t * 1000.0).round() as i64
}

impl Table {
    fn new(store: &Store, mode: Mode, from_trial: bool) -> Table {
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
    fn lap_caption(&self, view: LapView, i: usize) -> String {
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
    fn lap_level(&self, view: LapView, i: usize) -> Option<(String, &'static str)> {
        let (v, lap) = match view {
            LapView::TopLap => (self.laps.get(i).copied(), true),
            LapView::TopSpeed => (self.top_speed.v.get(i).copied(), false),
            LapView::WorstSpeed => (self.worst_speed.v.get(i).copied(), false),
            LapView::FirstSpeed => return None,
        };
        let Some(v) = v.filter(|&v| v > 0.0 && (!lap || v <= 99.0)) else {
            return Some(("-".into(), PGOTHIC));
        };
        // ラップは 8 倍、スピード (打/分) は 400 打にかかる秒数
        let t = if lap { v * 8.0 } else { 24000.0 / v };
        Some((level(t).to_string(), level_font(t)))
    }

    /// TOP Lap 10 のうち今回のラップを赤にする (Form_Load 0CFC〜: 同じ値は 1 回だけ使う)
    fn lap_red(&self) -> [bool; 10] {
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
    fn possible(&self) -> Option<f64> {
        (self.laps.len() >= 8).then(|| self.laps[..8].iter().sum())
    }

    /// Label12
    fn score(&self, mode: Mode) -> i64 {
        let Some(best) = self.rows.first().map(|r| ms(r.time)) else { return 0 };
        let v = if mode == Mode::Kihon { 512000 - best * 2 } else { 256000 - best };
        v.max(0)
    }
}

/// TOP15 ウィンドウを出す
pub fn show(app: &mut crate::app::App, ctx: &egui::Context) {
    // コンパクトモードから開いたときはメイン画面の左上に重ねる (frmMain の F5 / mnuTopLP_Click)
    let at = crate::compact::open_pos(ctx, "top15", app.windows.top15, app.settings.compact, egui::vec2(CLIENT_W, CLIENT_H));
    if !app.windows.top15 {
        return;
    }
    // 大きさは論理座標で渡す (egui が拡大率を掛ける)
    let mut builder = egui::ViewportBuilder::default()
        .with_title("タイプウェル国語Ｒ")
        .with_inner_size([CLIENT_W, CLIENT_H])
        .with_resizable(false)
        .with_maximize_button(false)
        .with_minimize_button(false)
        .with_active(true);
    if let Some(p) = at {
        builder = builder.with_position(p);
    }
    let mut close = false;
    let mut ok = false;
    ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("twelljr-top15"), builder, |ui, _class| {
        if ui.input(|i| i.viewport().close_requested()) {
            close = true;
        }
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(face())).show(ui, |ui| {
            if body(app, ui) {
                ok = true;
            }
        });
    });
    if close || ok {
        app.windows.top15 = false;
        app.view.top.cache = None;
        // Command1_Click: 今回の記録から開いたときは記録詳細へ
        if ok && app.view.top.from_trial && app.settings.show_detail {
            app.view.detail.kind = crate::detail::Kind::Auto;
            app.windows.detail = true;
        }
        app.view.top.from_trial = false;
    }
}

/// ラベル 1 つ。clip の外は切り取る (幅の足りない数値は元ソフトでも左が欠ける)。
/// ＭＳ フォントの無い環境では代わりのフォントの方が幅広いので、はみ出す分は 85% まで縮めてから切る。
/// AutoSize のラベルは clip = None (切らない)
#[allow(clippy::too_many_arguments)]
fn label(g: &P, r: Rect, clip: Option<Rect>, s: &str, fam: &str, pt: f32, c: Color32, al: Al, bold: bool, underline: bool) {
    if s.is_empty() {
        return;
    }
    let width = |pt: f32| {
        let font = FontId::new(pt * 96.0 / 72.0, FontFamily::Name(fam.into()));
        g.p.layout_no_wrap(s.to_string(), font, c).size().x
    };
    let mut pt = pt;
    let mut r = r;
    let clip = match clip {
        Some(cl) => {
            let w = width(pt);
            if w > r.width() {
                let f = (r.width() / w).max(0.85);
                // 文字の下端をそろえる
                r = r.translate(Vec2::new(0.0, pt * (1.0 - f) * 96.0 / 72.0 * 0.8));
                pt *= f;
            }
            r.intersect(cl).intersect(g.p.clip_rect())
        }
        None => g.p.clip_rect(),
    };
    let p = g.p.with_clip_rect(clip);
    let cg = P { p: &p, o: g.o };
    cg.text(r, s, fam, pt, c, al, bold);
    if underline {
        let size = pt * 96.0 / 72.0;
        let w = width(pt);
        let (x0, x1) = match al {
            Al::L => (r.left(), r.left() + w),
            Al::R => (r.right() - w, r.right()),
            Al::C => (r.center().x - w / 2.0, r.center().x + w / 2.0),
        };
        let y = (r.top() + size * 0.95).floor() + 0.5;
        p.line_segment([egui::pos2(x0, y), egui::pos2(x1, y)], Stroke::new(1.0, c));
    }
}

/// 中身を描く。OK で閉じるとき true
fn body(app: &mut crate::app::App, ui: &mut egui::Ui) -> bool {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(CLIENT_W, CLIENT_H), Sense::hover());
    let painter = ui.painter_at(rect);
    let g = P { p: &painter, o: rect.min };
    g.fill(rect, face());
    let mode = app.mode;
    let st = &mut app.view.top;
    let key: Key = {
        let t = &app.store.modes[&mode].trials;
        (mode, t.len(), t.last().map(|r| r.date), t.last().map(|r| r.memo.clone()).unwrap_or_default())
    };
    if st.cache.as_ref().is_none_or(|c| c.0 != key) {
        st.cache = Some((key.clone(), Table::new(&app.store, mode, st.from_trial)));
    }
    let Some((_, tb)) = st.cache.as_ref() else { return false };
    let theme = romaji_color(mode);

    // ---- キー操作 (Form_KeyDown) とボタン ----
    let (k1, k2, k3, k_ok) = ui.input(|i| {
        (
            i.key_pressed(egui::Key::F1),
            i.key_pressed(egui::Key::F2),
            i.key_pressed(egui::Key::F3),
            i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space),
        )
    });
    let first_speed = st.lap_view == LapView::FirstSpeed;
    // 見出しの帯 (Label1) はボタンより下に描く
    g.sunken(g.r(270.0, 285.0, 9300.0, 390.0), theme);
    g.sunken(g.r(270.0, 4530.0, 8100.0, 345.0), theme);
    // Command2 / Command3 / Command4 (ToolTipText "表示切替")
    let b1 = button(ui, &g, g.r(360.0, 375.0, 210.0, 210.0), "", false).on_hover_text("表示切替").clicked();
    let b2 = button(ui, &g, g.r(360.0, 4605.0, 195.0, 195.0), "", false).on_hover_text("表示切替").clicked();
    let b3 = !first_speed && button(ui, &g, g.r(7725.0, 4605.0, 195.0, 195.0), "", false).on_hover_text("表示切替").clicked();
    if k1 || b1 {
        st.speed = !st.speed;
    }
    if k2 || b2 {
        st.lap_view = st.lap_view.next();
        st.level = false;
    }
    if (k3 || b3) && st.lap_view != LapView::FirstSpeed {
        st.level = !st.level;
    }
    let ok = button(ui, &g, g.r(8700.0, 5040.0, 825.0, 405.0), "OK", true).clicked() || k_ok;

    // Timer1: 今回の行を 1 列ずつ白に、続けて 1 列ずつ赤に戻す (28 回 × 100ms)
    let step = match (st.anim, tb.new_row) {
        (Some(t0), Some(_)) => {
            let n = (t0.elapsed().as_millis() / 100) as usize;
            if n < 28 {
                ui.ctx().request_repaint_after(Duration::from_millis(100 - (t0.elapsed().as_millis() % 100) as u64));
            }
            n.min(28)
        }
        _ => 28,
    };
    let row_color = |row: usize, col: usize, normal: Color32| -> Color32 {
        if tb.new_row != Some(row) {
            normal
        } else if step > col && step <= col + 14 {
            Color32::WHITE
        } else {
            RED
        }
    };

    // ---- 上段の見出し ----
    label(&g, g.r(2640.0, 330.0, 2775.0, 270.0), None, "TOP 15  RANKING", PGOTHIC, 14.25, Color32::WHITE, Al::L, true, false);
    label(&g, g.r(5940.0, 360.0, 2460.0, 270.0), None, mode.label(), GOTHIC, 11.25, Color32::WHITE, Al::L, true, false);
    label(&g, g.r(615.0, 390.0, 315.0, 180.0), None, "[F1]", PGOTHIC, 9.0, Color32::WHITE, Al::L, false, false);
    g.sunken(g.r(270.0, 645.0, 9300.0, 270.0), face());
    let heads: [(f32, &str); 14] = [
        (390.0, "Rk"),
        (930.0, "Name etc."),
        (2730.0, if st.speed { "Speed" } else { "Time" }),
        (3525.0, "Lv"),
        (4050.0, "1"),
        (4590.0, "2"),
        (5130.0, "3"),
        (5670.0, "4"),
        (6210.0, "5"),
        (6750.0, "6"),
        (7290.0, "7"),
        (7830.0, "8"),
        (8250.0, "Ms"),
        (8850.0, "Date"),
    ];
    for (l, s) in heads {
        label(&g, g.r(l, 690.0, 1000.0, 180.0), None, s, PGOTHIC, 9.0, Color32::BLACK, Al::L, false, false);
    }

    // ---- 上段の表 (PictureBox ごとの列) ----
    // (枠の Left, 枠の幅, ラベルの Left, ラベルの幅)
    let mut cols: Vec<(f32, f32, f32, f32)> = vec![
        (270.0, 420.0, 75.0, 255.0),
        (690.0, 1755.0, 80.0, 1860.0),
        (2445.0, 960.0, 75.0, 765.0),
        (3405.0, 405.0, 30.0, 315.0),
    ];
    for k in 0..8 {
        cols.push((3810.0 + 540.0 * k as f32, 555.0, 75.0, 405.0));
    }
    cols.push((8145.0, 405.0, 75.0, 240.0));
    cols.push((8550.0, 1020.0, 90.0, 900.0));
    let mut inner = Vec::new();
    for &(bl, bw, _, _) in &cols {
        let b = g.r(bl, 885.0, bw, 3465.0);
        g.sunken(b, face());
        inner.push(b.shrink(2.0));
    }
    let cell = |c: usize, row: usize| -> Rect {
        let (_, _, cl, cw) = cols[c];
        Rect::from_min_size(inner[c].min + Vec2::new(cl / 15.0, 225.0 * row as f32 / 15.0), Vec2::new(cw / 15.0, 15.0))
    };
    let mut tips: Vec<(Rect, String)> = Vec::new();
    let in_top10 = |l: f64| tb.laps.iter().take(10).any(|&x| x == l);
    let mut juni = 1;
    for row in 0..15 {
        // lblJuni: 同タイムは同じ順位
        if row > 0 {
            let same = matches!((tb.rows.get(row - 1), tb.rows.get(row)), (Some(a), Some(b)) if ms(a.time) == ms(b.time));
            if !same {
                juni = row + 1;
            }
        }
        let c = row_color(row, 0, theme);
        label(&g, cell(0, row), Some(inner[0]), &juni.to_string(), PGOTHIC, 11.25, c, Al::C, false, false);
        let Some(r) = tb.rows.get(row) else { continue };
        label(&g, cell(1, row), Some(inner[1]), &r.name, GOTHIC, 11.25, row_color(row, 1, theme), Al::L, false, false);
        // "#00.0"
        let t = format!("{:0>4}", vb_fixed(if st.speed { 24000.0 / r.time } else { r.time }, 1));
        let c = row_color(row, 2, Color32::BLACK);
        label(&g, cell(2, row), Some(inner[2]), &t, PGOTHIC, 11.25, c, Al::R, true, false);
        tips.push((cell(2, row), format!("{:06.3}", r.time)));
        let c = row_color(row, 3, theme);
        label(&g, cell(3, row), Some(inner[3]), level(r.time), level_font(r.time), 11.25, c, Al::C, false, false);
        for (k, &l) in r.laps.iter().take(8).enumerate() {
            let c = row_color(row, 4 + k, theme);
            let u = in_top10(l);
            if st.speed {
                let t = l * 8.0;
                label(&g, cell(4 + k, row), Some(inner[4 + k]), level(t), level_font(t), 11.25, c, Al::C, false, u);
            } else {
                label(&g, cell(4 + k, row), Some(inner[4 + k]), &vb_fixed(l, 1), PGOTHIC, 11.25, c, Al::R, false, u);
            }
            tips.push((cell(4 + k, row), format!("{l:.3}")));
        }
        let c = row_color(row, 12, MAROON);
        label(&g, cell(12, row), Some(inner[12]), &r.misses.to_string(), PGOTHIC, 11.25, c, Al::R, false, false);
        label(&g, cell(13, row), Some(inner[13]), &r.date, PGOTHIC, 11.25, row_color(row, 13, theme), Al::L, false, false);
    }
    for (i, (r, tip)) in tips.into_iter().enumerate() {
        ui.interact(r, ui.scope_id().with(("tip", i)), Sense::hover()).on_hover_text(tip);
    }

    // ---- 下段: TOP Lap 10 ----
    label(&g, g.r(2640.0, 4560.0, 2055.0, 270.0), None, st.lap_view.title(), PGOTHIC, 12.0, Color32::WHITE, Al::L, true, false);
    label(&g, g.r(4920.0, 4605.0, 1200.0, 195.0), None, mode.label(), GOTHIC, 9.75, Color32::WHITE, Al::L, false, false);
    label(&g, g.r(600.0, 4605.0, 315.0, 180.0), None, "[F2]", PGOTHIC, 9.0, Color32::WHITE, Al::L, false, false);
    if st.lap_view != LapView::FirstSpeed {
        label(&g, g.r(7965.0, 4605.0, 315.0, 180.0), None, "[F3]", PGOTHIC, 9.0, Color32::WHITE, Al::L, false, false);
    }
    g.sunken(g.r(270.0, 4845.0, 8100.0, 270.0), face());
    // Label2: 同じ値が続くときは同じ番号
    let caps: Vec<String> = (0..10).map(|i| tb.lap_caption(st.lap_view, i)).collect();
    let mut nums = vec![String::from("1")];
    for i in 1..10 {
        let tie = caps[i - 1] == caps[i] && caps[i] != "-    " && !caps[i].is_empty();
        nums.push(if tie { nums[i - 1].clone() } else { (i + 1).to_string() });
    }
    let num_x = [600.0, 1260.0, 1950.0, 2640.0, 3330.0, 4020.0, 4695.0, 5400.0, 6090.0, 6765.0];
    for (i, x) in num_x.iter().enumerate() {
        label(&g, g.r(*x, 4905.0, 400.0, 180.0), None, &nums[i], PGOTHIC, 9.0, Color32::BLACK, Al::L, false, false);
    }
    label(&g, g.r(7440.0, 4905.0, 645.0, 180.0), None, "Possible", PGOTHIC, 9.0, Color32::BLACK, Al::L, false, false);
    let red = tb.lap_red();
    let new_idx = match st.lap_view {
        LapView::TopLap => None,
        LapView::TopSpeed => tb.top_speed.new,
        LapView::WorstSpeed => tb.worst_speed.new,
        LapView::FirstSpeed => tb.first.new,
    };
    for i in 0..10 {
        let b = g.r(270.0 + 690.0 * i as f32, 5100.0, 690.0, 330.0);
        g.sunken(b, face());
        let r = g.r(345.0 + 690.0 * i as f32, 5175.0, 570.0, 195.0);
        let c = match st.lap_view {
            LapView::TopLap if red[i] => RED,
            _ if new_idx == Some(i) => RED,
            _ => theme,
        };
        if st.level {
            if let Some((s, f)) = tb.lap_level(st.lap_view, i) {
                label(&g, r, Some(b.shrink(2.0)), &s, f, 9.75, c, Al::C, false, false);
            }
        } else {
            label(&g, r, Some(b.shrink(2.0)), &caps[i], PGOTHIC, 9.75, c, Al::R, false, false);
        }
    }
    let b8 = g.r(7200.0, 5100.0, 795.0, 330.0);
    let b9 = g.r(7995.0, 5100.0, 375.0, 330.0);
    g.sunken(b8, face());
    g.sunken(b9, face());
    if let Some(p) = tb.possible() {
        label(&g, g.r(7215.0, 5175.0, 735.0, 195.0), Some(b8), &format!("{p:.3}"), PGOTHIC, 9.75, POSSIBLE, Al::R, false, false);
        label(&g, g.r(8055.0, 5175.0, 255.0, 195.0), Some(b9), level(p), level_font(p), 9.75, POSSIBLE, Al::C, false, false);
    }

    // ---- Frame1 / Label12 ----
    frame(&g, g.r(8550.0, 4445.0, 1035.0, 480.0), None);
    let score = tb.score(mode).to_string();
    label(&g, g.r(8640.0, 4595.0, 810.0, 240.0), Some(rect), &score, PGOTHIC, 12.0, SCORE, Al::R, false, false);
    ok
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(laps: Vec<f64>, rows: Vec<(f64, Vec<f64>)>, new_row: Option<usize>) -> Table {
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
    fn possible_and_score() {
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
    fn score_first_record() {
        let t = table(vec![], vec![(63.417, vec![])], None);
        assert_eq!(t.score(Mode::Kihon), 385166);
        assert_eq!(t.score(Mode::Katakana), 256000 - 63417);
    }

    #[test]
    fn same_value_marked_once() {
        let t = table(vec![5.0, 5.0, 6.0], vec![(50.0, vec![5.0, 7.0])], Some(0));
        assert_eq!(&t.lap_red()[..3], &[true, false, false]);
    }
}
