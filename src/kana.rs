//! カナ別成績 (frmRomeBetu)。元ソフトと同じ配置で別ウィンドウに描く (ClientSize 9840x5715 twips)。
//!
//! 集計は frmMain.proc_5733D0 (完走時に Bptn*.log へ積む処理) の移植:
//!   * 出題ローマ字を先頭から見て、母音 (a i u e o) か「ん」(n でパターン '1' / '2') で 1 カナを区切る。
//!     `_` (語の区切り) と `-` (長音) は数えない。促音 (kka など) は該当カナなしで捨てられる
//!   * 1 カナの値 = その打鍵時間の合計 / 打鍵数 (秒/打)。ミスは位置ごとのミスロス (> 0 のみ) の合計 / 打鍵数
//!   * 先頭のカナ (0 番目: 初速を含む) は使わない。400 打目で切れた末尾は通常タイム 0 として積まれる
//!   * 異表記 (si / shi、tu / tsu、zya / ja / jya …) は同じカナ・行へまとめる。拗音 10 枠はモードごとに違う
//!   * 最近の値をカナ 50・母音 200・行 100 個まで持つ (新しい順)
//!
//! 表示 (frmRomeBetu.Form_Load / proc_516C90 / proc_51DCE4 / proc_51F324) は、新しい順に 0 でない値を
//! 数えて平均する (途中に 0 があればそこまで)。グラフの長さは各欄の最大値に対する割合。

use crate::classic::{face, P, Al, romaji_color};
use crate::detail::frame_c;
use crate::fonts::{GOTHIC, PGOTHIC};
use crate::records::{Store, TrialRecord};
use crate::stats::vb_fixed;
use crate::words::Mode;
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};

pub const CLIENT_W: f32 = 9840.0 / 15.0;
pub const CLIENT_H: f32 = 5715.0 / 15.0;

pub const KANA_N: usize = 80;
const KANA_CAP: usize = 50;
const VOWEL_CAP: usize = 200;
const ROW_CAP: usize = 100;

