//! メニューバーと右クリックメニュー (frmMain のメニュー定義)。
//!
//! 中身はまず [`Item`] の木として組み立て、前回と同じなら OS のメニューを作り直さない。
//! 選ばれた項目は id の文字列で [`act`] に渡す。

use crate::screens::Win;
use crate::state::{Core, Effect};
use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, MenuItemKind, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Runtime};
use twelljr_core::detail::Kind;
use twelljr_core::records::MissFilter;
use twelljr_core::settings::{Skin, Target};
use twelljr_core::stats;
use twelljr_core::words::Mode;

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Sep,
    /// (id, 表示, 有効, ショートカット)
    Act(String, String, bool, Option<&'static str>),
    /// (id, 表示, 有効, チェック)
    Check(String, String, bool, bool),
    /// (表示, 有効, 中身)
    Sub(String, bool, Vec<Item>),
}

fn act(id: impl Into<String>, text: impl Into<String>) -> Item {
    Item::Act(id.into(), text.into(), true, None)
}
fn act_on(id: impl Into<String>, text: impl Into<String>, on: bool, key: Option<&'static str>) -> Item {
    Item::Act(id.into(), text.into(), on, key)
}
fn check(id: impl Into<String>, text: impl Into<String>, on: bool, checked: bool) -> Item {
    Item::Check(id.into(), text.into(), on, checked)
}
fn sub(text: impl Into<String>, on: bool, items: Vec<Item>) -> Item {
    Item::Sub(text.into(), on, items)
}

const MODES: [(Mode, &str, &str, &str); 4] = [
    (Mode::Kihon, "kihon", "基本常用語(1)", "Ctrl+F1"),
    (Mode::Katakana, "katakana", "カタカナ語(2)", "Ctrl+F2"),
    (Mode::Kanji, "kanji", "漢　字(3)", "Ctrl+F3"),
    (Mode::Kotowaza, "kotowaza", "慣用句・ことわざ(4)", "Ctrl+F4"),
];

const BEST_TARGETS: [(Target, &str, &str); 4] = [
    (Target::Best, "best", "自己ベスト(K)"),
    (Target::BestMinus05, "best05", "ベスト(-)0.5秒(1)"),
    (Target::BestMinus10, "best10", "ベスト(-)1.0秒(2)"),
    (Target::BestMinus20, "best20", "ベスト(-)2.0秒(3)"),
];

/// 原版の 5 段階 (mnuPoint(1〜5))。「小」が 100%。下の 125% / 150% / 200% は移植版で足した倍率
const ZOOMS: [(f32, &str); 5] = [(1.357, "最大(G)  136%"), (1.286, "大(L)    129%"), (1.143, "中(M)    114%"), (1.0, "小(S)    100%"), (0.931, "最小(A)   93%")];
const EXTRA_ZOOMS: [(f32, &str); 3] = [(1.25, "125%"), (1.5, "150%"), (2.0, "200%")];

