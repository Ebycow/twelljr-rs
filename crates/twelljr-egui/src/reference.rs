//! 参考指標一覧 (frmReference — メイン画面の F12)。
//!
//! 元の Form_Load (frmReference.Form_FormEvent6) どおりに、前回・最高・1-4 ミス最高・ノーミス最高・
//! Possible・Best Lap・初速・最高速度・最低速度と、TOP100 のうち換算スコアが最も高い記録 (Place N) を並べる。
//!
//! * Adjust = (初速 10 位 − Time / 400) × 14 (予想されるタイムロスの調整)
//! * Convert = 60 × (400 − ミス)³ / 160000 / (Time + Adjust)
//! * Best Lap は 8 倍、最高・最低速度は 24000 / 打/分 を Time として計算し、Adjust の表示はそれぞれ 1/8・1/20
//! * Convert の最大値 (前回・最高・1-4 ミス・ノーミス・Place の行だけで比べる) に下線

pub use twelljr_core::reference::*;
use crate::classic::{Al, P, face, px};
use crate::detail::button;
use crate::fonts::GOTHIC;
use crate::records::Store;
use crate::stats::vb_fixed;
use crate::words::Mode;
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};

/// frmReference の ClientSize (6225 x 4125 twips)
pub const CLIENT_W: f32 = 6225.0 / 15.0;
pub const CLIENT_H: f32 = 4125.0 / 15.0;

const GRAY: Color32 = Color32::from_rgb(0x80, 0x80, 0x80);


#[derive(Default)]
pub struct State {
    data: Option<Reference>,
    pos: Option<Pos2>,
}

impl State {
    /// F12: 開けたら true
    pub fn open(&mut self, store: &Store, mode: Mode) -> bool {
        self.data = Reference::new(store, mode);
        self.pos = None;
        self.data.is_some()
    }
}

fn title(mode: Mode) -> String {
    format!("Reference 〔 {} 〕", mode.label())
}

pub fn show(app: &mut crate::app::App, ctx: &egui::Context) {
    if !app.windows.reference {
        return;
    }
    let mode = app.mode;
    let st = &mut app.view.reference;
    let Some(data) = st.data.clone() else {
        app.windows.reference = false;
        return;
    };
    if st.pos.is_none() {
        // 元は frmMain の中央に置く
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
    ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("twelljr-reference"), builder, |ui, _class| {
        if ui.input(|i| i.viewport().close_requested()) {
            close = true;
        }
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(face())).show(ui, |ui| {
            if body(&data, ui) {
                close = true;
            }
        });
    });
    if close {
        app.windows.reference = false;
    }
}

fn body(d: &Reference, ui: &mut egui::Ui) -> bool {
    let painter = ui.painter().clone();
    let g = P { p: &painter, o: ui.max_rect().min };
    // Picture2 (白地・3D 枠。子の座標は枠の内側 2px から)
    let pic = g.r(240.0, 240.0, 5730.0, 3195.0);
    g.sunken(pic, Color32::WHITE);
    let o = pic.min + Vec2::splat(2.0);
    let at = |l: f32, t: f32, w: f32, h: f32| Rect::from_min_size(o + Vec2::new(px(l), px(t)), Vec2::new(px(w), px(h)));
    let line_c = if crate::classic::modern() { crate::classic::LINE } else { Color32::BLACK };
    for y in [360.0, 1455.0, 2775.0] {
        let y = o.y + px(y) + 0.5;
        painter.line_segment([Pos2::new(o.x + px(90.0), y), Pos2::new(o.x + px(5580.0), y)], Stroke::new(1.0, line_c));
    }
    let ink = Color32::BLACK;
    let txt = |r: Rect, s: &str, c: Color32, al: Al| g.text(r, s, GOTHIC, 9.0, c, al, false);
    // 見出し (Label90)
    for (x, s) in [(120.0, "Item"), (1290.0, "Time"), (2235.0, "Speed"), (3150.0, "Lv"), (3600.0, "Ms"), (4110.0, "Convert"), (4995.0, "Adjust")] {
        txt(at(x, 120.0, 900.0, 180.0), s, ink, Al::L);
    }
    // 行 (Index, y, 項目名)
    let rows: [(usize, f32, &str); 10] = [
        (9, 480.0, "LastTime"),
        (0, 720.0, "Best"),
        (1, 960.0, "Miss 4-1"),
        (2, 1200.0, "No Miss"),
        (3, 1560.0, "Possible"),
        (7, 2520.0, "WstSpeed"),
        (4, 1800.0, "Best Lap"),
        (5, 2040.0, "FstSpeed"),
        (6, 2280.0, "TopSpeed"),
        (8, 2880.0, &d.place),
    ];
    for (i, y, name) in rows {
        let r = &d.rows[i];
        txt(at(120.0, y, 900.0, 180.0), name, ink, Al::L);
        // Possible・Best Lap・最高/最低速度の Convert と Adjust は灰色 (元の ForeColor)
        let gray = matches!(i, 3 | 4 | 6 | 7);
        if let Some(s) = &r.time {
            txt(at(1080.0, y, 720.0, 180.0), s, ink, Al::R);
        }
        if let Some(s) = &r.speed {
            txt(at(2040.0, y, 810.0, 180.0), s, ink, Al::R);
        }
        if let Some((s, fam)) = &r.lv {
            g.text(at(3150.0, y, 180.0, 180.0), s, crate::fonts::fam(*fam), 9.0, ink, Al::C, false);
        }
        if let Some(s) = &r.ms {
            txt(at(3600.0, y, 180.0, 180.0), s, ink, Al::R);
        }
        if let Some(s) = &r.convert {
            let rr = at(4020.0, y, 720.0, 180.0);
            let c = if gray { GRAY } else { ink };
            txt(rr, s, c, Al::R);
            if r.best {
                // FontUnderline
                let font = egui::FontId::new(12.0, egui::FontFamily::Name(GOTHIC.into()));
                let w = painter.layout_no_wrap(s.clone(), font, c).size().x;
                let uy = rr.top() + 13.5;
                painter.line_segment([Pos2::new(rr.right() - w, uy), Pos2::new(rr.right(), uy)], Stroke::new(1.0, c));
            }
        }
        if let Some(s) = &r.adjust {
            txt(at(4935.0, y, 630.0, 180.0), s, if gray { GRAY } else { ink }, Al::R);
        }
    }
    // Label1 (式の説明。初速 10 位のタイムを入れる)
    let l1 = g.r(390.0, 3600.0, 3600.0, 180.0);
    txt(l1, &format!("Adjust : ({}s - Time / 400) * 14", vb_fixed(d.first10, 3)), ink, Al::L);
    ui.interact(l1, ui.scope_id().with("ref-label1"), egui::Sense::hover())
        .on_hover_text("予想されるタイムロスの調整（便宜上初速第10位のタイムを利用）");
    // Command1 (OK。TabIndex 0 なので Enter・Space でも押せる)
    let ok = button(ui, &g, g.r(4920.0, 3540.0, 855.0, 375.0), "OK", true).clicked();
    ok || ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space))
}
