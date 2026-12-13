//! メニューバーと右クリックメニュー (frmMain のメニュー定義)。
//!
//! 中身は [`Item`] の木として組み立てる。デスクトップ版はこれを OS のメニューに、Web 版は HTML のメニューにする。
//! 選ばれた項目は id の文字列で [`run`] に渡す。

use crate::state::{Core, Effect};
use crate::win::Win;
use twelljr_core::detail::Kind;
use twelljr_core::records::MissFilter;
use twelljr_core::settings::{Settings, Skin, Target};
use twelljr_core::sound::{LapSound, MissSound, TypeSound};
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

/// Web 版の HTML のメニューへ送る形:
/// 区切りは { "kind": "sep" }、項目は { kind: "act" | "check", id, text, on, key | checked }、サブメニューは { kind: "sub", text, on, items }
impl serde::Serialize for Item {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(None)?;
        match self {
            Item::Sep => m.serialize_entry("kind", "sep")?,
            Item::Act(id, text, on, key) => {
                m.serialize_entry("kind", "act")?;
                m.serialize_entry("id", id)?;
                m.serialize_entry("text", text)?;
                m.serialize_entry("on", on)?;
                m.serialize_entry("key", key)?;
            }
            Item::Check(id, text, on, checked) => {
                m.serialize_entry("kind", "check")?;
                m.serialize_entry("id", id)?;
                m.serialize_entry("text", text)?;
                m.serialize_entry("on", on)?;
                m.serialize_entry("checked", checked)?;
            }
            Item::Sub(text, on, items) => {
                m.serialize_entry("kind", "sub")?;
                m.serialize_entry("text", text)?;
                m.serialize_entry("on", on)?;
                m.serialize_entry("items", items)?;
            }
        }
        m.end()
    }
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

/// スキン (部品の形) のメニューの表示
pub fn skin_label(k: Skin) -> &'static str {
    match k {
        Skin::Modern => "モダン(M)",
        Skin::Classic => "クラシック(C)",
        Skin::Flat => "フラット(F)",
        Skin::Emboss => "エンボス(E)",
    }
}

/// 音の種類・高さ・大きさをまとめて選ぶ窓 (移植版だけ)。オプションの窓の並びと、音の設定のサブメニューの最後に出す
const SOUND_SETTINGS: &str = "音の設定(V)...";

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

/// 原版の 5 段階 (mnuPoint(1〜5))。「小」が 100%。選ぶと窓がその大きさになり、そのあとは窓の大きさを自由に変えられる
const ZOOMS: [(f32, &str); 5] = [(1.357, "最大(G)  136%"), (1.286, "大(L)    129%"), (1.143, "中(M)    114%"), (1.0, "小(S)    100%"), (0.931, "最小(A)   93%")];

