//! カナ別成績 (frmRomeBetu)。元ソフトと同じ配置で別ウィンドウに描く (ClientSize 9840x5715 twips)。
//!
//! 集計は frmMain.proc_5733D0 (完走時に Bptn*.log へ積む処理) の移植:
//!   * 出題ローマ字を先頭から見て、母音 (a i u e o) か「ん」(n でパターン '1' / '2') で 1 カナを区切る。
//!     `_` (語の区切り) と `-` (長音) は数えない。促音 (kka など) は該当カナなしで捨てられる
//!   * 1 カナの値 = その打鍵時間の合計 / 打鍵数 (秒/打)。ミスは位置ごとのミスロス (> 0 のみ) の合計 / 打鍵数
//!   * 先頭のカナ (0 番目: 初速を含む) は使わない。400 打目で切れた末尾は通常タイム 0 として積まれる
//!   * 異表記 (si / shi、tu / tsu、zya / ja / jya …) は同じカナ・行へまとめる。拗音 10 枠はモードごとに違う
//!   * 最近の値をカナ 50・母音 200・行 100 個まで持つ (新しい順)
//!
//! 表示 (frmRomeBetu.Form_Load / proc_516C90 / proc_51DCE4 / proc_51F324) は、新しい順に 0 でない値を
//! 数えて平均する (途中に 0 があればそこまで)。グラフの長さは各欄の最大値に対する割合。

pub use twelljr_core::kana::*;
use crate::classic::{face, P, Al, romaji_color};
use crate::detail::frame_c;
use crate::fonts::{GOTHIC, PGOTHIC};
use crate::stats::vb_fixed;
use crate::words::Mode;
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};

pub const CLIENT_W: f32 = 9840.0 / 15.0;
pub const CLIENT_H: f32 = 5715.0 / 15.0;


/// VB の色 (&H00BBGGRR)
const fn bgr(v: u32) -> Color32 {
    Color32::from_rgb((v & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, ((v >> 16) & 0xFF) as u8)
}
/// 速い (16706262 = #D6EAFE)
const FAST: Color32 = bgr(16706262);
/// 遅い (15784190 = #FED8F0)
const SLOW: Color32 = bgr(15784190);
/// データなし (8421504 = #808080)
const GRAY: Color32 = bgr(8421504);
const RED: Color32 = bgr(255);


#[derive(Default)]
pub struct State {
    /// 0 = 1 ページ目 (ア〜ン)、1 = 2 ページ目 (ラ〜拗音)
    page: usize,
    /// 「ミス」表示
    miss: bool,
    pos: Option<Pos2>,
    data: Option<(Mode, Stats, Marks)>,
}

impl State {
    pub fn open(&mut self) {
        *self = State::default();
    }
}

/// ウィンドウのタイトル (漢字は「漢　字」、ことわざは原版どおり「カナ字別成績」)
fn title(m: Mode) -> &'static str {
    match m {
        Mode::Kihon => "カナ別成績 〔 基本常用語 〕",
        Mode::Katakana => "カナ別成績 〔 カタカナ語 〕",
        Mode::Kanji => "カナ別成績 〔 漢\u{3000}字 〕",
        Mode::Kotowaza => "カナ字別成績 〔 慣用句・ことわざ 〕",
    }
}

pub fn show(app: &mut crate::app::App, ctx: &egui::Context) {
    if !app.windows.kana {
        return;
    }
    let mode = app.mode;
    let st = &mut app.view.kana;
    if st.data.as_ref().is_none_or(|d| d.0 != mode) {
        let s = Stats::from_store(&app.store, mode);
        let m = Marks::new(&s);
        st.data = Some((mode, s, m));
    }
    if st.pos.is_none() {
        st.pos = ctx.input(|i| {
            let outer = i.viewport().outer_rect?;
            Some(outer.center() - Vec2::new(CLIENT_W / 2.0, CLIENT_H / 2.0 + 16.0))
        });
    }
    let mut builder = egui::ViewportBuilder::default()
        .with_title(title(mode))
        .with_inner_size([CLIENT_W, CLIENT_H])
        .with_resizable(false)
        .with_maximize_button(false)
        .with_minimize_button(false)
        .with_active(true);
    if let Some(p) = st.pos {
        builder = builder.with_position(p);
    }
    let mut close = false;
    ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("twelljr-kana"), builder, |ui, _class| {
        if ui.input(|i| i.viewport().close_requested()) {
            close = true;
        }
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(face())).show(ui, |ui| {
            if body(&mut app.view.kana, mode, ui) {
                close = true;
            }
        });
    });
    if close {
        app.windows.kana = false;
    }
}

