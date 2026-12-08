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

use crate::classic::{Al, face, P, romaji_color};
use crate::detail::{button, frame_c, level_font};
use crate::fonts::{GOTHIC, PGOTHIC};
use crate::records::{MissFilter, Store};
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

/// 総合レベルの表 (proc_584A70): (レベル, 左 = 一つ上, 右 = 一つ下, 一つ上に上がるポイント, レベルの幅)
const BANDS: [(&str, &str, &str, i64, i64); 44] = [
    ("ZA", "ZS", "ZB", 1230000, 10000),
    ("ZB", "ZA", "ZC", 1220000, 10000),
    ("ZC", "ZB", "ZD", 1210000, 10000),
    ("ZD", "ZC", "ZE", 1200000, 10000),
    ("ZE", "ZD", "ZF", 1190000, 10000),
    ("ZF", "ZE", "ZG", 1180000, 10000),
    ("ZG", "ZF", "ZH", 1170000, 10000),
    ("ZH", "ZG", "ZI", 1160000, 10000),
    ("ZI", "ZH", "ZJ", 1150000, 10000),
    ("ZJ", "ZI", "XX", 1140000, 10000),
    ("XX", "ZJ", "XS", 1130000, 10000),
    ("XS", "XX", "XA", 1120000, 10000),
    ("XA", "XS", "XB", 1110000, 10000),
    ("XB", "XA", "XC", 1100000, 10000),
    ("XC", "XB", "XD", 1090000, 10000),
    ("XD", "XC", "XE", 1080000, 10000),
    ("XE", "XD", "XF", 1070000, 10000),
    ("XF", "XE", "XG", 1060000, 10000),
    ("XG", "XF", "XH", 1050000, 10000),
    ("XH", "XG", "XI", 1040000, 10000),
    ("XI", "XH", "XJ", 1030000, 10000),
    ("XJ", "XI", "SS", 1020000, 10000),
    ("SS", "XJ", "SA", 1010000, 10000),
    ("SA", "SS", "SB", 1000000, 10000),
    ("SB", "SA", "SC", 990000, 10000),
    ("SC", "SB", "SD", 980000, 10000),
    ("SD", "SC", "SE", 970000, 10000),
    ("SE", "SD", "SF", 960000, 10000),
    ("SF", "SE", "SG", 950000, 10000),
    ("SG", "SF", "SH", 940000, 10000),
    ("SH", "SG", "SI", 930000, 10000),
    ("SI", "SH", "SJ", 920000, 10000),
    ("SJ", "SI", "A", 910000, 10000),
    ("A", "SJ", "B", 900000, 20000),
    ("B", "A", "C", 880000, 30000),
    ("C", "B", "D", 850000, 40000),
    ("D", "C", "E", 810000, 50000),
    ("E", "D", "F", 760000, 60000),
    ("F", "E", "G", 700000, 70000),
    ("G", "F", "H", 630000, 80000),
    ("H", "G", "I", 550000, 90000),
    ("I", "H", "J", 460000, 100000),
    ("J", "I", "-", 360000, 110000),
    // 「-」(J 未満) は ▼ と左の枠を出さず、あと何ポイントかだけ (+1 しない)
    ("-", "J", "-", 250000, 0),
];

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

/// 1 モードぶん
#[derive(Debug)]
struct Cell {
    time: Option<f64>,
    date: String,
    /// lblPoint (None = 「- 」, Some(0) = ちょうど 256.000 秒で「0」)
    point: Option<i64>,
}

#[derive(Debug)]
pub struct Summary {
    cells: Vec<Cell>,
    total: i64,
    /// Label13: 4 つの日付のうち最も新しいもの (文字列比較)
    latest: String,
    /// 4 モードとも記録があるときの総合レベル
    level: Option<&'static str>,
}

use crate::stats::{ms, round_ms};

impl Summary {
    pub fn new(store: &Store, view: u8) -> Summary {
        let filter = match view {
            0 => MissFilter::All,
            1 => MissFilter::WithinOnePercent,
            _ => MissFilter::NoMiss,
        };
        let mut cells = Vec::new();
        for m in Mode::ALL {
            let r = store.top(m, 1, filter).first().copied();
            let time = r.and_then(|r| r.time).map(round_ms);
            let date = r.map_or("-".to_string(), |r| {
                // 通常は TOP15 の日付 (BackSpace 方式なら " *" 付き)、他は記録詳細の日付
                let star = view == 0 && r.backspace;
                format!("{}{}", r.date.format("%y.%m.%d"), if star { " *" } else { "" })
            });
            let point = match time.map(ms) {
                Some(t_ms) if t_ms > 0 && t_ms <= 256_000 => {
                    let p = 256_000 - t_ms;
                    Some(if m == Mode::Kihon { p * 2 } else { p })
                }
                _ => None,
            };
            cells.push(Cell { time, date, point });
        }
        let total: i64 = cells.iter().filter_map(|c| c.point).sum();
        let latest = cells.iter().map(|c| c.date.clone()).max().unwrap_or_default();
        let level = if cells.iter().all(|c| c.point.is_some_and(|p| p > 0)) {
            Some(level((1_280_000 - total) as f64 / 5000.0))
        } else {
            None
        };
        Summary { cells, total, latest, level }
    }

