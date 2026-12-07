//! 練習実績 (frmRireki)・日別練習履歴 (frmAllRireki)・月別起動履歴 (frmKidou)。
//! どれも元ソフトと同じ配置で別ウィンドウに描く (座標は twips のまま、15 twips = 1 px)。
//!
//! * 練習実績 … 元は Past.log (1 日 1 行・最新が 0 行目・最大 360 日) を 15 日ずつ表示する
//!   (frmRireki.proc_54A79C)。ここでは記録から同じ表を作る。その日の最高タイムは、
//!   その日に TOP1 を更新していれば青、最後に更新した日は赤 (frmMain.proc_52121C の m8/m20/m32/m44)。
//!   F1 = 一番古い実績, F2 = ひとつ前, F3 = 次, F4 = 一番新しい実績 (Form_KeyDown)。
//! * 日別練習履歴 … 元は JR全履歴\yymmddt.txt (完走) / yymmdde.txt (中断) の固定幅の行を
//!   Mid で切り出して一覧にする (frmAllRireki.File1_Click / proc_5B6540)。ここでは記録から
//!   同じ行を作り、同じ位置で切り出す (列のずれ方も元と同じになる)。開いた日のファイルは
//!   元と同じ形式で JR全履歴 に書き出す (「?」の説明どおり表計算ソフトで使えるように)。
//! * 月別起動履歴 … 元は JR起動ログ\yymmBoot.txt (終了時に 1 行) を読む (frmKidou.File1_Click)。
//!   ここでは終了済みのセッションから同じ行を作る。今起動しているぶんは元と同じく出さない。

use crate::classic::{Al, face, P, romaji_color};
use crate::detail::{button, level_font};
use crate::fonts::{GOTHIC, PGOTHIC};
use crate::records::{Session, Store, TrialRecord};
use crate::stats::{level, ms, round_ms, vb_fixed};
use crate::words::Mode;
use chrono::{Datelike, Local, NaiveDate, NaiveDateTime};
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use std::collections::{BTreeMap, BTreeSet};

/// VB の色 (&H00BBGGRR)
const fn bgr(v: u32) -> Color32 {
    Color32::from_rgb((v & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, ((v >> 16) & 0xFF) as u8)
}
const BLACK: Color32 = Color32::BLACK;
const WHITE: Color32 = Color32::WHITE;
const RED: Color32 = bgr(255);
const BLUE: Color32 = bgr(0xFF0000);
const DARK: Color32 = bgr(0x400000);
const GRAY40: Color32 = bgr(0x404040);
const GRAY_BOX: Color32 = bgr(0xE0E0E0);

/// 元ソフトの日付 (Format "mmm.dd.yy")
fn mmm(d: NaiveDateTime) -> String {
    d.format("%b.%d.%y").to_string()
}

/// VB の Format(v, "@@@…") (右寄せ。長ければそのまま)
fn at(n: usize, s: &str) -> String {
    format!("{s:>n$}")
}

/// VB の Mid(s, start, len) (start は 1 から。文字単位)
fn mid(s: &[char], start: usize, len: usize) -> String {
    s.iter().skip(start - 1).take(len).collect()
}

/// VB の Val (先頭の数値部分)
fn val(s: &str) -> f64 {
    let t = s.trim_start();
    let end = t
        .char_indices()
        .take_while(|&(i, c)| c.is_ascii_digit() || c == '.' || (i == 0 && (c == '-' || c == '+')))
        .map(|(i, c)| i + c.len_utf8())
        .last()
        .unwrap_or(0);
    t[..end].parse().unwrap_or(0.0)
}

/// 枠内の文字が枠からはみ出さないように描く (VB の Label は枠で切れる)
#[allow(clippy::too_many_arguments)]
fn text_clip(g: &P, r: Rect, s: &str, fam: &str, pt: f32, c: Color32, al: Al, bold: bool) {
    let p = g.p.with_clip_rect(r.intersect(g.p.clip_rect()));
    P { p: &p, o: g.o }.text(r, s, fam, pt, c, al, bold);
}

/// BorderStyle = 1 のラベル (凹んだ枠) と、その中の文字
#[allow(clippy::too_many_arguments)]
fn boxed(g: &P, r: Rect, bg: Color32, s: &str, fam: &str, pt: f32, c: Color32, al: Al) {
    g.sunken(r, bg);
    let inner = Rect::from_min_max(r.min + Vec2::new(2.0, 2.0), r.max - Vec2::new(3.0, 1.0));
    text_clip(g, inner, s, fam, pt, c, al, false);
}

/// 出っ張った 3D の縁 (CommandButton・スクロールバーのつまみ)
fn raised(g: &P, r: Rect, pressed: bool) {
    if crate::classic::modern() {
        g.button_face(r, pressed, false, false);
        return;
    }
    g.fill(r, face());
    let s = |a: Pos2, b: Pos2, c: Color32| g.p.line_segment([a, b], Stroke::new(1.0, c));
    let (l, t, rr, bb) = (r.left() + 0.5, r.top() + 0.5, r.right() - 0.5, r.bottom() - 0.5);
    if pressed {
        s(Pos2::new(l, t), Pos2::new(rr, t), Color32::from_gray(160));
        s(Pos2::new(l, t), Pos2::new(l, bb), Color32::from_gray(160));
        s(Pos2::new(l, bb), Pos2::new(rr, bb), Color32::from_gray(160));
        s(Pos2::new(rr, t), Pos2::new(rr, bb), Color32::from_gray(160));
        return;
    }
    s(Pos2::new(l, t), Pos2::new(rr, t), Color32::from_gray(227));
    s(Pos2::new(l, t), Pos2::new(l, bb), Color32::from_gray(227));
    s(Pos2::new(l, bb), Pos2::new(rr, bb), Color32::from_gray(105));
    s(Pos2::new(rr, t), Pos2::new(rr, bb), Color32::from_gray(105));
    s(Pos2::new(l + 1.0, t + 1.0), Pos2::new(rr - 1.0, t + 1.0), WHITE);
    s(Pos2::new(l + 1.0, t + 1.0), Pos2::new(l + 1.0, bb - 1.0), WHITE);
    s(Pos2::new(l + 1.0, bb - 1.0), Pos2::new(rr - 1.0, bb - 1.0), Color32::from_gray(160));
    s(Pos2::new(rr - 1.0, t + 1.0), Pos2::new(rr - 1.0, bb - 1.0), Color32::from_gray(160));
}

/// 点線のフォーカス枠
fn focus_rect(g: &P, r: Rect) {
    let st = Stroke::new(1.0, BLACK);
    let mut x = r.left();
    while x < r.right() {
        g.p.line_segment([Pos2::new(x, r.top() + 0.5), Pos2::new((x + 1.0).min(r.right()), r.top() + 0.5)], st);
        g.p.line_segment([Pos2::new(x, r.bottom() - 0.5), Pos2::new((x + 1.0).min(r.right()), r.bottom() - 0.5)], st);
        x += 2.0;
    }
    let mut y = r.top();
    while y < r.bottom() {
        g.p.line_segment([Pos2::new(r.left() + 0.5, y), Pos2::new(r.left() + 0.5, (y + 1.0).min(r.bottom()))], st);
        g.p.line_segment([Pos2::new(r.right() - 0.5, y), Pos2::new(r.right() - 0.5, (y + 1.0).min(r.bottom()))], st);
        y += 2.0;
    }
}

// ---------------------------------------------------------------------------
// ListBox
// ---------------------------------------------------------------------------

#[derive(Default, Clone)]
pub struct ListState {
    pub sel: Option<usize>,
    top: usize,
    acc: f32,
    drag: Option<(f32, usize)>,
}

impl ListState {
    /// 行 i が見えるようにスクロールする (ListIndex を設定したとき)
    pub(crate) fn reveal(&mut self, i: usize, rows: usize) {
        if i < self.top {
            self.top = i;
        } else if i >= self.top + rows {
            self.top = i + 1 - rows;
        }
    }

    fn select(&mut self, i: Option<usize>) {
        self.sel = i;
        if i.is_none() {
            self.top = 0;
        }
    }
}

pub(crate) struct ListOut {
    /// クリックかキーで選択が変わった (VB の Click イベント)
    pub changed: bool,
    /// リストの中をクリックした (フォーカスが移る)
    pub clicked: bool,
}

/// 縦スクロールバーの矢印
fn sb_arrow(g: &P, r: Rect, up: bool, pressed: bool) {
    raised(g, r, pressed);
    let c = r.center() + if pressed { Vec2::splat(1.0) } else { Vec2::ZERO };
    let pts = if up {
        vec![Pos2::new(c.x - 3.5, c.y + 2.0), Pos2::new(c.x + 3.5, c.y + 2.0), Pos2::new(c.x, c.y - 1.5)]
    } else {
        vec![Pos2::new(c.x - 3.5, c.y - 1.5), Pos2::new(c.x + 3.5, c.y - 1.5), Pos2::new(c.x, c.y + 2.0)]
    };
    g.p.add(egui::Shape::convex_polygon(pts, BLACK, Stroke::NONE));
}

/// VB の ListBox (IntegralHeight: 行の高さ = 文字の高さ)。項目が収まらないときは縦スクロールバーを出す
#[allow(clippy::too_many_arguments)]
pub(crate) fn listbox(
    ui: &mut egui::Ui,
    g: &P,
    r: Rect,
    items: &[String],
    fam: &str,
    pt: f32,
    st: &mut ListState,
    focused: bool,
    id: &str,
) -> ListOut {
    let mut out = ListOut { changed: false, clicked: false };
    g.sunken(r, WHITE);
    let inner = r.shrink(2.0);
    let ih = (pt * 96.0 / 72.0).round();
    let rows = ((inner.height() / ih).floor() as usize).max(1);
    let n = items.len();
    let max_top = n.saturating_sub(rows);
    let need_sb = n > rows;
    let text_w = inner.width() - if need_sb { 16.0 } else { 0.0 };
    let area = Rect::from_min_size(inner.min, Vec2::new(text_w, inner.height()));

    // キー操作 (フォーカスがあるとき)
    if focused && n > 0 {
        let (up, down, pgup, pgdn, home, end) = ui.input(|i| {
            (
                i.key_pressed(egui::Key::ArrowUp),
                i.key_pressed(egui::Key::ArrowDown),
                i.key_pressed(egui::Key::PageUp),
                i.key_pressed(egui::Key::PageDown),
                i.key_pressed(egui::Key::Home),
                i.key_pressed(egui::Key::End),
            )
        });
        let cur = st.sel.unwrap_or(0) as isize;
        let mut next = cur;
        if up {
            next -= 1;
        }
        if down {
            next += if st.sel.is_none() { 0 } else { 1 };
        }
        if pgup {
            next -= rows as isize - 1;
        }
        if pgdn {
            next += rows as isize - 1;
        }
        if home {
            next = 0;
        }
        if end {
            next = n as isize - 1;
        }
        if up || down || pgup || pgdn || home || end {
            let next = next.clamp(0, n as isize - 1) as usize;
            if st.sel != Some(next) {
                st.sel = Some(next);
                out.changed = true;
            }
            if next < st.top {
                st.top = next;
            } else if next >= st.top + rows {
                st.top = next + 1 - rows;
            }
        }
    }

    // ホイール
    let resp = ui.interact(r, ui.scope_id().with((id, "list")), Sense::click());
    if resp.hovered() && need_sb {
        st.acc += ui.input(|i| i.smooth_scroll_delta.y);
        while st.acc >= ih {
            st.acc -= ih;
            st.top = st.top.saturating_sub(1);
        }
        while st.acc <= -ih {
            st.acc += ih;
            st.top = (st.top + 1).min(max_top);
        }
    }
    st.top = st.top.min(max_top);

    // 行のクリック
    if resp.clicked() {
        out.clicked = true;
        if let Some(p) = resp.interact_pointer_pos()
            && area.contains(p)
        {
            let i = st.top + ((p.y - area.top()) / ih).floor() as usize;
            if i < n && st.sel != Some(i) {
                st.sel = Some(i);
                out.changed = true;
            }
        }
    }

    // 行
    let p = g.p.with_clip_rect(area.intersect(g.p.clip_rect()));
    let gp = P { p: &p, o: g.o };
    for (k, s) in items.iter().enumerate().skip(st.top).take(rows) {
        let y = area.top() + ih * (k - st.top) as f32;
        let row = Rect::from_min_size(Pos2::new(area.left(), y), Vec2::new(area.width(), ih));
        let sel = st.sel == Some(k);
        if sel {
            gp.fill(row, crate::classic::accent());
        }
        gp.text(row.translate(Vec2::new(1.0, 0.0)), s, fam, pt, if sel { WHITE } else { BLACK }, Al::L, false);
    }
    if focused {
        let k = st.sel.unwrap_or(0);
        if k >= st.top && k < st.top + rows {
            let y = area.top() + ih * (k - st.top) as f32;
            focus_rect(&gp, Rect::from_min_size(Pos2::new(area.left(), y), Vec2::new(area.width(), ih)));
        }
    }

    // スクロールバー
    if need_sb {
        let sb = Rect::from_min_size(Pos2::new(area.right(), inner.top()), Vec2::new(16.0, inner.height()));
        g.fill(sb, Color32::from_gray(224));
        let up = Rect::from_min_size(sb.min, Vec2::new(16.0, 16.0));
        let dn = Rect::from_min_size(Pos2::new(sb.left(), sb.bottom() - 16.0), Vec2::new(16.0, 16.0));
        let track = Rect::from_min_max(Pos2::new(sb.left(), up.bottom()), Pos2::new(sb.right(), dn.top()));
        let th = (track.height() * rows as f32 / n as f32).max(8.0);
        let ty = track.top() + (track.height() - th) * st.top as f32 / max_top as f32;
        let thumb = Rect::from_min_size(Pos2::new(track.left(), ty), Vec2::new(16.0, th));
        let r_up = ui.interact(up, ui.scope_id().with((id, "up")), Sense::click());
        let r_dn = ui.interact(dn, ui.scope_id().with((id, "dn")), Sense::click());
        let r_tr = ui.interact(track, ui.scope_id().with((id, "track")), Sense::click_and_drag());
        if r_up.clicked() {
            st.top = st.top.saturating_sub(1);
        }
        if r_dn.clicked() {
            st.top = (st.top + 1).min(max_top);
        }
        if r_tr.drag_started()
            && let Some(p) = r_tr.interact_pointer_pos()
            && thumb.contains(p)
        {
            st.drag = Some((p.y, st.top));
        }
        if let (Some((y0, t0)), Some(p)) = (st.drag, r_tr.interact_pointer_pos())
            && r_tr.dragged()
        {
            let per = (track.height() - th) / max_top as f32;
            let d = ((p.y - y0) / per.max(0.1)).round() as isize;
            st.top = (t0 as isize + d).clamp(0, max_top as isize) as usize;
        }
        if r_tr.drag_stopped() {
            st.drag = None;
        }
        if r_tr.clicked()
            && let Some(p) = r_tr.interact_pointer_pos()
        {
            if p.y < thumb.top() {
                st.top = st.top.saturating_sub(rows);
            } else if p.y > thumb.bottom() {
                st.top = (st.top + rows).min(max_top);
            }
        }
        sb_arrow(g, up, true, r_up.is_pointer_button_down_on());
        sb_arrow(g, dn, false, r_dn.is_pointer_button_down_on());
        let ty = track.top() + (track.height() - th) * st.top as f32 / max_top as f32;
        raised(g, Rect::from_min_size(Pos2::new(track.left(), ty), Vec2::new(16.0, th)), false);
    }
    out
}

/// 別ウィンドウを出す共通部分。閉じるとき true
fn viewport(
    ctx: &egui::Context,
    key: &str,
    title: &str,
    size: Vec2,
    pos: &mut Option<Pos2>,
    place: impl Fn(Rect) -> Pos2,
    mut body: impl FnMut(&mut egui::Ui) -> bool,
) -> bool {
    if pos.is_none() {
        *pos = ctx.input(|i| i.viewport().outer_rect.map(&place));
    }
    let mut builder = egui::ViewportBuilder::default()
        .with_title(title)
        .with_inner_size(size)
        .with_resizable(false)
        .with_maximize_button(false)
        .with_minimize_button(false)
        .with_active(true);
    if let Some(p) = *pos {
        builder = builder.with_position(p);
    }
    let mut close = false;
    ctx.show_viewport_immediate(egui::ViewportId::from_hash_of(key), builder, |ui, _class| {
        if ui.input(|i| i.viewport().close_requested()) {
            close = true;
        }
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(face())).show(ui, |ui| {
            if body(ui) {
                close = true;
            }
        });
    });
    close
}

