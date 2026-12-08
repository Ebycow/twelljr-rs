//! 元ソフトと同じ配置のメイン画面 (表示サイズ 4 = 既定)。
//!
//! 座標は frmMain.proc_54E110 (サイズ 4 のレイアウト処理) の値を twips のまま使い、
//! 15 twips = 1 px で描く。色・太字の規則は KeyPress / proc_521F0C / Timer2 から。

use crate::app::{App, Phase};
use crate::engine::{LEN, State};
use crate::fonts::{GOTHIC, PGOTHIC};
use crate::stats;
use eframe::egui::{self, Align2, Color32, FontFamily, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub const CLIENT_W: f32 = 9840.0 / 15.0;
pub const CLIENT_H: f32 = 5430.0 / 15.0;

/// 画面の見た目 (スキン)。配置・フォント・判定は共通で、部品の描き方と色だけが変わる
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Skin {
    /// 細枠・角丸・落ち着いた配色 (既定)
    #[default]
    Modern,
    /// 元ソフトどおりの 3D 枠と原色
    Classic,
}

static MODERN: AtomicBool = AtomicBool::new(true);

/// 描画に使うスキンを切り替える (全ウィンドウ共通)
pub fn set_skin(skin: Skin) {
    MODERN.store(skin == Skin::Modern, Ordering::Relaxed);
}

/// モダンスキンで描くか
pub fn modern() -> bool {
    MODERN.load(Ordering::Relaxed)
}

/// 背景色。モダンは元の 3D 灰色 (240,240,240) をほんの少し青みに寄せる
pub fn face() -> Color32 {
    if modern() { Color32::from_rgb(0xF2, 0xF3, 0xF5) } else { Color32::from_rgb(240, 240, 240) }
}
/// 枠線・区切り線の色 (モダンは元の 3D 枠の代わりに 1px の細い線で囲む)
pub const LINE: Color32 = Color32::from_rgb(0xD0, 0xD4, 0xDA);
/// ボタンの枠線
pub const BTN_LINE: Color32 = Color32::from_rgb(0xC2, 0xC7, 0xCF);
/// 既定ボタン・フォーカスの差し色
pub const ACCENT: Color32 = Color32::from_rgb(0x3B, 0x6F, 0xD8);
/// 黒地のラベルは真っ黒ではなく濃いスレート色にする
pub const INK: Color32 = Color32::from_rgb(0x2B, 0x30, 0x38);
/// 枠の角丸 (px)。クラシックは 0
pub fn radius() -> f32 {
    if modern() { 2.0 } else { 0.0 }
}
/// 選択行・差し色 (クラシックは Wine の既定の強調色)
pub fn accent() -> Color32 {
    if modern() { ACCENT } else { Color32::from_rgb(0x33, 0x99, 0xFF) }
}
const TYPED_KANA: Color32 = Color32::from_rgb(0xC0, 0xC0, 0xC0);
const TYPED_ROMAJI: Color32 = Color32::from_rgb(0x80, 0x80, 0x80);
const UNREACH: Color32 = Color32::from_rgb(0x80, 0x80, 0x80);
fn red() -> Color32 {
    if modern() { Color32::from_rgb(0xE5, 0x20, 0x20) } else { Color32::from_rgb(255, 0, 0) }
}
const BLUE_WORD: Color32 = Color32::from_rgb(0, 0, 0xC0);

/// 流れる文字の枠 (Picture1) の Top。200 打を過ぎると 3990 → 3270 へ 90 ずつ上がる (Timer1)
pub struct FlowBox {
    pub top: f32,
    last: Instant,
}

impl Default for FlowBox {
    fn default() -> Self {
        FlowBox { top: 3990.0, last: Instant::now() }
    }
}

impl FlowBox {
    pub fn reset(&mut self) {
        self.top = 3990.0;
        self.last = Instant::now();
    }
    pub fn update(&mut self, pos: usize) -> bool {
        if pos > 199 && self.top > 3270.0 {
            if self.last.elapsed() >= Duration::from_millis(50) {
                self.top = (self.top - 90.0).max(3270.0);
                self.last = Instant::now();
            }
            return true;
        }
        false
    }
}

pub(crate) fn px(t: f32) -> f32 {
    t / 15.0
}

pub(crate) struct P<'a> {
    pub p: &'a egui::Painter,
    pub o: Pos2,
}

