//! 補足データ「For Heavy User」(frmHeavy — 記録詳細の F6)。
//!
//! 左側はいま記録詳細で開いている記録 (frmHeavy.Form_FormEvent6):
//!   * 全 / 1〜8 ラップの Time・Lv・Speed
//!   * 参 (w/o) … 遅いラップを 1 本・2 本除いた 7 本・6 本の平均から 400 打を換算
//!
//! 「データ取得」(Command1_Click) で全完走記録を集め、次を出す:
//!   * ％(a) / 順(a) … 同じ番号のラップの中での比率と順位 (全は全タイムの中)
//!   * ％(b) / 順(b) … 全ラップの中での比率と順位
//!   * 右側 … 比較する記録 (最初は各ラップの最高)。1〜9 キーで N 位、0 キーで上位 99 の平均
//!     (このときラップの速い順に ☆ ②〜⑦ ●)
//!
//! 一覧 (元の ListBox) は 9999 件まで、右側の順位は全ラップの 1000 位まで数える (元のまま)。
//! 元はデータ取得の結果を *.twl にキャッシュし、21 マスの進み具合を出すが、ここは毎回すぐ数える。

pub use twelljr_core::heavy::*;
use crate::classic::{Al, P, face, px};
use crate::detail::button;
use crate::fonts::{GOTHIC, PGOTHIC};
use crate::records::{Store, TrialRecord};
use crate::words::Mode;
use eframe::egui::{self, Color32, Rect, Sense, Stroke, Vec2};

/// frmHeavy の ClientSize (9840 x 5760 twips)
pub const CLIENT_W: f32 = 9840.0 / 15.0;
pub const CLIENT_H: f32 = 5760.0 / 15.0;

const RED: Color32 = Color32::from_rgb(255, 0, 0);
const BLUE: Color32 = Color32::from_rgb(0, 0, 255);
/// Shape1 の FillColor (&HC00000)
const BAR: Color32 = Color32::from_rgb(0, 0, 0xC0);

#[derive(Default)]
pub struct State {
    key: Option<(chrono::NaiveDateTime, Mode)>,
    left: Option<Left>,
    got: Option<Got>,
    title: String,
}

impl State {
    pub fn open(&mut self, r: &TrialRecord, detail_title: &str) {
        self.key = Some((r.date, r.mode));
        self.left = Some(Left::new(r));
        self.got = None;
        self.title = format!("{detail_title} 補足データ");
    }

    /// 確認用 (TWELLJR_OPEN=heavy): データ取得を押した状態にする
    pub fn fetch(&mut self, store: &Store, mode: Mode) {
        if let Some(left) = &self.left {
            self.got = Some(Got::new(left, Lists::new(store, mode)));
        }
    }
}

pub fn show(app: &mut crate::app::App, ctx: &egui::Context) {
    if !app.windows.heavy {
        return;
    }
    let mode = app.detail.as_ref().map_or(app.mode, |r| r.mode);
    let builder = egui::ViewportBuilder::default()
        .with_title(app.view.heavy.title.clone())
        .with_inner_size([CLIENT_W, CLIENT_H])
        .with_resizable(false)
        .with_maximize_button(false)
        .with_minimize_button(false)
        .with_active(true);
    let mut close = false;
    let store = &app.store;
    let st = &mut app.view.heavy;
    ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("twelljr-heavy"), builder, |ui, _class| {
        if ui.input(|i| i.viewport().close_requested()) {
            close = true;
        }
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(face())).show(ui, |ui| {
            if body(st, store, mode, ui) {
                close = true;
            }
        });
    });
    if close {
        app.windows.heavy = false;
    }
}