/// VB の色 (&H00BBGGRR)
const fn bgr(v: u32) -> Color32 {
    Color32::from_rgb((v & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, ((v >> 16) & 0xFF) as u8)
}
/// 速い (16706262 = #D6EAFE)
const FAST: Color32 = bgr(16706262);
/// 遅い (15784190 = #FED8F0)
const SLOW: Color32 = bgr(15784190);
/// データなし (8421504 = #808080)
const GRAY: Color32 = bgr(8421504);
const RED: Color32 = bgr(255);

/// 1 カナぶんの区切り (proc_5733D0 の var_D4 / var_9C / var_B8 / var_178)
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seg {
    pub romaji: String,
    /// zya 系の y を読み飛ばした (m548)
    pub zy: bool,
    /// 秒/打
    pub normal: f64,
    /// ミスロス 秒/打
    pub loss: f64,
}

/// 完走した記録を 1 カナずつに区切る (0 番目も含む)
pub fn segments(r: &TrialRecord) -> Vec<Seg> {
    let text: Vec<char> = r.text.chars().collect();
    let n = text.len().min(r.key_ms.len()).min(crate::engine::LEN);
    let losses = r.losses();
    let zy = r.zy_flags();
    let mut out = Vec::new();
    let mut cur = Seg::default();
    let mut keys = 0usize;
    for i in 0..n {
        let c = text[i];
        if c != '_' && c != '-' {
            cur.normal += r.key_ms[i] as f64;
            if let Some(&l) = losses.get(i)
                && l > 0.0
            {
                cur.loss += l;
            }
            cur.romaji.push(c);
            keys += 1;
            if zy[i] {
                cur.zy = true;
            }
        }
        let close = (c == 'n' && r.is_n_kana(&text, i)) || matches!(c, 'a' | 'i' | 'u' | 'e' | 'o');
        if close && keys > 0 {
            cur.normal = cur.normal / keys as f64 / 1000.0;
            cur.loss = cur.loss / keys as f64 / 1000.0;
            out.push(std::mem::take(&mut cur));
            keys = 0;
        }
    }
    // 400 打目で切れた末尾 (var_9C(seg) = 0。ミスロスは割らずに残るが使われない)
    if !cur.romaji.is_empty() {
        cur.normal = 0.0;
        out.push(cur);
    }
    out
}

/// (カナ番号 0..80, 母音 0..5, 行 0..15)。該当なしは None (元は 100 / 5 / 15 の捨て枠)
pub fn classify(s: &str, zy: bool, m: Mode) -> (Option<usize>, Option<usize>, Option<usize>) {
    let md = m.index();
    let k = |a: usize, v: usize, r: usize| (Some(a), Some(v), Some(r));
    let none = (None, None, None);
    match s {
        "a" => k(0, 0, 0),
        "i" => k(1, 1, 0),
        "u" => k(2, 2, 0),
        "e" => k(3, 3, 0),
        "o" => k(4, 4, 0),
        "ka" | "ca" => k(5, 0, 1),
        "ki" => k(6, 1, 1),
        "ku" | "cu" => k(7, 2, 1),
        "ke" => k(8, 3, 1),
        "ko" | "co" => k(9, 4, 1),
        "sa" => k(10, 0, 2),
        "si" | "shi" => k(11, 1, 2),
        "su" => k(12, 2, 2),
        "se" => k(13, 3, 2),
        "so" => k(14, 4, 2),
        "ta" => k(15, 0, 3),
        "ti" | "chi" | "ci" => k(16, 1, 3),
        "tu" | "tsu" => k(17, 2, 3),
        "te" => k(18, 3, 3),
        "to" => k(19, 4, 3),
        "na" => k(20, 0, 4),
        "ni" => k(21, 1, 4),
        "nu" => k(22, 2, 4),
        "ne" => k(23, 3, 4),
        "no" => k(24, 4, 4),
        "ha" => k(25, 0, 5),
        "hi" => k(26, 1, 5),
        "hu" | "fu" => k(27, 2, 5),
        "he" => k(28, 3, 5),
        "ho" => k(29, 4, 5),
        "ma" => k(30, 0, 6),
        "mi" => k(31, 1, 6),
        "mu" => k(32, 2, 6),
        "me" => k(33, 3, 6),
        "mo" => k(34, 4, 6),
        "ya" => k(35, 0, 7),
        "yu" => k(36, 2, 7),
        "yo" => k(37, 4, 7),
        "wa" => k(38, 0, 9),
        // ンは母音・行には数えない
        "nn" | "n" => (Some(39), None, None),
        "ra" => k(40, 0, 8),
        "ri" => k(41, 1, 8),
        "ru" => k(42, 2, 8),
        "re" => k(43, 3, 8),
        "ro" => k(44, 4, 8),
        "ga" => k(45, 0, 10),
        "gi" => k(46, 1, 10),
        "gu" => k(47, 2, 10),
        "ge" => k(48, 3, 10),
        "go" => k(49, 4, 10),
        // zya と打って y を読み飛ばした za / zu / zo は「ジャ / ジュ / ジョ」(その枠がないモードでは捨てる)
        "za" if zy => if md <= 1 { k(74, 0, 11) } else { none },
        "za" => k(50, 0, 11),
        "zi" | "ji" => k(51, 1, 11),
        "zu" if zy => if md != 1 { k(75, 2, 11) } else { none },
        "zu" => k(52, 2, 11),
        "ze" => k(53, 3, 11),
        "zo" if zy => if md != 1 { k(76, 4, 11) } else { none },
        "zo" => k(54, 4, 11),
        "da" => k(55, 0, 12),
        "di" => k(56, 1, 12),
        "du" => k(57, 2, 12),
        "de" => k(58, 3, 12),
        "do" => k(59, 4, 12),
        "ba" => k(60, 0, 13),
        "bi" => k(61, 1, 13),
        "bu" => k(62, 2, 13),
        "be" => k(63, 3, 13),
        "bo" => k(64, 4, 13),
        "pa" => k(65, 0, 14),
        "pi" => k(66, 1, 14),
        "pu" => k(67, 2, 14),
        "pe" => k(68, 3, 14),
        "po" => k(69, 4, 14),
        // モード別の頻出拗音 (70〜79)
        "kya" if md == 1 => k(70, 0, 1),
        "kyu" if md >= 2 => k(70, 2, 1),
        "kyo" if md == 0 => k(70, 4, 1),
        "kyo" if md >= 2 => k(71, 4, 1),
        "sya" | "sha" => if md <= 1 { k(71, 0, 2) } else { k(72, 0, 2) },
        "syu" | "shu" => if md <= 1 { k(72, 2, 2) } else { k(73, 2, 2) },
        "syo" | "sho" => if md <= 1 { k(73, 4, 2) } else { k(74, 4, 2) },
        "zya" | "ja" | "jya" if md <= 1 => k(74, 0, 11),
        "zyu" | "ju" | "jyu" if md != 1 => k(75, 2, 11),
        "zyo" | "jo" | "jyo" if md != 1 => k(76, 4, 11),
        "tya" | "cha" | "cya" if md == 0 => k(77, 0, 3),
        "tya" | "cha" | "cya" if md == 1 => k(75, 0, 3),
        "tyu" | "chu" | "cyu" if md == 2 => k(77, 2, 3),
        "tyo" | "cho" | "cyo" if md == 0 || md == 2 => k(78, 4, 3),
        "tyo" | "cho" | "cyo" if md == 3 => k(77, 4, 3),
        "thi" if md == 1 => k(76, 1, 3),
        "dhi" if md == 1 => k(77, 1, 12),
        "fwa" | "fa" if md == 1 => k(78, 0, 5),
        "fwi" | "fi" | "fyi" if md == 1 => k(79, 1, 5),
        "ryo" if md == 0 || md == 2 => k(79, 4, 8),
        "ryo" if md == 3 => k(78, 4, 8),
        "wo" if md == 3 => k(79, 4, 9),
        _ => none,
    }
}

/// 表示ラベル (proc_520BB8 / proc_536610)。70〜79 はモードで変わる
pub fn kana_label(i: usize, m: Mode) -> &'static str {
    const BASE: [&str; 70] = [
        "ア", "イ", "ウ", "エ", "オ", "カ", "キ", "ク", "ケ", "コ", "サ", "シ", "ス", "セ", "ソ", "タ", "チ", "ツ", "テ", "ト",
        "ナ", "ニ", "ヌ", "ネ", "ノ", "ハ", "ヒ", "フ", "ヘ", "ホ", "マ", "ミ", "ム", "メ", "モ", "ヤ", "ユ", "ヨ", "ワ", "ン",
        "ラ", "リ", "ル", "レ", "ロ", "ガ", "ギ", "グ", "ゲ", "ゴ", "ザ", "ジ", "ズ", "ゼ", "ゾ", "ダ", "ヂ", "ヅ", "デ", "ド",
        "バ", "ビ", "ブ", "ベ", "ボ", "パ", "ピ", "プ", "ペ", "ポ",
    ];
    const EXTRA: [[&str; 10]; 4] = [
        ["ｷｮ", "ｼｬ", "ｼｭ", "ｼｮ", "ｼﾞｬ", "ｼﾞｭ", "ｼﾞｮ", "ﾁｬ", "ﾁｮ", "ﾘｮ"],
        ["ｷｬ", "ｼｬ", "ｼｭ", "ｼｮ", "ｼﾞｬ", "ﾁｬ", "ﾃｨ", "ﾃﾞｨ", "ﾌｧ", "ﾌｨ"],
        ["ｷｭ", "ｷｮ", "ｼｬ", "ｼｭ", "ｼｮ", "ｼﾞｭ", "ｼﾞｮ", "ﾁｭ", "ﾁｮ", "ﾘｮ"],
        ["ｷｭ", "ｷｮ", "ｼｬ", "ｼｭ", "ｼｮ", "ｼﾞｭ", "ｼﾞｮ", "ﾁｮ", "ﾘｮ", "ヲ"],
    ];
    if i < 70 { BASE[i] } else { EXTRA[m.index()][i - 70] }
}

