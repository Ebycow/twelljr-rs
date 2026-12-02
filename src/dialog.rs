//! 完了後の順位ダイアログ (frmDialog)。元ソフトと同じ配置で別ウィンドウに描く (ClientSize 6000x1845 twips)。
//!
//! 中身は frmDialog.Form_Load (FormEvent6) の移植で、順位 (g_630048) によって 4 通りに変わる:
//!   * 1 位 … 「新記録樹立！」(太字・紺)。☆ が Timer2 (200ms) で白 ⇔ 紺に点滅し、
//!     Timer3 (50ms) が両脇に色の変わる点の斜線 (＼＼ と ／／) を打っていく
//!   * 2〜15 位 … 「N位にランクイン！」(同タイムは「N位タイ！！」)。☆ は Timer1 (250ms) で点滅
//!   * 16〜100 位 … 「がんばってください / N位でした。」(同タイムは「N位タイでした。」)。
//!     メモ欄は使えず、1 位・15 位との差を出す
//!   * 圏外 … 「残念でした。/ 100位以内に入らず」
//!
//! メモ欄 (Text1) には前回入力したメモ (g_630078) が入っている。元と違い、開いた時点では
//! フォーカスを入れず、クリックしてから入力できる (打ち終わりの指の滑りで文字が入らないように)。
//! OK か Enter で閉じる
//! (Command1_Click / Text1_KeyDown)。半角換算 12 文字を超えると注意を出して閉じない。
//! OK ボタンはスペースでは押せない (Command1_KeyPress)。

use crate::classic::{Al, face, P};
use crate::detail::{button, frame};
use crate::fonts::{GOTHIC, PGOTHIC};
use eframe::egui::{self, Color32, FontFamily, FontId, Pos2, Rect, Sense, Vec2};
use std::collections::HashMap;
use std::time::{Duration, Instant};

pub const CLIENT_W: f32 = 6000.0 / 15.0;
pub const CLIENT_H: f32 = 1845.0 / 15.0;

