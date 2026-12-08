//! コンパクトモード (frmMain の g_6300D0(103) = 1)。[F2] か右クリックメニューで切り替える。
//!
//! 配置は frmMain.proc_5586D0 (表示サイズ 4 の分) と、原版を Wine で動かして撮った画面から (twips)。
//! メニューバーを隠し、クライアントを 5400×1065 にして次の部品だけを出す:
//!
//! | 部品 | 位置・大きさ | 中身 |
//! |---|---|---|
//! | Picture1 | 90,90 5220×465 | 流れる文字 (lblBig)。カウントダウンは lblBig(0) に出す (Timer2) |
//! | Start | 90,675 825×300 | 「ready」 |
//! | KeikaTime | 1020,675 825×300 | 経過タイム (左寄せ・細字) |
//! | lblBack | KeikaTime と同じ | ミスした打鍵の前後 4 文字のローマ字 (KeyPress) |
//! | speSuii(0〜7) | 2910+300k,675 285×90 | ラップを終えたマスを黒にする (proc_5286BC) |
//! | vt816(0〜19) | 2310+150i,825 135×150 | 目標インジケーター |
//!
//! Picture1 の下端 (555) より上は白。完走すると frmDialog2 (1 行の成績) を出し、閉じたら待機画面へ戻る。

use crate::app::{App, Phase};
use crate::classic::{Al, P, face, kana_color, modern, romaji_color};
use crate::engine::{LEN, State};
use crate::fonts::{GOTHIC, PGOTHIC};
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};

/// クライアントの大きさ (twips 5400×1065)
pub const CLIENT_W: f32 = 5400.0 / 15.0;
pub const CLIENT_H: f32 = 1065.0 / 15.0;
/// Picture1 の下端。ここより上は白 (frmDialog2 もこの高さで上に重なる)
pub const BAND_H: f32 = 555.0;

impl App {
    /// コンパクトモードの画面を描く。ready ボタンが押されたら true
    pub fn compact(&mut self, ui: &mut egui::Ui) -> bool {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(CLIENT_W, CLIENT_H), Sense::hover());
        let painter = ui.painter_at(rect);
        let g = P { p: &painter, o: rect.min };
        g.fill(rect, face());
        g.fill(g.r(0.0, 0.0, 5400.0, BAND_H), Color32::WHITE);
        let running = self.phase == Phase::Running;
        let counting = self.phase == Phase::Countdown;
        let t = self.trial.as_ref();
        let done = t.is_some_and(|t| t.state == State::Finished);

        // 流れる文字 (Picture1 / lblBig)。コンパクトモードでは待機中も出したまま (proc_5586D0: Picture1.Visible)
        let rb = g.r(90.0, 90.0, 5220.0, 465.0);
        g.sunken(rb, Color32::WHITE);
        let bo = rb.min + Vec2::splat(2.0);
        let cell = |j: usize| {
            let top = if j == 3 { 30.0 } else { 45.0 };
            Rect::from_min_size(bo + Vec2::new(crate::classic::px(120.0 + 330.0 * j as f32), crate::classic::px(top)), Vec2::new(22.0, 23.0))
        };
        painter.rect_stroke(cell(3), crate::classic::radius(), Stroke::new(1.0, if modern() { crate::classic::INK } else { Color32::BLACK }), egui::StrokeKind::Inside);
        if let Some(t) = t.filter(|_| !done) {
            for j in 0..15usize {
                let k = t.kpos as isize - 3 + j as isize;
                if k < 0 || k as usize >= t.kana.len().min(264) {
                    continue;
                }
                let k = k as usize;
                if let Some(c) = kana_color(t, k, false) {
                    g.text(cell(j), &t.kana[k], GOTHIC, 15.75, c, Al::C, j == 3);
                }
            }
        }
        if counting {
            // Timer2: カウントダウンの数字は lblBig(0) に出す
            let n = self.countdown_left().ceil() as i32;
            if (1..=3).contains(&n) {
                g.text(cell(0), &n.to_string(), GOTHIC, 15.75, Color32::BLACK, Al::C, false);
            }
        }