const VOWEL_LABEL: [&str; 5] = ["ア", "イ", "ウ", "エ", "オ"];
const ROW_LABEL: [&str; 15] = ["ア", "カ", "サ", "タ", "ナ", "ハ", "マ", "ヤ", "ラ", "ワ", "ガ", "ザ", "ダ", "バ", "パ"];

/// 1 枠の平均 (m144 / m172 / m200 など)
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cell {
    pub normal: f64,
    pub loss: f64,
    pub n: usize,
}

/// 新しい順の値から平均を出す (0 の値が出たらそこまで)
fn average(vals: &[(f64, f64)]) -> Cell {
    let n = vals.iter().take_while(|v| v.0 != 0.0).count();
    if n == 0 {
        return Cell::default();
    }
    let s: f64 = vals[..n].iter().map(|v| v.0).sum();
    let l: f64 = vals[..n].iter().map(|v| v.1).sum();
    Cell { normal: s / n as f64, loss: l / n as f64, n }
}

#[derive(Clone, Debug)]
pub struct Stats {
    pub kana: Vec<Cell>,
    pub vowel: Vec<Cell>,
    pub row: Vec<Cell>,
}

impl Stats {
    /// `trials` は完走した記録を新しい順に
    pub fn collect<'a>(m: Mode, trials: impl Iterator<Item = &'a TrialRecord>) -> Stats {
        let mut kana: Vec<Vec<(f64, f64)>> = vec![vec![]; KANA_N];
        let mut vowel: Vec<Vec<(f64, f64)>> = vec![vec![]; 5];
        let mut row: Vec<Vec<(f64, f64)>> = vec![vec![]; 15];
        for r in trials {
            let segs = segments(r);
            for s in segs.iter().skip(1).rev() {
                let (k, v, w) = classify(&s.romaji, s.zy, m);
                let val = (s.normal, s.loss);
                if let Some(k) = k
                    && kana[k].len() < KANA_CAP
                {
                    kana[k].push(val);
                }
                if let Some(v) = v
                    && vowel[v].len() < VOWEL_CAP
                {
                    vowel[v].push(val);
                }
                if let Some(w) = w
                    && row[w].len() < ROW_CAP
                {
                    row[w].push(val);
                }
            }
            if kana.iter().all(|v| v.len() >= KANA_CAP)
                && vowel.iter().all(|v| v.len() >= VOWEL_CAP)
                && row.iter().all(|v| v.len() >= ROW_CAP)
            {
                break;
            }
        }
        Stats {
            kana: kana.iter().map(|v| average(v)).collect(),
            vowel: vowel.iter().map(|v| average(v)).collect(),
            row: row.iter().map(|v| average(v)).collect(),
        }
    }

    pub fn from_store(store: &Store, m: Mode) -> Stats {
        Stats::collect(m, store.completed(m).rev())
    }
}

