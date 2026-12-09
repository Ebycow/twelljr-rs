//! 総合成績 (frmSougou)。元ソフトと同じ配置で別ウィンドウに描く (ClientSize 8310x4440 twips)。
//!
//! 計算は frmSougou.proc_58263C / proc_584A70 / proc_511398 の移植
//! (逆コンパイラの呼び先表示は midx が 2 ずれているので、意味から呼び先を確定した):
//!   * 各モードの成績 … 通常 = TOP15 の 1 位、ミス１％以内 = ノーミス最高と 1-4 ミス最高の速い方、
//!     ノーミス = ノーミス最高。タイムが 0 か 256 秒超なら「-」でポイント 0
//!   * ポイント … 基本常用語 (256000 − タイム(ms)) × 2、他のモードは 256000 − タイム(ms)
//!   * 総合レベル … (基本×2 + カタカナ + 漢字 + ことわざ) / 5 秒のレベル (4 モードとも記録があるとき)
//!   * 上のレベルまであと … レベルごとの閾値 − 合計ポイント (+1)。▼ はレベルの幅の中の位置
//!   * Machine / Genius / Professional / Amateur … 合計が 110 万 / 100 万 / 90 万を超えるか
//!
//! キー操作 (Form_KeyDown): F2 で 通常 → ミス１％以内 → ノーミス を切り替える。

pub use twelljr_core::sougou::*;
use crate::classic::{Al, face, P, romaji_color};
use crate::detail::{button, frame_c, level_font};
use crate::fonts::{GOTHIC, PGOTHIC};
use crate::stats::level;
use crate::words::Mode;
use eframe::egui::{self, Color32, FontFamily, FontId, Pos2, Rect, Sense, Stroke, Vec2};

pub const CLIENT_W: f32 = 8310.0 / 15.0;
pub const CLIENT_H: f32 = 4440.0 / 15.0;

/// VB の色 (&H00BBGGRR)
const fn bgr(v: u32) -> Color32 {
    Color32::from_rgb((v & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, ((v >> 16) & 0xFF) as u8)
}
const DATE: Color32 = bgr(0x404040);
const DARK: Color32 = bgr(0x400000);
const NAVY: Color32 = bgr(0x800000);
const MAROON: Color32 = bgr(0x80);
const RED: Color32 = bgr(0xFF);
const CLASS: Color32 = bgr(0x61370A);


/// 2 文字のレベルは ＭＳ ゴシック、1 文字と「-」は ＭＳ Ｐゴシック
fn band_font(s: &str) -> &'static str {
    if s.len() >= 2 { GOTHIC } else { PGOTHIC }
}

#[derive(Default)]
pub struct State {
    /// m52: 0 = 通常, 1 = ミス１％以内, 2 = ノーミス
    view: u8,
    pos: Option<Pos2>,
}

impl State {
    pub fn open(&mut self) {
        *self = State::default();
    }
}


/// 総合成績ウィンドウを出す
pub fn show(app: &mut crate::app::App, ctx: &egui::Context) {
    if !app.windows.overall {
        return;
    }
    let compact = app.settings.compact;
    let st = &mut app.view.sougou;
    if st.pos.is_none() {
        // 元はメイン画面の中央に重ねる。コンパクトモードでは画面からはみ出さないように戻す (mnuSougouP_Click)
        st.pos = ctx.input(|i| {
            let outer = i.viewport().outer_rect?;
            Some(outer.center() - Vec2::new(CLIENT_W / 2.0, CLIENT_H / 2.0 + 16.0))
        });
        if compact && let Some(p) = st.pos {
            st.pos = Some(crate::compact::clamp_pos(ctx, p, Vec2::new(CLIENT_W, CLIENT_H)));
        }
    }
    let title = match st.view {
        0 => "タイプウェル国語Ｒ　　総合成績",
        1 => "タイプウェル国語Ｒ　　ミス１％以内総合成績",
        _ => "タイプウェル国語Ｒ　　ノーミス総合成績",
    };
    let mut builder = egui::ViewportBuilder::default()
        .with_title(title)
        .with_inner_size([CLIENT_W, CLIENT_H])
        .with_resizable(false)
        .with_maximize_button(false)
        .with_minimize_button(false)
        .with_active(true);
    if let Some(p) = st.pos {
        builder = builder.with_position(p);
    }
    let mut close = false;
    ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("twelljr-sougou"), builder, |ui, _class| {
        if ui.input(|i| i.viewport().close_requested()) {
            close = true;
        }
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(face())).show(ui, |ui| {
            if body(app, ui) {
                close = true;
            }
        });
    });
    if close {
        app.windows.overall = false;
    }
}

#[allow(clippy::too_many_arguments)]
fn text(g: &P, r: Rect, s: &str, fam: &str, pt: f32, c: Color32, al: Al, bold: bool) {
    g.text(r, s, fam, pt, c, al, bold);
}