fn same_zoom(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// 目標設定のレベルの表記 (原版: "レベル - ZS   (&S)"。アクセスキーは最後の文字)
fn level_caption(name: &str) -> String {
    format!("レベル - {name}\u{3000}({})", name.chars().last().unwrap_or(' '))
}

/// 目標設定 (段階的解放 frmMain.proc_55312C): 最高記録より 2 段以上速いレベルは選べず、
/// 今のレベルの直前にだけ区切り線が出る。記録なしは 999.9 秒扱いで J だけ選べる
fn target_menu(c: &Core) -> Vec<Item> {
    let cur = c.settings.target(c.mode);
    let best_t = c.store.best(c.mode, MissFilter::All).unwrap_or(999.9);
    let level = |name: &str| {
        let on = !stats::target_locked(name, best_t);
        check(format!("target:level:{name}"), level_caption(name), on, cur == Target::Level(name.to_string()))
    };
    // サブメニュー最後の ZJ / XJ / SJ の線はサブメニューの外に出る
    let levels = |names: &[&str]| {
        let mut v = Vec::new();
        for (i, n) in names.iter().enumerate() {
            v.push(level(n));
            if i + 1 < names.len() && stats::target_line_after(n, best_t) {
                v.push(Item::Sep);
            }
        }
        v
    };
    let line = |name: &str| if stats::target_line_after(name, best_t) { vec![Item::Sep] } else { vec![] };
    let sub_on = |name: &str| !stats::target_locked(name, best_t);
    // 元のメニューは S の中に X、X の中に Z が入れ子になっている
    let z = sub(level_caption("Z"), sub_on("ZJ"), levels(&["ZS", "ZA", "ZB", "ZC", "ZD", "ZE", "ZF", "ZG", "ZH", "ZI", "ZJ"]));
    let mut x = vec![z];
    x.extend(line("ZJ"));
    x.extend(levels(&["XX", "XS", "XA", "XB", "XC", "XD", "XE", "XF", "XG", "XH", "XI", "XJ"]));
    let mut s = vec![sub(level_caption("X"), sub_on("XJ"), x)];
    s.extend(line("XJ"));
    s.extend(levels(&["SS", "SA", "SB", "SC", "SD", "SE", "SF", "SG", "SH", "SI", "SJ"]));
    let mut v = vec![check("target:none", "なし(N)", true, cur == Target::None), Item::Sep, sub(level_caption("S"), sub_on("SJ"), s)];
    v.extend(line("SJ"));
    v.extend(levels(&["A", "B", "C", "D", "E", "F", "G", "H", "I", "J"]));
    v.push(Item::Sep);
    let has_best = c.store.best(c.mode, MissFilter::All).is_some();
    for (t, id, l) in BEST_TARGETS {
        v.push(check(format!("target:{id}"), l, has_best, cur == t));
    }
    v
}

/// 通常モードのメニューバー
pub fn bar(c: &Core) -> Vec<Item> {
    let busy = c.busy();
    let s = &c.settings;
    let mut v = Vec::new();
    v.push(sub("ファイル(F)", true, vec![act("reset", "やり直し          Esc"), Item::Sep, act("quit", "終了(X)")]));

    let mut modes: Vec<Item> = MODES.iter().map(|&(m, id, l, k)| check(format!("mode:{id}"), format!("{l}    {k}"), true, c.mode == m)).collect();
    modes.push(Item::Sep);
    modes.push(act_on("nigate", "苦手語句練習(N)...", !busy, Some("Ctrl+N")));
    v.push(sub("練習モード(T)", true, modes));

    v.push(sub("目標設定(M)", !busy, target_menu(c)));

    let has_any = c.has_record(MissFilter::All);
    let has_few = c.has_record(MissFilter::OneToFour);
    let has_nomiss = c.has_record(MissFilter::NoMiss);
    // 見出しはモードごとに変わる (frmMain.proc_557108: mnuTopL / mnuTop99 の Caption)
    let ml = c.mode.label();
    let big = !s.is_smallest();
    v.push(sub(
        "結果表示(K)",
        !busy,
        vec![
            act_on("top15", format!("{ml}トップ15(T)..."), has_any, Some("F5")),
            act_on("top99", format!("{ml}トップ99出力(Q)"), has_any, Some("Ctrl+F5")),
            act_on("kana", "カナ別成績(K)", has_any, None),
            Item::Sep,
            act_on("detail:last", "前回の記録詳細(S)", has_any, Some("Ctrl+S")),
            act_on("detail:best", "最高記録詳細(B)", has_any, Some("Ctrl+B")),
            act_on("detail:few", "１-４ミス最高記録詳細(F)", has_few, Some("Ctrl+F")),
            act_on("detail:nomiss", "ノーミス最高記録詳細(O)", has_nomiss, Some("Ctrl+O")),
            Item::Sep,
            act_on("sougou", "総合成績(G)", true, Some("F6")),
            act_on("daily", "練習実績(R)", true, Some("F7")),
            // 画面サイズ「最小」では日別練習履歴・月別起動履歴が使えない (proc_551C48)
            act_on("history", "日別練習履歴(D)", big, Some("Ctrl+F7")),
            act_on("sessions", "月別起動履歴(M)", big, Some("Shift+F7")),
        ],
    ));

    let onoff = |id: &str, cur: bool, yes: &str, no: &str| vec![check(format!("{id}:1"), yes, true, cur), check(format!("{id}:0"), no, true, !cur)];
    let mut zooms: Vec<Item> = ZOOMS.iter().map(|&(z, l)| check(format!("zoom:{z}"), l, true, same_zoom(s.zoom, z))).collect();
    zooms.push(Item::Sep);
    zooms.extend(EXTRA_ZOOMS.iter().map(|&(z, l)| check(format!("zoom:{z}"), l, true, same_zoom(s.zoom, z))));
    let fonts = twelljr_core::fonts::FONT_SETS
        .iter()
        .enumerate()
        .map(|(i, l)| check(format!("font:{i}"), *l, twelljr_core::fonts::available(i as u8), s.font_set == i as u8))
        .collect();
    v.push(sub(
        "オプション(O)",
        !busy,
        vec![
            act("keyguide", if s.key_guide { "キーのガイドを閉じる(G)" } else { "キーのガイドを表示(G)" }),
            Item::Sep,
            sub("文字・画面サイズ設定(S)", true, zooms),
            sub("フォント設定(F)", true, fonts),
            sub(
                "スキン(L)",
                true,
                vec![check("skin:modern", "モダン(M)", true, s.skin == Skin::Modern), check("skin:classic", "クラシック(C)", true, s.skin == Skin::Classic)],
            ),
            sub("流れる文字設定(B)", true, onoff("flow", s.flow_box, "流れる文字を表示する(Y)", "流れる文字を表示しない(N)")),
            sub(
                "カウントダウン設定(C)",
                true,
                [(3, "３秒後にスタート(3)"), (2, "２秒後にスタート(2)"), (1, "１秒後にスタート(1)"), (0, "すぐにスタート(0)")]
                    .iter()
                    .map(|&(n, l)| check(format!("countdown:{n}"), l, true, s.countdown == n))
                    .collect(),
            ),
            sub("結果表示設定(K)", true, onoff("show_detail", s.show_detail, "一回ごとに詳細を表示する(Y)", "一回ごとに詳細を表示しない(N)")),
            sub(
                "キーのガイド設定(D)",
                true,
                vec![
                    check("keyguide_miss:0", "全文字ガイドする(A)", true, !s.key_guide_miss_only),
                    check("keyguide_miss:1", "ミスした文字だけガイドする(M)", true, s.key_guide_miss_only),
                ],
            ),
            sub("ミスの音設定(O)", true, onoff("beep", s.miss_beep, "音を出す(Y)", "音を出さない(N)")),
            sub("Esc等履歴設定(E)", true, onoff("save_aborted", s.save_aborted, "中断した記録も保存する(Y)", "中断した記録は保存しない(N)")),
            sub(
                "TOP99保存設定(T)",
                true,
                vec![check("top99_by_date:0", "常に上書き保存する(U)", true, !s.top99_by_date), check("top99_by_date:1", "日付単位で保存する(H)", true, s.top99_by_date)],
            ),
            Item::Sep,
            act("win:keika", "経過タイム等表示設定(Q)..."),
            act("win:romaji", "ローマ字表示設定(R)..."),
            act("win:indicator", "目標インジケーター設定(M)..."),
            act("win:nigate_settei", "苦手語句設定(N)..."),
            act("win:miss", "ミス制限設定(U)..."),
            // 移植版だけの項目 (データの保存先・ミス中断の専用保存など) をまとめた画面
            Item::Sep,
            act("win:settings", "その他の設定..."),
        ],
    ));
    v.push(sub("ヘルプ(H)", !busy, vec![act("readme", "ReadMe(R)"), act("win:about", "このソフトについて")]));
    v
}

/// 右クリックメニュー (mnuTimea)。通常モードの計測中は出さない (frmMain の MouseUp: Start が無効なら何もしない)。
/// コンパクトモードの計測中は「やり直し」だけのメニュー (mnuEscape)。
/// 待機中のコンパクトモードは、コンパクトモードでだけ出る項目 (proc_5586D0 で mnucc〜mnuSizeP を Visible にする) を足す
pub fn context(c: &Core) -> Option<Vec<Item>> {
    let compact = c.settings.compact;
    if c.is_modal() {
        return None;
    }
    if c.busy() {
        // mnuYarinaoshiP_Click: 計測中なら中断として数えてから待機画面へ
        return compact.then(|| vec![act("abort", "やり直し          Esc")]);
    }
    let timea = sub(
        c.elapsed_caption(),
        true,
        vec![check("once:0", "練習続行(C)", true, !c.once), check("once:1", "あと１回で終了(O)", true, c.once), Item::Sep, act("quit", "終了(X)")],
    );
    if !compact {
        return Some(vec![timea, Item::Sep, act("toggle_compact", "コンパクトモード(C)        F2")]);
    }
    let has_best = c.store.best(c.mode, MissFilter::All).is_some();
    let cur = c.settings.target(c.mode);
    let has_any = c.has_record(MissFilter::All);
    // レベル目標はなく、なしと自己ベスト系だけ (mnuNashiP / mnuJikoshinP 〜 mnuJikoshin20P)
    let mut targets = vec![check("target:none", "なし(N)", true, cur == Target::None)];
    targets.extend(BEST_TARGETS.iter().map(|(t, id, l)| check(format!("target:{id}"), *l, has_best, cur == *t)));
    let results = vec![
        act_on("top15", "トップ15(T)...          F5", has_any, None),
        act_on("top99", "トップ99(Q)          Ctrl+F5", has_any, None),
        Item::Sep,
        act_on("detail:last", "前回の記録詳細(S)          Ctrl+S", has_any, None),
        act_on("detail:best", "最高記録詳細(B)             Ctrl+B", has_any, None),
        act_on("detail:few", "１-４ミス最高記録詳細(F)  Ctrl+F", c.has_record(MissFilter::OneToFour), None),
        act_on("detail:nomiss", "ノーミス最高記録詳細(O)    Ctrl+O", c.has_record(MissFilter::NoMiss), None),
        Item::Sep,
        act("sougou", "総合成績(G)          F6"),
        act("daily", "練習実績(R)          F7"),
    ];
    Some(vec![
        timea,
        Item::Sep,
        // mnuNormal: キャプションはモードで変わる (Form_MouseUp / Start_KeyDown)
        act("toggle_compact", "通常モード(N)          F2"),
        act("reset", "やり直し          Esc"),
        Item::Sep,
        sub("練習モード(T)", true, MODES.iter().map(|&(m, id, l, k)| check(format!("mode:{id}"), format!("{l}    {k}"), true, c.mode == m)).collect()),
        sub("目標設定(M)", true, targets),
        sub("結果表示(K)", true, results),
        Item::Sep,
        // mnuPointP(1〜5)。移植版で足した 125% などはない
        sub("文字・画面サイズ設定(S)", true, ZOOMS.iter().map(|&(z, l)| check(format!("zoom:{z}"), l, true, same_zoom(c.settings.zoom, z))).collect()),
    ])
}

/// 選ばれた項目を実行する。窓を開く・終了するなどは Effect で返す
pub fn run(c: &mut Core, id: &str) -> Effect {
    let (head, arg) = id.split_once(':').unwrap_or((id, ""));
    let s = &mut c.settings;
    let mut changed = true;
    match head {
        "reset" => {
            if c.busy() {
                c.abort();
            }
            c.reset_screen();
            return Effect::None;
        }
        "abort" => {
            c.abort();
            return Effect::None;
        }
        "quit" => return Effect::Quit,
        "once" => {
            c.once = arg == "1";
            return Effect::None;
        }
        "toggle_compact" => {
            c.toggle_compact();
            return Effect::None;
        }
        "mode" => {
            if let Some(&(m, ..)) = MODES.iter().find(|(_, id, ..)| *id == arg) {
                c.set_mode(m);
            }
            return Effect::None;
        }
        "nigate" => return c.open_nigate(),
        "target" => {
            let t = match arg {
                "none" => Target::None,
                a if a.starts_with("level:") => Target::Level(a["level:".len()..].to_string()),
                a => match BEST_TARGETS.iter().find(|(_, id, _)| *id == a) {
                    Some((t, ..)) => t.clone(),
                    None => return Effect::None,
                },
            };
            c.set_target(t);
            return Effect::None;
        }
        "top15" => return Effect::Open(Win::Top15),
        "top99" => {
            c.export_top99();
            return Effect::None;
        }
        "kana" => return Effect::Open(Win::Kana),
        "detail" => {
            let k = match arg {
                "best" => Kind::Best,
                "few" => Kind::FewMiss,
                "nomiss" => Kind::NoMiss,
                _ => Kind::Last,
            };
            return c.pick_detail(k);
        }
        "sougou" => return Effect::Open(Win::Sougou),
        "daily" => return Effect::Open(Win::Daily),
        "history" => return Effect::Open(Win::History),
        "sessions" => return Effect::Open(Win::Sessions),
        "readme" => {
            c.open_readme();
            return Effect::None;
        }
        "win" => {
            return match Win::from_label(arg) {
                Some(w) => Effect::Open(w),
                None => Effect::None,
            };
        }
        "keyguide" => s.key_guide = !s.key_guide,
        "keyguide_miss" => s.key_guide_miss_only = arg == "1",
        "zoom" => s.zoom = arg.parse().unwrap_or(1.0),
        "font" => s.font_set = arg.parse().unwrap_or(0),
        "skin" => s.skin = if arg == "classic" { Skin::Classic } else { Skin::Modern },
        "flow" => s.flow_box = arg == "1",
        "countdown" => s.countdown = arg.parse().unwrap_or(3),
        "show_detail" => s.show_detail = arg == "1",
        "beep" => s.miss_beep = arg == "1",
        "save_aborted" => s.save_aborted = arg == "1",
        "top99_by_date" => s.top99_by_date = arg == "1",
        _ => changed = false,
    }
    if changed {
        c.save_settings();
    }
    Effect::None
}

/// 「(X)」を原版の「(&X)」にする (Windows / Linux ではアクセスキーになり、macOS では & が消える)
fn mnemonic(text: &str) -> String {
    let c: Vec<char> = text.chars().collect();
    for i in (0..c.len().saturating_sub(2)).rev() {
        if c[i] == '(' && c[i + 2] == ')' && c[i + 1].is_ascii_alphanumeric() {
            let mut out: String = c[..=i].iter().collect();
            out.push('&');
            out.extend(&c[i + 1..]);
            return out;
        }
    }
    text.to_string()
}

/// 項目の木を OS のメニュー項目にする
fn realize<R: Runtime>(app: &AppHandle<R>, items: &[Item]) -> tauri::Result<Vec<MenuItemKind<R>>> {
    let mut out = Vec::new();
    for it in items {
        out.push(match it {
            Item::Sep => MenuItemKind::Predefined(PredefinedMenuItem::separator(app)?),
            Item::Act(id, text, on, key) => MenuItemKind::MenuItem(MenuItem::with_id(app, id.as_str(), mnemonic(text), *on, *key)?),
            Item::Check(id, text, on, checked) => {
                MenuItemKind::Check(CheckMenuItem::with_id(app, id.as_str(), mnemonic(text), *on, *checked, None::<&str>)?)
            }
            Item::Sub(text, on, items) => {
                let kids = realize(app, items)?;
                let refs: Vec<&dyn IsMenuItem<R>> = kids.iter().map(|k| k as &dyn IsMenuItem<R>).collect();
                MenuItemKind::Submenu(Submenu::with_items(app, mnemonic(text), *on, &refs)?)
            }
        });
    }
    Ok(out)
}

pub fn build<R: Runtime>(app: &AppHandle<R>, items: &[Item]) -> tauri::Result<Menu<R>> {
    let kids = realize(app, items)?;
    let refs: Vec<&dyn IsMenuItem<R>> = kids.iter().map(|k| k as &dyn IsMenuItem<R>).collect();
    Menu::with_items(app, &refs)
}

/// macOS はメニューが画面上端に 1 つだけなので、先頭にアプリのメニュー、ファイルの後ろに編集メニュー (メモ欄のコピー・貼り付け) を足す
#[cfg(target_os = "macos")]
fn mac_extras<R: Runtime>(app: &AppHandle<R>, menu: &Menu<R>) -> tauri::Result<()> {
    let app_menu = Submenu::with_items(
        app,
        "TWellJR",
        true,
        &[
            &MenuItem::with_id(app, "win:about", "このソフトについて", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::hide(app, Some("TWellJR を隠す"))?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "quit", "TWellJR を終了", true, Some("Cmd+Q"))?,
        ],
    )?;
    menu.prepend(&app_menu)?;
    let edit = Submenu::with_items(
        app,
        "編集(E)",
        true,
        &[
            &PredefinedMenuItem::undo(app, Some("取り消す"))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, Some("切り取り"))?,
            &PredefinedMenuItem::copy(app, Some("コピー"))?,
            &PredefinedMenuItem::paste(app, Some("貼り付け"))?,
            &PredefinedMenuItem::select_all(app, Some("すべてを選択"))?,
        ],
    )?;
    // ファイル (アプリのメニューの次) の後ろ。コンパクトモードはメニューが空なので末尾
    let at = menu.items()?.len().min(2);
    menu.insert(&edit, at)?;
    Ok(())
}