/// 色分け (Form_Load の後半)。速い = 水色、遅い = ピンク
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Marks {
    pub vowel_fast: usize,
    pub vowel_slow: usize,
    /// (1 番, 2 番)
    pub row_fast: [usize; 2],
    pub row_slow: [usize; 2],
    pub kana_fast: [usize; 5],
    pub kana_slow: [usize; 5],
}

/// 最大 (同値は先)。見つからなければ既定 0
fn max_at(v: &[f64]) -> usize {
    let (mut best, mut at) = (0.0, 0);
    for (i, &x) in v.iter().enumerate() {
        if best < x {
            best = x;
            at = i;
        }
    }
    at
}

/// 0 以外の最小 (同値は先)
fn min_at(v: &[f64]) -> usize {
    let (mut best, mut at) = (999.0, 0);
    for (i, &x) in v.iter().enumerate() {
        if best > x && x != 0.0 {
            best = x;
            at = i;
        }
    }
    at
}

impl Marks {
    pub fn new(s: &Stats) -> Marks {
        let vowel: Vec<f64> = s.vowel.iter().map(|c| c.normal).collect();
        let mut row: Vec<f64> = s.row.iter().map(|c| c.normal).collect();
        let (vowel_slow, vowel_fast) = (max_at(&vowel), min_at(&vowel));
        let (slow0, fast0) = (max_at(&row), min_at(&row));
        // 2 番目: いちばん遅い行を 0 にして最大、遅い・速い行を 999 にして最小
        row[slow0] = 0.0;
        let slow1 = max_at(&row);
        row[slow0] = 999.0;
        row[fast0] = 999.0;
        let fast1 = min_at(&row);
        // カナは速い・遅いを 5 つずつ (選んだものは 999 / 0 にして除く)
        let mut fast: Vec<f64> = s.kana.iter().map(|c| c.normal).collect();
        let mut slow = fast.clone();
        let (mut kana_fast, mut kana_slow) = ([0; 5], [0; 5]);
        for v in 0..5 {
            kana_fast[v] = min_at(&fast);
            kana_slow[v] = max_at(&slow);
            fast[kana_fast[v]] = 999.0;
            slow[kana_slow[v]] = 0.0;
        }
        Marks { vowel_fast, vowel_slow, row_fast: [fast0, fast1], row_slow: [slow0, slow1], kana_fast, kana_slow }
    }
}