/// 無効 (Enabled = False) のラベル: 灰色の文字に白い影
fn disabled_text(g: &P, r: Rect, s: &str) {
    text(g, r.translate(Vec2::splat(1.0)), s, PGOTHIC, 9.0, Color32::WHITE, Al::C, false);
    text(g, r, s, PGOTHIC, 9.0, Color32::from_gray(160), Al::C, false);
}

/// 中身を描く。OK で閉じるとき true
fn body(app: &mut crate::app::App, ui: &mut egui::Ui) -> bool {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(CLIENT_W, CLIENT_H), Sense::hover());
    let painter = ui.painter_at(rect);
    let g = P { p: &painter, o: rect.min };
    g.fill(rect, face());
    let st = &mut app.view.sougou;
    if ui.input(|i| i.key_pressed(egui::Key::F2)) {
        st.view = (st.view + 1) % 3;
    }
    let sum = Summary::new(&app.store, st.view);
    let black = Color32::BLACK;

    // ---- Frame2: 各モードの成績 ----
    let (fx, fy) = (240.0, 210.0);
    let at = |x: f32, y: f32, w: f32, h: f32| g.r(fx + x, fy + y, w, h);
    let cap = match st.view {
        0 => "各モードの成績",
        1 => "各モードのミス１％以内成績",
        _ => "各モードのノーミス成績",
    };
    frame_c(&g, g.r(fx, fy, 7815.0, 2065.0), Some(cap), black);
    // Label14(1) は枠の上辺に重なる (背景で線を隠す)
    {
        let s = " [F2]で通常⇔ミス１％以内⇔ノーミス切替 ";
        let font = FontId::new(12.0, FontFamily::Name(PGOTHIC.into()));
        let w = g.p.layout_no_wrap(s.to_string(), font, black).size().x;
        let r = at(4350.0, 15.0, 0.0, 180.0);
        g.fill(Rect::from_min_size(r.min, Vec2::new(w, 14.0)), face());
        text(&g, r, s, PGOTHIC, 9.0, black, Al::L, false);
    }
    let time_x = [420.0, 2250.0, 4080.0, 5910.0];
    let sec_x = [1230.0, 3090.0, 4890.0, 6720.0];
    let lv_x = [1680.0, 3510.0, 5340.0, 7155.0];
    let pt_x = [1110.0, 2940.0, 4770.0, 6600.0];
    let date_x = [855.0, 2685.0, 4515.0, 6345.0];
    let names = ["基本常用語", "カタカナ語", "漢　字", "慣用句・ことわざ"];
    for (i, m) in Mode::ALL.iter().enumerate() {
        let c = romaji_color(*m);
        let x0 = 240.0 + 1830.0 * i as f32;
        g.sunken(at(x0, 390.0, 1830.0, 375.0), c);
        text(&g, at(x0 + 60.0, 480.0, 1710.0, 240.0), names[i], GOTHIC, 9.0, Color32::WHITE, Al::C, false);
        let bx = at(x0, 750.0, 1830.0, 1020.0);
        g.sunken(bx, face());
        let cell = &sum.cells[i];
        let (t, lv, lv_font) = match cell.time {
            Some(t) if t > 0.0 && t < 999.0 => {
                let (lv, f) = if cell.point.is_some_and(|p| p > 0) { (level(t), level_font(t)) } else { ("-", PGOTHIC) };
                (format!("{t:.3}"), lv, f)
            }
            _ => ("- ".to_string(), "-", PGOTHIC),
        };
        text(&g, at(time_x[i], 855.0, 765.0, 225.0), &t, PGOTHIC, 11.25, c, Al::R, false);
        text(&g, at(sec_x[i], 885.0, 195.0, 195.0), "秒", PGOTHIC, 9.75, c, Al::L, false);
        text(&g, at(lv_x[i] - 200.0, 855.0, 610.0, 225.0), lv, lv_font, 11.25, c, Al::C, false);
        text(&g, at(time_x[i], 1200.0, 585.0, 180.0), "ポイント", PGOTHIC, 9.0, black, Al::L, false);
        let pr = at(pt_x[i], 1155.0, 855.0, 255.0);
        g.sunken(pr, Color32::WHITE);
        let p = match cell.point {
            Some(v) => v.to_string(),
            None => "- ".into(),
        };
        text(&g, pr.shrink2(Vec2::new(3.0, 1.0)), &p, PGOTHIC, 9.75, black, Al::R, false);
        let d = if cell.time.is_some_and(|t| t > 0.0 && t < 999.0) { cell.date.as_str() } else { "-" };
        text(&g, at(date_x[i] - 200.0, 1500.0, 1060.0, 180.0), d, PGOTHIC, 9.0, DATE, Al::C, false);
    }

    // ---- Frame1: 総合成績 ----
    let (fx, fy) = (240.0, 2430.0);
    let at = |x: f32, y: f32, w: f32, h: f32| g.r(fx + x, fy + y, w, h);
    let cap = match st.view {
        0 => "総合成績",
        1 => "ミス１％以内総合成績",
        _ => "ノーミス総合成績",
    };
    frame_c(&g, g.r(fx, fy, 6690.0, 1725.0), Some(cap), black);
    g.sunken(at(270.0, 360.0, 1335.0, 1110.0), face());
    text(&g, at(420.0, 540.0, 765.0, 180.0), "【ポイント】", PGOTHIC, 9.0, black, Al::L, false);
    let tr = at(390.0, 810.0, 1095.0, 300.0);
    g.sunken(tr, Color32::WHITE);
    text(&g, tr.shrink2(Vec2::new(3.0, 2.0)), &sum.total.to_string(), PGOTHIC, 11.25, black, Al::R, true);
    text(&g, at(612.0 - 200.0, 1188.0, 1048.0, 180.0), &sum.latest, PGOTHIC, 9.0, black, Al::C, false);
    text(&g, at(3825.0, 390.0, 675.0, 180.0), "【レベル】", PGOTHIC, 9.0, black, Al::L, false);

    let label10 = |s: &str| {
        let r = at(2670.0, 720.0, 3135.0, 375.0);
        let font = FontId::new(12.0, FontFamily::Name(GOTHIC.into()));
        let galley = g.p.layout(s.to_string(), font, MAROON, r.width());
        g.p.galley(r.min, galley, MAROON);
    };
    match (sum.level, sum.remaining()) {
        (Some("ZS"), _) => label10("レベルＺＳに到達しました！あなたは人間ではありません。"),
        (Some(lv), Some((b, rest, pos))) => {
            // 線と目盛り (Line1 / Line2 / Line3)
            let y = g.o.y + 985.0 / 15.0 + fy / 15.0;
            let x = |t: f32| g.o.x + (fx + t) / 15.0;
            g.p.line_segment([Pos2::new(x(1830.0), y), Pos2::new(x(6390.0), y)], Stroke::new(2.0, NAVY));
            for lx in [2520.0, 5700.0] {
                let (y0, y1) = (g.o.y + (fy + 870.0) / 15.0, g.o.y + (fy + 1080.0) / 15.0);
                g.p.line_segment([Pos2::new(x(lx) + 0.5, y0), Pos2::new(x(lx) + 0.5, y1)], Stroke::new(1.0, NAVY));
            }
            text(&g, at(1980.0, 570.0, 420.0, 300.0), b.1, band_font(b.1), 11.25, DARK, Al::C, true);
            text(&g, at(5850.0, 570.0, 420.0, 300.0), b.2, band_font(b.2), 11.25, DARK, Al::C, true);
            // 現在のレベルの枠: ▼ が右寄り (あと半分以上) なら左の枠、そうでなければ右の枠
            let left_box = pos.is_some_and(|p| p > 0.5);
            let bx = if left_box { 3120.0 } else { 4680.0 };
            let br = at(bx, 480.0, 495.0, 345.0);
            g.sunken(br, Color32::WHITE);
            text(&g, br.translate(Vec2::new(0.0, 3.0)), lv, band_font(lv), 12.0, black, Al::C, true);
            if let Some(p) = pos {
                let tx = 2430.0 + 3180.0 * p as f32;
                text(&g, at(tx, 750.0, 225.0, 225.0), "▼", PGOTHIC, 11.25, RED, Al::L, false);
            }
            text(&g, at(2640.0, 1230.0, 1485.0, 180.0), "上のレベルまであと", PGOTHIC, 9.0, black, Al::L, false);
            let rr = at(4200.0, 1200.0, 720.0, 255.0);
            g.sunken(rr, Color32::WHITE);
            text(&g, rr.shrink2(Vec2::new(3.0, 1.0)), &rest.to_string(), PGOTHIC, 9.75, black, Al::R, false);
            text(&g, at(5025.0, 1230.0, 585.0, 180.0), "ポイント", PGOTHIC, 9.0, black, Al::L, false);
        }
        _ => label10("総合レベルを表示するには、すべてのモードで記録を出す必要があります。"),
    }

    // ---- Label11: Machine / Genius / Professional / Amateur ----
    let class = sum.class();
    for (i, (s, x, y)) in [
        ("Machine", 7125.0, 2550.0),
        ("Genius", 7125.0, 2850.0),
        ("Professional", 7095.0, 3150.0),
        ("Amateur", 7125.0, 3450.0),
    ]
    .iter()
    .enumerate()
    {
        let r = g.r(*x - 100.0, *y, 1145.0, 180.0);
        if class == Some(i) {
            text(&g, r, s, PGOTHIC, 9.0, CLASS, Al::C, false);
        } else {
            disabled_text(&g, r, s);
        }
    }

    // ---- OK ----
    let ok = button(ui, &g, g.r(7200.0, 3780.0, 855.0, 375.0), "OK", true).clicked();
    ok || ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space))
}
