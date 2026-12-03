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

use crate::classic::{Al, P, face, px};
use crate::detail::{button, level_font};
use crate::fonts::{GOTHIC, PGOTHIC};
use crate::records::{Store, TrialRecord};
use crate::stats::{level, ms, round_ms, vb_fixed};
use crate::words::Mode;
use eframe::egui::{self, Color32, Rect, Sense, Stroke, Vec2};

/// frmHeavy の ClientSize (9840 x 5760 twips)
pub const CLIENT_W: f32 = 9840.0 / 15.0;
pub const CLIENT_H: f32 = 5760.0 / 15.0;

const RED: Color32 = Color32::from_rgb(255, 0, 0);
const BLUE: Color32 = Color32::from_rgb(0, 0, 255);
/// Shape1 の FillColor (&HC00000)
const BAR: Color32 = Color32::from_rgb(0, 0, 0xC0);
/// 元の ListBox (ListKiho / List1) の上限
const LIST_MAX: usize = 9999;

/// F6 で開けるか (FormD の KeyDown: 日別履歴が 30 日分以上、TOP100 が埋まっている)
pub fn can_open(store: &Store, mode: Mode) -> bool {
    let mut days: Vec<chrono::NaiveDate> = Mode::ALL.iter().flat_map(|&m| store.completed(m).map(|r| r.date.date())).collect();
    days.sort();
    days.dedup();
    days.len() >= 30 && store.completed(mode).count() >= 100
}

/// 1 行 (Time / Lv / Speed)
#[derive(Clone, Debug, Default, PartialEq)]
struct Cells {
    time: String,
    lv: String,
    font: &'static str,
    speed: String,
}

fn cells(t: f64, lv_t: f64, speed: f64) -> Cells {
    Cells { time: format!("{t:.3}"), lv: level(lv_t).to_string(), font: level_font(lv_t), speed: vb_fixed(speed, 2) }
}

/// 左側 (記録詳細の記録から)
#[derive(Clone, Debug)]
struct Left {
    /// 0 = 全, 1〜8 = ラップ, 9 = 参 (w/o 1), 10 = 参 (w/o 2)
    rows: [Cells; 11],
    /// lblLap(11) / lblLap(12)
    wo: [String; 2],
    /// ms (0 = 全, 1〜8 = ラップ, 9・10 = 換算)
    v: [i64; 11],
}

impl Left {
    fn new(r: &TrialRecord) -> Left {
        let time = round_ms(r.time.unwrap_or(0.0));
        let laps: Vec<f64> = (0..8).map(|k| round_ms(r.laps.get(k).copied().unwrap_or(0.0))).collect();
        let mut rows: [Cells; 11] = Default::default();
        let mut v = [0i64; 11];
        rows[0] = cells(time, time, 24000.0 / time);
        v[0] = ms(time);
        for k in 0..8 {
            rows[k + 1] = cells(laps[k], laps[k] * 8.0, 3000.0 / laps[k]);
            v[k + 1] = ms(laps[k]);
        }
        // ListTmp: "00.000" & ラップ番号 の昇順 (同じタイムは番号の小さい方が先)
        let mut order: Vec<usize> = (0..8).collect();
        order.sort_by_key(|&k| (ms(laps[k]), k));
        for (row, n) in [(9usize, 7usize), (10, 6)] {
            let sum: f64 = order[..n].iter().map(|&k| laps[k]).sum();
            let t = round_ms(sum * 8.0 / n as f64);
            rows[row] = cells(t, t, 24000.0 / t);
            v[row] = ms(t);
        }
        let wo = [format!("w/o {}", order[7] + 1), format!("w/o {} {}", order[6] + 1, order[7] + 1)];
        Left { rows, wo, v }
    }
}

/// 全完走記録から作る一覧 (昇順・9999 件まで)
#[derive(Clone, Debug, Default)]
struct Lists {
    /// ListKiho(0) = 全タイム, ListKiho(1..=8) = ラップごと
    kiho: [Vec<i64>; 9],
    /// List1 = 全ラップ
    all: Vec<i64>,
}