        // ready ボタン (Start)
        let rs = g.r(90.0, 675.0, 825.0, 300.0);
        // 完走後、順位ダイアログを閉じて待機画面に戻るまで (proc_557108 まで) は押せない
        let enabled = !(running || counting || self.phase == Phase::Done);
        let resp = ui.interact(rs, ui.scope_id().with("ready"), if enabled { Sense::click() } else { Sense::hover() });
        g.button_face(rs, resp.is_pointer_button_down_on(), enabled && resp.hovered(), false);
        let fg = if enabled { Color32::BLACK } else { Color32::from_gray(160) };
        g.text(Rect::from_min_size(rs.min + Vec2::new(0.0, 3.0), rs.size()), "ready", GOTHIC, 9.0, fg, Al::C, false);
        let clicked = enabled && resp.clicked();

        // 経過タイム (KeikaTime: 左寄せ・細字)。隠す設定は通常モードと同じく結果表示の間だけ解く
        let rk = g.r(1020.0, 675.0, 825.0, 300.0);
        let hide = self.settings.hide_elapsed && !self.reveal;
        g.sunken(rk, if hide { face() } else { Color32::WHITE });
        if !hide {
            let s = if running {
                format!("{:.1} ", self.elapsed_secs())
            } else if self.shown_time == 0.0 {
                " 0.0 ".to_string()
            } else {
                format!("{:.1} ", self.shown_time)
            };
            g.text(rk.shrink2(Vec2::new(3.0, 2.0)), &s, PGOTHIC, 11.25, Color32::BLACK, Al::L, false);
        }

        // ミスした打鍵の前後 4 文字 (lblBack の上に lblMoji(m60 − 1 〜 m60 + 2) を出す)
        if let Some(t) = t.filter(|t| running && t.cur_missed) {
            g.sunken(rk, Color32::WHITE);
            let mode_c = romaji_color(self.mode);
            // 打つべき文字は 2 マス目 (lblBack.Left + 60 + 幅)。1 打目なら 1 マス目は空
            for i in t.pos.saturating_sub(1)..(t.pos + 3).min(LEN) {
                let n = i + 1 - t.pos;
                let ch = t.exp[i];
                let s = if ch == '_' {
                    if i == t.pos { "_".to_string() } else { " ".to_string() }
                } else if self.settings.uppercase {
                    ch.to_ascii_uppercase().to_string()
                } else {
                    ch.to_string()
                };
                let c = if i < t.pos {
                    Color32::from_gray(128)
                } else if i == t.pos {
                    Color32::from_rgb(255, 0, 0)
                } else {
                    mode_c
                };
                g.text(g.r(1020.0 + 60.0 + 180.0 * n as f32, 675.0 + 30.0, 180.0, 240.0), &s, GOTHIC, 12.0, c, Al::C, false);
            }
        }

        // ラップのマス (speSuii)。終えたラップは黒
        for k in 0..8 {
            let r = g.r(2910.0 + 300.0 * k as f32, 675.0, 285.0, 90.0);
            let lap_done = t.is_some_and(|t| t.laps[k].is_some());
            painter.rect_filled(r, 0.0, if lap_done { Color32::BLACK } else { Color32::WHITE });
            painter.rect_stroke(r, 0.0, Stroke::new(1.0, Color32::from_gray(128)), egui::StrokeKind::Inside);
        }

        // 目標インジケーター (vt816)
        for (i, c) in self.indicator_cells().iter().enumerate() {
            let r = g.r(2310.0 + 150.0 * i as f32, 825.0, 135.0, 150.0);
            let lit = *c != face();
            painter.rect_filled(r, 0.0, if lit { *c } else { face() });
            painter.rect_stroke(r, 0.0, Stroke::new(1.0, Color32::from_gray(128)), egui::StrokeKind::Inside);
        }
        clicked
    }
}

/// コンパクトモードから開いた結果の画面の位置 (frmMain.Start_KeyDown の F5 / Ctrl+S / F7、mnuTopLP_Click など):
/// メイン画面の左上に合わせ、画面からはみ出す分だけ戻す
pub fn child_pos(ctx: &egui::Context, size: Vec2) -> Option<Pos2> {
    let outer = ctx.input(|i| i.viewport().outer_rect)?;
    Some(clamp_pos(ctx, outer.min, size))
}