/// メイン画面の中央に重ねる (mnuKidou_Click / mnuZenrireki_Click)
fn centered(size: Vec2) -> impl Fn(Rect) -> Pos2 {
    move |outer: Rect| outer.center() - Vec2::new(size.x / 2.0, size.y / 2.0 + 16.0)
}

#[derive(Default)]
pub struct State {
    pub rireki: Rireki,
    pub all: AllRireki,
    pub kidou: Kidou,
}

pub fn show(app: &mut crate::app::App, ctx: &egui::Context) {
    show_rireki(app, ctx);
    show_all(app, ctx);
    show_kidou(app, ctx);
}

// ---------------------------------------------------------------------------
// 練習実績 (frmRireki)
// ---------------------------------------------------------------------------

pub const RIREKI_W: f32 = 9840.0 / 15.0;
pub const RIREKI_H: f32 = 5715.0 / 15.0;

#[derive(Default)]
pub struct Rireki {
    /// 表示している先頭の行 (m116。0 = 最新)
    off: usize,
    pos: Option<Pos2>,
    open: bool,
}

/// モードごとの (最高タイム, 回数, その日に TOP1 を更新したか)
type Cells = [Option<(f64, usize, bool)>; 4];

/// Past.log の 1 行 (1 日)
#[derive(Debug)]
pub struct Day {
    pub date: NaiveDate,
    pub cells: Cells,
}

#[derive(Debug)]
pub struct PastLog {
    /// 新しい日から最大 360 日
    pub days: Vec<Day>,
    /// 日数 (Label12)
    pub n_days: usize,
    /// モードごとの通算回数 (Label11 / 13 / 14 / 15)
    pub counts: [usize; 4],
    /// モードごとに、最後に TOP1 を更新した日の行 (m80 / m84 / m88 / m92)
    pub last_rec: [Option<usize>; 4],
}

impl PastLog {
    pub fn new(store: &Store) -> PastLog {
        let mut map: BTreeMap<NaiveDate, Cells> = BTreeMap::new();
        let mut counts = [0; 4];
        for (k, m) in Mode::ALL.iter().enumerate() {
            for (d, best, n, rec) in store.daily(*m) {
                map.entry(d).or_default()[k] = best.map(|b| (b, n, rec));
                counts[k] += n;
            }
        }
        let n_days = map.len();
        let days: Vec<Day> = map.into_iter().rev().take(360).map(|(date, cells)| Day { date, cells }).collect();
        let mut last_rec = [None; 4];
        for (k, lr) in last_rec.iter_mut().enumerate() {
            *lr = days.iter().position(|d| d.cells[k].is_some_and(|c| c.2));
        }
        PastLog { days, n_days, counts, last_rec }
    }

