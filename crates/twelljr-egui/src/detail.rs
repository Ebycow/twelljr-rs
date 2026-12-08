//! 記録詳細 (FormD)。元ソフトと同じ配置で別ウィンドウに描く (ClientSize 9840x5715 twips)。
//!
//! 集計は FormD.Form_Load (FormEvent6) の移植:
//!   * 速く打った語句 / 遅く打った語句 … 語ごとの 秒/打 の小さい順・大きい順 8 語
//!   * ﾛｽ/打 … 語のミスロス (m4800) の合計 / 打数
//!   * 遅いローマ字 … 母音か「ん」で区切った音ごとの 秒/打 の大きい順
//!   * タイムロス … m4800 (最後にミスした時刻 − 直前の正打時刻) の合計
//!   * トップ/ワーストスピード … 連続 20 打の最速・最遅 (打/分)
//!   * 前半/後半最速ペース維持 … 19〜199 打目 / 200〜399 打目で累計ペースが最速の点から 400 打を予想
//!   * 安定度 (F4) … Label14 / Label43 / Label44
//!
//! キー操作は Form_KeyDown (FormEvent15): R = リプレイ, F1 = 表示切替, F3 = 平均の単位,
//! F4 = 安定度, F7 = 予想タイム切替, F5 = 100 位より下の順位を全完走記録から数える (proc_52B86C)。
//! F6 (補足データ frmHeavy) は未移植。
//! グラフは proc_522590 / proc_547104 / proc_51ED78、リプレイは proc_51818C / Timer2、
//! 語句やローマ字のクリックによる強調は GW / BW / lblMojinarabi_MouseDown から。

pub use twelljr_core::detail::*;
use crate::classic::{Al, LINE, P, face, px, romaji_color};
use crate::engine::LEN;
use crate::fonts::{GOTHIC, PGOTHIC};
use crate::stats::{level, vb_fixed};
use crate::words::Mode;
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use std::time::Instant;

pub const CLIENT_W: f32 = 9840.0 / 15.0;
pub const CLIENT_H: f32 = 5715.0 / 15.0;