/// CommandButton (Enabled = False は灰色の浮き彫り文字で押せない)
pub(crate) fn button(ui: &mut egui::Ui, g: &P, r: Rect, label: &str, enabled: bool, default: bool) -> bool {
    if enabled {
        return crate::detail::button(ui, g, r, label, default).clicked();
    }
    g.button_face(r, false, false, false);
    let tr = Rect::from_min_size(r.min + Vec2::new(0.0, (r.height() - 16.0) / 2.0), r.size());
    g.text(tr.translate(Vec2::splat(1.0)), label, PGOTHIC, 9.0, Color32::WHITE, Al::C, false);
    g.text(tr, label, PGOTHIC, 9.0, Color32::from_gray(160), Al::C, false);
    false
}

/// Shape (BorderStyle 1・BackStyle 1)。幅 0 でも枠の 1px は残る
fn bar(g: &P, r: Rect, fill: Color32, border: Color32) {
    let r = Rect::from_min_size(r.min, Vec2::new(r.width().max(1.0), r.height()));
    g.p.rect_filled(r, 0.0, fill);
    g.p.rect_stroke(r, 0.0, Stroke::new(1.0, border), egui::StrokeKind::Inside);
}

fn tip(ui: &mut egui::Ui, r: Rect, id: (&str, usize), n: Option<usize>) {
    if let Some(n) = n {
        ui.interact(r, ui.scope_id().with(id), Sense::hover()).on_hover_text(format!("サンプル数\u{3000}{n}"));
    }
}