#[derive(Default)]
pub struct State {
    /// 0 = 1 ページ目 (ア〜ン)、1 = 2 ページ目 (ラ〜拗音)
    page: usize,
    /// 「ミス」表示
    miss: bool,
    pos: Option<Pos2>,
    data: Option<(Mode, Stats, Marks)>,
}

impl State {
    pub fn open(&mut self) {
        *self = State::default();
    }
}

/// ウィンドウのタイトル (漢字は「漢　字」、ことわざは原版どおり「カナ字別成績」)
fn title(m: Mode) -> &'static str {
    match m {
        Mode::Kihon => "カナ別成績 〔 基本常用語 〕",
        Mode::Katakana => "カナ別成績 〔 カタカナ語 〕",
        Mode::Kanji => "カナ別成績 〔 漢\u{3000}字 〕",
        Mode::Kotowaza => "カナ字別成績 〔 慣用句・ことわざ 〕",
    }
}

pub fn show(app: &mut crate::app::App, ctx: &egui::Context) {
    if !app.windows.kana {
        return;
    }
    let mode = app.mode;
    let st = &mut app.view.kana;
    if st.data.as_ref().is_none_or(|d| d.0 != mode) {
        let s = Stats::from_store(&app.store, mode);
        let m = Marks::new(&s);
        st.data = Some((mode, s, m));
    }
    if st.pos.is_none() {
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
    ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("twelljr-kana"), builder, |ui, _class| {
        if ui.input(|i| i.viewport().close_requested()) {
            close = true;
        }
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(face())).show(ui, |ui| {
            if body(&mut app.view.kana, mode, ui) {
                close = true;
            }
        });
    });
    if close {
        app.windows.kana = false;
    }
}

/// CommandButton (Enabled = False は灰色の浮き彫り文字で押せない)
pub(crate) fn button(ui: &mut egui::Ui, g: &P, r: Rect, label: &str, enabled: bool, default: bool) -> bool {
    if enabled {
        return crate::detail::button(ui, g, r, label, default).clicked();
    }
    g.button_face(r, false, false, false);
    let tr = Rect::from_min_size(r.min + Vec2::new(0.0, (r.height() - 16.0) / 2.0), r.size());
    g.text(tr.translate(Vec2::splat(1.0)), label, PGOTHIC, 9.0, Color32::WHITE, Al::C, false);
    g.text(tr, label, PGOTHIC, 9.0, Color32::from_gray(160), Al::C, false);
    false
}

/// Shape (BorderStyle 1・BackStyle 1)。幅 0 でも枠の 1px は残る
fn bar(g: &P, r: Rect, fill: Color32, border: Color32) {
    let r = Rect::from_min_size(r.min, Vec2::new(r.width().max(1.0), r.height()));
    g.p.rect_filled(r, 0.0, fill);
    g.p.rect_stroke(r, 0.0, Stroke::new(1.0, border), egui::StrokeKind::Inside);
}

fn tip(ui: &mut egui::Ui, r: Rect, id: (&str, usize), n: Option<usize>) {
    if let Some(n) = n {
        ui.interact(r, ui.scope_id().with(id), Sense::hover()).on_hover_text(format!("サンプル数\u{3000}{n}"));
    }
}