    /// m96: 最後の行の番号 (行がなければ -1)
    fn last(&self) -> isize {
        self.days.len() as isize - 1
    }

    /// 全ページ数 (lblBunshi(1) = Int(m96 / 15) + 1)
    fn pages(&self) -> isize {
        self.last().div_euclid(15) + 1
    }
}

/// ページ送りボタンの絵 (frmRireki_cmdKuri(n)_Picture.ico の 11〜20 行目)
const KURI: [[&str; 10]; 4] = [
    [
        ".........#........##",
        ".........#......####",
        ".........#....######",
        ".........#..########",
        ".........###########",
        ".........###########",
        ".........#..########",
        ".........#....######",
        ".........#......####",
        ".........#........##",
    ],
    [
        "..................##",
        "................####",
        "..............######",
        "............########",
        "..........##########",
        "..........##########",
        "............########",
        "..............######",
        "................####",
        "..................##",
    ],
    [
        "..........##........",
        "..........####......",
        "..........######....",
        "..........########..",
        "..........##########",
        "..........##########",
        "..........########..",
        "..........######....",
        "..........####......",
        "..........##........",
    ],
    [
        "..........##........#",
        "..........####......#",
        "..........######....#",
        "..........########..#",
        "..........###########",
        "..........###########",
        "..........########..#",
        "..........######....#",
        "..........####......#",
        "..........##........#",
    ],
];

/// Style = 1 (グラフィック) の CommandButton。絵は 32×32 をボタンの中央に置く
fn pic_button(ui: &mut egui::Ui, g: &P, r: Rect, pic: &[&str; 10], enabled: bool, tip: &str) -> bool {
    let id = ui.scope_id().with(("kuri", r.min.x as i32));
    let resp = ui.interact(r, id, if enabled { Sense::click() } else { Sense::hover() });
    let pressed = enabled && resp.is_pointer_button_down_on();
    raised(g, r, pressed);
    let o = r.center() - Vec2::new(16.0, 16.0) + if pressed { Vec2::splat(1.0) } else { Vec2::ZERO };
    let dot = |x: usize, y: usize, d: f32, c: Color32| {
        let p = o + Vec2::new(x as f32 + d, (11 + y) as f32 + d);
        g.p.rect_filled(Rect::from_min_size(p, Vec2::splat(1.0)), 0.0, c);
    };
    for (y, row) in pic.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            if ch == '#' {
                if enabled {
                    dot(x, y, 0.0, BLACK);
                } else {
                    dot(x, y, 1.0, WHITE);
                }
            }
        }
    }
    if !enabled {
        for (y, row) in pic.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                if ch == '#' {
                    dot(x, y, 0.0, Color32::from_gray(160));
                }
            }
        }
    }
    let resp = resp.on_hover_text(tip);
    enabled && resp.clicked()
}

fn show_rireki(app: &mut crate::app::App, ctx: &egui::Context) {
    if !app.windows.daily {
        app.view.history.rireki = Rireki::default();
        return;
    }
    if !app.view.history.rireki.open {
        app.view.history.rireki = Rireki { open: true, ..Default::default() };
    }
    let size = Vec2::new(RIREKI_W, RIREKI_H);
    let mut pos = app.view.history.rireki.pos;
    // 元はメイン画面の左上に重ねる (mnuRenJisseki_Click)。コンパクトモードでは画面からはみ出さないように戻す (mnuRenJissekiP_Click)
    if pos.is_none() && app.settings.compact {
        pos = crate::compact::child_pos(ctx, size);
    }
    let close = viewport(ctx, "twelljr-rireki", "タイプウェル国語Ｒ　　練習実績", size, &mut pos, |o| o.min, |ui| {
        rireki_body(app, ui)
    });
    app.view.history.rireki.pos = pos;
    if close {
        app.windows.daily = false;
        app.view.history.rireki = Rireki::default();
    }
}

fn rireki_body(app: &mut crate::app::App, ui: &mut egui::Ui) -> bool {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(RIREKI_W, RIREKI_H), Sense::hover());
    let painter = ui.painter_at(rect);
    let g = P { p: &painter, o: rect.min };
    g.fill(rect, face());
    let log = PastLog::new(&app.store);
    let st = &mut app.view.history.rireki;
    let last = log.last();

    // キー操作 (Form_KeyDown: F1〜F4)
    let (f1, f2, f3, f4, close_key) = ui.input(|i| {
        (
            i.key_pressed(egui::Key::F1),
            i.key_pressed(egui::Key::F2),
            i.key_pressed(egui::Key::F3),
            i.key_pressed(egui::Key::F4),
            i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space),
        )
    });
    let mut go = [f1, f2 && (st.off as isize + 15) <= last, f3 && st.off >= 15, f4];

    // ---- 見出し (Label3 / Label9 / Label4 / Label16) ----
    let heads: [(f32, f32, u32); 5] = [
        (360.0, 1200.0, 0x404040),
        (1560.0, 1980.0, 0x800000),
        (3540.0, 1980.0, 0x61370A),
        (5520.0, 1980.0, 0x4A4000),
        (7500.0, 1980.0, 0x580122),
    ];
    for (x, w, c) in heads {
        g.sunken(g.r(x, 300.0, w, 600.0), bgr(c));
    }
    g.text(g.r(810.0, 510.0, 375.0, 180.0), "日付", PGOTHIC, 9.0, WHITE, Al::C, false);
    for (x, w, s) in [
        (1800.0, 1575.0, "基本常用語"),
        (4035.0, 1005.0, "カタカナ語"),
        (6240.0, 615.0, "漢　字"),
        (7695.0, 1605.0, "慣用句・ことわざ"),
    ] {
        g.text(g.r(x, 420.0, w, 180.0), s, GOTHIC, 9.0, WHITE, Al::C, true);
    }
    for k in 0..4 {
        let dx = 1980.0 * k as f32;
        g.text(g.r([1935.0, 3915.0, 5910.0, 7875.0][k], 660.0, 375.0, 180.0), "Time", PGOTHIC, 9.0, WHITE, Al::L, false);
        g.text(g.r([2640.0, 4605.0, 6600.0, 8580.0][k], 660.0, 180.0, 180.0), "Lv", PGOTHIC, 9.0, WHITE, Al::L, false);
        g.text(g.r(3120.0 + dx, 675.0, 210.0, 180.0), "No", PGOTHIC, 9.0, WHITE, Al::L, false);
    }

    // ---- 表の枠 (Label5 / Label6 / Label7 / Label8) ----
    g.sunken(g.r(360.0, 900.0, 1200.0, 3735.0), face());
    g.sunken(g.r(360.0, 4620.0, 1200.0, 420.0), face());
    for k in 0..4 {
        let x = 1560.0 + 1980.0 * k as f32;
        g.sunken(g.r(x, 900.0, 1980.0, 3735.0), face());
        g.sunken(g.r(x, 4620.0, 1980.0, 420.0), face());
    }

    // ---- 15 日分 (proc_54A79C) ----
    let time_x = [1710.0, 3690.0, 5670.0, 7650.0];
    let lv_x = [(2610.0, 270.0), (4590.0, 255.0), (6570.0, 285.0), (8550.0, 285.0)];
    let no_x = [3000.0, 4980.0, 6970.0, 8950.0];
    for i in 0..15 {
        let y = 960.0 + 240.0 * i as f32;
        let row = log.days.get(st.off + i);
        let date = row.map_or("-".to_string(), |d| d.date.format("%y.%m.%d").to_string());
        text_clip(&g, g.r(570.0, y, 810.0, 225.0), &date, PGOTHIC, 11.25, BLACK, Al::C, false);
        for k in 0..4 {
            let cell = row.and_then(|d| d.cells[k]).filter(|c| c.0 > 0.0);
            let tr = g.r(time_x[k], y, 765.0, 225.0);
            let lr = g.r(lv_x[k].0, y, lv_x[k].1, 225.0);
            match cell {
                Some((t, n, rec)) => {
                    let c = if !rec {
                        BLACK
                    } else if log.last_rec[k] == Some(st.off + i) {
                        RED
                    } else {
                        BLUE
                    };
                    text_clip(&g, tr, &vb_fixed(t, 3), PGOTHIC, 11.25, c, Al::R, false);
                    text_clip(&g, lr, level(t), level_font(t), 11.25, BLACK, Al::C, false);
                    boxed(&g, g.r(no_x[k], y, 420.0, 255.0), WHITE, &n.to_string(), PGOTHIC, 9.75, BLACK, Al::R);
                }
                None => {
                    text_clip(&g, tr, "-", PGOTHIC, 11.25, BLACK, Al::C, false);
                    text_clip(&g, lr, "-", PGOTHIC, 11.25, BLACK, Al::C, false);
                }
            }
        }
    }

    // ---- 合計 (Label10〜15) ----
    g.text(g.r(540.0, 4745.0, 360.0, 180.0), "日数", PGOTHIC, 9.0, BLACK, Al::L, false);
    boxed(&g, g.r(930.0, 4695.0, 495.0, 255.0), WHITE, &log.n_days.to_string(), PGOTHIC, 9.75, BLACK, Al::R);
    for k in 0..4 {
        let x = 1800.0 + 1980.0 * k as f32;
        g.text(g.r(x, 4745.0, 720.0, 180.0), "通算回数", PGOTHIC, 9.0, BLACK, Al::L, false);
        let bx = [2640.0, 4620.0, 6600.0, 8580.0][k];
        boxed(&g, g.r(bx, 4695.0, 735.0, 255.0), WHITE, &log.counts[k].to_string(), PGOTHIC, 9.75, BLACK, Al::R);
    }
    g.text(g.r(480.0, 5235.0, 900.0, 180.0), "総通算回数", PGOTHIC, 9.0, BLACK, Al::L, false);
    let total: usize = log.counts.iter().sum();
    // Label2 (総通算回数。高さは 300 twips)
    boxed(&g, g.r(1560.0, 5175.0, 855.0, 300.0), WHITE, &total.to_string(), PGOTHIC, 11.25, BLACK, Al::R);

    // ---- ページ (lblBunshi) ----
    let page = st.off / 15 + 1;
    g.text(g.r(2925.0, 5250.0, 180.0, 180.0), &page.to_string(), PGOTHIC, 9.0, BLACK, Al::L, false);
    g.text(g.r(3175.0, 5250.0, 90.0, 180.0), "/", PGOTHIC, 9.0, BLACK, Al::L, false);
    g.text(g.r(3360.0, 5250.0, 180.0, 180.0), &log.pages().to_string(), PGOTHIC, 9.0, BLACK, Al::R, false);

    // ---- cmdKuri (proc_50E958 で使える/使えないを決める) ----
    let older = (st.off as isize + 15) <= last;
    let newer = st.off >= 15;
    let tips = ["一番古い実績へ [F1]", "ひとつ前の実績へ [F2]", "次の実績へ [F3]", "一番新しい実績へ [F4]"];
    for (k, x) in [5520.0, 6000.0, 6660.0, 7140.0].into_iter().enumerate() {
        let en = if k < 2 { older } else { newer };
        if pic_button(ui, &g, g.r(x, 5190.0, 375.0, 300.0), &KURI[k], en, tips[k]) {
            go[k] = true;
        }
    }
    if go[0] {
        st.off = (last.max(0) as usize / 15) * 15;
    } else if go[1] {
        st.off += 15;
    } else if go[2] {
        st.off -= 15;
    } else if go[3] {
        st.off = 0;
    }

    // ---- OK ----
    let ok = button(ui, &g, g.r(8400.0, 5145.0, 975.0, 375.0), "OK", true).clicked();
    ok || close_key
}