/// 窓が画面の右端・下端 (タスクバーの分 495 twips を除く) からはみ出す分だけ戻し、左上が負なら 0 にする
/// (コンパクトモードの mnuSougouP_Click などの後半)
pub fn clamp_pos(ctx: &egui::Context, mut p: Pos2, size: Vec2) -> Pos2 {
    ctx.input(|i| {
        let v = i.viewport();
        if let (Some(m), Some(outer)) = (v.monitor_size, v.outer_rect) {
            // タイトルバーの分 (outer と inner の差) も足して収める
            let deco = v.inner_rect.map_or(28.0, |r| r.min.y - outer.min.y);
            p.x = p.x.min(m.x - size.x);
            p.y = p.y.min(m.y - 495.0 / 15.0 - size.y - deco);
        }
    });
    Pos2::new(p.x.max(0.0), p.y.max(0.0))
}

/// 位置を覚えていない窓 (TOP15・記録詳細) を開いたときの位置。開いた最初のフレームで決めて、閉じるまで同じ値を返す。
/// 通常モードで開いたときは None (OS に任せる)
pub fn open_pos(ctx: &egui::Context, key: &str, shown: bool, compact: bool, size: Vec2) -> Option<Pos2> {
    let id = egui::Id::unique(("twelljr-open-pos", key));
    if !shown {
        ctx.data_mut(|d| d.remove::<Option<Pos2>>(id));
        return None;
    }
    if let Some(p) = ctx.data(|d| d.get_temp::<Option<Pos2>>(id)) {
        return p;
    }
    let p = if compact { child_pos(ctx, size) } else { None };
    ctx.data_mut(|d| d.insert_temp(id, p));
    p
}

/// コンパクトモードの完了ダイアログ (frmDialog2: 1 行で順位・タイム・レベル・ミス数を出す)
pub struct Dialog2 {
    /// g_630048 (0 始まり)。100 = 100 位以内に入らず
    pub rank: usize,
    /// 同タイムのときの表示順位 (g_630134 = 255 なら g_630048 − g_630049 + 1)
    pub tie: Option<usize>,
    pub time: f64,
    pub misses: u32,
    pub mode: crate::words::Mode,
    /// 窓の位置 (開いたときにメイン画面の左上に合わせる)
    pos: Option<Pos2>,
}

impl Dialog2 {
    pub fn new(rank: usize, tie: Option<usize>, time: f64, misses: u32, mode: crate::words::Mode) -> Self {
        Dialog2 { rank, tie, time, misses, mode, pos: None }
    }

    /// メモを残す (15 位以内)。メモは入力せず、前回のメモ (g_630078) をそのまま使う
    pub fn memo_kept(&self) -> bool {
        self.rank < 15
    }

    /// lbl1: 「新記録！」/「    N 位」/「100 位外」(Format "@@@@@" で右寄せ 5 桁)
    pub fn rank_text(&self) -> String {
        match self.rank {
            0 => "新記録！".to_string(),
            r if r < 100 => format!("{:>5} 位", self.tie.unwrap_or(r + 1)),
            _ => "100 位外".to_string(),
        }
    }

    /// lbl2: "Time:" & Format(Format(time, "#0.000"), "@@@@@@@") & "s"
    pub fn time_text(&self) -> String {
        format!("Time:{:>7}s", format!("{:.3}", self.time))
    }

    /// lbl4: "Ms:" & Format(misses, "@@")
    pub fn miss_text(&self) -> String {
        format!("Ms:{:>2}", self.misses)
    }
}

/// frmDialog2 を出す。閉じたら true。
/// 窓はメイン画面と同じ位置・同じ幅で、高さは Picture1 の下端まで (Form_Load)。キャプションは「基本常用語　成績」など
pub fn show_dialog2(d: &mut Dialog2, ctx: &egui::Context) -> bool {
    if d.pos.is_none() {
        d.pos = ctx.input(|i| i.viewport().outer_rect.map(|r| r.min));
    }
    let size = Vec2::new(CLIENT_W, BAND_H / 15.0);
    let mut builder = egui::ViewportBuilder::default()
        .with_title(format!("{}\u{3000}成績", d.mode.label()))
        .with_inner_size(size)
        .with_resizable(false)
        .with_maximize_button(false)
        .with_minimize_button(false)
        .with_active(true);
    if let Some(p) = d.pos {
        builder = builder.with_position(p);
    }
    let mut close = false;
    ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("twelljr-dialog2"), builder, |ui, _class| {
        if ui.input(|i| i.viewport().close_requested()) {
            close = true;
        }
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(face())).show(ui, |ui| {
            if dialog2_body(d, ui, size) {
                close = true;
            }
        });
    });
    close
}