impl Lists {
    fn new(store: &Store, mode: Mode) -> Lists {
        let mut l = Lists::default();
        for r in store.completed(mode) {
            l.kiho[0].push(ms(r.time.unwrap_or(0.0)));
            for k in 0..8 {
                let lap = ms(r.laps.get(k).copied().unwrap_or(0.0));
                l.kiho[k + 1].push(lap);
                l.all.push(lap);
            }
        }
        for v in l.kiho.iter_mut().chain(std::iter::once(&mut l.all)) {
            v.sort();
            v.truncate(LIST_MAX);
        }
        l
    }
}

/// 同じ値の最初の位置 + 1 (なければ None)
fn find(list: &[i64], v: i64) -> Option<usize> {
    list.iter().position(|&x| x == v).map(|i| i + 1)
}

/// 右側 1 行 (Time / Lv / Speed / 順)
#[derive(Clone, Debug, Default)]
struct Right {
    c: Cells,
    jun: String,
    red: bool,
    /// 0 キー (Average 99) のラップ順の印 (☆ ②〜⑦ ●)。左寄せで出す
    mark: Option<&'static str>,
}

/// データ取得後の表示
#[derive(Clone, Debug)]
struct Got {
    lists: Lists,
    /// ％(a)・順(a) (1〜8)。0・9・10 行は ％(b)・順(b) の位置に出す
    pa: [String; 11],
    ja: [String; 11],
    pb: [String; 11],
    jb: [String; 11],
    pa_c: [Option<Color32>; 11],
    ja_c: [Option<Color32>; 11],
    pb_c: [Option<Color32>; 11],
    jb_c: [Option<Color32>; 11],
    /// 右側 (0 = 全, 1〜8, 9 = 合計, 10 = Possible)
    right: [Right; 11],
    /// lblRekidai(1..=8): "+" (全の 1 位の平均より速い) / "*" (どれもなければ最速ラップ)
    rekidai: [Option<&'static str>; 9],
    /// Label1(8)
    caption: &'static str,
    total: usize,
}

const CAPTIONS: [&str; 9] =
    ["Best Record", "2nd Record", "3rd Record", "4th Record", "5th Record", "6th Record", "7th Record", "8th Record", "9th Record"];

impl Got {
    fn new(left: &Left, lists: Lists) -> Got {
        let total = lists.kiho[0].len();
        let s = |x: &str| x.parse::<f64>().unwrap_or(0.0);
        let mut g = Got {
            pa: Default::default(),
            ja: Default::default(),
            pb: Default::default(),
            jb: Default::default(),
            pa_c: [None; 11],
            ja_c: [None; 11],
            pb_c: [None; 11],
            jb_c: [None; 11],
            right: Default::default(),
            rekidai: [None; 9],
            caption: CAPTIONS[0],
            total,
            lists,
        };
        let l = &g.lists;
        let best_lap = l.all.first().copied().unwrap_or(1).max(1) as f64;
        for k in 1..=8 {
            let lv = left.v[k];
            g.ja[k] = find(&l.kiho[k], lv).map_or("-- ".into(), |j| j.to_string());
            g.jb[k] = find(&l.all, lv).map_or("-- ".into(), |j| j.to_string());
            g.pb[k] = vb_fixed(best_lap * 100.0 / lv.max(1) as f64, 2);
        }
        let best_total = l.kiho[0].first().copied().unwrap_or(1).max(1);
        g.jb[0] = find(&l.kiho[0], left.v[0]).map_or("-- ".into(), |j| j.to_string());
        // 参の行: 同じ値か、より遅い最初の記録の位置
        for row in [9, 10] {
            let j = l.kiho[0].iter().position(|&x| x >= left.v[row]).map(|i| i + 1);
            g.jb[row] = j.map_or("-- ".into(), |j| j.to_string());
        }
        for row in [0, 9, 10] {
            g.pb[row] = vb_fixed(best_total as f64 * 100.0 / left.v[row].max(1) as f64, 2);
        }
        g.compare(0, true);
        // ％(a) は最初の比較 (各ラップの最高) の Speed との比
        for k in 1..=8 {
            g.pa[k] = vb_fixed(s(&left.rows[k].speed) * 100.0 / s(&g.right[k].c.speed).max(0.01), 2);
        }
        // 右下の Possible (全ラップの上位 8 本の合計)
        let possible: i64 = g.lists.all.iter().take(8).sum();
        let pt = possible as f64 / 1000.0;
        g.right[10] = Right { c: cells(pt, pt, 24000.0 / pt.max(0.001)), ..Default::default() };
        g.colors(left);
        g
    }