// ---------------------------------------------------------------------------
// 日別練習履歴 (frmAllRireki)
// ---------------------------------------------------------------------------

pub const ALL_W: f32 = 9840.0 / 15.0;
pub const ALL_H: f32 = 5760.0 / 15.0;

/// 日別履歴ファイル 1 つぶん (yymmddt.txt = 完走 / yymmdde.txt = 中断)
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct DayFile {
    pub date: NaiveDate,
    pub escape: bool,
}

impl DayFile {
    /// List5 の表示 ("261127Record" / "261127Escape")
    fn label(self) -> String {
        format!("{}{}", self.date.format("%y%m%d"), if self.escape { "Escape" } else { "Record" })
    }
    /// タイトルの日付部分 (m156)
    fn title(self) -> String {
        format!("{}{}", self.date.format("%y%m%d"), if self.escape { "(Escape)" } else { "" })
    }
    fn file_name(self) -> String {
        format!("{}{}.txt", self.date.format("%y%m%d"), if self.escape { "e" } else { "t" })
    }
}

/// 一覧の 1 行 (ファイルの 1 行を Mid で切り出したもの)
#[derive(Clone, Debug)]
pub struct Line {
    pub date: String,   // m116 (1, 9)
    pub tod: String,    // m56 (12, 8)
    pub mode: String,   // m60 = " " & (22, 4)
    pub time: String,   // m64 (28, 7)
    pub lv: String,     // m68 (37, 2)
    pub laps: [String; 8], // m72〜m100 (41 + 8k, 6)
    pub miss: String,   // m104 (105, 2)
    pub stable: String, // m108 (113, 8)
    pub ju: String,     // m112 (109, 2)。"00" は " -"
}

impl Line {
    pub fn parse(s: &str) -> Line {
        let c: Vec<char> = s.chars().collect();
        let ju = mid(&c, 109, 2);
        Line {
            date: mid(&c, 1, 9),
            tod: mid(&c, 12, 8),
            mode: format!(" {}", mid(&c, 22, 4)),
            time: mid(&c, 28, 7),
            lv: mid(&c, 37, 2),
            laps: std::array::from_fn(|k| mid(&c, 41 + 8 * k, 6)),
            miss: mid(&c, 105, 2),
            stable: mid(&c, 113, 8),
            ju: if ju == "00" { " -".into() } else { ju },
        }
    }

    /// List1 の 1 行 (proc_5B6540)
    pub fn list_text(&self, no: usize) -> String {
        let mut s = format!("{}{}  {}  {}", at(4, &no.to_string()), self.mode, self.time, self.lv);
        for l in &self.laps {
            s += "  ";
            s += l;
        }
        s + "  " + &self.miss + "  " + &self.ju
    }
}

/// ファイル上のモード名 (5 文字)
fn mode5(m: Mode) -> &'static str {
    match m {
        Mode::Kihon => " 基本常用",
        Mode::Katakana => " カタカナ",
        Mode::Kanji => " 漢\u{3000}\u{3000}字",
        Mode::Kotowaza => " 慣用こと",
    }
}

/// Stable (frmMain.proc_531D88): 平均ラップ − 平均から最も離れたラップの差 を平均で割った %
pub fn stable_pct(time: f64, laps: &[f64]) -> String {
    let avg = time / 8.0;
    let dev = laps.iter().map(|l| (l - avg).abs()).fold(0.0, f64::max);
    if avg - dev <= 0.0 { "0.000".into() } else { vb_fixed((avg - dev) * 100.0 / avg, 3) }
}

/// 完走した記録の行 (yymmddt.txt)。ju = 記録したときの順位 (100 位以内でなければ None)
pub fn record_line(r: &TrialRecord, ju: Option<usize>) -> String {
    let t = round_ms(r.time.unwrap_or(0.0));
    let laps: Vec<String> = (0..8).map(|k| at(7, &vb_fixed(r.laps.get(k).copied().unwrap_or(0.0), 3))).collect();
    format!(
        "{},{},{},{},{},{},{},{},{}%",
        at(9, &mmm(r.date)),
        at(9, &r.date.format("%H:%M:%S").to_string()),
        mode5(r.mode),
        at(8, &vb_fixed(t, 3)),
        at(3, level(t)),
        laps.join(","),
        at(3, &r.misses.to_string()),
        ju.map_or("  -".to_string(), |j| at(3, &j.to_string())),
        at(8, &stable_pct(t, &r.laps)),
    )
}

/// 中断した記録の行 (yymmdde.txt, frmMain.proc_52C9B0)
pub fn escape_line(r: &TrialRecord) -> String {
    let secs = r.abort_secs.unwrap_or_else(|| r.key_ms.iter().map(|&m| m as f64).sum::<f64>() / 1000.0);
    let laps: Vec<String> = (0..8)
        .map(|k| match r.laps.get(k) {
            Some(&l) if l != 0.0 => at(7, &vb_fixed(l, 3)),
            _ => "    -  ".to_string(),
        })
        .collect();
    format!(
        "{},{},{},{},  -,{}",
        at(9, &mmm(r.date)),
        at(9, &r.date.format("%H:%M:%S").to_string()),
        mode5(r.mode),
        at(8, &vb_fixed(secs, 3)),
        laps.join(","),
    )
}

/// 記録したときの順位 (frmMain の順位計算: 100 位以内のときだけ。同タイムは先の記録と同じ順位)
fn rank_at(prev: &[i64], me: i64) -> Option<usize> {
    let mut v = prev.to_vec();
    v.sort();
    if v.len() >= 100 && me >= v[99] {
        return None;
    }
    let below = v.iter().filter(|&&t| t < me).count();
    Some(below + 1)
}

/// 日別履歴ファイルの行を記録から作る (ファイルに追記された順 = 記録した順)
pub fn day_lines(store: &Store, f: DayFile) -> Vec<String> {
    let mut rows: Vec<(NaiveDateTime, String)> = Vec::new();
    for m in Mode::ALL {
        let mut prev: Vec<i64> = Vec::new();
        for r in &store.modes[&m].trials {
            let on_day = r.date.date() == f.date;
            match r.time {
                Some(t) => {
                    if on_day && !f.escape {
                        rows.push((r.date, record_line(r, rank_at(&prev, ms(t)))));
                    }
                    prev.push(ms(t));
                }
                None if on_day && f.escape => rows.push((r.date, escape_line(r))),
                None => {}
            }
        }
    }
    rows.sort_by_key(|(d, _)| *d);
    rows.into_iter().map(|(_, s)| s).collect()
}

/// 元と同じ形式で JR全履歴\yymmdd{t,e}.txt を書き出し、その行を返す (書けなくても行は返す)。
/// 元は完走・中断のたびに 1 行ずつ足す (proc_531D88 / proc_52C9B0) が、ここは記録から
/// その日の分を作り直して書くので、中身は同じになる
pub fn write_day_file(store: &Store, f: DayFile) -> Vec<String> {
    let raw = day_lines(store, f);
    let dir = store.dir().join("JR全履歴");
    if std::fs::create_dir_all(&dir).is_ok() {
        let mut s = String::new();
        for l in &raw {
            s += l;
            s += "\r\n";
        }
        let _ = std::fs::write(dir.join(f.file_name()), s);
    }
    raw
}

/// List5 に並ぶファイル (新しい順。同じ日は Record が先)。今日の Record はいつもある
pub fn day_files(store: &Store, today: NaiveDate) -> Vec<DayFile> {
    let mut set = BTreeSet::new();
    set.insert(DayFile { date: today, escape: false });
    for m in Mode::ALL {
        for r in &store.modes[&m].trials {
            set.insert(DayFile { date: r.date.date(), escape: r.time.is_none() });
        }
    }
    // ファイル名順 ("261127e.txt" < "261127t.txt") の逆
    let mut v: Vec<DayFile> = set.into_iter().collect();
    v.sort_by_key(|f| (f.date, !f.escape));
    v.reverse();
    v
}