fn body(st: &mut State, mode: Mode, ui: &mut egui::Ui) -> bool {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(CLIENT_W, CLIENT_H), Sense::hover());
    let painter = ui.painter_at(rect);
    let g = P { p: &painter, o: rect.min };
    g.fill(rect, face());
    let Some((_, stats, marks)) = st.data.as_ref() else { return false };
    let black = Color32::BLACK;
    let bar_color = if st.miss { RED } else { romaji_color(mode) };
    let val = |c: &Cell| if st.miss { c.loss } else { c.normal };

    // 母音別・行別: 表示値は通常タイムで灰色を決め、ミス表示でもそのまま (proc_51F324 は灰色を付け直さない)
    let vmax = stats.vowel.iter().map(val).fold(0.0, f64::max);
    let rmax = stats.row.iter().map(val).fold(0.0, f64::max);
    let mut boin = |frame: (f32, f32), lx: f32, tx: f32, gx: f32, full: f32, j: usize, label: &str, c: &Cell, max: f64, bg: Color32| {
        let y = 390.0 + 240.0 * j as f32;
        let at = |x: f32, y: f32, w: f32, h: f32| g.r(frame.0 + x, frame.1 + y, w, h);
        let caption = if max == 0.0 { "0.000".to_string() } else { vb_fixed(val(c), 3) };
        let gray = vb_fixed(c.normal, 3) == "0.000";
        let ink = if gray { GRAY } else { black };
        let lr = at(lx, y, 180.0, 180.0);
        g.text(lr, label, PGOTHIC, 9.0, ink, Al::C, false);
        tip(ui, lr, (label, lx as usize + j), (max != 0.0).then_some(c.n));
        g.text(at(tx, y, 450.0, 180.0), &caption, GOTHIC, 9.0, ink, Al::L, false);
        let w = if max == 0.0 { 0.0 } else { (full as f64 * val(c) / max) as f32 };
        bar(&g, at(gx, y + 15.0, w, 135.0), bg, if gray { GRAY } else { black });
    };
    frame_c(&g, g.r(270.0, 225.0, 2505.0, 1785.0), Some("母音別"), black);
    for (j, c) in stats.vowel.iter().enumerate() {
        let bg = match () {
            _ if st.miss => bar_color,
            _ if j == marks.vowel_slow => SLOW,
            _ if j == marks.vowel_fast => FAST,
            _ => bar_color,
        };
        boin((270.0, 225.0), 255.0, 555.0, 1140.0, 1110.0, j, VOWEL_LABEL[j], c, vmax, bg);
    }
    frame_c(&g, g.r(2910.0, 225.0, 6660.0, 1785.0), Some("行別"), black);
    for (j, c) in stats.row.iter().enumerate() {
        // 塗る順: 速い 1 番 → 遅い 1 番 → 遅い 2 番 → 速い 2 番 (後から塗った色が残る)
        let mut bg = bar_color;
        if !st.miss {
            for (k, col) in [(marks.row_fast[0], FAST), (marks.row_slow[0], SLOW), (marks.row_slow[1], SLOW), (marks.row_fast[1], FAST)] {
                if k == j {
                    bg = col;
                }
            }
        }
        let col = j / 5;
        let (lx, tx, gx) = [(255.0, 575.0, 1165.0), (2400.0, 2715.0, 3300.0), (4530.0, 4835.0, 5415.0)][col];
        boin((2910.0, 225.0), lx, tx, gx, 990.0, j % 5, ROW_LABEL[j], c, rmax, bg);
    }

    // カナ別 (1 ページ 40 カナ)
    let (fx, fy) = (270.0, 2160.0);
    frame_c(&g, g.r(fx, fy, 8310.0, 3270.0), Some("カナ別"), black);
    let kmax = stats.kana.iter().map(val).fold(0.0, f64::max);
    const YS: [f32; 10] = [390.0, 630.0, 870.0, 1110.0, 1350.0, 1860.0, 2100.0, 2340.0, 2580.0, 2820.0];
    for slot in 0..40 {
        let k = st.page * 40 + slot;
        let c = &stats.kana[k];
        let (col, j) = (slot / 10, slot % 10);
        let lx = [255.0, 2265.0, 4275.0, 6270.0][col];
        let tx = [555.0, 2565.0, 4575.0, 6585.0][col];
        let gx = [1140.0, 3150.0, 5160.0, 7170.0][col];
        let lw = if col == 3 { 225.0 } else { 180.0 };
        let at = |x: f32, y: f32, w: f32, h: f32| g.r(fx + x, fy + y, w, h);
        let y = YS[j];
        let caption = if kmax == 0.0 { "0.000".to_string() } else { vb_fixed(val(c), 3) };
        // 通常は表示が 0.000、ミスはサンプル数 0 で灰色
        let gray = if st.miss { c.n == 0 } else { caption == "0.000" };
        let ink = if gray { GRAY } else { black };
        let lr = at(lx, y, lw, 180.0);
        let label = kana_label(k, mode);
        g.text(lr, label, PGOTHIC, 9.0, ink, Al::C, false);
        tip(ui, lr, ("kana", k), (kmax != 0.0).then_some(c.n));
        g.text(at(tx, y, 450.0, 180.0), &caption, GOTHIC, 9.0, ink, Al::L, false);
        let mut bg = bar_color;
        if !st.miss {
            for v in 0..5 {
                if marks.kana_fast[v] == k {
                    bg = FAST;
                }
                if marks.kana_slow[v] == k {
                    bg = SLOW;
                }
            }
        }
        let w = if kmax == 0.0 { 0.0 } else { (885.0 * val(c) / kmax) as f32 };
        bar(&g, at(gx, y + 15.0, w, 135.0), bg, if gray { GRAY } else { black });
    }

    // 右側: ページ (1 / 2) と ﾐｽ の表示、ボタン
    let red_if = |b: bool| if b { RED } else { black };
    g.text(g.r(8805.0, 2310.0, 180.0, 180.0), "1", PGOTHIC, 9.0, red_if(st.page == 0), Al::C, true);
    g.text(g.r(9075.0, 2310.0, 180.0, 180.0), "2", PGOTHIC, 9.0, red_if(st.page == 1), Al::C, true);
    g.text(g.r(9330.0, 2310.0, 240.0, 180.0), "ﾐｽ", PGOTHIC, 9.0, red_if(st.miss), Al::C, true);
    for y in [2640.0, 3720.0] {
        let r = g.r(8760.0, y, 795.0, 15.0);
        g.p.line_segment([Pos2::new(r.left(), r.top() + 0.5), Pos2::new(r.right(), r.top() + 0.5)], Stroke::new(1.0, Color32::WHITE));
    }
    if button(ui, &g, g.r(8760.0, 2760.0, 810.0, 375.0), "前へ", st.page == 1, false) {
        st.page = 0;
    }
    if button(ui, &g, g.r(8760.0, 3240.0, 810.0, 375.0), "次へ", st.page == 0, false) {
        st.page = 1;
    }
    if button(ui, &g, g.r(8760.0, 3840.0, 810.0, 375.0), "通常", st.miss, false) {
        st.miss = false;
    }
    if button(ui, &g, g.r(8760.0, 4320.0, 810.0, 375.0), "ミス", !st.miss, false) {
        st.miss = true;
    }
    let ok = button(ui, &g, g.r(8760.0, 5040.0, 810.0, 375.0), "OK", true, true);
    ok || ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space))
}