/// VB の色 (&H00BBGGRR)
const fn bgr(v: u32) -> Color32 {
    Color32::from_rgb((v & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, ((v >> 16) & 0xFF) as u8)
}
const FAST_BG: Color32 = bgr(16704455);
const SLOW_BG: Color32 = bgr(15784190);
const PICK_BG: Color32 = bgr(12648447);
const SEP_FG: Color32 = bgr(14737632);
const RED: Color32 = bgr(255);
const BLUE: Color32 = bgr(16711680);
const NAVY: Color32 = bgr(8388608);
const MAROON: Color32 = bgr(128);
const FRAME_CAP: Color32 = bgr(0x400000);
const FRONT: Color32 = bgr(16744576);
const BACK: Color32 = bgr(16711935);
const GRAY_BOX: Color32 = bgr(0xE0E0E0);


/// リプレイ後の速度メーターの状態
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Bars {
    /// proc_522590 の初期状態
    #[default]
    Rest,
    /// Timer2 の終了処理後
    Ended,
}

/// 文字の強調 (クリック)
#[derive(Clone, PartialEq, Default)]
enum Mark {
    #[default]
    None,
    /// 黄色: 語句 (GW/BW) や遅いローマ字 (lblMojinarabi) をクリック
    Pick(Vec<usize>),
    /// 白: トップ/ワーストスピードの 20 打、グラフ上の位置
    White(Vec<usize>),
}

#[derive(Default)]
pub struct State {
    pub kind: Kind,
    key: Option<(chrono::NaiveDateTime, u64, Mode, bool)>,
    data: Option<Data>,
    mark: Mark,
    /// グラフのカーソル (Line10 / Picture3)
    cursor: Option<usize>,
    replay: Option<Instant>,
    bars: Bars,
    /// F7: 0 = ミスなしの場合, 1 = 前半最速ペース維持, 2 = 後半最速ペース維持
    f7: u8,
    /// F5 で数えた順位 (100 位より下のとき)
    deep: Option<DeepRank>,
    /// F6: 補足データ (frmHeavy) を開く
    heavy_req: bool,
}


impl State {
    fn reset_view(&mut self) {
        self.mark = Mark::None;
        self.cursor = None;
        self.replay = None;
        self.bars = Bars::Rest;
        self.f7 = 0;
        self.deep = None;
    }

    fn clear(&mut self) {
        self.key = None;
        self.data = None;
        self.reset_view();
    }
}

/// 記録詳細ウィンドウを出す
pub fn show(app: &mut crate::app::App, ctx: &egui::Context) {
    if !app.windows.detail {
        app.view.detail.clear();
        crate::compact::open_pos(ctx, "detail", false, false, Vec2::ZERO);
        return;
    }
    let st = &mut app.view.detail;
    if let Some(r) = &app.detail {
        let key = (r.date, r.time.unwrap_or(0.0).to_bits(), r.mode, app.settings.uppercase);
        if st.key != Some(key) {
            st.key = Some(key);
            st.data = Data::new(r, &app.store, app.settings.uppercase, st.kind == Kind::External);
            // 前回・最高 (と完走直後) は保存した時点の順位を出す。ノーミス・1-4ミスは今の上位 100 から探す
            // (FormD.Form_Load: g_6300C8 < 2 なら m8844 + 1、それ以外は TimeXXX.log をタイムで検索)
            if let (Some(d), Some(k)) = (st.data.as_mut(), r.rank_at)
                && matches!(st.kind, Kind::Auto | Kind::Last | Kind::Best | Kind::External)
            {
                d.rank = (k < 100).then_some(k as usize + 1);
            }
            st.reset_view();
        }
    } else if st.key.is_some() || st.data.is_some() {
        st.clear();
    }
    let title = st.kind.title(app.detail.as_ref().map_or(app.mode, |r| r.mode));
    // コンパクトモードから開いたときはメイン画面の左上に重ねる (frmMain の Ctrl+S / mnuKako10P_Click など)
    let at = crate::compact::open_pos(ctx, "detail", true, app.settings.compact, egui::vec2(CLIENT_W, CLIENT_H));
    // 大きさは論理座標で渡す (egui が拡大率を掛ける)
    let mut builder = egui::ViewportBuilder::default()
        .with_title(title)
        .with_inner_size([CLIENT_W, CLIENT_H])
        .with_resizable(false)
        .with_maximize_button(false)
        .with_minimize_button(false)
        .with_active(true);
    if let Some(p) = at {
        builder = builder.with_position(p);
    }
    let mut close = false;
    ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("twelljr-detail"), builder, |ui, _class| {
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
        app.windows.detail = false;
        app.view.detail.clear();
    }
    if std::mem::take(&mut app.view.detail.heavy_req)
        && let Some(r) = &app.detail
    {
        let title = app.view.detail.kind.title(r.mode);
        app.view.heavy.open(r, &title);
        app.windows.heavy = true;
    }
}

/// 中身を描く。OK で閉じるとき true
fn body(app: &mut crate::app::App, ui: &mut egui::Ui) -> bool {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(CLIENT_W, CLIENT_H), Sense::hover());
    let painter = ui.painter_at(rect);
    let g = P { p: &painter, o: rect.min };
    g.fill(rect, face());
    let st = &mut app.view.detail;
    let Some(d) = st.data.as_ref() else {
        g.text(g.r(360.0, 240.0, 8000.0, 300.0), "まだ記録がありません。", PGOTHIC, 9.0, Color32::BLACK, Al::L, false);
        let ok = button(ui, &g, g.r(8700.0, 5040.0, 825.0, 375.0), "OK", true).clicked();
        return ok || ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Escape));
    };
    let s = &mut app.settings;
    let mut settings_changed = false;
    let mut close = false;

    // リプレイの進み具合 (Timer2)
    let mut replay_n = None;
    if let Some(t0) = st.replay {
        let e = t0.elapsed().as_secs_f64() * 1000.0;
        if e > d.cum[LEN - 1] {
            st.replay = None;
            st.bars = Bars::Ended;
        } else {
            replay_n = Some((d.typed_at(e), e));
            ui.ctx().request_repaint();
        }
    }
    let replaying = replay_n.is_some();

    // キー操作 (Form_KeyDown)
    let (k_r, k_f1, k_f3, k_f4, k_f5, k_f6, k_f7, k_close) = ui.input(|i| {
        (
            i.key_pressed(egui::Key::R),
            i.key_pressed(egui::Key::F1),
            i.key_pressed(egui::Key::F3),
            i.key_pressed(egui::Key::F4),
            i.key_pressed(egui::Key::F5),
            i.key_pressed(egui::Key::F6),
            i.key_pressed(egui::Key::F7),
            // FormD には Cancel ボタンも KeyCode 27 の処理もないので Esc では閉じない
            i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space),
        )
    });
    let mut toggle_replay = k_r;
    if k_f1 {
        s.detail_view = (s.detail_view + 1) % 3;
        settings_changed = true;
    }
    if k_f3 {
        s.detail_per_key = !s.detail_per_key;
        settings_changed = true;
    }
    if k_f4 {
        s.detail_stability = !s.detail_stability;
        settings_changed = true;
    }
    // F5: リプレイ中でなく、順位が「- 位」のときだけ
    // (外部リプレイは手元の記録と比べないので F5 / F6 は効かない)
    let external = st.kind == Kind::External;
    if k_f5 && !replaying && !external && d.rank.is_none() && st.deep.is_none() {
        st.deep = Some(deep_rank(&app.store, d.mode, d.time));
    }
    // F6: リプレイ中でなく、日別履歴が 30 日分以上・TOP100 が埋まっているとき (FormD の KeyDown)
    if k_f6 && !replaying && !external && crate::heavy::can_open(&app.store, d.mode) {
        st.heavy_req = true;
    }
    if k_f7 && !replaying {
        st.f7 = (st.f7 + 1) % 3;
        st.bars = Bars::Rest;
    }
    if k_close {
        close = true;
    }

    let upper = s.uppercase;
    // ラベルやボタンの上にマウスがあるか (それ以外の場所での MouseMove で色を戻す)
    let mut hot = false;
    let text_c = romaji_color(d.mode);

    // ---- 上段: 400 文字 (Label1) ----
    let mut clicked_char = None;
    for i in 0..LEN {
        let r = g.r(360.0 + 165.0 * (i % 50) as f32, 240.0 + 240.0 * (i / 50) as f32, 180.0, 225.0);
        let c = d.ch[i];
        let missed = d.loss[i] > 0.0;
        let (bg, fg) = if let Some((n, _)) = replay_n {
            let fg = if i < n {
                if missed { RED } else { Color32::WHITE }
            } else {
                text_c
            };
            (None, fg)
        } else {
            let bg = match &st.mark {
                Mark::Pick(v) if v.contains(&i) => Some(PICK_BG),
                Mark::White(v) if v.contains(&i) => Some(Color32::WHITE),
                _ => d.base_bg(i).map(|w| match w {
                    WordSpeed::Fast => FAST_BG,
                    WordSpeed::Slow => SLOW_BG,
                }),
            };
            let fg = if missed {
                RED
            } else if c == '_' {
                SEP_FG
            } else {
                text_c
            };
            (bg, fg)
        };
        if let Some(bg) = bg {
            g.fill(r, bg);
        }
        let shown = if upper { c.to_ascii_uppercase() } else { c };
        g.text(r, &shown.to_string(), GOTHIC, 11.25, fg, Al::C, false);
        let resp = ui.interact(r, ui.scope_id().with(("ch", i)), Sense::click());
        if !replaying {
            let lo = if d.loss[i] < 0.0 { String::new() } else { format!("({:.3})", d.loss[i] / 1000.0) };
            let resp = resp.on_hover_text(format!("{:.3}{}秒", d.ms[i] / 1000.0, lo));
            if resp.clicked() {
                clicked_char = Some(i);
            }
        }
    }
    for row in 0..8 {
        let y = px(465.0 + 240.0 * row as f32) + 0.5;
        painter.line_segment(
            [g.o + Vec2::new(px(330.0), y), g.o + Vec2::new(px(8610.0), y)],
            Stroke::new(1.0, Color32::BLACK),
        );
    }
    // ラップと歴代順位
    let laps_shown = replay_n.map_or(8, |(n, _)| (n / 50).min(8));
    for i in 0..8 {
        let r = g.r(8955.0, 240.0 + 240.0 * i as f32, 585.0, 240.0);
        g.sunken(r, Color32::WHITE);
        if i < laps_shown {
            num(&g, r, &format!("{:.3}", d.laps[i]));
        }
        let (m, blue) = &d.lap_mark[i];
        g.text(
            g.r(8745.0, 270.0 + 240.0 * i as f32, 180.0, 180.0),
            m,
            PGOTHIC,
            9.0,
            if *blue { BLUE } else { Color32::BLACK },
            Al::R,
            false,
        );
    }

    // ---- 中段左: [F1] 表示切替 ----
    let mut pick: Option<Mark> = None;
    let mut speed_click: Option<bool> = None; // true = トップ, false = ワースト
    if s.detail_view == 0 {
        // Frame2(0): 得意語句
        let f0 = (330.0, 2340.0);
        frame(&g, g.r(f0.0, f0.1, 2445.0, 2550.0), Some("[F1] : 表示切替"));
        let at = |x: f32, y: f32, w: f32, h: f32| g.r(f0.0 + x, f0.1 + y, w, h);
        g.text(at(435.0, 240.0, 720.0, 180.0), "得意語句", PGOTHIC, 9.0, Color32::BLACK, Al::L, false);
        g.text(at(1650.0, 240.0, 585.0, 180.0), "ﾀｲﾑ/打", PGOTHIC, 9.0, Color32::BLACK, Al::L, false);
        white_line(&g, at(180.0, 465.0, 2100.0, 15.0));
        for (j, (w, t)) in d.good.iter().enumerate() {
            let r = at(225.0, 555.0 + 240.0 * j as f32, 1185.0, 195.0);
            g.fill(r, FAST_BG);
            let name: String = d.disp.get(*w).map_or(String::new(), |s| s.chars().take(5).collect());
            g.text(r, &name, GOTHIC, 9.0, text_c, Al::C, false);
            let resp = ui.interact(r, ui.scope_id().with(("gw", j)), Sense::click());
            hot |= resp.hovered();
            if resp.clicked() && !replaying {
                pick = Some(Mark::Pick((0..LEN).filter(|&i| d.word[i] == *w).collect()));
            }
            g.text(at(1530.0, 555.0 + 240.0 * j as f32, 720.0, 195.0), &format!("{} 秒", vb_fixed(*t, 3)), PGOTHIC, 9.0, Color32::BLACK, Al::R, false);
        }
        // Frame2(1): 苦手語句
        let f1 = (3000.0, 2340.0);
        frame(&g, g.r(f1.0, f1.1, 3315.0, 2550.0), None);
        let at = |x: f32, y: f32, w: f32, h: f32| g.r(f1.0 + x, f1.1 + y, w, h);
        g.text(at(435.0, 240.0, 720.0, 180.0), "苦手語句", PGOTHIC, 9.0, Color32::BLACK, Al::L, false);
        g.text(at(1680.0, 240.0, 585.0, 180.0), "ﾀｲﾑ/打", PGOTHIC, 9.0, Color32::BLACK, Al::L, false);
        g.text(at(2550.0, 240.0, 495.0, 180.0), "ﾛｽ/打", PGOTHIC, 9.0, MAROON, Al::L, false);
        white_line(&g, at(180.0, 465.0, 2940.0, 15.0));
        for (j, (w, t, l)) in d.bad.iter().enumerate() {
            let y = 555.0 + 240.0 * j as f32;
            let r = at(225.0, y, 1195.0, 195.0);
            g.fill(r, SLOW_BG);
            let name: String = d.disp.get(*w).map_or(String::new(), |s| s.chars().take(5).collect());
            g.text(r, &name, GOTHIC, 9.0, text_c, Al::C, false);
            let resp = ui.interact(r, ui.scope_id().with(("bw", j)), Sense::click());
            hot |= resp.hovered();
            if resp.clicked() && !replaying {
                pick = Some(Mark::Pick((0..LEN).filter(|&i| d.word[i] == *w).collect()));
            }
            g.text(at(1560.0, y, 720.0, 195.0), &format!("{} 秒", vb_fixed(*t, 3)), PGOTHIC, 9.0, Color32::BLACK, Al::R, false);
            let ls = if *l == 0.0 { "-     ".to_string() } else { format!("{} 秒", vb_fixed(*l, 3)) };
            g.text(at(2430.0, y, 690.0, 195.0), &ls, PGOTHIC, 9.0, MAROON, Al::R, false);
        }
    } else {
        let hover = graph_view(ui, &g, d, st, s, replay_n);
        if let Some(c) = hover {
            st.cursor = c;
            if let Some(i) = c {
                st.mark = Mark::White(vec![i]);
            } else {
                st.mark = Mark::None;
            }
        }
    }

    // Frame3: 遅いローマ字 ([F1] のグラフ・速度メーター (Frame5) の下に隠れる)
    let f3 = (6540.0, 2340.0);
    let slow_shown = if s.detail_view == 0 { 6 } else { 0 };
    if s.detail_view == 0 {
        frame(&g, g.r(f3.0, f3.1, 870.0, 2550.0), None);
        for (j, line) in ["遅い", "ロー", "マ字"].iter().enumerate() {
            g.text(g.r(f3.0 + 255.0, f3.1 + 240.0 + 180.0 * j as f32, 420.0, 180.0), line, GOTHIC, 9.0, Color32::BLACK, Al::L, false);
        }
        white_line(&g, g.r(f3.0 + 210.0, f3.1 + 855.0, 450.0, 15.0));
    }
    for (j, (sy, t, k)) in d.slow.iter().enumerate().take(slow_shown) {
        let r = g.r(f3.0 + 240.0, f3.1 + 975.0 + 240.0 * j as f32, 420.0, 195.0);
        g.text(r, sy, GOTHIC, 9.75, MAROON, Al::C, false);
        let resp = ui.interact(r, ui.scope_id().with(("moji", j)), Sense::click());
        hot |= resp.hovered();
        if !replaying {
            let resp = resp.on_hover_text(format!("{t:.3} 秒"));
            if resp.clicked() {
                pick = Some(Mark::Pick((0..LEN).filter(|&i| d.syl[i] == *k).collect()));
            }
        }
    }

    // Frame4: ワースト/トップスピード
    let f4 = (330.0, 4905.0);
    frame(&g, g.r(f4.0, f4.1, 5985.0, 525.0), None);
    let at = |x: f32, y: f32, w: f32, h: f32| g.r(f4.0 + x, f4.1 + y, w, h);
    let rk = |v: Option<usize>| v.map_or(String::new(), |k| k.to_string());
    let items = [
        (at(270.0, 225.0, 1065.0, 180.0), "ﾜｰｽﾄｽﾋﾟｰﾄﾞ".to_string(), Color32::BLACK, Al::L, Some(false)),
        (at(1245.0, 225.0, 240.0, 180.0), rk(d.rank_worst), BLUE, Al::C, Some(false)),
        (at(2070.0, 225.0, 570.0, 180.0), "打/分".to_string(), Color32::BLACK, Al::R, Some(false)),
        (at(2940.0, 225.0, 180.0, 180.0), "～".to_string(), Color32::BLACK, Al::L, None),
        (at(3480.0, 225.0, 990.0, 180.0), "ﾄｯﾌﾟｽﾋﾟｰﾄﾞ".to_string(), Color32::BLACK, Al::L, Some(true)),
        (at(4365.0, 225.0, 240.0, 180.0), rk(d.rank_top), BLUE, Al::C, Some(true)),
        (at(5190.0, 225.0, 570.0, 180.0), "打/分".to_string(), Color32::BLACK, Al::R, Some(true)),
    ];
    for (j, (r, t, c, al, which)) in items.iter().enumerate() {
        g.text(*r, t, PGOTHIC, 9.0, *c, *al, false);
        if let Some(w) = which {
            let resp = ui.interact(*r, ui.scope_id().with(("sp", j)), Sense::click());
            hot |= resp.hovered();
            if resp.clicked() {
                speed_click = Some(*w);
            }
        }
    }
    for (j, (x, v, w)) in [(1485.0, d.worst, false), (4605.0, d.top, true)].iter().enumerate() {
        let r = at(*x, 195.0, 585.0, 240.0);
        g.sunken(r, Color32::WHITE);
        num(&g, r, &format!("{v:.1}"));
        let resp = ui.interact(r, ui.scope_id().with(("spv", j)), Sense::click());
        hot |= resp.hovered();
        if resp.clicked() {
            speed_click = Some(*w);
        }
    }

    // ---- 右側 ----
    // Frame1(1): タイム・順位・レベル・ミス
    let fr = (7605.0, 2340.0);
    frame(&g, g.r(fr.0, fr.1, 1950.0, 930.0), None);
    let at = |x: f32, y: f32, w: f32, h: f32| g.r(fr.0 + x, fr.1 + y, w, h);
    let rt = at(180.0, 270.0, 705.0, 240.0);
    g.sunken(rt, Color32::WHITE);
    let tshown = replay_n.map_or(d.time, |(_, e)| e / 1000.0);
    num(&g, rt, &format!("{tshown:.3}"));
    g.text(at(945.0, 300.0, 180.0, 180.0), "秒", PGOTHIC, 9.0, NAVY, Al::L, false);
    let jun = match (d.rank, st.deep) {
        (Some(k), _) => format!("{k} 位"),
        (None, Some(DeepRank::Rank { rank, .. })) => format!("{rank} 位"),
        (None, Some(DeepRank::Overflow)) => "OverFlow".to_string(),
        (None, None) => "- 位".to_string(),
    };
    // 4 桁の順位・OverFlow は lblJun を 2 段目の左、lblGrade を 1 段目の右へ動かす
    let wide = matches!(st.deep, Some(DeepRank::Rank { index, .. }) if index > 999) || st.deep == Some(DeepRank::Overflow);
    let (jun_r, lv_r) = if d.rank.is_none() && wide {
        (at(120.0, 585.0, 735.0, 195.0), at(1470.0, 300.0, 255.0, 195.0))
    } else {
        (at(1005.0, 300.0, 735.0, 195.0), at(300.0, 585.0, 255.0, 195.0))
    };
    g.text(jun_r, &jun, PGOTHIC, 9.0, NAVY, Al::R, false);
    if d.rank.is_none() && let Some(dr) = st.deep {
        let tip = match dr {
            DeepRank::Rank { total, .. } => format!("打切り {total} 回"),
            DeepRank::Overflow => "順位取得不可".to_string(),
        };
        if ui.interact(jun_r, ui.scope_id().with("lblJun"), Sense::hover()).on_hover_text(tip).hovered() {
            hot = true;
        }
    }
    let lv = level(d.time);
    g.text(lv_r, lv, level_font(d.time), 9.0, NAVY, Al::R, false);
    g.text(at(885.0, 585.0, 855.0, 195.0), &format!("ミス {} 回", d.misses), PGOTHIC, 9.0, RED, Al::R, false);

    // 凡例
    g.fill(g.r(7635.0, 3435.0, 180.0, 195.0), FAST_BG);
    g.text(g.r(8100.0, 3435.0, 1260.0, 180.0), "速く打った語句", GOTHIC, 9.0, Color32::BLACK, Al::L, false);
    g.fill(g.r(7635.0, 3675.0, 180.0, 195.0), SLOW_BG);
    g.text(g.r(8100.0, 3675.0, 1260.0, 180.0), "遅く打った語句", GOTHIC, 9.0, Color32::BLACK, Al::L, false);
    let rm = g.r(7635.0, 3900.0, 195.0, 210.0);
    g.sunken(rm, face());
    g.text(rm.translate(Vec2::new(0.0, 1.0)), "M", PGOTHIC, 9.0, RED, Al::C, false);
    g.text(g.r(8100.0, 3915.0, 1080.0, 180.0), "ミスした文字", GOTHIC, 9.0, Color32::BLACK, Al::L, false);
    g.text(g.r(7635.0, 4200.0, 900.0, 180.0), "タイムロス", GOTHIC, 9.0, RED, Al::L, false);
    g.text(g.r(8685.0, 4200.0, 825.0, 195.0), &format!("{:.3}秒", d.total_loss), GOTHIC, 9.0, RED, Al::R, false);
    let (cap, col) = match st.f7 {
        1 => ("前半最速ペース維持", FRONT),
        2 => ("後半最速ペース維持", BACK),
        _ => ("ミスなしの場合", NAVY),
    };
    g.text(g.r(7635.0, 4455.0, 1260.0, 180.0), cap, GOTHIC, 9.0, col, Al::L, false);
    g.text(g.r(7635.0, 4680.0, 360.0, 180.0), "[F7]", GOTHIC, 9.0, Color32::BLACK, Al::L, false);
    g.text(g.r(8040.0, 4680.0, 1470.0, 195.0), &d.pred[st.f7 as usize], GOTHIC, 9.0, col, Al::R, false);
    let (avg, unit) = if s.detail_per_key {
        (format!("{:.3}", d.time / 400.0), "秒/打 [F3]")
    } else {
        (format!("{:.2}", 400.0 / d.time), "打/秒 [F3]")
    };
    let r21 = g.r(7635.0, 4980.0, 360.0, 180.0);
    g.text(r21, "平均", PGOTHIC, 9.0, Color32::BLACK, Al::L, false);
    let r13 = g.r(7980.0, 4980.0, 540.0, 195.0);
    g.text(r13, &avg, GOTHIC, 9.0, Color32::BLACK, Al::R, false);
    let r18 = g.r(7635.0, 5190.0, 900.0, 180.0);
    g.text(r18, unit, GOTHIC, 9.0, Color32::BLACK, Al::L, false);
    for (j, r) in [r21, r13, r18].iter().enumerate() {
        let resp = ui.interact(*r, ui.scope_id().with(("avg", j)), Sense::click());
        hot |= resp.hovered();
        if resp.double_clicked() {
            s.detail_per_key = !s.detail_per_key;
            settings_changed = true;
        }
    }

    // ボタン
    let cap = if replaying { "ｷｬﾝｾﾙ" } else { "Replay" };
    let b2 = button(ui, &g, g.r(6540.0, 5040.0, 870.0, 375.0), cap, false);
    let b1 = button(ui, &g, g.r(8700.0, 5040.0, 825.0, 375.0), "OK", true);
    hot |= b1.hovered() || b2.hovered();
    toggle_replay |= b2.clicked();
    close |= b1.clicked();

    // ---- 操作の反映 ----
    if toggle_replay {
        if replaying {
            // キャンセル (proc_51818C の後半)
            st.replay = None;
            st.bars = Bars::Rest;
        } else {
            st.replay = Some(Instant::now());
            st.mark = Mark::None;
            st.cursor = None;
            ui.ctx().request_repaint();
        }
    }
    if !replaying {
        if let Some(p) = pick {
            st.mark = p;
        }
        if let Some(i) = clicked_char {
            // proc_50F54C で戻してから、19 打目以降ならグラフのカーソルを出す
            if i < 19 {
                st.mark = Mark::None;
                st.cursor = None;
            } else {
                st.mark = Mark::White(vec![i]);
                st.cursor = Some(i);
            }
        }
        if let Some(top) = speed_click {
            let a = if top { d.top_at } else { d.worst_at };
            let mut v = match std::mem::take(&mut st.mark) {
                Mark::White(v) => v,
                _ => Vec::new(),
            };
            v.extend(a..a + 20);
            st.mark = Mark::White(v);
            st.cursor = Some(a + 19);
        }
        // フレームや背景の上にマウスが来たら元の色に戻す (Frame2/3/4・Form の MouseMove)。
        // 文字の並び (Form_MouseMove の除外範囲) とグラフの上は除く
        if let Some(p) = ui.input(|i| i.pointer.hover_pos()) {
            let grid = g.r(330.0, 240.0, 8295.0, 1920.0);
            let graph = g.r(330.0 + 215.0, 2340.0 + 300.0, 6660.0, 1690.0);
            if rect.contains(p) && !hot && !grid.contains(p) && !(s.detail_view == 1 && graph.contains(p)) {
                st.mark = Mark::None;
                st.cursor = None;
            }
        }
    }

    if settings_changed {
        app.save_settings();
    }
    close
}