const FILTERS: [&str; 5] = ["全　種目", "基本常用", "カタカナ", "漢　　字", "慣用こと"];
const FILTER_TITLE: [&str; 5] = ["全種目", "基本常用語", "カタカナ語", "漢字", "慣用句・ことわざ"];
const SORTS: [&str; 3] = ["時刻昇順", "時刻降順", "タイム順"];

const HELP: [&str; 11] = [
    "",
    "",
    "",
    "            -----------------------------------------------------------------------------",
    "\u{3000}\u{3000} \u{3000}\u{3000}\u{3000}\u{3000}「全履歴」フォルダに入っている日別履歴ファイルは CSV形式で保存されています。",
    "\u{3000} \u{3000}\u{3000}\u{3000}\u{3000}\u{3000}そのため表計算ソフトを利用して加工することができます。",
    "",
    "\u{3000}\u{3000} \u{3000}\u{3000}\u{3000}\u{3000}加工する場合は、加工したいファイルを別のディレクトリにコピーして、拡張子を",
    "\u{3000}\u{3000}\u{3000} \u{3000}\u{3000}\u{3000}\".txt\"から\".csv\"に変更してください。日別履歴ファイルは直接編集しないように",
    "\u{3000}\u{3000}\u{3000} \u{3000}\u{3000}\u{3000}注意してください。直接編集するとリストが正しく表示されなくなります。",
    "            -----------------------------------------------------------------------------",
];

/// 一覧の中身 (proc_5B6540 の結果)
#[derive(Default)]
pub struct Listing {
    /// 表示順の行番号 (m136)
    pub order: Vec<usize>,
    pub text: Vec<String>,
    /// Average の欄 (Label14(0..=10))。None なら全部「   -  」
    pub avg: Option<[String; 11]>,
}

/// 種目 (0 = 全種目) と並び順で一覧を作る
pub fn listing(lines: &[Line], filter: usize, sort: usize, escape: bool) -> Listing {
    let want = |l: &Line| filter == 0 || l.mode == mode5(Mode::ALL[filter - 1]);
    let idx: Vec<usize> = (0..lines.len()).filter(|&i| want(&lines[i])).collect();
    let order: Vec<usize> = match sort {
        0 => idx.clone(),
        1 => idx.iter().rev().copied().collect(),
        _ => {
            // List3 (Sorted): タイムの文字列 & Format(行, "@@@@@") の文字列順
            let mut keys: Vec<(String, usize)> =
                idx.iter().map(|&i| (format!("{}{}", lines[i].time, at(5, &i.to_string())), i)).collect();
            keys.sort();
            keys.into_iter().map(|(_, i)| i).collect()
        }
    };
    let text = order.iter().map(|&i| lines[i].list_text(i + 1)).collect();
    let avg = (!order.is_empty() && !escape).then(|| {
        let n = order.len() as f64;
        let mut sum = [0.0f64; 9];
        let mut miss = 0i64;
        for &i in &order {
            let l = &lines[i];
            sum[0] += val(&l.time);
            for k in 0..8 {
                sum[k + 1] += val(&l.laps[k]);
            }
            miss += val(&l.miss).round() as i64;
        }
        let mut a: [String; 11] = Default::default();
        a[0] = vb_fixed(sum[0] / n, 3);
        for k in 1..9 {
            a[k] = vb_fixed(sum[k] / n, 3);
        }
        a[9] = level(sum[0] / n).to_string();
        a[10] = vb_fixed(miss as f64 / n, 0);
        a
    });
    Listing { order, text, avg }
}

#[derive(Default)]
pub struct AllRireki {
    open: bool,
    pos: Option<Pos2>,
    file: Option<DayFile>,
    lines: Vec<Line>,
    filter: usize,
    sort: usize,
    list: ListState,
    files: ListState,
    filters: ListState,
    sorts: ListState,
    /// 「?」で説明を出している
    help: bool,
    /// フォーカスのあるリスト (1 = List1, 5 = List5, 2 = List2, 4 = List4)
    focus: u8,
}

impl AllRireki {
    fn load(&mut self, store: &Store, f: DayFile) {
        let raw = write_day_file(store, f);
        self.lines = raw.iter().map(|s| Line::parse(s)).collect();
        self.file = Some(f);
        self.help = false;
        self.list = ListState::default();
    }
}

fn show_all(app: &mut crate::app::App, ctx: &egui::Context) {
    if !app.windows.history {
        app.view.history.all = AllRireki::default();
        return;
    }
    let st = &mut app.view.history.all;
    if !st.open {
        // Form_Load: 今日のファイルを読み、種目と並び順を前回の設定にする
        *st = AllRireki { open: true, ..Default::default() };
        let today = Local::now().date_naive();
        st.load(&app.store, DayFile { date: today, escape: false });
        st.filter = if app.settings.history_all { 0 } else { app.mode.index() + 1 };
        st.sort = (app.settings.history_sort as usize).min(2);
        st.filters.sel = Some(st.filter);
        st.sorts.sel = Some(st.sort);
        st.list.sel = Some(0);
    }
    let f = st.file.unwrap_or(DayFile { date: Local::now().date_naive(), escape: false });
    let title = format!("日別練習履歴 - {}{}{}リスト", f.title(), FILTER_TITLE[st.filter], SORTS[st.sort]);
    let size = Vec2::new(ALL_W, ALL_H);
    let mut pos = st.pos;
    let close = viewport(ctx, "twelljr-allrireki", &title, size, &mut pos, centered(size), |ui| all_body(app, ui));
    app.view.history.all.pos = pos;
    if close {
        app.windows.history = false;
        app.view.history.all = AllRireki::default();
    }
}