/// メニューバーを今の状態に合わせる。前回と同じ中身なら何もしない。
/// コンパクトモードはメニューバーを隠す (macOS はアプリと編集のメニューだけにする)
pub fn install<R: Runtime>(app: &AppHandle<R>, c: &Core, last: &mut Option<Vec<Item>>) {
    let items = if c.settings.compact { Vec::new() } else { bar(c) };
    if last.as_ref() == Some(&items) {
        return;
    }
    *last = Some(items.clone());
    let Some(main) = tauri::Manager::get_webview_window(app, "main") else { return };
    let Ok(menu) = build(app, &items) else { return };
    #[cfg(target_os = "macos")]
    {
        let _ = main;
        let _ = mac_extras(app, &menu);
        let _ = app.set_menu(menu);
    }
    #[cfg(not(target_os = "macos"))]
    {
        if items.is_empty() {
            let _ = main.remove_menu();
        } else {
            let _ = main.set_menu(menu);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mnemonics_like_original() {
        assert_eq!(mnemonic("ファイル(F)"), "ファイル(&F)");
        assert_eq!(mnemonic("ベスト(-)0.5秒(1)"), "ベスト(-)0.5秒(&1)");
        assert_eq!(mnemonic("苦手語句練習(N)..."), "苦手語句練習(&N)...");
        assert_eq!(mnemonic("やり直し          Esc"), "やり直し          Esc");
        assert_eq!(level_caption("ZS"), "レベル - ZS\u{3000}(S)");
    }
}
