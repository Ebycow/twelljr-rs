//! 参考指標一覧 (frmReference — メイン画面の F12)。
//!
//! 元の Form_Load (frmReference.Form_FormEvent6) どおりに、前回・最高・1-4 ミス最高・ノーミス最高・
//! Possible・Best Lap・初速・最高速度・最低速度と、TOP100 のうち換算スコアが最も高い記録 (Place N) を並べる。
//!
//! * Adjust = (初速 10 位 − Time / 400) × 14 (予想されるタイムロスの調整)
//! * Convert = 60 × (400 − ミス)³ / 160000 / (Time + Adjust)
//! * Best Lap は 8 倍、最高・最低速度は 24000 / 打/分 を Time として計算し、Adjust の表示はそれぞれ 1/8・1/20
//! * Convert の最大値 (前回・最高・1-4 ミス・ノーミス・Place の行だけで比べる) に下線

use crate::classic::{Al, P, face, px};
use crate::detail::{button, level_font};
use crate::fonts::GOTHIC;
use crate::records::{MissFilter, Store};
use crate::stats::{level, round_ms, vb_fixed};
use crate::words::Mode;
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};

/// frmReference の ClientSize (6225 x 4125 twips)
pub const CLIENT_W: f32 = 6225.0 / 15.0;
pub const CLIENT_H: f32 = 4125.0 / 15.0;

const GRAY: Color32 = Color32::from_rgb(0x80, 0x80, 0x80);

/// 1 行分の表示 (Label91〜96 の Caption)。None の欄は表示しない (Visible = False)
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    pub time: Option<String>,
    pub speed: Option<String>,
    pub lv: Option<(String, &'static str)>,
    pub convert: Option<String>,
    pub ms: Option<String>,
    pub adjust: Option<String>,
    /// Convert に下線 (最大値)
    pub best: bool,
}

/// 表示する内容。rows の添字は元の Label9x の Index (9 = LastTime, 0 = Best, …, 8 = Place)
#[derive(Clone, Debug, PartialEq)]
pub struct Reference {
    pub rows: [Row; 10],
    /// Label90(11) の Caption ("Place N")
    pub place: String,
    /// 初速 10 位 (Label1 の式に出す)
    pub first10: f64,
}

/// "@@@@" (右寄せ 4 文字)
fn at4(s: &str) -> String {
    format!("{s:>4}")
}

/// 計算に使う値 (元の Single と同じく ms に丸めたタイム)
struct Calc {
    first10: f64,
}

impl Calc {
    fn adjust(&self, t: f64) -> f64 {
        14.0 * self.first10 - 14.0 * t / 400.0
    }
    fn convert(&self, t: f64, misses: u32) -> f64 {
        let ok = 400.0 - misses.min(400) as f64;
        60.0 * ok.powi(3) / 160000.0 / (t + self.adjust(t))
    }
    /// 記録 1 件の行 (LastTime / Best / Miss 4-1 / No Miss / Place)
    fn record(&self, t: f64, misses: u32) -> (Row, f64) {
        let conv = self.convert(t, misses);
        let row = Row {
            time: Some(format!("{}s", vb_fixed(t, 3))),
            speed: Some(format!("{}s/m", vb_fixed(24000.0 / t, 1))),
            lv: Some((level(t).to_string(), level_font(t))),
            convert: Some(format!("{}pt", vb_fixed(conv, 1))),
            ms: Some(misses.to_string()),
            adjust: Some(format!("({}s)", at4(&vb_fixed(self.adjust(t), 1)))),
            best: false,
        };
        (row, conv)
    }
}

fn dash_row() -> Row {
    let d = || Some("-   ".to_string());
    Row { time: d(), speed: d(), lv: Some(("-".into(), GOTHIC)), convert: d(), ms: Some("-".into()), adjust: d(), best: false }
}