    /// 右側を N 位の記録 (n = 0..9) か、上位 99 の平均 (n = 99) にする (proc_545F60)。
    /// first = データ取得直後 (色は 順 = 1 を赤にする。キーで切り替えたあとは速いラップを赤)
    fn compare(&mut self, n: usize, first: bool) {
        let l = &self.lists;
        let pick = |v: &[i64]| -> Option<f64> {
            if n == 99 {
                (v.len() >= 99).then(|| v[..99].iter().sum::<i64>() as f64 / 99.0 / 1000.0)
            } else {
                v.get(n).map(|&x| x as f64 / 1000.0)
            }
        };
        for k in 1..=8 {
            let Some(t) = pick(&l.kiho[k]) else {
                self.right[k] = Right::default();
                continue;
            };
            let t = round_ms(t);
            let jun = l.all.iter().take(1000).position(|&x| x == ms(t)).map_or("- ".into(), |j| (j + 1).to_string());
            self.right[k] = Right { c: cells(t, t * 8.0, 3000.0 / t), jun, red: false, mark: None };
        }
        if let Some(t) = pick(&l.kiho[0]) {
            let t = round_ms(t);
            let jun = if n == 99 { "- ".to_string() } else { (n + 1).to_string() };
            self.right[0] = Right { c: cells(t, t, 24000.0 / t), jun, red: false, mark: None };
        }
        let sum: f64 = (1..=8).map(|k| self.right[k].c.time.parse::<f64>().unwrap_or(0.0)).sum();
        let sum = round_ms(sum);
        self.right[9] = Right { c: cells(sum, sum, 24000.0 / sum.max(0.001)), ..Default::default() };
        self.caption = if n == 99 { "Average 99" } else { CAPTIONS[n] };
        if first {
            for k in 1..=8 {
                self.right[k].red = self.right[k].jun == "1";
            }
        } else {
            // 速い順 ("@@@@@@" & 番号 の昇順)
            let mut order: Vec<usize> = (1..=8).collect();
            order.sort_by_key(|&k| (ms(self.right[k].c.time.parse::<f64>().unwrap_or(0.0)), k));
            self.right[order[0]].red = true;
            if n == 99 {
                for (i, &k) in order.iter().enumerate() {
                    self.right[k].mark = Some([" ☆", " ②", " ③", " ④", " ⑤", " ⑥", " ⑦", " ●"][i]);
                }
            }
        }
    }