/// VB の色 (&H00BBGGRR)
const fn bgr(v: u32) -> Color32 {
    Color32::from_rgb((v & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, ((v >> 16) & 0xFF) as u8)
}

/// QBColor(n)
fn qb(n: u32) -> Color32 {
    const T: [u32; 16] = [
        0x000000, 0x800000, 0x008000, 0x808000, 0x000080, 0x800080, 0x008080, 0xC0C0C0, 0x808080, 0xFF0000, 0x00FF00,
        0xFFFF00, 0x0000FF, 0xFF00FF, 0x00FFFF, 0xFFFFFF,
    ];
    bgr(T[(n & 15) as usize])
}

/// 半角換算の長さ (StrConv(vbFromUnicode) 後の LenB): 半角英数・半角カナは 1、他は 2
fn len_b(s: &str) -> usize {
    s.chars().map(|c| if c.is_ascii() || ('\u{FF61}'..='\u{FF9F}').contains(&c) { 1 } else { 2 }).sum()
}

pub struct RankDialog {
    /// g_630048 (0 始まり)。100 = 100 位以内に入らず
    pub rank: usize,
    /// 同タイムのときの表示順位 (g_630048 − g_630049 + 1)
    pub tie: Option<usize>,
    /// (1 位との差, 15 位との差) 秒
    pub diff: (f64, f64),
    pub memo: String,
    /// Label4 を「半角12文字以内で…」に変えた
    warn: bool,
    t0: Instant,
    /// Timer3 の状態 (m56, m60, m64) と打った点
    ticks: u64,
    m56: i32,
    m60: i32,
    m64: u32,
    dots: HashMap<(i32, i32), Color32>,
    /// 別ウィンドウの位置 (開いたときに決める)
    pos: Option<Pos2>,
}

impl RankDialog {
    pub fn new(rank: usize, tie: Option<usize>, diff: (f64, f64), memo: String) -> Self {
        RankDialog {
            rank,
            tie,
            diff,
            memo,
            warn: false,
            t0: Instant::now(),
            ticks: 0,
            m56: 0,
            m60: 0,
            m64: 0,
            dots: HashMap::new(),
            pos: None,
        }
    }

    /// メモを入力できる (15 位以内)
    pub fn memo_enabled(&self) -> bool {
        self.rank < 15
    }

    /// Timer3: 50ms ごとに点を 2 つ打つ (表示サイズ 4 = 標準のときの値)
    fn timer3(&mut self) {
        let target = (self.t0.elapsed().as_millis() / 50) as u64;
        while self.ticks < target {
            self.ticks += 1;
            self.m56 += 30;
            if self.m56 == 210 {
                self.m56 = 0;
                self.m60 += 60;
                self.m64 = match self.m64 {
                    9 => 12,
                    10 => 13,
                    11 => 14,
                    12 => 15,
                    13 => 9,
                    14 => 10,
                    _ => 11,
                };
            }
            if self.m60 == 240 {
                self.m60 = 0;
            }
            let c = qb(self.m64);
            let y = 930 - self.m56;
            self.dots.insert((765 - self.m56 - self.m60, y), c);
            self.dots.insert((2370 + self.m56 + self.m60, y), c);
        }
    }

    /// ☆ の色 (Timer1 / Timer2: QBColor 15 ⇔ 1。最初の 1 回目で 15)
    fn star_color(&self) -> Color32 {
        let iv = match self.rank {
            0 => 200,
            1..=14 => 250,
            _ => return Color32::BLACK,
        };
        let n = self.t0.elapsed().as_millis() / iv;
        if n == 0 {
            Color32::BLACK
        } else if n % 2 == 1 {
            qb(15)
        } else {
            qb(1)
        }
    }
}

/// 閉じたら Some(Some(確定メモ))、×で閉じたときは Some(None) (Form_Unload と同じく g_630078 を更新しない)
pub fn show(d: &mut RankDialog, ctx: &egui::Context) -> Option<Option<String>> {
    if d.pos.is_none() {
        // 元は frmMain の下寄り・左右中央に出す
        d.pos = ctx.input(|i| {
            let v = i.viewport();
            let outer = v.outer_rect?;
            let inner = v.inner_rect?;
            Some(Pos2::new(outer.center().x - CLIENT_W / 2.0, inner.top() + 24.0 + 188.0))
        });
    }
    let mut builder = egui::ViewportBuilder::default()
        .with_title("タイプウェル国語Ｒ")
        .with_inner_size([CLIENT_W, CLIENT_H])
        .with_resizable(false)
        .with_maximize_button(false)
        .with_minimize_button(false)
        .with_active(true);
    if let Some(p) = d.pos {
        builder = builder.with_position(p);
    }
    let mut result = None;
    ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("twelljr-rank-dialog"), builder, |ui, _class| {
        if ui.input(|i| i.viewport().close_requested()) {
            result = Some(None);
        }
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(face())).show(ui, |ui| {
            if body(d, ui) {
                result = Some(Some(d.memo.clone()));
            }
        });
    });
    if d.rank == 0 {
        ctx.request_repaint_after(Duration::from_millis(50));
    } else if d.rank < 15 {
        ctx.request_repaint_after(Duration::from_millis(125));
    }
    result
}

#[allow(clippy::too_many_arguments)]
fn text(g: &P, l: f32, t: f32, s: &str, fam: &str, pt: f32, c: Color32, bold: bool) {
    g.text(g.r(l, t, 6000.0, 400.0), s, fam, pt, c, Al::L, bold);
}