    /// 上のレベルまであと何ポイントか (Label8(0) の表示) と、▼ の位置 (0 = 一つ上の線, 1 = 一つ下の線)
    fn remaining(&self) -> Option<(&'static (&'static str, &'static str, &'static str, i64, i64), i64, Option<f64>)> {
        let lv = self.level?;
        let b = BANDS.iter().find(|b| b.0 == lv)?;
        let m188 = b.3 - self.total;
        if b.4 == 0 {
            return Some((b, m188, None));
        }
        Some((b, m188 + 1, Some(m188 as f64 / b.4 as f64)))
    }

    /// Label11: 0 = Machine … 3 = Amateur
    fn class(&self) -> Option<usize> {
        self.level?;
        Some(if self.total > 1_100_000 {
            0
        } else if self.total > 1_000_000 {
            1
        } else if self.total > 900_000 {
            2
        } else {
            3
        })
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

#[cfg(test)]
mod tests {
    use super::*;

    fn summary(times: [Option<f64>; 4]) -> Summary {
        let cells: Vec<Cell> = times
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let t = t.map(round_ms);
                let point = match t.map(ms) {
                    Some(t_ms) if t_ms > 0 && t_ms <= 256_000 => {
                        let p = 256_000 - t_ms;
                        Some(if i == 0 { p * 2 } else { p })
                    }
                    _ => None,
                };
                Cell { time: t, date: "26.11.27".into(), point }
            })
            .collect();
        let total: i64 = cells.iter().filter_map(|c| c.point).sum();
        let level = cells
            .iter()
            .all(|c| c.point.is_some_and(|p| p > 0))
            .then(|| level((1_280_000 - total) as f64 / 5000.0));
        Summary { cells, total, latest: "26.11.27".into(), level }
    }

    /// 架空の記録 (4 モードとも 61.250) で式を確かめる:
    /// 389500 / 194750 ×3、合計 973750、SC、左 SB 右 SD、あと 6251、Professional
    #[test]
    fn four_modes() {
        let s = summary([Some(61.25); 4]);
        let p: Vec<Option<i64>> = s.cells.iter().map(|c| c.point).collect();
        assert_eq!(p, [Some(389500), Some(194750), Some(194750), Some(194750)]);
        assert_eq!(s.total, 973750);
        assert_eq!(s.level, Some("SC"));
        let (b, rest, pos) = s.remaining().unwrap();
        assert_eq!((b.1, b.2, rest), ("SB", "SD", 6251));
        // ▼ は SD 寄り (980000 - 973750 = 6250 / 幅 10000)
        assert!((pos.unwrap() - 0.625).abs() < 1e-9);
        assert_eq!(s.class(), Some(2));
    }

    /// サブミリ秒端数 (59.9997 -> 60.000) やちょうど 256.000 秒の境界で矛盾しないこと
    #[test]
    fn subms_and_256_boundary() {
        let s = summary([Some(59.9997); 4]);
        assert_eq!(s.total, 980_000);
        assert_eq!(s.level, Some("SC"));
        let (_, rest, pos) = s.remaining().unwrap();
        assert_eq!(rest, 1);
        assert!((pos.unwrap() - 0.0).abs() < 1e-9);

        let s256 = summary([Some(256.0); 4]);
        assert_eq!(s256.cells[0].point, Some(0));
        assert_eq!(s256.level, None);
    }

    /// 1 モードしか記録がないとき: 合計は基本常用語の 2 倍ぶんだけ、総合レベルなし
    #[test]
    fn partial() {
        let s = summary([Some(61.25), None, None, None]);
        assert_eq!(s.total, 389500);
        assert_eq!(s.level, None);
        assert_eq!(s.class(), None);
    }

    #[test]
    fn bands_are_contiguous() {
        for w in BANDS.windows(2) {
            if w[1].4 > 0 {
                assert_eq!(w[0].3 - w[0].4, w[1].3, "{} → {}", w[0].0, w[1].0);
            }
        }
    }
}