/// [F1] でグラフ (1) / 速度メーター (2) を出す (Frame5)。グラフ上のカーソル位置の変化を返す
fn graph_view(
    ui: &mut egui::Ui,
    g: &P,
    d: &Data,
    st: &State,
    s: &crate::settings::Settings,
    replay_n: Option<(usize, f64)>,
) -> Option<Option<usize>> {
    let (fx, fy) = (330.0, 2340.0);
    frame(g, g.r(fx, fy, 7080.0, 2550.0), Some("[F1] : 表示切替"));
    let at = |x: f32, y: f32, w: f32, h: f32| g.r(fx + x, fy + y, w, h);
    let range = d.range();
    let upto = replay_n.map_or(LEN, |(n, _)| n);
    let mut cursor_change = None;
    // ラップごとのレベル (Label27) と初速の順位 (Label26 / lblRekidaiF)
    for i in 0..8 {
        let r = at(735.0 + 780.0 * i as f32, 2070.0, 330.0, 240.0);
        g.sunken(r, Color32::WHITE);
        let t = d.laps[i] * 8.0;
        g.text(r.shrink2(Vec2::new(0.0, 2.0)), level(t), level_font(t), 9.0, Color32::BLACK, Al::C, false);
    }
    if let Some(k) = d.rank_first {
        g.text(at(210.0, 2100.0, 255.0, 180.0), "Fst", PGOTHIC, 9.0, BLUE, Al::L, false);
        g.text(at(480.0, 2100.0, 180.0, 180.0), &k.to_string(), PGOTHIC, 9.0, BLUE, Al::R, false);
    }
    let ready = replay_n.is_some_and(|(n, e)| (1..=19).contains(&n) && (e / 1000.0).fract() <= 0.5);

    if s.detail_view == 1 {
        // Picture2: グラフ
        let pr = at(215.0, 300.0, 6660.0, 1690.0);
        g.sunken(pr, Color32::WHITE);
        let inner = pr.shrink(2.0);
        let p = g.p.with_clip_rect(inner);
        let o = pr.min + Vec2::new(2.0, 2.0);
        let xi = |i: usize| o.x + px(15.0 * (i + 2 * (i / 50)) as f32 + 270.0) + 0.5;
        let yv = |v: f64| o.y + px((1500.0 - (v - d.worst) * 1350.0 / range) as f32);
        let dot_line = |y: f32, from: usize, c: Color32| {
            for i in from..LEN {
                let x = xi(i);
                p.line_segment([Pos2::new(x - 0.5, y + 0.5), Pos2::new(x + 0.5, y + 0.5)], Stroke::new(1.0, c));
            }
        };
        dot_line(o.y + px(150.0), 10, bgr(8421504));
        dot_line(o.y + px(1500.0), 10, bgr(8421504));
        dot_line(yv(d.avg_speed()), 19, bgr(12632256));
        // 赤: 瞬間速度 (20 打), 青: 平均速度
        let vrun = |x: f32, y1: f32, y2: f32, c: Color32| {
            let (a, b) = if y1 <= y2 { (y1, y2) } else { (y2, y1) };
            p.line_segment([Pos2::new(x, a), Pos2::new(x, b.max(a + 1.0))], Stroke::new(1.0, c));
        };
        let navy = romaji_color(d.mode);
        for i in 19..LEN - 1 {
            if i + 1 >= upto {
                break;
            }
            vrun(xi(i), yv(d.inst(i)), yv(d.inst(i + 1)), RED);
            vrun(xi(i), yv(d.avg(i)), yv(d.avg(i + 1)), navy);
        }
        // F7: 予想ペースの線
        if replay_n.is_none() && st.f7 > 0 {
            let (a, c) = if st.f7 == 1 { (d.front_at, FRONT) } else { (d.back_at, BACK) };
            let y = yv(d.avg(a));
            for i in a..LEN {
                p.line_segment([Pos2::new(xi(i) - 0.5, y + 0.5), Pos2::new(xi(i) + 0.5, y + 0.5)], Stroke::new(1.0, c));
            }
        }
        // レベル (Label25): 上 = トップ, 下 = ワースト, 平均の高さ
        let lab = |y: f32, t: f64| {
            g.text(Rect::from_min_size(o + Vec2::new(px(60.0), px(y)), Vec2::new(px(300.0), px(180.0))), level(t), level_font(t), 9.0, Color32::BLACK, Al::C, false);
        };
        lab(60.0, 24000.0 / d.top);
        lab(1395.0, 24000.0 / d.worst);
        lab((1410.0 - (d.avg_speed() - d.worst) * 1350.0 / range) as f32, d.time);
        // 安定度 (F4) と平均打鍵速度 (Label37)
        let boxes = [
            (450.0, &d.stab[0], "ラップ安定度", s.detail_stability),
            (2010.0, &d.stab[1], "高速側安定度", s.detail_stability),
            (2790.0, &d.stab[2], "低速側安定度", s.detail_stability),
        ];
        for (j, (x, v, tip, vis)) in boxes.iter().enumerate() {
            if !vis {
                continue;
            }
            let r = Rect::from_min_size(o + Vec2::new(px(*x), px(1230.0)), Vec2::new(px(570.0), px(240.0)));
            g.sunken(r, Color32::WHITE);
            num(g, r, v);
            ui.interact(r, ui.scope_id().with(("stab", j)), Sense::hover()).on_hover_text(*tip);
        }
        let r37 = Rect::from_min_size(o + Vec2::new(px(5895.0), px(1230.0)), Vec2::new(px(570.0), px(240.0)));
        g.sunken(r37, Color32::WHITE);
        let v37 = match replay_n {
            Some((n, _)) if n > 19 => format!("{:.1}", d.avg(n - 1)),
            Some(_) => String::new(),
            None => format!("{:.1}", d.avg_speed()),
        };
        num(g, r37, &v37);
        ui.interact(r37, ui.scope_id().with("l37"), Sense::hover()).on_hover_text("平均打鍵速度（打/分）");
        if ready {
            g.text(Rect::from_min_size(o + Vec2::new(px(5925.0), px(270.0)), Vec2::new(px(480.0), px(180.0))), "Ready", PGOTHIC, 9.0, RED, Al::L, false);
        }

        // マウスの位置でカーソル (proc_517E14)
        if replay_n.is_none() {
            let resp = ui.interact(inner, ui.scope_id().with("graph"), Sense::hover());
            if let Some(h) = resp.hover_pos() {
                let xp = h.x - o.x - px(270.0);
                let col = xp.round() as i32;
                let row = (col / 52).clamp(0, 7);
                let i = col - 2 * row;
                let in_gap = col - row * 52 >= 50;
                let y_ok = h.y >= o.y + px(150.0) - 13.0 && h.y <= o.y + px(1500.0) + 7.0;
                cursor_change = Some(if (19..LEN as i32).contains(&i) && !in_gap && y_ok { Some(i as usize) } else { None });
            }
        }
        // カーソル (Line10) とポップアップ (Picture3)
        if let Some(i) = st.cursor.filter(|_| replay_n.is_none()) {
            let x = xi(i);
            let c = if d.loss[i] > 0.0 { bgr(12632319) } else { bgr(16761024) };
            p.line_segment([Pos2::new(x, o.y + px(165.0)), Pos2::new(x, o.y + px(1505.0))], Stroke::new(1.0, c));
            let left = if i < 204 { 3870.0 } else { 480.0 };
            let pr3 = Rect::from_min_size(o + Vec2::new(px(left), px(240.0)), Vec2::new(px(2550.0), px(675.0)));
            g.fill(pr3, Color32::WHITE);
            g.p.rect_stroke(pr3, 0.0, Stroke::new(1.0, Color32::BLACK), egui::StrokeKind::Inside);
            let q = |x: f32, y: f32, w: f32| Rect::from_min_size(pr3.min + Vec2::new(px(x), px(y)), Vec2::new(px(w), px(180.0)));
            let (avg_v, avg_l) = if i == LEN - 1 { (d.avg_speed(), d.time) } else { (d.avg(i), d.avg_time(i)) };
            g.text(q(120.0, 120.0, 1230.0), "瞬間速度（赤） ：", PGOTHIC, 9.0, Color32::BLACK, Al::L, false);
            g.text(q(1410.0, 120.0, 690.0), &format!("{:.1} st", d.inst(i)), PGOTHIC, 9.0, Color32::BLACK, Al::R, false);
            let it = d.inst_time(i);
            g.text(q(2190.0, 120.0, 210.0), level(it), level_font(it), 9.0, Color32::BLACK, Al::C, false);
            g.text(q(120.0, 360.0, 1230.0), "平均速度（青） ：", PGOTHIC, 9.0, Color32::BLACK, Al::L, false);
            g.text(q(1410.0, 360.0, 690.0), &format!("{avg_v:.1} st"), PGOTHIC, 9.0, Color32::BLACK, Al::R, false);
            g.text(q(2190.0, 360.0, 210.0), level(avg_l), level_font(avg_l), 9.0, Color32::BLACK, Al::C, false);
        }
    } else {
        // 速度メーター (Picture1 など)
        let line6 = 1290.0;
        let scale = |v: f64| ((v - d.worst) * 5475.0 / range) as f32;
        let pos = line6 + scale(d.avg_speed());
        let live = replay_n.filter(|(n, _)| *n > 19).map(|(n, _)| n - 1);
        let ended = replay_n.is_none() && st.bars == Bars::Ended;
        let (w0, w1) = match live {
            Some(i) => (scale(d.avg(i)).max(0.0), scale(d.inst(i)).max(0.0)),
            None if replay_n.is_some() => (0.0, 0.0),
            None if ended => (pos - line6, scale(d.inst(LEN - 1)).max(0.0)),
            None => (pos - line6, 5475.0),
        };
        // レベルと、そのフォント (2 文字のレベルはゴシック)
        let lv = |t: f64| (level(t), level_font(t));
        let (v0, l0, v1, l1) = match live {
            Some(i) => (format!("{:.1}", d.avg(i)), lv(d.avg_time(i)), format!("{:.1}", d.inst(i)), lv(d.inst_time(i))),
            None if ended => (
                format!("{:.1}", d.avg_speed()),
                lv(d.time),
                format!("{:.1}", d.inst(LEN - 1)),
                lv(d.inst_time(LEN - 1)),
            ),
            None => ("0".into(), ("-", GOTHIC), "0".into(), ("-", GOTHIC)),
        };
        let count = match replay_n {
            Some((n, _)) => n.to_string(),
            None if ended => "400".into(),
            None => "0".into(),
        };
        for (x, t) in [(1185.0, 24000.0 / d.worst), (6660.0, 24000.0 / d.top), (pos - 90.0, d.time)] {
            g.text(at(x, 390.0, 225.0, 180.0), level(t), level_font(t), 9.0, Color32::BLACK, Al::C, false);
        }
        let r30 = at(6060.0, 360.0, 360.0, 240.0);
        g.sunken(r30, Color32::WHITE);
        num(g, r30, &count);
        g.text(at(1500.0, 510.0, 720.0, 180.0), "平均速度", PGOTHIC, 9.0, Color32::BLACK, Al::L, false);
        g.text(at(1500.0, 1080.0, 720.0, 180.0), "瞬間速度", PGOTHIC, 9.0, Color32::BLACK, Al::L, false);
        for (y, v, l) in [(690.0, &v0, l0), (1275.0, &v1, l1)] {
            let r = at(270.0, y, 570.0, 240.0);
            g.sunken(r, Color32::WHITE);
            num(g, r, v);
            let r = at(840.0, y, 330.0, 240.0);
            g.sunken(r, GRAY_BOX);
            g.text(r.shrink2(Vec2::new(0.0, 2.0)), l.0, l.1, 9.0, Color32::BLACK, Al::C, false);
        }
        g.fill(at(1305.0, 720.0, w0, 210.0), romaji_color(d.mode));
        g.fill(at(1305.0, 1290.0, w1, 210.0), bgr(128));
        // Label31: リプレイ中に平均速度バーが到達した最右端のレベル表示
        let peak_upto = match live {
            Some(i) => Some(i),
            None if ended => Some(LEN - 1),
            None => None,
        };
        if let Some(upto) = peak_upto {
            let mut best_i = 19usize;
            let mut best_v = d.avg(19);
            for k in 20..=upto {
                let v = d.avg(k);
                if v > best_v {
                    best_v = v;
                    best_i = k;
                }
            }
            let pw = scale(best_v).max(0.0);
            let r31 = at(1305.0 + pw, 720.0, 210.0, 210.0);
            g.fill(r31, Color32::WHITE);
            g.p.rect_stroke(r31, 0.0, Stroke::new(1.0, Color32::BLACK), egui::StrokeKind::Inside);
            let pt = d.avg_time(best_i);
            g.text(r31.translate(Vec2::new(0.0, 1.0)), level(pt), level_font(pt), 9.0, NAVY, Al::C, false);
        }
        let vline = |x: f32, y1: f32, y2: f32, c: Color32| {
            let x = g.o.x + px(fx + x) + 0.5;
            g.p.line_segment([Pos2::new(x, g.o.y + px(fy + y1)), Pos2::new(x, g.o.y + px(fy + y2))], Stroke::new(1.0, c));
        };
        vline(line6, 690.0, 1530.0, Color32::BLACK);
        vline(6780.0, 690.0, 1530.0, Color32::BLACK);
        vline(pos, 690.0, 960.0, NAVY);
        vline(pos, 1260.0, 1530.0, NAVY);
        let r32 = at(pos - 300.0, 990.0, 570.0, 240.0);
        g.sunken(r32, GRAY_BOX);
        num(g, r32, &format!("{:.1}", d.avg_speed()));
        if ready {
            g.text(at(6000.0, 1020.0, 480.0, 180.0), "Ready", PGOTHIC, 9.0, RED, Al::L, false);
        }
        g.text(at(780.0, 1680.0, 975.0, 180.0), "ﾜｰｽﾄｽﾋﾟｰﾄﾞ", PGOTHIC, 9.0, Color32::BLACK, Al::L, false);
        g.text(at(pos - 420.0, 1680.0, 870.0, 180.0), "最終ｽﾋﾟｰﾄﾞ", PGOTHIC, 9.0, Color32::BLACK, Al::L, false);
        g.text(at(6015.0, 1680.0, 855.0, 180.0), "ﾄｯﾌﾟｽﾋﾟｰﾄﾞ", PGOTHIC, 9.0, Color32::BLACK, Al::L, false);
    }
    cursor_change
}