/// 中身を描く。閉じるとき true
fn body(d: &mut RankDialog, ui: &mut egui::Ui) -> bool {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(CLIENT_W, CLIENT_H), Sense::hover());
    let painter = ui.painter_at(rect);
    let g = P { p: &painter, o: rect.min };
    g.fill(rect, face());
    let navy = bgr(0x400000);
    let enabled = d.memo_enabled();

    // ---- 順位の表示 (Label3 / lblHoshi / Label1 / Label2) ----
    let star = d.star_color();
    let (l3, l3x, stars_dx, l1, l2, l12dx): (&str, f32, Option<f32>, Option<String>, &str, f32) = match d.rank {
        0 => ("おめでとうございます", 630.0, Some(0.0), None, "新記録樹立！", -90.0),
        1..=14 => match d.tie {
            Some(n) => ("おめでとうございます", 630.0, Some(0.0), Some(n.to_string()), "位タイ！！", 360.0),
            None => ("おめでとうございます", 630.0, Some(0.0), Some((d.rank + 1).to_string()), "位にランクイン！", 0.0),
        },
        15..=99 => match d.tie {
            Some(n) => ("がんばってください", 720.0, Some(90.0), Some(n.to_string()), "位タイでした。", 120.0),
            None => ("がんばってください", 720.0, Some(90.0), Some((d.rank + 1).to_string()), "位でした。", 360.0),
        },
        _ => ("残念でした。", 450.0, None, Some("100".into()), "位以内に入らず", 60.0),
    };
    text(&g, l3x, 300.0, l3, PGOTHIC, 11.25, bgr(0x61370A), false);
    if let Some(dx) = stars_dx {
        text(&g, 300.0 + dx, 300.0, "☆", PGOTHIC, 11.25, star, false);
        text(&g, 2655.0 - dx, 300.0, "☆", PGOTHIC, 11.25, star, false);
    }
    if let Some(n) = &l1 {
        // Label1 は右寄せ・AutoSize: 数字の右端が Label2 の手前 (設計時の右端 885) にそろう
        g.text(g.r(360.0 + l12dx, 705.0, 525.0, 285.0), n, PGOTHIC, 14.25, bgr(0xC00000), Al::R, true);
    }
    if d.rank == 0 {
        // Label2 は太字・紺。Left は −90 (表示サイズ 4)
        text(&g, 960.0 + l12dx, 735.0, l2, PGOTHIC, 12.0, bgr(8388608), true);
        d.timer3();
        for (&(x, y), &c) in &d.dots {
            let p = g.o + Vec2::new(x as f32 / 15.0, y as f32 / 15.0);
            g.p.rect_filled(Rect::from_min_size(p, Vec2::splat(1.0)), 0.0, c);
        }
    } else {
        text(&g, 960.0 + l12dx, 735.0, l2, PGOTHIC, 12.0, Color32::BLACK, false);
    }

    // ---- 右側: 説明 (Label4) か 差 (Frame1) ----
    if enabled {
        let (s, c) = if d.warn {
            ("半角12文字以内で入力してください。", bgr(192))
        } else {
            ("半角12文字以内で名前（メモ）などを入力してください。何も入力しない場合は記録達成時刻が入ります。", navy)
        };
        let r = g.r(3180.0, 315.0, 2565.0, 720.0);
        let font = FontId::new(9.0 * 96.0 / 72.0, FontFamily::Name(GOTHIC.into()));
        let galley = g.p.layout(s.to_string(), font, c, r.width());
        g.p.galley(r.min, galley, c);
    } else {
        frame(&g, g.r(3150.0, 195.0, 2565.0, 840.0), None);
        for (i, (cap, v)) in [("１位との差  -", d.diff.0), ("15位との差  -　", d.diff.1)].iter().enumerate() {
            let y = 195.0 + 255.0 + 240.0 * i as f32;
            text(&g, 3150.0 + 240.0, y, cap, GOTHIC, 9.0, navy, false);
            let r = g.r(3150.0 + 1530.0, y, 810.0, 180.0);
            g.text(r, &format!("{v:.3} 秒"), PGOTHIC, 9.0, navy, Al::R, false);
        }
    }

    // ---- Text1 ----
    let tr = g.r(360.0, 1260.0, 2415.0, 300.0);
    g.sunken(tr, if enabled { Color32::WHITE } else { face() });
    let font = FontId::new(9.75 * 96.0 / 72.0, FontFamily::Name(GOTHIC.into()));
    let te = egui::TextEdit::singleline(&mut d.memo)
        .frame(egui::Frame::NONE)
        .font(font)
        .text_color(if enabled { Color32::BLACK } else { Color32::from_gray(128) })
        .interactive(enabled)
        .margin(Vec2::ZERO);
    let inner = Rect::from_min_max(tr.min + Vec2::new(4.0, 3.0), tr.max - Vec2::new(3.0, 2.0));
    // 元ソフトは開いた時点で Text1 にフォーカスがあるが、打ち終わりの指の滑りで
    // メモに文字が入ってしまうので、クリックするまでは入力を受け付けない
    ui.put(inner, te);

    // ---- OK (Command1) ----
    let ok_clicked = button(ui, &g, g.r(4560.0, 1230.0, 1095.0, 375.0), "OK", true).clicked();
    let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
    if ok_clicked || enter {
        if enabled && len_b(&d.memo) > 12 {
            d.warn = true;
            return false;
        }
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_width_length() {
        assert_eq!(len_b("abcdefghijkl"), 12);
        assert_eq!(len_b("あいう"), 6);
        assert_eq!(len_b("ｱｲｳ"), 3);
    }

    /// Timer3 の点: 4 本の斜線 × 7 点 (左右対称)
    #[test]
    fn timer3_lines() {
        let mut d = RankDialog::new(0, None, (0.0, 0.0), String::new());
        d.t0 = Instant::now() - Duration::from_millis(50 * 200);
        d.timer3();
        assert_eq!(d.dots.len(), 2 * 4 * 7);
        assert!(d.dots.contains_key(&(765, 930)) && d.dots.contains_key(&(585 - 180, 750)));
        assert!(d.dots.contains_key(&(2370, 930)) && d.dots.contains_key(&(2370 + 180 + 180, 750)));
    }
}