fn body(st: &mut State, store: &Store, mode: Mode, ui: &mut egui::Ui) -> bool {
    let Some(left) = st.left.clone() else { return true };
    let painter = ui.painter().clone();
    let g = P { p: &painter, o: ui.max_rect().min };
    // キー (Form_KeyDown): データ取得後だけ。1〜9 = N 位, 0 = 上位 99 の平均
    if let Some(got) = &mut st.got {
        let keys = [
            egui::Key::Num1,
            egui::Key::Num2,
            egui::Key::Num3,
            egui::Key::Num4,
            egui::Key::Num5,
            egui::Key::Num6,
            egui::Key::Num7,
            egui::Key::Num8,
            egui::Key::Num9,
        ];
        for (n, k) in keys.iter().enumerate() {
            if ui.input(|i| i.key_pressed(*k)) {
                got.compare(n, false);
            }
        }
        if ui.input(|i| i.key_pressed(egui::Key::Num0)) {
            got.compare(99, false);
        }
    }

    // Picture1 (子の座標は 3D 枠の内側 2px から)
    let pic = g.r(300.0, 300.0, 9255.0, 4575.0);
    g.sunken(pic, face());
    let o = pic.min + Vec2::splat(2.0);
    let at = |l: f32, t: f32, w: f32, h: f32| Rect::from_min_size(o + Vec2::new(px(l), px(t)), Vec2::new(px(w), px(h)));
    let ink = Color32::BLACK;
    let head = |x: f32, s: &str| g.text(at(x, 240.0, 1000.0, 180.0), s, PGOTHIC, 9.0, ink, Al::L, false);
    for (x, s) in [(240.0, "行"), (840.0, "Time"), (1590.0, "Lv"), (2160.0, "Speed"), (3150.0, "％(a)"), (3855.0, "順(a)"), (4650.0, "％(b)"), (5355.0, "順(b)"), (7800.0, "Speed"), (8640.0, "順")] {
        head(x, s);
    }
    let got = st.got.as_ref();
    let cap_r = at(6360.0, 240.0, 990.0, 180.0);
    g.text(cap_r, got.map_or("Best Record", |g| g.caption), GOTHIC, 9.0, ink, Al::L, false);
    ui.interact(cap_r, ui.scope_id().with("heavy-cap"), Sense::hover()).on_hover_text("Press Number");
    // Line1
    let ly = o.y + px(3690.0) + 0.5;
    painter.line_segment([egui::pos2(o.x + px(240.0), ly), egui::pos2(o.x + px(8910.0), ly)], Stroke::new(1.0, Color32::from_gray(128)));

    // 白い枠の値 (BorderStyle = 1, Appearance = 0 は 1px の黒枠)
    let boxed = |r: Rect, s: &str, fam: &str, c: Color32, al: Al| {
        g.fill(r, Color32::WHITE);
        painter.rect_stroke(r, 0.0, Stroke::new(1.0, Color32::BLACK), egui::StrokeKind::Inside);
        g.text(r.shrink2(Vec2::new(2.0, 1.0)), s, fam, 9.0, c, al, false);
    };
    let ys: [f32; 11] = [3360.0, 600.0, 930.0, 1260.0, 1590.0, 1920.0, 2250.0, 2580.0, 2910.0, 3840.0, 4080.0];
    // 行の見出し (lblLap)
    for (i, &y) in ys.iter().enumerate() {
        let s = match i {
            0 => "全".to_string(),
            9 | 10 => if i == 9 { "参".into() } else { String::new() },
            k => k.to_string(),
        };
        let x = if i == 0 || i >= 9 { 240.0 } else { 270.0 };
        g.text(at(x, y + 15.0, 200.0, 180.0), &s, PGOTHIC, 9.0, ink, Al::L, false);
    }
    g.text(at(4545.0, 3855.0, 900.0, 180.0), &left.wo[0], PGOTHIC, 9.0, ink, Al::L, false);
    g.text(at(4545.0, 4095.0, 900.0, 180.0), &left.wo[1], PGOTHIC, 9.0, ink, Al::L, false);
    g.text(at(5880.0, 3855.0, 200.0, 180.0), "参", PGOTHIC, 9.0, ink, Al::L, false);
    // 左側
    for (i, &y) in ys.iter().enumerate() {
        let c = &left.rows[i];
        boxed(at(690.0, y, 630.0, 210.0), &c.time, PGOTHIC, ink, Al::R);
        boxed(at(1545.0, y, 300.0, 210.0), &c.lv, crate::fonts::fam(c.font), ink, Al::C);
        boxed(at(2070.0, y, 630.0, 210.0), &c.speed, PGOTHIC, ink, Al::R);
    }
    // ％・順 (0・9・10 行は ％(a)・順(a) の位置に lblPB・lblJunB)
    let col = |c: Option<twelljr_core::stats::Hi>| {
        c.map_or(ink, |h| match h {
            twelljr_core::stats::Hi::Red => RED,
            twelljr_core::stats::Hi::Blue => BLUE,
        })
    };
    for (i, &y) in ys.iter().enumerate() {
        let (pa, ja, pb, jb, pa_c, ja_c, pb_c, jb_c) = match got {
            Some(gt) => (&gt.pa[i][..], &gt.ja[i][..], &gt.pb[i][..], &gt.jb[i][..], gt.pa_c[i], gt.ja_c[i], gt.pb_c[i], gt.jb_c[i]),
            None => ("", "", "", "", None, None, None, None),
        };
        if i == 0 || i >= 9 {
            boxed(at(3015.0, y, 600.0, 210.0), pb, GOTHIC, col(pb_c), Al::R);
            boxed(at(3810.0, y, 450.0, 210.0), jb, GOTHIC, col(jb_c), Al::R);
        } else {
            boxed(at(3015.0, y, 600.0, 210.0), pa, GOTHIC, col(pa_c), Al::R);
            boxed(at(3810.0, y, 450.0, 210.0), ja, GOTHIC, col(ja_c), Al::R);
            boxed(at(4515.0, y, 600.0, 210.0), pb, GOTHIC, col(pb_c), Al::R);
            boxed(at(5310.0, y, 450.0, 210.0), jb, GOTHIC, col(jb_c), Al::R);
        }
    }
    // 右側 (0 行は元から赤字)
    for (i, &y) in ys.iter().enumerate() {
        let r = got.map(|gt| gt.right[i].clone()).unwrap_or_default();
        let c = if i == 0 || r.red { RED } else { ink };
        boxed(at(6330.0, y, 630.0, 210.0), &r.c.time, PGOTHIC, c, Al::R);
        boxed(at(7185.0, y, 300.0, 210.0), &r.c.lv, if r.c.lv.is_empty() { GOTHIC } else { crate::fonts::fam(r.c.font) }, c, Al::C);
        boxed(at(7710.0, y, 630.0, 210.0), &r.c.speed, PGOTHIC, c, Al::R);
        if i <= 8 {
            match r.mark {
                Some(m) => boxed(at(8550.0, y, 345.0, 210.0), m, GOTHIC, c, Al::L),
                None => boxed(at(8550.0, y, 345.0, 210.0), &r.jun, GOTHIC, c, Al::R),
            }
        }
    }
    // lblRekidai ("+" / "*")
    if let Some(gt) = got {
        for (y, m) in ys.iter().zip(gt.rekidai.iter()).skip(1) {
            if let Some(m) = m {
                g.text(at(2760.0, y + 15.0, 90.0, 180.0), m, PGOTHIC, 9.0, ink, Al::R, false);
            }
        }
    }

    // 下段: データ取得・進み具合 (Shape1) ・打切り N 回・閉じる
    let fetched = got.is_some();
    for i in 0..21 {
        let r = g.r(1800.0 + 120.0 * i as f32, 5100.0, 105.0, 255.0);
        g.fill(r, if fetched { BAR } else { Color32::WHITE });
        painter.rect_stroke(r, 0.0, Stroke::new(1.0, Color32::BLACK), egui::StrokeKind::Inside);
    }
    g.text(g.r(4920.0, 5130.0, 600.0, 180.0), "打切り", PGOTHIC, 9.0, ink, Al::L, false);
    let rn = g.r(5520.0, 5100.0, 615.0, 255.0);
    g.sunken(rn, Color32::WHITE);
    g.text(rn.shrink2(Vec2::new(3.0, 2.0)), &got.map_or(String::new(), |g| g.total.to_string()), PGOTHIC, 9.0, ink, Al::R, false);
    g.text(g.r(6240.0, 5130.0, 180.0, 180.0), "回", PGOTHIC, 9.0, ink, Al::L, false);
    if button(ui, &g, g.r(330.0, 5040.0, 1215.0, 375.0), "データ取得", !fetched).clicked() && !fetched {
        st.got = Some(Got::new(&left, Lists::new(store, mode)));
    }
    // Command2 (Cancel = True なので Esc でも閉じる)
    button(ui, &g, g.r(8700.0, 5040.0, 825.0, 375.0), "閉じる", false).clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape))
}
