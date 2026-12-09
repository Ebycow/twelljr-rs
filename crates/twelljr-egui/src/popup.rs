//! 右クリックメニュー (frmMain の mnuTimea / mnuEscape を PopupMenu で出すもの)。
//!
//! egui のポップアップは窓の中にしか出せず、コンパクトモードの窓 (高さ 71px) では切れてしまうので、
//! 枠なしの別窓にメニューを描く。原版の Windows のメニューと同じく、メイン画面の外にはみ出してよい。
//! サブメニューは上の階層の窓の右に、もうひとつ窓を出す。

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use std::time::{Duration, Instant};

/// メニューの 1 行
pub enum Entry<A> {
    Item {
        text: String,
        /// 右に寄せて出すショートカット
        key: &'static str,
        enabled: bool,
        checked: bool,
        act: A,
    },
    Sub {
        text: String,
        items: Vec<Entry<A>>,
    },
    Sep,
}

impl<A> Entry<A> {
    pub fn item(text: impl Into<String>, key: &'static str, act: A) -> Self {
        Entry::Item { text: text.into(), key, enabled: true, checked: false, act }
    }
    pub fn enabled(mut self, on: bool) -> Self {
        if let Entry::Item { enabled, .. } = &mut self {
            *enabled = on;
        }
        self
    }
    pub fn checked(mut self, on: bool) -> Self {
        if let Entry::Item { checked, .. } = &mut self {
            *checked = on;
        }
        self
    }
    pub fn sub(text: impl Into<String>, items: Vec<Entry<A>>) -> Self {
        Entry::Sub { text: text.into(), items }
    }
    fn height(&self) -> f32 {
        if matches!(self, Entry::Sep) { SEP_H } else { ROW_H }
    }
}

const ROW_H: f32 = 20.0;
const SEP_H: f32 = 7.0;
/// 左のチェック印の幅と右の ▶ の幅
const LEFT: f32 = 22.0;
const RIGHT: f32 = 22.0;
const PAD: f32 = 3.0;

/// 開いているメニュー
pub struct PopupMenu {
    /// 左上の位置 (画面の座標)
    pub at: Pos2,
    /// 開いているサブメニュー (上の階層の行番号)
    sub: Option<usize>,
    t0: Instant,
    /// どちらかの窓にフォーカスがあった最後の時刻
    last_focus: Option<Instant>,
}

/// 上の階層の窓の ID
fn top_id() -> egui::ViewportId {
    egui::ViewportId::from_hash_of("twelljr-popup-menu")
}

impl PopupMenu {
    pub fn new(at: Pos2) -> Self {
        PopupMenu { at, sub: None, t0: Instant::now(), last_focus: None }
    }
}

/// 1 列分の幅を文字の幅から決める
fn column_width<A>(ctx: &egui::Context, items: &[Entry<A>]) -> f32 {
    let font = font();
    let w = |s: &str| ctx.fonts_mut(|f| f.layout_no_wrap(s.to_string(), font.clone(), Color32::BLACK).size().x);
    let mut m: f32 = 80.0;
    for e in items {
        match e {
            Entry::Item { text, key, .. } => m = m.max(w(text) + if key.is_empty() { 0.0 } else { 24.0 + w(key) }),
            Entry::Sub { text, .. } => m = m.max(w(text)),
            Entry::Sep => {}
        }
    }
    LEFT + m + RIGHT
}

fn column_height<A>(items: &[Entry<A>]) -> f32 {
    items.iter().map(Entry::height).sum::<f32>() + PAD * 2.0
}

fn font() -> FontId {
    FontId::proportional(12.5)
}

/// メニューを出す。項目を選んだら Some(Some(act))、何も選ばずに閉じたら Some(None)。
/// 上の階層とサブメニューはそれぞれ別の窓にする (透明な窓は使えないので)
pub fn show<A: Clone>(ctx: &egui::Context, st: &mut PopupMenu, entries: &[Entry<A>]) -> Option<Option<A>> {
    let w1 = column_width(ctx, entries);
    let h1 = column_height(entries);
    let mut result = None;
    let mut focused = false;
    let mut esc = false;
    let at = st.at;
    let opened = st.sub;
    if let Some((act, f, e)) = column_window(ctx, top_id(), at, Vec2::new(w1, h1), entries, Some(&mut st.sub), true) {
        result = act.map(Some);
        focused |= f;
        esc |= e;
    }
    // 開いているサブメニュー: 親の行の右に並べる
    if let Some(i) = opened
        && let Entry::Sub { items, .. } = &entries[i]
    {
        let y: f32 = entries[..i].iter().map(Entry::height).sum::<f32>();
        let size = Vec2::new(column_width(ctx, items), column_height(items));
        let id = egui::ViewportId::from_hash_of(("twelljr-popup-sub", i));
        if let Some((act, f, e)) = column_window(ctx, id, at + Vec2::new(w1 - 2.0, y), size, items, None, false) {
            if act.is_some() {
                result = act.map(Some);
            }
            focused |= f;
            esc |= e;
        }
    }
    if focused {
        st.last_focus = Some(Instant::now());
    } else if st.last_focus.is_none() && st.t0.elapsed() < Duration::from_millis(500) {
        // ほかのアプリが前にあるときに右クリックされても、メニューにフォーカスを渡す
        ctx.send_viewport_cmd_to(top_id(), egui::ViewportCommand::Focus);
    }
    // ほかを押してどちらの窓にもフォーカスがなくなったら閉じる。窓の間でフォーカスが移るあいだは待つ。
    // 一度もフォーカスが来ないときは、メイン画面を押すか Esc で閉じる (app.rs)
    let lost = st.last_focus.is_some_and(|t| t.elapsed() > Duration::from_millis(250));
    if result.is_none() && (esc || lost) {
        result = Some(None);
    }
    ctx.request_repaint_after(Duration::from_millis(100));
    result
}