fn body(st: &mut State, mode: Mode, ui: &mut egui::Ui) -> bool {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(CLIENT_W, CLIENT_H), Sense::hover());
    let painter = ui.painter_at(rect);
    let g = P { p: &painter, o: rect.min };
    g.fill(rect, face());
    let Some((_, stats, marks)) = st.data.as_ref() else { return false };
    let black = Color32::BLACK;
    let bar_color = if st.miss { RED } else { romaji_color(mode) };
    let val = |c: &Cell| if st.miss { c.loss } else { c.normal };

    // 母音別・行別: 表示値は通常タイムで灰色を決め、ミス表示でもそのまま (proc_51F324 は灰色を付け直さない)
    let vmax = stats.vowel.iter().map(val).fold(0.0, f64::max);
    let rmax = stats.row.iter().map(val).fold(0.0, f64::max);
    let mut boin = |frame: (f32, f32), lx: f32, tx: f32, gx: f32, full: f32, j: usize, label: &str, c: &Cell, max: f64, bg: Color32| {
        let y = 390.0 + 240.0 * j as f32;
        let at = |x: f32, y: f32, w: f32, h: f32| g.r(frame.0 + x, frame.1 + y, w, h);
        let caption = if max == 0.0 { "0.000".to_string() } else { vb_fixed(val(c), 3) };
        let gray = vb_fixed(c.normal, 3) == "0.000";
        let ink = if gray { GRAY } else { black };
        let lr = at(lx, y, 180.0, 180.0);
        g.text(lr, label, PGOTHIC, 9.0, ink, Al::C, false);
        tip(ui, lr, (label, lx as usize + j), (max != 0.0).then_some(c.n));
        g.text(at(tx, y, 450.0, 180.0), &caption, GOTHIC, 9.0, ink, Al::L, false);
        let w = if max == 0.0 { 0.0 } else { (full as f64 * val(c) / max) as f32 };
        bar(&g, at(gx, y + 15.0, w, 135.0), bg, if gray { GRAY } else { black });
    };
    frame_c(&g, g.r(270.0, 225.0, 2505.0, 1785.0), Some("母音別"), black);
    for (j, c) in stats.vowel.iter().enumerate() {
        let bg = match () {
            _ if st.miss => bar_color,
            _ if j == marks.vowel_slow => SLOW,
            _ if j == marks.vowel_fast => FAST,
            _ => bar_color,
        };
        boin((270.0, 225.0), 255.0, 555.0, 1140.0, 1110.0, j, VOWEL_LABEL[j], c, vmax, bg);
    }
    frame_c(&g, g.r(2910.0, 225.0, 6660.0, 1785.0), Some("行別"), black);
    for (j, c) in stats.row.iter().enumerate() {
        // 塗る順: 速い 1 番 → 遅い 1 番 → 遅い 2 番 → 速い 2 番 (後から塗った色が残る)
        let mut bg = bar_color;
        if !st.miss {
            for (k, col) in [(marks.row_fast[0], FAST), (marks.row_slow[0], SLOW), (marks.row_slow[1], SLOW), (marks.row_fast[1], FAST)] {
                if k == j {
                    bg = col;
                }
            }
        }
        let col = j / 5;
        let (lx, tx, gx) = [(255.0, 575.0, 1165.0), (2400.0, 2715.0, 3300.0), (4530.0, 4835.0, 5415.0)][col];
        boin((2910.0, 225.0), lx, tx, gx, 990.0, j % 5, ROW_LABEL[j], c, rmax, bg);
    }

    // カナ別 (1 ページ 40 カナ)
    let (fx, fy) = (270.0, 2160.0);
    frame_c(&g, g.r(fx, fy, 8310.0, 3270.0), Some("カナ別"), black);
    let kmax = stats.kana.iter().map(val).fold(0.0, f64::max);
    const YS: [f32; 10] = [390.0, 630.0, 870.0, 1110.0, 1350.0, 1860.0, 2100.0, 2340.0, 2580.0, 2820.0];
    for slot in 0..40 {
        let k = st.page * 40 + slot;
        let c = &stats.kana[k];
        let (col, j) = (slot / 10, slot % 10);
        let lx = [255.0, 2265.0, 4275.0, 6270.0][col];
        let tx = [555.0, 2565.0, 4575.0, 6585.0][col];
        let gx = [1140.0, 3150.0, 5160.0, 7170.0][col];
        let lw = if col == 3 { 225.0 } else { 180.0 };
        let at = |x: f32, y: f32, w: f32, h: f32| g.r(fx + x, fy + y, w, h);
        let y = YS[j];
        let caption = if kmax == 0.0 { "0.000".to_string() } else { vb_fixed(val(c), 3) };
        // 通常は表示が 0.000、ミスはサンプル数 0 で灰色
        let gray = if st.miss { c.n == 0 } else { caption == "0.000" };
        let ink = if gray { GRAY } else { black };
        let lr = at(lx, y, lw, 180.0);
        let label = kana_label(k, mode);
        g.text(lr, label, PGOTHIC, 9.0, ink, Al::C, false);
        tip(ui, lr, ("kana", k), (kmax != 0.0).then_some(c.n));
        g.text(at(tx, y, 450.0, 180.0), &caption, GOTHIC, 9.0, ink, Al::L, false);
        let mut bg = bar_color;
        if !st.miss {
            for v in 0..5 {
                if marks.kana_fast[v] == k {
                    bg = FAST;
                }
                if marks.kana_slow[v] == k {
                    bg = SLOW;
                }
            }
        }
        let w = if kmax == 0.0 { 0.0 } else { (885.0 * val(c) / kmax) as f32 };
        bar(&g, at(gx, y + 15.0, w, 135.0), bg, if gray { GRAY } else { black });
    }

    // 右側: ページ (1 / 2) と ﾐｽ の表示、ボタン
    let red_if = |b: bool| if b { RED } else { black };
    g.text(g.r(8805.0, 2310.0, 180.0, 180.0), "1", PGOTHIC, 9.0, red_if(st.page == 0), Al::C, true);
    g.text(g.r(9075.0, 2310.0, 180.0, 180.0), "2", PGOTHIC, 9.0, red_if(st.page == 1), Al::C, true);
    g.text(g.r(9330.0, 2310.0, 240.0, 180.0), "ﾐｽ", PGOTHIC, 9.0, red_if(st.miss), Al::C, true);
    for y in [2640.0, 3720.0] {
        let r = g.r(8760.0, y, 795.0, 15.0);
        g.p.line_segment([Pos2::new(r.left(), r.top() + 0.5), Pos2::new(r.right(), r.top() + 0.5)], Stroke::new(1.0, Color32::WHITE));
    }
    if button(ui, &g, g.r(8760.0, 2760.0, 810.0, 375.0), "前へ", st.page == 1, false) {
        st.page = 0;
    }
    if button(ui, &g, g.r(8760.0, 3240.0, 810.0, 375.0), "次へ", st.page == 0, false) {
        st.page = 1;
    }
    if button(ui, &g, g.r(8760.0, 3840.0, 810.0, 375.0), "通常", st.miss, false) {
        st.miss = false;
    }
    if button(ui, &g, g.r(8760.0, 4320.0, 810.0, 375.0), "ミス", !st.miss, false) {
        st.miss = true;
    }
    let ok = button(ui, &g, g.r(8760.0, 5040.0, 810.0, 375.0), "OK", true, true);
    ok || ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::LEN;

    /// 出題 text と 1 打ごとの ms から記録を作る (パターンは「ん」以外 '0')
    fn rec(text: &str, ms: impl Fn(usize) -> u32) -> TrialRecord {
        let text: String = text.chars().cycle().take(LEN).collect();
        let pat: String = text.chars().map(|c| if c == 'N' { '1' } else { '0' }).collect();
        let text = text.replace('N', "n");
        TrialRecord {
            mode: Mode::Kihon,
            date: chrono::Local::now().naive_local(),
            time: Some(60.0),
            laps: vec![7.5; 8],
            misses: 0,
            backspace: false,
            key_ms: (0..LEN).map(ms).collect(),
            words: vec![],
            miss_chars: vec![],
            replay: vec![],
            text,
            kana: vec![],
            memo: String::new(),
            pat,
            loss_ms: vec![-1; LEN],
            miss_limit: None,
            abort_secs: None,
            rank_at: None,
            zy_skip: Some(vec![]),
        }
    }

    #[test]
    fn segments_split_on_vowel_and_n() {
        // ka N_ shi a - : 「カン シアー」
        let r = rec("kaN_shia-_", |i| 100 + i as u32);
        let s = segments(&r);
        let names: Vec<&str> = s.iter().take(5).map(|x| x.romaji.as_str()).collect();
        assert_eq!(names, ["ka", "n", "shi", "a", "ka"]);
        // ka = (100 + 101) / 2 / 1000
        assert!((s[0].normal - 0.1005).abs() < 1e-12);
        // shi は _ を飛ばして 4, 5, 6 番目
        assert!((s[2].normal - 0.105).abs() < 1e-12);
    }

    #[test]
    fn truncated_tail_is_zero() {
        // kakkak… の 399・400 打目が k なので "kk" で切れる
        let r = rec("kak", |_| 100);
        let s = segments(&r);
        let last = s.last().unwrap();
        assert_eq!(last.romaji, "kk");
        assert_eq!(last.normal, 0.0);
    }

    #[test]
    fn variants_share_a_slot_and_yoon_depends_on_mode() {
        assert_eq!(classify("si", false, Mode::Kihon), classify("shi", false, Mode::Kihon));
        assert_eq!(classify("tsu", false, Mode::Kanji), (Some(17), Some(2), Some(3)));
        assert_eq!(classify("n", false, Mode::Kihon), (Some(39), None, None));
        assert_eq!(classify("kka", false, Mode::Kihon), (None, None, None));
        assert_eq!(classify("kyo", false, Mode::Kihon), (Some(70), Some(4), Some(1)));
        assert_eq!(classify("kyo", false, Mode::Katakana), (None, None, None));
        assert_eq!(classify("kyo", false, Mode::Kanji), (Some(71), Some(4), Some(1)));
        assert_eq!(classify("cha", false, Mode::Katakana), (Some(75), Some(0), Some(3)));
        assert_eq!(classify("ja", false, Mode::Kanji), (None, None, None));
        assert_eq!(classify("za", true, Mode::Kihon), (Some(74), Some(0), Some(11)));
        assert_eq!(classify("za", false, Mode::Kihon), (Some(50), Some(0), Some(11)));
        assert_eq!(classify("za", true, Mode::Kanji), (None, None, None));
        assert_eq!(classify("wo", false, Mode::Kotowaza), (Some(79), Some(4), Some(9)));
        assert_eq!(kana_label(79, Mode::Kotowaza), "ヲ");
        assert_eq!(kana_label(74, Mode::Katakana), "ｼﾞｬ");
    }

    #[test]
    fn first_kana_is_skipped_and_recent_first() {
        // "ka" ばかり: 1 記録 200 カナ、先頭を除いて 199 個
        let old = rec("ka", |_| 300);
        let new = rec("ka", |_| 100);
        let s = Stats::collect(Mode::Kihon, [&new, &old].into_iter());
        assert_eq!(s.kana[5].n, 50);
        assert!((s.kana[5].normal - 0.1).abs() < 1e-12);
        assert_eq!(s.vowel[0].n, 200);
        // 新しい記録の 199 個 + 古い記録の 1 個
        assert!((s.vowel[0].normal - (0.1 * 199.0 + 0.3) / 200.0).abs() < 1e-12);
        assert_eq!(s.row[1].n, 100);
        assert_eq!(s.kana[0].n, 0);
    }

    #[test]
    fn zero_value_stops_the_average() {
        let v = [(0.2, 0.0), (0.0, 0.0), (0.4, 0.1)];
        assert_eq!(average(&v), Cell { normal: 0.2, loss: 0.0, n: 1 });
        assert_eq!(average(&v[1..]).n, 0);
    }

    #[test]
    fn marks_pick_fast_and_slow() {
        let cell = |x: f64| Cell { normal: x, loss: 0.0, n: if x > 0.0 { 1 } else { 0 } };
        let mut kana = vec![cell(0.0); KANA_N];
        for (i, x) in [(3, 0.1), (7, 0.5), (8, 0.2), (40, 0.3), (41, 0.15), (42, 0.25), (43, 0.35)] {
            kana[i] = cell(x);
        }
        let row: Vec<Cell> = (0..15).map(|i| cell([0.2, 0.1, 0.3, 0.4, 0.0][i % 5] + i as f64 / 100.0)).collect();
        let s = Stats { kana, vowel: [0.2, 0.15, 0.0, 0.3, 0.25].map(cell).to_vec(), row };
        let m = Marks::new(&s);
        assert_eq!((m.vowel_fast, m.vowel_slow), (1, 3));
        assert_eq!(m.row_slow, [13, 8]);
        assert_eq!(m.row_fast, [4, 9]);
        assert_eq!(m.kana_fast, [3, 41, 8, 42, 40]);
        assert_eq!(m.kana_slow, [7, 43, 40, 42, 8]);
    }
}
