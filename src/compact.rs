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
        let enabled = !(running || counting);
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

/// コンパクトモードから開いた結果の画面の位置 (frmMain.Start_KeyDown の F5 / Ctrl+S など):
/// メイン画面の左上に合わせ、画面の右端・下端 (タスクバーの分 495 twips) からはみ出す分だけ戻す
pub fn child_pos(ctx: &egui::Context, size: Vec2) -> Option<Pos2> {
    ctx.input(|i| {
        let v = i.viewport();
        let outer = v.outer_rect?;
        let mut p = outer.min;
        if let Some(m) = v.monitor_size {
            // タイトルバーの分 (outer と inner の差) も足して収める
            let deco = v.inner_rect.map_or(28.0, |r| r.min.y - outer.min.y);
            p.x = p.x.min(m.x - size.x);
            p.y = p.y.min(m.y - 495.0 / 15.0 - size.y - deco);
        }
        Some(Pos2::new(p.x.max(0.0), p.y.max(0.0)))
    })
}