fn same_zoom(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// Web 版で幅を固定するときの決まった幅 (px)
const WEB_WIDTHS: [u32; 4] = [800, 1024, 1280, 1600];

/// 文字・画面サイズ設定の並び。Web 版だけ、ブラウザの窓の横幅・縦幅に合わせる項目と、幅を固定する項目を足す
/// (どれかを選ぶと倍率の印は消える)
fn zoom_items(s: &Settings) -> Vec<Item> {
    let web = cfg!(target_arch = "wasm32");
    let ratio = !web || s.web_fit == 0;
    let mut v: Vec<Item> = ZOOMS.iter().map(|&(z, l)| check(format!("zoom:{z}"), l, true, ratio && same_zoom(s.zoom, z))).collect();
    if web {
        v.push(Item::Sep);
        v.push(check("zoom:fitw", "ウインドウ横幅に合わせる(W)", true, s.web_fit == 1));
        v.push(check("zoom:fith", "ウインドウ縦幅に合わせる(H)", true, s.web_fit == 2));
        v.push(Item::Sep);
        let fixed = s.web_fit == 3;
        for px in WEB_WIDTHS {
            v.push(check(format!("zoom:px:{px}"), format!("幅 {px}px で固定"), true, fixed && s.web_width == px));
        }
        // 決まった幅でない固定は、数値で指定の項目に今の幅を出して印を付ける
        let custom = fixed && !WEB_WIDTHS.contains(&s.web_width);
        let text = if custom { format!("幅を数値で指定(N)...  {}px", s.web_width) } else { "幅を数値で指定(N)...".to_string() };
        v.push(check("win:web_size", text, true, custom));
    }
    v
}

/// 目標設定のレベルの表記 (原版: "レベル - ZS   (&S)"。アクセスキーは最後の文字)
pub(crate) fn level_caption(name: &str) -> String {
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
    let zooms = zoom_items(s);
    // 書体は画面に同梱しているので、どれも選べる
    let fonts = twelljr_core::fonts::BUNDLED_FONT_SETS
        .iter()
        .enumerate()
        .map(|(i, l)| check(format!("font:{i}"), *l, true, s.font_set == i as u8))
        .collect();
    v.push(sub(
        "オプション(O)",
        !busy,
        vec![
            act("keyguide", if s.key_guide { "キーのガイドを閉じる(G)" } else { "キーのガイドを表示(G)" }),
            Item::Sep,
            sub("文字・画面サイズ設定(S)", true, zooms),
            sub("フォント設定(F)", true, fonts),
            sub("スキン(L)", true, {
                let mut v: Vec<Item> = Skin::ALL.iter().map(|&k| check(format!("skin:{}", k.id()), skin_label(k), true, s.skin == k)).collect();
                v.push(Item::Sep);
                v.push(act("win:skin", "スキンの設定(S)..."));
                v
            }),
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
            sub("ミスの音設定(O)", true, {
                let mut v = onoff("beep", s.miss_beep, "音を出す(Y)", "音を出さない(N)");
                // 音の種類は移植版で足したもの (原版は OS の警告音だけ)。選ぶと一度鳴らす
                v.push(Item::Sep);
                let cur = s.miss_sound.effective();
                v.extend(MissSound::ALL.iter().filter(|k| k.available()).map(|&k| check(format!("miss_sound:{}", k.id()), k.label(), true, cur == k)));
                v.extend([Item::Sep, act("win:sound", SOUND_SETTINGS)]);
                v
            }),
            // タイプ音は移植版で足したもの (原版にはない)。選ぶと一度鳴らす
            sub("タイプ音設定(P)", true, {
                let mut v = vec![check("type_sound:off", TypeSound::Off.label(), true, s.type_sound == TypeSound::Off), Item::Sep];
                v.extend(TypeSound::ALL.iter().filter(|&&k| k != TypeSound::Off).map(|&k| check(format!("type_sound:{}", k.id()), k.label(), true, s.type_sound == k)));
                v.extend([Item::Sep, act("win:sound", SOUND_SETTINGS)]);
                v
            }),
            // ラップの音も移植版で足したもの。選ぶと一度鳴らす。高さ・大きさはどの音も「音の設定」の窓で選ぶ
            sub("ラップの音設定(A)", true, {
                let mut v = vec![check("lap_sound:off", LapSound::Off.label(), true, s.lap_sound == LapSound::Off), Item::Sep];
                v.extend(LapSound::ALL.iter().filter(|&&k| k != LapSound::Off).map(|&k| check(format!("lap_sound:{}", k.id()), k.label(), true, s.lap_sound == k)));
                v.extend([Item::Sep, act("win:sound", SOUND_SETTINGS)]);
                v
            }),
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
            act("win:sound", SOUND_SETTINGS),
            // 移植版だけの項目 (データの保存先・ミス中断の専用保存など) をまとめた画面
            Item::Sep,
            act("win:settings", "その他の設定..."),
        ],
    ));
    // 原版のヘルプにある「ReadMe」(mnuReadMe) は省く: 原版の ReadMe.txt は作者の文章で同梱できない
    v.push(sub("ヘルプ(H)", !busy, vec![act("win:about", "このソフトについて")]));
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
        // mnuPointP(1〜5)
        sub("文字・画面サイズ設定(S)", true, zoom_items(&c.settings)),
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
        "win" => {
            return match Win::from_label(arg) {
                Some(w) => Effect::Open(w),
                None => Effect::None,
            };
        }
        "keyguide" => s.key_guide = !s.key_guide,
        "keyguide_miss" => s.key_guide_miss_only = arg == "1",
        "zoom" => match arg {
            "fitw" => s.web_fit = 1,
            "fith" => s.web_fit = 2,
            _ if arg.starts_with("px:") => {
                let Ok(px) = arg[3..].parse::<u32>() else { return Effect::None };
                s.web_width = px.clamp(twelljr_core::settings::WEB_WIDTH_MIN, twelljr_core::settings::WEB_WIDTH_MAX);
                s.web_fit = 3;
            }
            _ => {
                s.zoom = arg.parse().unwrap_or(1.0);
                s.web_fit = 0;
            }
        },
        "font" => s.font_set = arg.parse().unwrap_or(0),
        "skin" => s.skin = Skin::from_id(arg).unwrap_or_default(),
        "flow" => s.flow_box = arg == "1",
        "countdown" => s.countdown = arg.parse().unwrap_or(3),
        "show_detail" => s.show_detail = arg == "1",
        "beep" => s.miss_beep = arg == "1",
        "miss_sound" => {
            let Some(k) = MissSound::from_id(arg) else { return Effect::None };
            s.miss_sound = k;
            s.miss_beep = true;
            twelljr_core::shell::beep(k, s.miss_tone());
        }
        "type_sound" => {
            let Some(k) = TypeSound::from_id(arg) else { return Effect::None };
            s.type_sound = k;
            twelljr_core::shell::click(k, s.type_tone());
        }
        "lap_sound" => {
            let Some(k) = LapSound::from_id(arg) else { return Effect::None };
            s.lap_sound = k;
            twelljr_core::shell::lap(k, s.lap_tone());
        }
        "save_aborted" => s.save_aborted = arg == "1",
        "top99_by_date" => s.top99_by_date = arg == "1",
        _ => changed = false,
    }
    if changed {
        c.save_settings();
    }
    Effect::None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_caption_like_original() {
        assert_eq!(level_caption("ZS"), "レベル - ZS\u{3000}(S)");
    }

    #[test]
    fn zoom_fit_and_ratio_replace_each_other() {
        let d = std::env::temp_dir().join(format!("twelljr-menu-zoom-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let mut c = Core::new(d.clone());
        run(&mut c, "zoom:0.931");
        assert!(c.settings.is_smallest());
        // 窓に合わせると倍率は残したまま使わない (「最小」の制限も外れる)
        run(&mut c, "zoom:fitw");
        assert_eq!((c.settings.web_fit, c.settings.zoom), (1, 0.931));
        assert!(!c.settings.is_smallest());
        run(&mut c, "zoom:fith");
        assert_eq!(c.settings.web_fit, 2);
        run(&mut c, "zoom:px:1280");
        assert_eq!((c.settings.web_fit, c.settings.web_width), (3, 1280));
        assert!(!c.settings.is_smallest());
        // 倍率を選ぶと合わせるのをやめる
        run(&mut c, "zoom:1.143");
        assert_eq!((c.settings.web_fit, c.settings.zoom), (0, 1.143));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn items_to_json_for_web() {
        let v = serde_json::to_value(vec![
            sub("ファイル(F)", true, vec![act_on("reset", "やり直し", true, Some("Esc")), Item::Sep, check("beep:1", "音を出す(Y)", false, true)]),
        ])
        .unwrap();
        assert_eq!(
            v,
            serde_json::json!([{ "kind": "sub", "text": "ファイル(F)", "on": true, "items": [
                { "kind": "act", "id": "reset", "text": "やり直し", "on": true, "key": "Esc" },
                { "kind": "sep" },
                { "kind": "check", "id": "beep:1", "text": "音を出す(Y)", "on": false, "checked": true },
            ] }])
        );
    }
}