impl Reference {
    /// 開けるときだけ Some (frmMain の F12: 前回の記録があり、初速 10 位まで埋まっていること)
    pub fn new(store: &Store, mode: Mode) -> Option<Reference> {
        let last = store.completed(mode).next_back()?;
        let firsts = store.top_by(mode, 10, |r| r.first(), false);
        let first10 = round_ms(*firsts.get(9)?);
        if first10 == 0.0 || first10 >= 999.0 {
            return None;
        }
        let c = Calc { first10 };
        let mut rows: [Row; 10] = Default::default();
        // Convert の最大値は表示と同じく小数第 1 位に丸めた値で比べる
        let shown = |v: f64| vb_fixed(v, 1).parse::<f64>().unwrap_or(0.0);
        let mut max = 0.0f64;
        let mut cand: Vec<(usize, f64)> = Vec::new();

        let rec = |r: &crate::records::TrialRecord| (round_ms(r.time.unwrap_or(0.0)), r.misses);
        // 9: LastTime (DtldXXX.log の 0 番 = 前回)
        let (t, m) = rec(last);
        let (row, conv) = c.record(t, m);
        rows[9] = row;
        cand.push((9, shown(conv)));
        // 0: Best
        let top = store.top(mode, 100, MissFilter::All);
        let (t, m) = rec(top[0]);
        let (row, conv) = c.record(t, m);
        rows[0] = row;
        cand.push((0, shown(conv)));
        // 1: Miss 4-1, 2: No Miss
        for (i, f) in [(1, MissFilter::OneToFour), (2, MissFilter::NoMiss)] {
            match store.top(mode, 1, f).first() {
                Some(r) => {
                    let (t, m) = rec(r);
                    let (row, conv) = c.record(t, m);
                    rows[i] = row;
                    cand.push((i, shown(conv)));
                }
                None => rows[i] = dash_row(),
            }
        }
        // 3: Possible (TOP Lap 1〜8 位の合計。ミスなしとして換算)
        let laps = store.top_laps(mode, 10);
        // t: 換算に使うタイム、shown: Time 欄の値、div: Adjust 欄の割る数
        let lap_row = |t: f64, shown: f64, speed: f64, div: f64| Row {
            time: Some(format!("{}s", vb_fixed(shown, 3))),
            speed: Some(format!("{}s/m", vb_fixed(speed, 1))),
            lv: Some((level(t).to_string(), level_font(t))),
            convert: Some(format!("{}pt", vb_fixed(c.convert(t, 0), 1))),
            ms: None,
            adjust: Some(format!("({}s)", at4(&vb_fixed(c.adjust(t) / div, 1)))),
            best: false,
        };
        let no_data = || Row { ms: None, ..dash_row() };
        rows[3] = if laps.len() >= 8 {
            let p: f64 = laps[..8].iter().sum();
            lap_row(p, p, 24000.0 / p, 1.0)
        } else {
            no_data()
        };
        // 4: Best Lap (1 位のラップを 8 倍して換算。Speed は 3000 / ラップ、Adjust は 1/8)
        rows[4] = match laps.first() {
            Some(&l) => lap_row(l * 8.0, l, 3000.0 / l, 8.0),
            None => no_data(),
        };
        // 5: FstSpeed (初速 1 位のタイムだけ)
        rows[5] = Row { time: Some(format!("{}s", vb_fixed(round_ms(firsts[0]), 3))), ..Default::default() };
        // 6: TopSpeed, 7: WstSpeed (打/分 → 24000 / 打/分 を Time として換算。Time 欄と Adjust 欄は出さない)
        for (i, k) in [(6usize, 0usize), (7, 1)] {
            let v = store.top_by(mode, 1, |r| r.speeds().map(|s| if k == 0 { s.0 } else { s.1 }), true);
            rows[i] = match v.first() {
                Some(&s) if s > 0.0 => {
                    let t = 24000.0 / s;
                    Row {
                        speed: Some(format!("{}s/m", vb_fixed(s, 1))),
                        lv: Some((level(t).to_string(), level_font(t))),
                        convert: Some(format!("{}pt", vb_fixed(c.convert(t, 0), 1))),
                        ..Default::default()
                    }
                }
                _ => Row { speed: Some("-   ".into()), lv: Some(("-".into(), GOTHIC)), convert: Some("-   ".into()), ..Default::default() },
            };
        }
        // 8: TOP100 のうち換算スコアが最も高い記録 (同じ値なら上位の記録)
        let mut best_i = 0;
        let mut best_v = 0.0;
        for (i, r) in top.iter().enumerate() {
            let (t, m) = rec(r);
            let v = c.convert(t, m);
            if best_v < v {
                best_v = v;
                best_i = i;
            }
        }
        let (t, m) = rec(top[best_i]);
        let (row, conv) = c.record(t, m);
        rows[8] = row;
        cand.push((8, shown(conv)));
        for &(_, v) in &cand {
            max = max.max(v);
        }
        for (i, v) in cand {
            if v == max {
                rows[i].best = true;
            }
        }
        Some(Reference { rows, place: format!("Place {}", best_i + 1), first10 })
    }
}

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
    let name = match mode {
        Mode::Kanji => "漢\u{3000}字",
        m => m.name(),
    };
    format!("Reference 〔 {name} 〕")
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
            g.text(at(3150.0, y, 180.0, 180.0), s, fam, 9.0, ink, Al::C, false);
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

#[cfg(test)]
mod tests {
    use super::*;

    /// 架空の値で式を確かめる: 初速 10 位 0.500 秒・Time 40.000 秒・2 ミス
    /// Adjust = (0.5 − 0.1) × 14 = 5.6、Convert = 60 × 398³ / 160000 / 45.6 ≈ 518.5
    #[test]
    fn adjust_and_convert() {
        let c = Calc { first10: 0.5 };
        assert!((c.adjust(40.0) - 5.6).abs() < 1e-9);
        let (row, _) = c.record(40.0, 2);
        assert_eq!(row.convert.as_deref(), Some("518.5pt"));
        assert_eq!(row.adjust.as_deref(), Some("( 5.6s)"));
        assert_eq!(row.speed.as_deref(), Some("600.0s/m"));
        assert_eq!(row.time.as_deref(), Some("40.000s"));
    }
}