fn all_body(app: &mut crate::app::App, ui: &mut egui::Ui) -> bool {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ALL_W, ALL_H), Sense::hover());
    let painter = ui.painter_at(rect);
    let g = P { p: &painter, o: rect.min };
    g.fill(rect, face());
    let today = Local::now().date_naive();
    let files = day_files(&app.store, today);
    let st = &mut app.view.history.all;
    let escape = st.file.is_some_and(|f| f.escape);
    let lst = listing(&st.lines, st.filter, st.sort, escape);
    let mode_color = if st.filter == 0 { BLACK } else { romaji_color(Mode::ALL[st.filter - 1]) };

    // ---- 見出し (Label1 / Label2) ----
    g.sunken(g.r(300.0, 300.0, 9255.0, 315.0), mode_color);
    let heads = [
        (345.0, "   No"),
        (975.0, "Mode"),
        (1875.0, "Time"),
        (2505.0, "Lvl"),
        (3000.0, "Lap1"),
        (3720.0, "Lap2"),
        (4440.0, "Lap3"),
        (5160.0, "Lap4"),
        (5880.0, "Lap5"),
        (6600.0, "Lap6"),
        (7320.0, "Lap7"),
        (8040.0, "Lap8"),
        (8580.0, "Mis"),
        (8985.0, "Ju"),
    ];
    for (x, s) in heads {
        g.text(g.r(x, 360.0, 600.0, 180.0), s, PGOTHIC, 9.0, WHITE, Al::L, false);
    }

    // ---- List1 ----
    let help_text: Vec<String> = HELP.iter().map(|s| s.to_string()).collect();
    if st.help {
        // ? ボタン (Command2_Click): List1.Enabled = False にしてヘルプ文に入れ替えるだけ。
        // 選択中の記録は覚えたままで、下の個別記録欄もそのまま
        let mut dummy = ListState::default();
        listbox(ui, &g, g.r(300.0, 600.0, 9255.0, 2760.0), &help_text, GOTHIC, 9.0, &mut dummy, false, "list1help");
    } else {
        let o1 = listbox(ui, &g, g.r(300.0, 600.0, 9255.0, 2760.0), &lst.text, GOTHIC, 9.0, &mut st.list, st.focus == 1, "list1");
        if o1.clicked {
            st.focus = 1;
        }
    }

    // ---- Average (Label12 / Label13 / Label14) ----
    g.sunken(g.r(300.0, 3350.0, 1320.0, 270.0), mode_color);
    g.text(g.r(600.0, 3390.0, 630.0, 180.0), "Average", PGOTHIC, 9.0, WHITE, Al::L, false);
    g.sunken(g.r(1605.0, 3350.0, 7950.0, 270.0), WHITE);
    let avg_pos: [(f32, f32); 11] = [
        (1605.0, 735.0),
        (2880.0, 540.0),
        (3600.0, 540.0),
        (4320.0, 540.0),
        (5040.0, 540.0),
        (5760.0, 540.0),
        (6480.0, 540.0),
        (7200.0, 540.0),
        (7920.0, 540.0),
        (2520.0, 180.0),
        (8640.0, 180.0),
    ];
    for (k, (x, w)) in avg_pos.iter().enumerate() {
        let s = match (&lst.avg, st.help) {
            (Some(a), false) => a[k].clone(),
            _ => "   -  ".to_string(),
        };
        text_clip(&g, g.r(*x, 3390.0, *w, 180.0).expand2(Vec2::new(6.0, 0.0)), &s, GOTHIC, 9.0, BLACK, Al::R, false);
    }

    // ---- 日別履歴ファイル (Label5 / Command2 / List5) ----
    g.text(g.r(300.0, 3810.0, 1335.0, 180.0), "日別履歴ファイル", PGOTHIC, 9.0, DARK, Al::L, false);
    if button(ui, &g, g.r(1680.0, 3780.0, 240.0, 240.0), "?", false).clicked() {
        st.help = true;
        if st.focus == 1 {
            st.focus = 0;
        }
    }
    let labels: Vec<String> = files.iter().map(|f| f.label()).collect();
    st.files.sel = st.file.and_then(|f| files.iter().position(|x| *x == f)).filter(|_| st.files.sel.is_some());
    let o5 = listbox(ui, &g, g.r(300.0, 4185.0, 1635.0, 1230.0), &labels, GOTHIC, 9.75, &mut st.files, st.focus == 5, "list5");
    if o5.clicked {
        st.focus = 5;
    }
    let mut reload = None;
    if o5.changed
        && let Some(i) = st.files.sel
    {
        reload = Some(files[i]);
    }

    // ---- 種目 (List2) と並び順 (List4) ----
    let fl: Vec<String> = FILTERS.iter().map(|s| s.to_string()).collect();
    let o2 = listbox(ui, &g, g.r(2085.0, 3765.0, 975.0, 960.0), &fl, GOTHIC, 9.0, &mut st.filters, st.focus == 2, "list2");
    if o2.clicked {
        st.focus = 2;
    }
    let sl: Vec<String> = SORTS.iter().map(|s| s.to_string()).collect();
    let o4 = listbox(ui, &g, g.r(2085.0, 4815.0, 975.0, 600.0), &sl, GOTHIC, 9.0, &mut st.sorts, st.focus == 4, "list4");
    if o4.clicked {
        st.focus = 4;
    }
    let mut relist = false;
    if o2.changed
        && let Some(i) = st.filters.sel
    {
        st.filter = i;
        app.settings.history_all = i == 0;
        relist = true;
    }
    if o4.changed
        && let Some(i) = st.sorts.sel
    {
        st.sort = i;
        app.settings.history_sort = i as u8;
        relist = true;
    }

    // ---- 個別記録 (Label6〜Label11) ----
    g.fill(g.r(3240.0, 3765.0, 3600.0, 300.0), GRAY_BOX);
    g.fill(g.r(7020.0, 3765.0, 1200.0, 300.0), WHITE);
    g.fill(g.r(8340.0, 3765.0, 1200.0, 300.0), WHITE);
    let sel = st.list.sel.and_then(|k| lst.order.get(k).copied());
    let line = sel.map(|i| &st.lines[i]);
    let total = st.lines.len();
    let no = sel.map_or(0, |i| i + 1);
    g.text(
        g.r(3360.0, 3825.0, 3375.0, 195.0),
        &format!("個別記録\u{3000}Record No. {no} / {total}"),
        GOTHIC,
        9.75,
        DARK,
        Al::C,
        false,
    );
    let (date, tod) = line.map_or(("-".to_string(), "-".to_string()), |l| (l.date.clone(), l.tod.clone()));
    g.text(g.r(7140.0, 3825.0, 945.0, 195.0), &date, GOTHIC, 9.75, BLACK, Al::C, false);
    g.text(g.r(8520.0, 3825.0, 840.0, 195.0), &tod, GOTHIC, 9.75, BLACK, Al::C, false);
    // Label4: 見出しの黒い枠 (偶数) と値の白い枠 (奇数)。種目で選ぶと Label4(0..=24 Step 2) の色が変わる
    let boxes: [(f32, f32, f32, f32, f32); 13] = [
        (3240.0, 4200.0, 735.0, 3960.0, 795.0),
        (4890.0, 4200.0, 735.0, 5610.0, 735.0),
        (6450.0, 4200.0, 735.0, 7170.0, 735.0),
        (6450.0, 4500.0, 735.0, 7170.0, 735.0),
        (4890.0, 4500.0, 735.0, 5610.0, 735.0),
        (4890.0, 4800.0, 735.0, 5610.0, 735.0),
        (4890.0, 5100.0, 735.0, 5610.0, 735.0),
        (6450.0, 4800.0, 735.0, 7170.0, 735.0),
        (6450.0, 5100.0, 735.0, 7170.0, 735.0),
        (8010.0, 4200.0, 735.0, 8730.0, 825.0),
        (8010.0, 4500.0, 735.0, 8730.0, 825.0),
        (3240.0, 4500.0, 735.0, 3960.0, 795.0),
        (3240.0, 5100.0, 735.0, 3960.0, 795.0),
    ];
    for (bx, y, bw, wx, ww) in boxes.iter() {
        g.sunken(g.r(*bx, *y, *bw, 300.0), mode_color);
        g.sunken(g.r(*wx, *y, *ww, 300.0), WHITE);
    }
    for (x, y, s) in [
        (3405.0, 4245.0, "Time"),
        (3390.0, 4545.0, "Level"),
        (3405.0, 5145.0, "Rank"),
        (5070.0, 4245.0, "Lap1"),
        (5070.0, 4545.0, "Lap2"),
        (5070.0, 4845.0, "Lap3"),
        (5070.0, 5145.0, "Lap4"),
        (6630.0, 4245.0, "Lap5"),
        (6630.0, 4545.0, "Lap6"),
        (6630.0, 4845.0, "Lap7"),
        (6630.0, 5145.0, "Lap8"),
        (8190.0, 4245.0, "Miss"),
        (8130.0, 4545.0, "Stable"),
    ] {
        g.text(g.r(x, y, 600.0, 180.0), s, PGOTHIC, 9.0, WHITE, Al::L, false);
    }
    g.text(g.r(3270.0, 4890.0, 1260.0, 180.0), "記録達成時順位", PGOTHIC, 9.0, GRAY40, Al::L, false);
    let (time, laps, lv, ju, miss, stable) = match line {
        Some(l) => (l.time.clone(), l.laps.clone(), l.lv.clone(), l.ju.clone(), l.miss.clone(), l.stable.clone()),
        None => ("-".into(), std::array::from_fn(|_| "-  ".to_string()), "-".into(), String::new(), String::new(), String::new()),
    };
    let rt = |x: f32, y: f32, w: f32, s: &str, fam: &str| {
        text_clip(&g, g.r(x, y, w, 180.0).expand2(Vec2::new(6.0, 0.0)), s, fam, 9.0, BLACK, Al::R, false);
    };
    rt(4080.0, 4260.0, 570.0, &time, PGOTHIC);
    for (k, l) in laps.iter().enumerate() {
        let x = if k < 4 { 5640.0 } else { 7215.0 };
        rt(x, 4260.0 + 300.0 * (k % 4) as f32, 570.0, l, PGOTHIC);
    }
    // Label11 は AutoSize (文字に合わせて広がるので切れない)
    let auto = |x: f32, y: f32, w: f32, s: &str, fam: &str| g.text(g.r(x, y, w, 180.0), s, fam, 9.0, BLACK, Al::R, false);
    auto(4470.0, 4560.0, 180.0, &lv, GOTHIC);
    auto(4470.0, 5160.0, 180.0, &ju, PGOTHIC);
    auto(9240.0, 4260.0, 180.0, &miss, PGOTHIC);
    auto(8880.0, 4560.0, 570.0, &stable, PGOTHIC);

    // ---- OK ----
    let ok = button(ui, &g, g.r(8610.0, 5040.0, 945.0, 375.0), "OK", false).clicked();
    let keys = ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space) || i.key_pressed(egui::Key::Escape));

    if let Some(f) = reload {
        st.load(&app.store, f);
        st.files.sel = files.iter().position(|x| *x == f);
        st.list.sel = Some(0);
    }
    if relist {
        st.help = false;
        st.list = ListState::default();
        st.list.select(Some(0));
    }
    if o2.changed || o4.changed {
        app.save_settings();
    }
    ok || keys
}

// ---------------------------------------------------------------------------
// 月別起動履歴 (frmKidou)
// ---------------------------------------------------------------------------

pub const KIDOU_W: f32 = 9840.0 / 15.0;
pub const KIDOU_H: f32 = 5760.0 / 15.0;

const BOOT_SORTS: [&str; 5] = ["日付昇順", "日付降順", "使用時間順", "打切回数順", "Esc 回数順"];
const BOOT_TITLE: [&str; 5] = ["日付昇順", "日付降順", "使用時間順", "打切回数順", "Esc回数順"];

/// 起動ログの 1 行 (JR起動ログ\yymmBoot.txt, frmMain.Form_Unload)
pub fn boot_line(s: &Session, done_secs: f64) -> String {
    let used = (s.end - s.start).num_milliseconds() as f64 / 1000.0;
    let esc = if s.esc_saved { at(5, &s.trials.saturating_sub(s.completed).to_string()) } else { "    -".to_string() };
    format!(
        "{}, {}, {}, {}, {}, {},{}, {},{}",
        mmm(s.start),
        s.start.format("%H:%M:%S"),
        mmm(s.end),
        s.end.format("%H:%M:%S"),
        at(6, &vb_fixed(used, 0)),
        at(5, &vb_fixed(done_secs, 0)),
        at(5, &s.completed.to_string()),
        at(5, &vb_fixed(s.esc_secs, 0)),
        esc,
    )
}

/// 秒を "--h06m56s" の形に (秒の "00" を "--" にするかどうか)
fn hms(secs: f64, dash_sec: bool) -> String {
    let h = (secs / 3600.0).floor();
    let m = ((secs - h * 3600.0) / 60.0).floor();
    let s = secs - (secs / 60.0).floor() * 60.0;
    let two = |v: f64, dash: bool| {
        let t = vb_fixed(v, 0);
        let t = if t.len() < 2 { format!("0{t}") } else { t };
        if dash && t == "00" { "--".to_string() } else { t }
    };
    format!("{}h{}m{}s", two(h, true), two(m, true), two(s, dash_sec))
}