#[derive(Clone, Copy)]
pub(crate) enum Al {
    L,
    R,
    C,
}

impl P<'_> {
    pub fn r(&self, l: f32, t: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(self.o + Vec2::new(px(l), px(t)), Vec2::new(px(w), px(h)))
    }
    pub fn fill(&self, r: Rect, c: Color32) {
        self.p.rect_filled(r, 0.0, c);
    }
    /// BorderStyle=1 のラベル。クラシックは 3D の凹み枠、モダンは角を少し丸めた 1px の細枠
    pub fn sunken(&self, r: Rect, bg: Color32) {
        if !modern() {
            self.fill(r, bg);
            let s = |a: Pos2, b: Pos2, c: Color32| self.p.line_segment([a, b], Stroke::new(1.0, c));
            let (l, t, rr, b) = (r.left() + 0.5, r.top() + 0.5, r.right() - 0.5, r.bottom() - 0.5);
            s(Pos2::new(l, t), Pos2::new(rr, t), Color32::from_gray(160));
            s(Pos2::new(l, t), Pos2::new(l, b), Color32::from_gray(160));
            s(Pos2::new(l, b), Pos2::new(rr, b), Color32::WHITE);
            s(Pos2::new(rr, t), Pos2::new(rr, b), Color32::WHITE);
            s(Pos2::new(l + 1.0, t + 1.0), Pos2::new(rr - 1.0, t + 1.0), Color32::from_gray(105));
            s(Pos2::new(l + 1.0, t + 1.0), Pos2::new(l + 1.0, b - 1.0), Color32::from_gray(105));
            return;
        }
        let bg = if bg == Color32::BLACK { INK } else { bg };
        let dark = (bg.r() as u32 + bg.g() as u32 + bg.b() as u32) < 300;
        self.p.rect_filled(r, radius(), bg);
        if !dark {
            self.p.rect_stroke(r, radius(), Stroke::new(1.0, LINE), egui::StrokeKind::Inside);
        }
    }
    /// 横の区切り線 (クラシックは 2 本線の彫り込み)
    pub fn etched_h(&self, r: Rect) {
        let y = r.top() + 0.5;
        if !modern() {
            self.p.line_segment([Pos2::new(r.left(), y), Pos2::new(r.right(), y)], Stroke::new(1.0, Color32::from_gray(160)));
            self.p.line_segment(
                [Pos2::new(r.left(), y + 1.0), Pos2::new(r.right(), y + 1.0)],
                Stroke::new(1.0, Color32::WHITE),
            );
            return;
        }
        self.p.line_segment([Pos2::new(r.left(), y), Pos2::new(r.right(), y)], Stroke::new(1.0, LINE));
    }
    /// ボタンの面 (CommandButton・スクロールバーのつまみ)。
    /// クラシックは 3D の出っ張り (既定ボタンは黒枠と点線のフォーカス枠)、モダンは白地に細枠と下側の薄い影
    pub fn button_face(&self, r: Rect, pressed: bool, hovered: bool, default: bool) {
        if !modern() {
            self.classic_button_face(r, pressed, default);
            return;
        }
        let fill = if pressed {
            Color32::from_rgb(0xE4, 0xE7, 0xEB)
        } else if hovered {
            Color32::from_rgb(0xF8, 0xF9, 0xFB)
        } else {
            Color32::WHITE
        };
        if !pressed {
            self.p.rect_filled(r.translate(Vec2::new(0.0, 1.0)), radius() + 1.0, Color32::from_black_alpha(14));
        }
        self.p.rect_filled(r, radius() + 1.0, fill);
        let st = if default { Stroke::new(1.5, ACCENT) } else { Stroke::new(1.0, BTN_LINE) };
        self.p.rect_stroke(r, radius() + 1.0, st, egui::StrokeKind::Inside);
    }
    fn classic_button_face(&self, r: Rect, pressed: bool, default: bool) {
        self.fill(r, face());
        let s = |a: Pos2, b: Pos2, c: Color32| self.p.line_segment([a, b], Stroke::new(1.0, c));
        let mut b = r;
        if default {
            self.p.rect_stroke(r, 0.0, Stroke::new(1.0, Color32::BLACK), egui::StrokeKind::Inside);
            b = r.shrink(1.0);
        }
        let (l, t, rr, bb) = (b.left() + 0.5, b.top() + 0.5, b.right() - 0.5, b.bottom() - 0.5);
        let (hi, lo) = if pressed { (Color32::from_gray(105), Color32::WHITE) } else { (Color32::WHITE, Color32::from_gray(105)) };
        s(Pos2::new(l, t), Pos2::new(rr, t), hi);
        s(Pos2::new(l, t), Pos2::new(l, bb), hi);
        s(Pos2::new(l, bb), Pos2::new(rr, bb), lo);
        s(Pos2::new(rr, t), Pos2::new(rr, bb), lo);
        s(Pos2::new(l + 1.0, bb - 1.0), Pos2::new(rr - 1.0, bb - 1.0), Color32::from_gray(160));
        s(Pos2::new(rr - 1.0, t + 1.0), Pos2::new(rr - 1.0, bb - 1.0), Color32::from_gray(160));
        if default {
            // フォーカス枠 (点線)
            let fr = b.shrink(3.0);
            let mut x = fr.left();
            while x < fr.right() {
                let x2 = (x + 1.0).min(fr.right());
                s(Pos2::new(x, fr.top() + 0.5), Pos2::new(x2, fr.top() + 0.5), Color32::BLACK);
                s(Pos2::new(x, fr.bottom() - 0.5), Pos2::new(x2, fr.bottom() - 0.5), Color32::BLACK);
                x += 2.0;
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn text(&self, r: Rect, s: &str, fam: &str, pt: f32, c: Color32, al: Al, bold: bool) {
        let size = pt * 96.0 / 72.0;
        let font = FontId::new(size, FontFamily::Name(fam.into()));
        let (pos, a) = match al {
            Al::L => (r.left_top(), Align2::LEFT_TOP),
            Al::R => (r.right_top(), Align2::RIGHT_TOP),
            Al::C => (r.center_top(), Align2::CENTER_TOP),
        };
        self.p.text(pos, a, s, font.clone(), c);
        if bold {
            self.p.text(pos + Vec2::new(0.6, 0.0), a, s, font, c);
        }
    }
}

impl App {
    /// メイン画面を描く。READY ボタンが押されたら true
    pub fn classic(&mut self, ui: &mut egui::Ui) -> bool {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(CLIENT_W, CLIENT_H), Sense::hover());
        let painter = ui.painter_at(rect);
        let g = P { p: &painter, o: rect.min };
        g.fill(rect, face());
        let running = self.phase == Phase::Running;
        let counting = self.phase == Phase::Countdown;
        let t = self.trial.as_ref();
        let done = t.is_some_and(|t| t.state == State::Finished);

        // 区切り線 (Label5 / Label6)
        g.etched_h(g.r(0.0, 0.0, 10125.0, 45.0));
        g.etched_h(g.r(0.0, 5040.0, 10005.0, 45.0));

        // カウントダウン欄 (Label3)
        let r3 = g.r(420.0, 315.0, 735.0, 360.0);
        g.sunken(r3, Color32::WHITE);
        let (cd, cdc) = match self.phase {
            Phase::Countdown => (self.countdown_text(), Color32::BLACK),
            Phase::Running => (" GO!".to_string(), red()),
            Phase::Done if self.trial.is_some() => (" GO!".to_string(), red()),
            _ => (String::new(), Color32::BLACK),
        };
        g.text(r3.shrink2(Vec2::new(2.0, 1.0)), &cd, PGOTHIC, 15.75, cdc, Al::L, false);

        // READY ボタン (Start)
        let rs = g.r(1650.0, 300.0, 1695.0, 405.0);
        // 完走後、順位ダイアログを閉じて待機画面に戻るまで (proc_557108 まで) は押せない
        let enabled = !(running || counting || self.phase == Phase::Done);
        let resp = ui.interact(rs, ui.scope_id().with("ready"), if enabled { Sense::click() } else { Sense::hover() });
        let pressed = resp.is_pointer_button_down_on();
        g.button_face(rs, pressed, enabled && resp.hovered(), false);
        g.text(
            Rect::from_min_size(rs.min + Vec2::new(0.0, 5.0), rs.size()),
            "READY",
            GOTHIC,
            12.0,
            if enabled { Color32::BLACK } else { Color32::from_gray(160) },
            Al::C,
            false,
        );
        let clicked = enabled && resp.clicked();

        // モード名 (Label7: proc_557108 で g_6300AC のモード色にする)
        // Left = (ScaleWidth - Width) / 2
        let mode_color = romaji_color(self.mode);
        let mode_header = format!("【 {} 】", self.mode.name());
        g.text(
            g.r((9840.0 - 4200.0) / 2.0, 390.0, 4200.0, 240.0),
            &mode_header,
            GOTHIC,
            12.0,
            mode_color,
            Al::C,
            true,
        );
        // Time (Label2) と経過 (KeikaTime)
        g.text(g.r(7530.0, 375.0, 570.0, 240.0), "Time", GOTHIC, 12.0, Color32::BLACK, Al::L, true);
        let rk = g.r(8280.0, 315.0, 1155.0, 360.0);
        // 隠す設定は待機中・カウントダウン中・計測中を通して効く。見せるのは完走直後の結果表示の間だけ
        let hide_elapsed = self.settings.hide_elapsed && !self.reveal;
        g.sunken(rk, if hide_elapsed { face() } else { Color32::WHITE });
        let elapsed = if running { self.elapsed_secs() } else { self.shown_time };
        if !hide_elapsed {
            g.text(rk.shrink2(Vec2::new(4.0, 1.0)), &format!("{:.1} ", elapsed), PGOTHIC, 15.75, Color32::BLACK, Al::R, true);
        }

        // かな欄 (Line / Shape / Label1)。モダンは元の上下の黒線の代わりに細枠の白いカードにする
        if modern() {
            let card = Rect::from_min_max(g.r(270.0, 900.0, 0.0, 0.0).min, g.r(9585.0, 2415.0, 0.0, 0.0).min);
            painter.rect_filled(card, radius() + 2.0, Color32::WHITE);
            painter.rect_stroke(card, radius() + 2.0, Stroke::new(1.0, LINE), egui::StrokeKind::Inside);
            for i in 0..5 {
                let y = 945.0 + 240.0 * i as f32 + 225.0;
                g.fill(g.r(300.0, y, 9270.0, 15.0), Color32::from_rgb(0xEE, 0xF0, 0xF3));
            }
        } else {
            g.fill(g.r(270.0, 915.0, 9315.0, 1500.0), Color32::WHITE);
            for i in 0..5 {
                let y = 945.0 + 240.0 * i as f32 + 225.0;
                g.fill(g.r(300.0, y, 9270.0, 15.0), Color32::from_gray(232));
            }
            for y in [900.0, 2400.0] {
                painter.line_segment(
                    [g.o + Vec2::new(px(285.0) - 2.0, px(y)), g.o + Vec2::new(px(9550.0) + 2.0, px(y))],
                    Stroke::new(1.0, Color32::BLACK),
                );
            }
        }
        if let Some(t) = t {
            if !counting {
                for (k, s) in t.kana.iter().enumerate().take(264) {
                    // lblKana(0〜263): 幅 240 (行末だけ 225)・中央寄せ。Start_Click で
                    // み・の・ぬ・か・ふ・へ・が・ぶ・べ だけ Alignment = 0 (左寄せ) にする
                    let w = if k % 44 == 43 { 225.0 } else { 240.0 };
                    let r = g.r(300.0 + 210.0 * (k % 44) as f32, 945.0 + 240.0 * (k / 44) as f32, w, 225.0);
                    let al = if ["み", "の", "ぬ", "か", "ふ", "へ", "が", "ぶ", "べ"].contains(&s.as_str()) { Al::L } else { Al::C };
                    let c = kana_color(t, k, done);
                    if let Some(c) = c {
                        g.text(r, s, PGOTHIC, 11.0, c, al, false);
                    }
                }
            }
        }

        // インジケーター・Level・Miss
        let ind = self.indicator_cells();
        for (i, c) in ind.iter().enumerate() {
            let r = g.r(300.0 + 150.0 * i as f32, 2580.0, 135.0, 150.0);
            if modern() {
                let lit = *c != face();
                painter.rect_filled(r, 2.0, if lit { *c } else { Color32::WHITE });
                if !lit {
                    painter.rect_stroke(r, 2.0, Stroke::new(1.0, BTN_LINE), egui::StrokeKind::Inside);
                }
            } else {
                g.fill(r, *c);
                painter.rect_stroke(r, 0.0, Stroke::new(1.0, Color32::from_gray(110)), egui::StrokeKind::Inside);
            }
        }
        g.text(g.r(7710.0, 2550.0, 555.0, 240.0), "Level", GOTHIC, 9.75, Color32::from_gray(64), Al::L, false);
        g.text(g.r(8760.0, 2550.0, 450.0, 240.0), "Miss", GOTHIC, 9.75, Color32::from_gray(64), Al::L, false);
        // Label10: レベルとフォント (proc_51B39C の g_630044。2 文字のレベル = 76 秒未満はゴシック)
        let rt = self.result.as_ref().and_then(|r| r.time).map(stats::round_ms);
        let lvl = rt.map(stats::level).unwrap_or("-");
        let lvl_font = rt.map_or(PGOTHIC, crate::detail::level_font);
        g.text(g.r(8250.0, 2535.0, 420.0, 240.0), lvl, lvl_font, 11.25, Color32::BLACK, Al::C, false);
        let misses = t.map(|t| t.misses).unwrap_or(0);
        if !(self.settings.hide_misses && !self.reveal) {
            g.text(g.r(9120.0, 2530.0, 390.0, 240.0), &format!(" {}", misses), PGOTHIC, 11.25, Color32::BLACK, Al::R, false);
        }
        let tmsg = self.target_message();
        let wait_bs = t.is_some_and(|t| t.waiting_backspace());
        if let Some(msg) = &tmsg {
            g.text(g.r(3960.0, 2550.0, 3135.0, 255.0), &msg.0, PGOTHIC, 9.75, msg.1, Al::L, false);
            // Label9 の下に隠れた Label8 (目標) のツールチップは出たまま
            if let Some(secs) = self.trial_target_secs {
                let r8 = g.r(4920.0, 2550.0, 2055.0, 255.0);
                ui.interact(r8, ui.scope_id().with("target_label"), Sense::hover())
                    .on_hover_text(self.settings.target(self.mode).tooltip(secs));
            }
        } else if wait_bs {
            g.text(g.r(4920.0, 2550.0, 2055.0, 255.0), "BackSpace で戻ってください", PGOTHIC, 9.75, red(), Al::L, false);
        } else {
            let target = self.settings.target(self.mode);
            let secs = if running { self.trial_target_secs } else { self.current_target_secs() };
            if let (Some(cap), Some(secs)) = (target.caption(), secs) {
                let r8 = g.r(4920.0, 2550.0, 2055.0, 255.0);
                g.text(r8, &cap, PGOTHIC, 9.75, red(), Al::L, false);
                ui.interact(r8, ui.scope_id().with("target_label"), Sense::hover())
                    .on_hover_text(target.tooltip(secs));
            }
        }

        // ローマ字欄
        match t {
            Some(t) if !counting => {
                let flow = self.settings.flow_box && !done;
                let moved = t.pos >= 200;
                let hidden = |i: usize| -> bool {
                    if !flow {
                        return false;
                    }
                    let (row, col) = (i / 50, i % 50);
                    let rows = if moved { 1..4 } else { 4..7 };
                    rows.contains(&row) && (11..=44).contains(&col)
                };
                let (ws, we) = current_word(t);
                let mode_color = romaji_color(self.mode);
                for i in 0..LEN {
                    if hidden(i) {
                        continue;
                    }
                    let r = g.r(270.0 + 165.0 * (i % 50) as f32, 2895.0 + 240.0 * (i / 50) as f32, 180.0, 240.0);
                    let ch = t.exp[i];
                    let missed = t.t_miss[i].is_some();
                    let cur_miss = i == t.pos && t.cur_missed && !done;
                    let s = if ch == '_' {
                        if cur_miss { "_".to_string() } else { " ".to_string() }
                    } else if self.settings.uppercase {
                        ch.to_ascii_uppercase().to_string()
                    } else {
                        ch.to_string()
                    };
                    let c = if i < t.pos {
                        if done && missed { red() } else { TYPED_ROMAJI }
                    } else if cur_miss {
                        red()
                    } else {
                        mode_color
                    };
                    let bold = !done && i >= ws && i < we;
                    g.text(r, &s, GOTHIC, 12.0, c, Al::C, bold);
                }
                // ラップ (LapTime)
                let hide_laps = self.settings.hide_laps && !self.reveal;
                for i in 0..8 {
                    let r = g.r(8850.0, 2895.0 + 240.0 * i as f32, 735.0, 240.0);
                    g.sunken(r, if hide_laps { face() } else { Color32::WHITE });
                    if !hide_laps
                        && let Some(v) = t.laps[i]
                    {
                        g.text(r.shrink2(Vec2::new(3.0, 1.0)), &format!("{:.3} ", v), PGOTHIC, 9.0, Color32::BLACK, Al::R, false);
                    }
                }
                // 流れる文字 (Picture1 / lblBig)
                if flow {
                    let rb = g.r(2280.0, self.flow.top, 5220.0, 465.0);
                    g.sunken(rb, Color32::WHITE);
                    // 子コントロールの座標は 3D 枠 (2px) の内側が原点
                    let bo = rb.min + Vec2::splat(2.0);
                    for j in 0..15usize {
                        let k = t.kpos as isize - 3 + j as isize;
                        let top = if j == 3 { 30.0 } else { 45.0 };
                        let r = Rect::from_min_size(
                            bo + Vec2::new(px(120.0 + 330.0 * j as f32), px(top)),
                            Vec2::new(px(330.0), px(345.0)),
                        );
                        if j == 3 {
                            painter.rect_stroke(r, radius(), Stroke::new(1.0, if modern() { INK } else { Color32::BLACK }), egui::StrokeKind::Inside);
                        }
                        if k < 0 || k as usize >= t.kana.len().min(264) {
                            continue;
                        }
                        let k = k as usize;
                        if let Some(c) = kana_color(t, k, false) {
                            // lblBig(3) だけ FontBold (weight 700)
                            g.text(r, &t.kana[k], GOTHIC, 15.75, c, Al::C, j == 3);
                        }
                    }
                }
            }
            _ => {
                // 待機中はモード色の面 (proc_557108: lblMoji(400).BackColor = g_6300AC)
                painter.rect_filled(g.r(270.0, 2880.0, 9300.0, 1935.0), radius() * 2.0, mode_color);
            }
        }

        // バージョン (Label4)。原版は「ver2.2.3 Jan.13.2014」だが、ここには移植版のバージョンを出す
        let ver = concat!("ver", env!("CARGO_PKG_VERSION"));
        g.text(g.r(7500.0, 5160.0, 1965.0, 195.0), ver, GOTHIC, 9.75, Color32::from_gray(128), Al::R, false);
        clicked
    }

    fn countdown_text(&self) -> String {
        let left = self.countdown_left();
        match left.ceil() as i32 {
            3 => " 3".into(),
            2 => "   2".into(),
            1 => "     1".into(),
            n if n > 3 => format!(" {n}"),
            _ => " GO!".into(),
        }
    }

    /// Timer3: 目標ペースとの差を 20 マスで表示
    pub(crate) fn indicator_cells(&self) -> [Color32; 20] {
        let (Some(target_secs), Some(t)) = (self.trial_target_secs, self.trial.as_ref()) else {
            return [face(); 20];
        };
        let elapsed = match self.phase {
            Phase::Running => self.elapsed_secs(),
            // 完走後は Timer3 が止まった時の色を残す
            Phase::Done => self.shown_time,
            _ => return [face(); 20],
        };
        let mut cells = indicator_cells_for(
            target_secs,
            t.pos,
            elapsed,
            self.settings.indicator_ahead_step,
            self.settings.indicator_behind_step,
        );
        if self.phase == Phase::Done
            && let Some(tm) = self.result.as_ref().and_then(|r| r.time)
        {
            // 先頭のマスは目標達成なら青、未達成なら黄 (frmMain.proc_5286BC: m196 * 8 > m148)
            let achieved = (tm * 1000.0).round() < (target_secs * 1000.0).round();
            cells[0] = if achieved { ahead_blue() } else { behind_yellow() };
        }
        cells
    }

    fn target_message(&self) -> Option<(String, Color32)> {
        let target_secs = self.trial_target_secs?;
        let r = self.result.as_ref()?;
        let tm = r.time?;
        Some(target_message_for(target_secs, tm))
    }
}

/// インジケーターの色 (元は 0000FF / FFFF0F。原色を少しだけ落ち着かせる)
fn ahead_blue() -> Color32 {
    if modern() { Color32::from_rgb(0x25, 0x5D, 0xF0) } else { Color32::from_rgb(0, 0, 255) }
}
fn behind_yellow() -> Color32 {
    if modern() { Color32::from_rgb(0xF7, 0xD0, 0x2C) } else { Color32::from_rgb(255, 255, 0x0F) }
}

/// Timer3_Timer 相当: 目標タイム (合計秒) と現在打数・経過秒から 20 マスの色を決める。
/// 元ソフトは `For i = 0 To Int(diff / step)` で 0..=n を塗るため (diff / step).floor() + 1 マス点灯する。
fn indicator_cells_for(target_secs: f64, pos: usize, elapsed: f64, ahead_step: f64, behind_step: f64) -> [Color32; 20] {
    let mut cells = [face(); 20];
    let expect = target_secs / LEN as f64 * pos as f64;
    if expect - elapsed < 0.0 {
        // 遅れ: behind_step 秒ごとに 1 マス。10 マスまで黄色、それ以降は赤
        let n = (((elapsed - expect) / behind_step.max(0.1)) as usize + 1).min(20);
        for (i, c) in cells.iter_mut().enumerate().take(n) {
            *c = if i < 10 { behind_yellow() } else { red() };
        }
    } else {
        // 先行: ahead_step 秒ごとに 1 マス、青
        let n = (((expect - elapsed) / ahead_step.max(0.1)) as usize + 1).min(20);
        for c in cells.iter_mut().take(n) {
            *c = ahead_blue();
        }
    }
    cells
}

fn target_message_for(target_secs: f64, tm: f64) -> (String, Color32) {
    let ms = |t: f64| (t * 1000.0).round() as i64;
    if ms(tm) < ms(target_secs) {
        ("目標達成！".into(), red())
    } else {
        (format!("目標まであと {:.3} 秒", (tm - target_secs).max(0.0) + 0.001), Color32::BLACK)
    }
}

/// ローマ字の色 (proc_557108 で g_6300AC にモードごとの色を入れている。値は BGR)
pub(crate) fn romaji_color(m: crate::words::Mode) -> Color32 {
    let bgr: u32 = match m {
        crate::words::Mode::Kihon => 8388608,
        crate::words::Mode::Katakana => 6371082,
        crate::words::Mode::Kanji => 4866048,
        crate::words::Mode::Kotowaza => 5767458,
    };
    Color32::from_rgb((bgr & 0xFF) as u8, ((bgr >> 8) & 0xFF) as u8, ((bgr >> 16) & 0xFF) as u8)
}

/// かなの色。None = 表示しない (未入力の区切り "_")
pub(crate) fn kana_color(t: &crate::engine::Trial, k: usize, done: bool) -> Option<Color32> {
    let s = &t.kana[k];
    if done {
        // 終了時 (proc_5286BC): 全部黒、ミスした文字は赤、区切りは非表示
        if s == "_" {
            return None;
        }
        return Some(if t.kana_missed[k] { red() } else { Color32::BLACK });
    }
    if k < t.kpos {
        return Some(TYPED_KANA);
    }
    if k == t.kpos && t.cur_missed {
        return Some(red());
    }
    if s == "_" {
        return None;
    }
    if k >= t.reachable_kana {
        return Some(UNREACH);
    }
    if t.kana_blue[k] {
        return Some(BLUE_WORD);
    }
    Some(Color32::BLACK)
}

/// 太字にする「いま打っている語」の範囲 (lblMoji の FontBold, KeyPress の区切り処理)
fn current_word(t: &crate::engine::Trial) -> (usize, usize) {
    let mut s = t.pos.min(LEN - 1);
    while s > 0 && t.exp[s - 1] != '_' {
        s -= 1;
    }
    if t.exp[t.pos.min(LEN - 1)] == '_' {
        // 区切りの上にいるときは次の語
        s = t.pos + 1;
    }
    let mut e = s;
    while e < LEN && t.exp[e] != '_' {
        e += 1;
    }
    (s, e)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indicator_matches_vb6_cells() {
        let blue = ahead_blue();
        let yellow = behind_yellow();

        // 目標 40.0 秒、200 打時点の期待経過は 20.0 秒
        // 0.2 秒先行 -> 青 1 マス (0..=0)
        let c = indicator_cells_for(40.0, 200, 19.8, 0.5, 1.0);
        assert_eq!(c.iter().filter(|&&x| x == blue).count(), 1);
        // 2.0 秒先行 -> 青 5 マス (0..=4)
        let c = indicator_cells_for(40.0, 200, 18.0, 0.5, 1.0);
        assert_eq!(c.iter().filter(|&&x| x == blue).count(), 5);
        // 刻み 1.0 秒なら 2.0 秒先行 -> 青 3 マス (0..=2)
        let c = indicator_cells_for(40.0, 200, 18.0, 1.0, 1.0);
        assert_eq!(c.iter().filter(|&&x| x == blue).count(), 3);
        // 0.3 秒遅れ -> 黄 1 マス (0..=0)
        let c = indicator_cells_for(40.0, 200, 20.3, 0.5, 1.0);
        assert_eq!(c.iter().filter(|&&x| x == yellow).count(), 1);
        // 10.5 秒遅れ -> 黄 10 マス + 赤 1 マス
        let c = indicator_cells_for(40.0, 200, 30.5, 0.5, 1.0);
        assert_eq!(c.iter().filter(|&&x| x == yellow).count(), 10);
        assert_eq!(c.iter().filter(|&&x| x == red()).count(), 1);
    }

    #[test]
    fn target_message_boundaries() {
        assert_eq!(target_message_for(56.0, 55.999).0, "目標達成！");
        assert_eq!(target_message_for(56.0, 56.000).0, "目標まであと 0.001 秒");
        assert_eq!(target_message_for(55.123, 55.122).0, "目標達成！");
        assert_eq!(target_message_for(55.123, 55.123).0, "目標まであと 0.001 秒");
    }
}