    /// 比率と順位の色 (proc_5327B4)
    fn colors(&mut self, left: &Left) {
        let n = self.total as f64;
        let s = |x: &str| x.trim().parse::<f64>().unwrap_or(0.0);
        let pct = |v: f64, hi: f64, lo: f64| {
            if v >= hi {
                Some(RED)
            } else if v >= lo {
                Some(BLUE)
            } else {
                None
            }
        };
        let rank = |v: f64, base: f64| {
            if v == 0.0 {
                None
            } else if v <= base * 0.01 {
                Some(RED)
            } else if v <= base * 0.05 {
                Some(BLUE)
            } else {
                None
            }
        };
        for k in 1..=8 {
            self.pa_c[k] = pct(s(&self.pa[k]), 95.0, 85.0);
            self.pb_c[k] = pct(s(&self.pb[k]), 95.0, 85.0);
            self.ja_c[k] = rank(s(&self.ja[k]), n);
            self.jb_c[k] = rank(s(&self.jb[k]), n * 8.0);
        }
        self.pb_c[0] = pct(s(&self.pb[0]), 97.0, 91.0);
        self.jb_c[0] = rank(s(&self.jb[0]), n);
        // ラップの印: 全の 1 位の平均より速いラップに "+"、どれもなければ最速ラップに "*"
        let best_avg = self.lists.kiho[0].first().copied().unwrap_or(0) as f64 / 8.0;
        for k in 1..=8 {
            if best_avg > left.v[k] as f64 {
                self.rekidai[k] = Some("+");
            }
        }
        if self.rekidai.iter().all(|m| m.is_none()) {
            let fastest = (1..=8).min_by_key(|&k| (left.v[k], k)).unwrap_or(1);
            self.rekidai[fastest] = Some("*");
        }
    }
}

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
        boxed(at(1545.0, y, 300.0, 210.0), &c.lv, c.font, ink, Al::C);
        boxed(at(2070.0, y, 630.0, 210.0), &c.speed, PGOTHIC, ink, Al::R);
    }
    // ％・順 (0・9・10 行は ％(a)・順(a) の位置に lblPB・lblJunB)
    let col = |c: Option<Color32>| c.unwrap_or(ink);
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
        boxed(at(7185.0, y, 300.0, 210.0), &r.c.lv, if r.c.lv.is_empty() { GOTHIC } else { r.c.font }, c, Al::C);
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

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(time: f64, laps: [f64; 8]) -> TrialRecord {
        TrialRecord {
            mode: Mode::Kihon,
            date: chrono::NaiveDate::from_ymd_opt(2026, 10, 5).unwrap().and_hms_opt(21, 0, 0).unwrap(),
            time: Some(time),
            laps: laps.to_vec(),
            misses: 0,
            backspace: false,
            key_ms: vec![],
            words: vec![],
            miss_chars: vec![],
            replay: vec![],
            text: String::new(),
            kana: vec![],
            memo: String::new(),
            pat: String::new(),
            loss_ms: vec![],
            miss_limit: None,
            abort_secs: None,
            rank_at: None,
            zy_skip: None,
        }
    }

    /// 架空の記録: 遅いラップを除いた換算と w/o の番号 (同じタイムは番号の小さい方が速い扱い)
    #[test]
    fn left_without_slow_laps() {
        let l = Left::new(&rec(61.25, [8.0, 7.5, 7.75, 7.25, 7.625, 7.375, 7.875, 7.875]));
        // 7 本: 53.25 × 8 / 7 = 60.857、6 本: 45.375 × 8 / 6 = 60.5
        assert_eq!(l.rows[9].time, "60.857");
        assert_eq!(l.rows[10].time, "60.500");
        assert_eq!(l.wo, ["w/o 1".to_string(), "w/o 8 1".to_string()]);
        assert_eq!(l.rows[1].speed, "375.00");
        assert_eq!(l.rows[0].speed, "391.84");
    }

    /// 架空の一覧で順位・比率・右側 (最初は各ラップの最高、0 キーで上位の平均と ☆〜●)
    #[test]
    fn ranks_and_compare() {
        let me = rec(61.25, [8.0, 7.5, 7.75, 7.25, 7.625, 7.375, 7.875, 7.875]);
        let other = rec(60.0, [7.0, 7.5, 7.5, 7.5, 7.5, 7.5, 7.5, 8.0]);
        let left = Left::new(&me);
        let mut lists = Lists::default();
        for r in [&me, &other] {
            lists.kiho[0].push(ms(r.time.unwrap()));
            for k in 0..8 {
                lists.kiho[k + 1].push(ms(r.laps[k]));
                lists.all.push(ms(r.laps[k]));
            }
        }
        for v in lists.kiho.iter_mut().chain(std::iter::once(&mut lists.all)) {
            v.sort();
        }
        let mut g = Got::new(&left, lists);
        assert_eq!(g.total, 2);
        // 全: 2 件中 2 位、比率 60 / 61.25
        assert_eq!(g.jb[0], "2");
        assert_eq!(g.pb[0], "97.96");
        // ラップ 1 (8.0) は同じ番号で 2 位、全ラップ 16 本で 15 位 (8.0 が 2 本あり最初の位置)
        assert_eq!(g.ja[1], "2");
        assert_eq!(g.jb[1], "15");
        // 右側のラップ 1 は最高の 7.0 (全ラップでも 1 位なので赤)
        assert_eq!(g.right[1].c.time, "7.000");
        assert_eq!(g.right[1].jun, "1");
        assert!(g.right[1].red);
        // 2 件しかないので 99 件の平均は出せず、右側は空のまま。2 位との比較はできる
        g.compare(1, false);
        assert_eq!(g.caption, "2nd Record");
        assert_eq!(g.right[1].c.time, "8.000");
    }
}