/// 1 列分の窓。(押された項目, フォーカスがあるか, Esc が押されたか) を返す
fn column_window<A: Clone>(
    ctx: &egui::Context,
    id: egui::ViewportId,
    at: Pos2,
    size: Vec2,
    items: &[Entry<A>],
    open: Option<&mut Option<usize>>,
    active: bool,
) -> Option<(Option<A>, bool, bool)> {
    let builder = egui::ViewportBuilder::default()
        .with_title("menu")
        .with_decorations(false)
        .with_resizable(false)
        .with_taskbar(false)
        .with_window_level(egui::WindowLevel::AlwaysOnTop)
        .with_inner_size(size)
        .with_position(at)
        .with_active(active);
    let mut out = None;
    let mut none = None;
    let open = open.unwrap_or(&mut none);
    let top = active;
    ctx.show_viewport_immediate(id, builder, |ui, _class| {
        let (focused, esc) = ui.input(|i| (i.viewport().focused == Some(true), i.key_pressed(egui::Key::Escape)));
        let v = ui.visuals().clone();
        let frame = egui::Frame::NONE.fill(v.window_fill).stroke(Stroke::new(1.0, Color32::from_gray(160)));
        let mut act = None;
        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            let r = ui.max_rect();
            let p = ui.painter().clone();
            act = column(ui, &p, r, items, open, top, &v);
        });
        out = Some((act, focused, esc));
    });
    out
}

/// 1 列を描いて、押された項目を返す。top なら行に乗ったときにサブメニューを開く
fn column<A: Clone>(
    ui: &mut egui::Ui,
    p: &egui::Painter,
    r: Rect,
    items: &[Entry<A>],
    open: &mut Option<usize>,
    top: bool,
    v: &egui::Visuals,
) -> Option<A> {
    let mut y = r.top() + PAD;
    let mut out = None;
    for (i, e) in items.iter().enumerate() {
        let row = Rect::from_min_size(Pos2::new(r.left() + 2.0, y), Vec2::new(r.width() - 4.0, e.height()));
        y += e.height();
        match e {
            Entry::Sep => {
                let my = row.center().y;
                p.line_segment(
                    [Pos2::new(row.left() + 4.0, my), Pos2::new(row.right() - 4.0, my)],
                    Stroke::new(1.0, Color32::from_gray(190)),
                );
            }
            Entry::Item { text, key, enabled, checked, act } => {
                let resp = ui.interact(row, ui.scope_id().with(("popup", top, i)), if *enabled { Sense::click() } else { Sense::hover() });
                if resp.hovered() && top {
                    *open = None;
                }
                let hot = *enabled && resp.hovered();
                if hot {
                    p.rect_filled(row, 3.0, v.selection.bg_fill);
                }
                let fg = if !*enabled {
                    Color32::from_gray(150)
                } else if hot && !crate::classic::modern() {
                    Color32::WHITE
                } else {
                    Color32::BLACK
                };
                if *checked {
                    p.text(Pos2::new(row.left() + 6.0, row.center().y), Align2::LEFT_CENTER, "✔", font(), fg);
                }
                p.text(Pos2::new(row.left() + LEFT, row.center().y), Align2::LEFT_CENTER, text, font(), fg);
                if !key.is_empty() {
                    p.text(Pos2::new(row.right() - RIGHT, row.center().y), Align2::RIGHT_CENTER, key, font(), fg);
                }
                if resp.clicked() {
                    out = Some(act.clone());
                }
            }
            Entry::Sub { text, .. } => {
                let resp = ui.interact(row, ui.scope_id().with(("popup-sub", top, i)), Sense::click());
                if resp.hovered() || resp.clicked() {
                    *open = Some(i);
                }
                let hot = *open == Some(i);
                if hot {
                    p.rect_filled(row, 3.0, v.selection.bg_fill);
                }
                let fg = if hot && !crate::classic::modern() { Color32::WHITE } else { Color32::BLACK };
                p.text(Pos2::new(row.left() + LEFT, row.center().y), Align2::LEFT_CENTER, text, font(), fg);
                p.text(Pos2::new(row.right() - 8.0, row.center().y), Align2::RIGHT_CENTER, "▶", FontId::proportional(9.0), fg);
            }
        }
    }
    out
}