/// "hh:mm" (総使用時間 m など)
fn hhmm(secs: f64) -> String {
    let h = (secs / 3600.0).floor();
    let m = ((secs - h * 3600.0) / 60.0).floor();
    format!("{:02}:{:02}", h as i64, m as i64)
}

/// 一覧の 1 行の項目 (Mid で切り出したもの)
#[derive(Clone, Debug)]
pub struct BootRow {
    pub no: String,      // m100
    pub s_date: String,  // m52
    pub s_time: String,  // m56
    pub e_date: String,  // m60
    pub e_time: String,  // m64
    pub used: String,    // m68
    pub done_s: String,  // m72
    pub done_n: String,  // m76
    pub esc_s: String,   // m80
    pub esc_n: String,   // m84
}

impl BootRow {
    pub fn parse(s: &str, i: usize) -> BootRow {
        let c: Vec<char> = s.chars().collect();
        BootRow {
            no: at(4, &(i + 1).to_string()),
            s_date: mid(&c, 1, 9),
            s_time: mid(&c, 12, 8),
            e_date: format!(" {}", mid(&c, 22, 9)),
            e_time: mid(&c, 33, 8),
            used: mid(&c, 42, 7),
            done_s: mid(&c, 50, 6),
            done_n: mid(&c, 57, 5),
            esc_s: mid(&c, 63, 6),
            esc_n: mid(&c, 70, 5),
        }
    }

    pub fn text(&self) -> String {
        format!(
            "{}  {}  {}  - {}  {}    {}    {}{}   {}{}",
            self.no,
            self.s_date,
            self.s_time,
            self.e_date,
            self.e_time,
            hms(val(&self.used), false),
            hms(val(&self.done_s), true),
            self.done_n,
            hms(val(&self.esc_s), true),
            self.esc_n
        )
    }
}

/// 月ごとのファイル (yymm)。今月はいつもある (Form_Load で空のファイルを作る)
pub fn boot_months(store: &Store, today: NaiveDate) -> Vec<(i32, u32)> {
    let mut set: BTreeSet<(i32, u32)> = store.sessions.iter().map(|s| (s.end.year(), s.end.month())).collect();
    set.insert((today.year(), today.month()));
    set.into_iter().rev().collect()
}

/// その月の行 (終了した順)
pub fn boot_rows(store: &Store, ym: (i32, u32)) -> Vec<BootRow> {
    let mut list: Vec<&Session> = store.sessions.iter().filter(|s| (s.end.year(), s.end.month()) == ym).collect();
    list.sort_by_key(|s| s.end);
    list.iter()
        .enumerate()
        .map(|(i, s)| {
            // 古いセッション (打切時間を記録していない) は記録から求める
            let done = if s.done_secs == 0.0 && s.completed > 0 {
                Mode::ALL
                    .iter()
                    .flat_map(|m| store.modes[m].trials.iter())
                    .filter(|r| r.date >= s.start && r.date <= s.end)
                    .filter_map(|r| r.time)
                    .sum()
            } else {
                s.done_secs
            };
            BootRow::parse(&boot_line(s, done), i)
        })
        .collect()
}

/// 並べ替え (proc_5135E8 / proc_5155CC / proc_516294 / proc_515C24 / proc_5165D0)
pub fn boot_order(rows: &[BootRow], sort: usize) -> Vec<usize> {
    let n = rows.len();
    match sort {
        0 => (0..n).collect(),
        1 => (0..n).rev().collect(),
        _ => {
            // List3 (Sorted) に 項目 & No を入れて、後ろから読む
            let key = |r: &BootRow| match sort {
                2 => r.used.clone(),
                3 => r.done_n.clone(),
                _ => r.esc_n.clone(),
            };
            let mut keys: Vec<(String, usize)> = (0..n).map(|i| (format!("{}{}", key(&rows[i]), rows[i].no), i)).collect();
            keys.sort();
            keys.into_iter().rev().map(|(_, i)| i).collect()
        }
    }
}

/// 下の集計欄 (Label5(0..=8))
pub fn boot_stats(rows: &[BootRow]) -> [String; 9] {
    let n = rows.len();
    let used: f64 = rows.iter().map(|r| val(&r.used)).fold(0.0, |a, b| a + b);
    let done_n = rows.iter().map(|r| val(&r.done_n).round() as i64).sum::<i64>() as f64;
    let done_s: f64 = rows.iter().map(|r| val(&r.done_s)).fold(0.0, |a, b| a + b);
    let esc: Vec<&BootRow> = rows.iter().filter(|r| r.esc_n != "    -").collect();
    let esc_n = esc.iter().map(|r| val(&r.esc_n).round() as i64).sum::<i64>() as f64;
    let esc_s: f64 = esc.iter().map(|r| val(&r.esc_s)).fold(0.0, |a, b| a + b);
    // 元は m108 (= 件数 − 1) <= 0 のとき平均を 0 にする (1 件だけでも 0)
    let avg_used = if n <= 1 { 0.0 } else { val(&vb_fixed(used / n as f64, 0)) };
    let h = (avg_used / 3600.0).floor();
    let m = ((avg_used - h * 3600.0) / 60.0).floor();
    let s = avg_used - (avg_used / 60.0).floor() * 60.0;
    [
        format!("{:02}:{:02}:{:02}", h as i64, m as i64, s as i64),
        n.to_string(),
        hhmm(used),
        if n <= 1 { "0".into() } else { vb_fixed(done_n / n as f64, 0) },
        format!("{done_n}"),
        hhmm(done_s),
        if esc.is_empty() { "0".into() } else { vb_fixed(esc_n / esc.len() as f64, 0) },
        format!("{esc_n}"),
        hhmm(esc_s),
    ]
}

#[derive(Default)]
pub struct Kidou {
    open: bool,
    pos: Option<Pos2>,
    month: (i32, u32),
    sort: usize,
    list: ListState,
    sorts: ListState,
    months: ListState,
    focus: u8,
}

fn show_kidou(app: &mut crate::app::App, ctx: &egui::Context) {
    if !app.windows.sessions {
        app.view.history.kidou = Kidou::default();
        return;
    }
    let today = Local::now().date_naive();
    let st = &mut app.view.history.kidou;
    if !st.open {
        *st = Kidou { open: true, ..Default::default() };
        // 元の frmKidou.Form_Load は当月の JR起動ログ\yymmBoot.txt がなければ空で作る
        let dir = app.store.dir().join("JR起動ログ");
        let path = dir.join(format!("{}Boot.txt", today.format("%y%m")));
        if !path.exists() && std::fs::create_dir_all(&dir).is_ok() {
            let _ = std::fs::write(&path, "");
        }
        st.month = boot_months(&app.store, today)[0];
        st.months.sel = Some(0);
        st.sort = (app.settings.boot_sort as usize).min(4);
    }
    let title = format!("月別起動履歴\u{3000}-\u{3000}{:02}{:02}{}", st.month.0 % 100, st.month.1, BOOT_TITLE[st.sort]);
    let size = Vec2::new(KIDOU_W, KIDOU_H);
    let mut pos = st.pos;
    let close = viewport(ctx, "twelljr-kidou", &title, size, &mut pos, centered(size), |ui| kidou_body(app, ui, today));
    app.view.history.kidou.pos = pos;
    if close {
        app.windows.sessions = false;
        app.view.history.kidou = Kidou::default();
    }
}