fn dialog2_body(d: &Dialog2, ui: &mut egui::Ui, size: Vec2) -> bool {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter_at(rect);
    let g = P { p: &painter, o: rect.min };
    g.fill(rect, face());
    let h = BAND_H;
    // 文字の幅 (AutoSize) を測って、左から 240 twips ずつ空けて並べる (表示サイズ 4: var_88 = 240)
    let font = egui::FontId::new(9.0 * 96.0 / 72.0, egui::FontFamily::Name(GOTHIC.into()));
    let width = |s: &str| ui.fonts_mut(|f| f.layout_no_wrap(s.to_string(), font.clone(), Color32::BLACK).size().x) * 15.0 + 30.0;
    let lbl_h = 180.0;
    let top = (h - lbl_h) / 2.0;
    let mut x = 360.0;
    // lbl1 (順位。太字・&H00C00000)
    let s1 = d.rank_text();
    g.text(g.r(x, top, 2000.0, lbl_h), &s1, GOTHIC, 9.0, Color32::from_rgb(0, 0, 0xC0), Al::L, true);
    x += width(&s1) + 240.0;
    // lbl2 (タイム)
    let s2 = d.time_text();
    g.text(g.r(x, top, 2000.0, lbl_h), &s2, GOTHIC, 9.0, Color32::BLACK, Al::L, false);
    x += width(&s2) + 240.0;
    // lbl3 (レベル。白地の枠つき。上は lbl1 より 15 上)
    let lv = crate::stats::level(crate::stats::round_ms(d.time));
    let w3 = width(lv) + 30.0;
    let r3 = g.r(x, top - 15.0, w3, 210.0);
    g.sunken(r3, Color32::WHITE);
    g.text(Rect::from_min_size(r3.min + Vec2::new(0.0, 1.5), r3.size()), lv, crate::detail::level_font(d.time), 9.0, Color32::BLACK, Al::C, false);
    x += w3 + 240.0;
    // lbl4 (ミス数。赤)
    g.text(g.r(x, top, 2000.0, lbl_h), &d.miss_text(), GOTHIC, 9.0, Color32::from_rgb(255, 0, 0), Al::L, false);
    // OK (Command1): 右端から 240、上下中央。スペースでは押せない (Command1_KeyPress)
    let ok_r = g.r(5400.0 - 810.0 - 240.0, (h - 330.0) / 2.0, 810.0, 330.0);
    let ok = crate::detail::button(ui, &g, ok_r, "OK", true).clicked();
    ok || ui.input(|i| i.key_pressed(egui::Key::Enter))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::words::Mode;

    #[test]
    fn dialog2_texts() {
        let d = Dialog2::new(0, None, 52.4, 3, Mode::Kihon);
        assert_eq!(d.rank_text(), "新記録！");
        assert_eq!(d.time_text(), "Time: 52.400s");
        assert_eq!(d.miss_text(), "Ms: 3");
        assert_eq!(Dialog2::new(2, None, 52.4, 12, Mode::Kihon).rank_text(), "    3 位");
        assert_eq!(Dialog2::new(4, Some(3), 52.4, 0, Mode::Kihon).rank_text(), "    3 位");
        assert_eq!(Dialog2::new(100, None, 152.4, 0, Mode::Kihon).rank_text(), "100 位外");
        assert_eq!(Dialog2::new(100, None, 152.4, 0, Mode::Kihon).time_text(), "Time:152.400s");
        assert!(Dialog2::new(14, None, 1.0, 0, Mode::Kihon).memo_kept());
        assert!(!Dialog2::new(15, None, 1.0, 0, Mode::Kihon).memo_kept());
    }
}