/// 枠付きの数値 (右寄せ)。入りきらないときは文字を小さくする
fn num(g: &P, r: Rect, v: &str) {
    let r = r.shrink2(Vec2::new(3.0, 2.0));
    let size = 9.0 * 96.0 / 72.0;
    let font = egui::FontId::new(size, egui::FontFamily::Name(PGOTHIC.into()));
    let w = g.p.layout_no_wrap(v.to_string(), font, Color32::BLACK).size().x;
    let pt = if w > r.width() { 9.0 * r.width() / w } else { 9.0 };
    let r = r.translate(Vec2::new(0.0, (9.0 - pt) * 0.6));
    g.text(r, v, PGOTHIC, pt, Color32::BLACK, Al::R, false);
}

pub(crate) fn level_font(t: f64) -> &'static str {
    crate::fonts::fam(twelljr_core::stats::level_font(t))
}

/// Frame: 凹んだ線の枠。上辺は見出しの高さの中央
pub(crate) fn frame(g: &P, r: Rect, caption: Option<&str>) {
    frame_c(g, r, caption, FRAME_CAP);
}

/// Frame (見出しの色を指定)
pub(crate) fn frame_c(g: &P, r: Rect, caption: Option<&str>, cap_color: Color32) {
    let r = Rect::from_min_max(Pos2::new(r.left(), r.top() + 6.0), r.max);
    if crate::classic::modern() {
        g.p.rect_stroke(r.shrink(0.5), 3.0, Stroke::new(1.0, LINE), egui::StrokeKind::Inside);
    } else {
        let dark = Color32::from_gray(160);
        let s = |a: Pos2, b: Pos2, c: Color32| g.p.line_segment([a, b], Stroke::new(1.0, c));
        let (l, t, rr, b) = (r.left() + 0.5, r.top() + 0.5, r.right() - 1.5, r.bottom() - 1.5);
        s(Pos2::new(l, t), Pos2::new(rr, t), dark);
        s(Pos2::new(l, t), Pos2::new(l, b), dark);
        s(Pos2::new(l, b), Pos2::new(rr, b), dark);
        s(Pos2::new(rr, t), Pos2::new(rr, b), dark);
        s(Pos2::new(l + 1.0, t + 1.0), Pos2::new(rr - 1.0, t + 1.0), Color32::WHITE);
        s(Pos2::new(l + 1.0, t + 1.0), Pos2::new(l + 1.0, b - 1.0), Color32::WHITE);
        s(Pos2::new(l, b + 1.0), Pos2::new(rr + 1.0, b + 1.0), Color32::WHITE);
        s(Pos2::new(rr + 1.0, t), Pos2::new(rr + 1.0, b + 1.0), Color32::WHITE);
    }
    if let Some(c) = caption {
        let font = egui::FontId::new(12.0, egui::FontFamily::Name(PGOTHIC.into()));
        let w = g.p.layout_no_wrap(c.to_string(), font, cap_color).size().x;
        let cr = Rect::from_min_size(Pos2::new(r.left() + 7.0, r.top() - 7.0), Vec2::new(w + 2.0, 14.0));
        g.fill(cr, face());
        g.text(cr.translate(Vec2::new(1.0, 0.0)), c, PGOTHIC, 9.0, cap_color, Al::L, false);
    }
}

/// 白い区切り線 (Line2 / Line3 / Line4)
fn white_line(g: &P, r: Rect) {
    let y = r.top() + 0.5;
    g.p.line_segment([Pos2::new(r.left(), y), Pos2::new(r.right(), y)], Stroke::new(1.0, if crate::classic::modern() { LINE } else { Color32::WHITE }));
}

/// CommandButton
pub(crate) fn button(ui: &mut egui::Ui, g: &P, r: Rect, label: &str, default: bool) -> egui::Response {
    let resp = ui.interact(r, ui.scope_id().with(("btn", label, r.min.x as i32, r.min.y as i32)), Sense::click());
    let pressed = resp.is_pointer_button_down_on();
    g.button_face(r, pressed, resp.hovered(), default);
    let tr = Rect::from_min_size(r.min + Vec2::new(0.0, (r.height() - 16.0) / 2.0), r.size());
    g.text(tr, label, PGOTHIC, 9.0, Color32::BLACK, Al::C, false);
    resp
}