fn kidou_body(app: &mut crate::app::App, ui: &mut egui::Ui, today: NaiveDate) -> bool {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(KIDOU_W, KIDOU_H), Sense::hover());
    let painter = ui.painter_at(rect);
    let g = P { p: &painter, o: rect.min };
    g.fill(rect, face());
    let months = boot_months(&app.store, today);
    let st = &mut app.view.history.kidou;
    let rows = boot_rows(&app.store, st.month);
    let order = boot_order(&rows, st.sort);

    // ---- 見出し (Label1 / label2) ----
    g.sunken(g.r(300.0, 300.0, 9255.0, 315.0), BLACK);
    for (x, y, s) in [
        (330.0, 360.0, "   No"),
        (1035.0, 375.0, "起動日"),
        (1875.0, 375.0, "起動時刻"),
        (3195.0, 375.0, "終了日"),
        (4035.0, 375.0, "終了時刻"),
        (5160.0, 375.0, "使用時間"),
        (6240.0, 375.0, "打切時間計・回数"),
        (7815.0, 375.0, "Esc時間計・回数"),
    ] {
        g.text(g.r(x, y, 1400.0, 180.0), s, PGOTHIC, 9.0, WHITE, Al::L, false);
    }

    // ---- List1 ----
    let items: Vec<String> = order.iter().map(|&i| rows[i].text()).collect();
    let o1 = listbox(ui, &g, g.r(300.0, 600.0, 9255.0, 3660.0), &items, GOTHIC, 9.0, &mut st.list, st.focus == 1, "k1");
    if o1.clicked {
        // List1_Click は List2.SetFocus だけ (一覧は見るだけで、キー操作は並び順に戻る)
        st.focus = 2;
    }

    // ---- 並び順 (List2) ----
    let sl: Vec<String> = BOOT_SORTS.iter().map(|s| s.to_string()).collect();
    let o2 = listbox(ui, &g, g.r(300.0, 4440.0, 1095.0, 960.0), &sl, GOTHIC, 9.0, &mut st.sorts, st.focus == 2, "k2");
    if o2.clicked {
        st.focus = 2;
    }

    // ---- 集計 (Label3 / Label4 / Label5) ----
    for (bx, wx) in [(1560.0, 2805.0), (3885.0, 5130.0), (6210.0, 7455.0)] {
        for y in [4440.0, 4800.0, 5100.0] {
            g.sunken(g.r(bx, y, 1260.0, 300.0), BLACK);
            g.sunken(g.r(wx, y, 1020.0, 300.0), WHITE);
        }
    }
    for (x, y, s) in [
        (1635.0, 4500.0, "平均使用時間"),
        (1635.0, 4860.0, "総起動回数"),
        (1635.0, 5160.0, "総使用時間 m"),
        (3960.0, 4500.0, "平均打切回数"),
        (3960.0, 4860.0, "総打切回数"),
        (3960.0, 5160.0, "総打切時間 m"),
        (6285.0, 4500.0, "平均Esc回数"),
        (6285.0, 4860.0, "総Esc回数"),
        (6285.0, 5160.0, "総Esc時間 m"),
    ] {
        g.text(g.r(x, y, 1200.0, 180.0), s, PGOTHIC, 9.0, WHITE, Al::L, false);
    }
    let stats = boot_stats(&rows);
    let pos: [(f32, f32); 9] = [
        (2970.0, 4500.0),
        (2970.0, 4860.0),
        (2970.0, 5160.0),
        (5295.0, 4500.0),
        (5295.0, 4860.0),
        (5295.0, 5160.0),
        (7620.0, 4500.0),
        (7620.0, 4860.0),
        (7620.0, 5160.0),
    ];
    for (k, (x, y)) in pos.iter().enumerate() {
        // Label5(0) だけ AutoSize で左寄せ
        let al = if k == 0 { Al::L } else { Al::R };
        g.text(g.r(*x, *y, 720.0, 180.0), &stats[k], GOTHIC, 9.0, BLACK, al, false);
    }

    // ---- 月 (List4) ----
    let ml: Vec<String> = months.iter().map(|(y, m)| format!("{:02}{:02}log", y % 100, m)).collect();
    let o4 = listbox(ui, &g, g.r(8640.0, 4440.0, 915.0, 420.0), &ml, GOTHIC, 9.0, &mut st.months, st.focus == 4, "k4");
    if o4.clicked {
        st.focus = 4;
    }

    // ---- OK ----
    let ok = button(ui, &g, g.r(8655.0, 5040.0, 900.0, 375.0), "OK", false).clicked();
    let keys = ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space));

    let mut save = false;
    if o2.changed
        && let Some(i) = st.sorts.sel
    {
        st.sort = i;
        st.list = ListState::default();
        app.settings.boot_sort = i as u8;
        save = true;
    }
    if o4.changed
        && let Some(i) = st.months.sel
    {
        st.month = months[i];
        st.list = ListState::default();
    }
    if save {
        app.save_settings();
    }
    ok || keys
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn dt(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S").unwrap()
    }

    fn rec(date: &str, time: f64, laps: [f64; 8], misses: u32) -> TrialRecord {
        TrialRecord {
            mode: Mode::Kihon,
            date: dt(date),
            time: Some(time),
            laps: laps.to_vec(),
            misses,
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

    /// 架空の記録で、元の JR全履歴 の行と同じ並び・同じ切り出し位置になること
    #[test]
    fn record_line_matches_original_format() {
        let r = rec("2026-10-05 21:14:09", 61.25, [8.0, 7.5, 7.75, 7.25, 7.625, 7.375, 7.875, 7.875], 12);
        let line = record_line(&r, Some(3));
        assert_eq!(
            line,
            "Oct.05.26, 21:14:09, 基本常用,  61.250, SC,  8.000,  7.500,  7.750,  7.250,  7.625,  7.375,  7.875,  7.875, 12,  3,  94.694%"
        );
        let l = Line::parse(&line);
        assert_eq!((l.date.as_str(), l.tod.as_str(), l.mode.as_str()), ("Oct.05.26", "21:14:09", " 基本常用"));
        assert_eq!((l.time.as_str(), l.lv.as_str()), (" 61.250", "SC"));
        assert_eq!((l.laps[0].as_str(), l.laps[7].as_str()), (" 8.000", " 7.875"));
        assert_eq!((l.miss.as_str(), l.ju.as_str(), l.stable.as_str()), ("12", " 3", " 94.694%"));
        assert_eq!(
            l.list_text(1),
            "   1 基本常用   61.250  SC   8.000   7.500   7.750   7.250   7.625   7.375   7.875   7.875  12   3"
        );
        // 100 位に入らなかった記録は " -"
        assert_eq!(Line::parse(&record_line(&r, None)).ju, " -");
    }

    /// Stable = (平均ラップ − 平均から最も離れたラップとの差) / 平均ラップ
    #[test]
    fn stable_is_max_deviation_based() {
        assert_eq!(stable_pct(61.25, &[8.0, 7.5, 7.75, 7.25, 7.625, 7.375, 7.875, 7.875]), "94.694");
        assert_eq!(stable_pct(16.0, &[2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0]), "100.000");
        assert_eq!(stable_pct(16.0, &[10.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.5, 0.5]), "0.000");
    }

    /// 中断した記録の行: レベルは「-」、走っていないラップは「-」
    #[test]
    fn escape_line_format() {
        let mut r = rec("2026-10-05 21:20:00", 0.0, [0.0; 8], 0);
        r.time = None;
        r.laps = vec![9.5, 8.25];
        r.abort_secs = Some(23.4567);
        let line = escape_line(&r);
        assert_eq!(line, "Oct.05.26, 21:20:00, 基本常用,  23.457,  -,  9.500,  8.250,    -  ,    -  ,    -  ,    -  ,    -  ,    -  ");
        let l = Line::parse(&line);
        assert_eq!((l.time.as_str(), l.lv.as_str(), l.laps[2].as_str(), l.miss.as_str()), (" 23.457", " -", "   -  ", ""));
    }

    #[test]
    fn rank_is_first_of_ties_and_limited_to_100() {
        assert_eq!(rank_at(&[], 50_000), Some(1));
        assert_eq!(rank_at(&[50_000, 40_000], 50_000), Some(2));
        let many: Vec<i64> = (0..100).map(|i| 30_000 + i).collect();
        assert_eq!(rank_at(&many, 40_000), None);
        assert_eq!(rank_at(&many, 30_050), Some(51));
    }

    /// 架空の起動ログで、元の一覧の行と集計の値になること
    #[test]
    fn boot_rows_and_stats() {
        let s = |a: &str, b: &str, n: u32, done: f64| Session {
            start: dt(a),
            end: dt(b),
            trials: n,
            completed: n,
            done_secs: done,
            esc_secs: 0.0,
            esc_saved: false,
        };
        let sessions = [
            s("2026-10-05 20:00:00", "2026-10-05 20:07:30", 2, 123.4),
            s("2026-10-05 21:00:00", "2026-10-05 21:00:20", 0, 0.0),
            s("2026-10-06 07:00:00", "2026-10-06 07:12:00", 5, 310.0),
            s("2026-10-06 23:58:00", "2026-10-07 00:03:10", 1, 70.0),
            s("2026-10-07 12:00:00", "2026-10-07 12:05:00", 0, 0.0),
        ];
        assert_eq!(
            boot_line(&sessions[0], 123.4),
            "Oct.05.26, 20:00:00, Oct.05.26, 20:07:30,    450,   123,    2,     0,    -"
        );
        let rows: Vec<BootRow> = sessions.iter().enumerate().map(|(i, s)| BootRow::parse(&boot_line(s, s.done_secs), i)).collect();
        assert_eq!(
            rows[0].text(),
            "   1  Oct.05.26  20:00:00  -  Oct.05.26  20:07:30    --h07m30s    --h02m03s    2   --h--m--s    -"
        );
        // 使用時間の秒は 00 でも「--」にしない (打切・Esc は「--」)
        assert!(rows[1].text().contains("    --h--m20s    --h--m--s    0"));
        assert!(rows[2].text().contains("--h12m00s"));
        let st = boot_stats(&rows);
        assert_eq!(st, ["00:06:00", "5", "00:30", "2", "8", "00:08", "0", "0", "00:00"].map(String::from));
        assert_eq!(boot_order(&rows, 0), vec![0, 1, 2, 3, 4]);
        assert_eq!(boot_order(&rows, 1), vec![4, 3, 2, 1, 0]);
        assert_eq!(boot_order(&rows, 2), vec![2, 0, 3, 4, 1]);
        // 中断を保存する設定のときは Esc 回数を数える
        let mut e = sessions[0].clone();
        e.trials = 5;
        e.esc_saved = true;
        e.esc_secs = 61.0;
        let r = BootRow::parse(&boot_line(&e, e.done_secs), 0);
        assert!(r.text().ends_with("   --h01m01s    3"));
    }

    /// 元は 1 件だけの月は平均を 0 にする
    #[test]
    fn boot_stats_single_session_average_is_zero() {
        let s = Session { start: dt("2026-10-05 20:00:00"), end: dt("2026-10-05 20:10:00"), completed: 3, trials: 3, ..Default::default() };
        let st = boot_stats(&[BootRow::parse(&boot_line(&s, 100.0), 0)]);
        assert_eq!((st[0].as_str(), st[3].as_str(), st[4].as_str()), ("00:00:00", "0", "3"));
    }

    #[test]
    fn day_files_newest_first_record_before_escape() {
        let d = |s: &str| NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap();
        let mut v = [
            DayFile { date: d("2026-11-27"), escape: true },
            DayFile { date: d("2026-11-27"), escape: false },
            DayFile { date: d("2026-11-30"), escape: false },
        ];
        v.sort_by_key(|f| (f.date, !f.escape));
        v.reverse();
        let l: Vec<String> = v.iter().map(|f| f.label()).collect();
        assert_eq!(l, ["261130Record", "261127Record", "261127Escape"]);
    }
}
