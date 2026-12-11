//! メニューと各種ウィンドウ (TOP15・記録詳細・総合成績・苦手語句・カナ別成績・設定)。
//! 練習実績・日別練習履歴・月別起動履歴は history.rs。

use crate::app::{App, GRAY, Phase, RED};
use crate::records::MissFilter;
use crate::shell;
use crate::words::Mode;
use twelljr_core::sound::MissSound;
use eframe::egui::{self, Align2, Color32, FontId, RichText, Sense, Vec2};

#[derive(Default)]
pub struct ViewState {
    /// ローマ字表示設定の編集中の値 (ローマ字の表記と大文字表示)。OK で反映
    pub romaji_draft: Option<(crate::settings::RomajiPrefs, bool)>,
    /// 経過タイム等表示設定の編集中の値 (経過タイム・ラップ・ミス回数を「表示する」か)。OK で反映
    pub keika_draft: Option<[bool; 3]>,
    /// 目標インジケーター設定の編集中の値 (Text1 / Text2 の文字列、Label3 のエラー文)。OK で反映
    pub indicator_draft: Option<(String, String, Option<&'static str>)>,
    /// ミス制限設定の編集中の値 (Text1、Check1、Label2 のエラー文)。OK で反映
    pub miss_draft: Option<(String, bool, Option<&'static str>)>,
    /// キーのガイドを開いた位置 (開いたときだけメイン画面に合わせる)
    pub key_guide_at: Option<egui::Pos2>,
    pub top: crate::ranking::State,
    pub sougou: crate::sougou::State,
    pub history: crate::history::State,
    pub kana: crate::kana::State,
    pub nigate: crate::nigate::State,
    pub settei: crate::nigate::Settei,
    pub detail: crate::detail::State,
    pub reference: crate::reference::State,
    pub heavy: crate::heavy::State,
    pub info: Option<String>,
    pub title: String,
}

/// メニューを開く。窓の下端に収まらないときは中身をスクロールさせる
/// (元の Windows のメニューは窓の外まで伸びるが、egui のメニューは窓の中にしか出せない)
fn menu(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.menu_button(title, |ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        let top = ui.next_widget_position().y;
        let max_h = (ui.ctx().content_rect().bottom() - top - 10.0).max(60.0);
        egui::ScrollArea::vertical().max_height(max_h).show(ui, add);
    });
}

/// メニュー (frmMain のメニュー定義に合わせる。ランキングは省略)
pub fn menu_bar(app: &mut App, ui: &mut egui::Ui) {
    let busy = app.busy();
    let check = |on: bool, s: &str| format!("{}{}", if on { "✔ " } else { "    " }, s);
    egui::MenuBar::new().ui(ui, |ui| {
        menu(ui, "ファイル(F)", |ui| {
            if ui.button("やり直し          Esc").clicked() {
                if busy {
                    app.abort();
                }
                app.reset_screen();
                ui.close();
            }
            ui.separator();
            if ui.button("終了(X)").clicked() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
        menu(ui, "練習モード(T)", |ui| {
            for (i, m) in Mode::ALL.iter().enumerate() {
                let label = match m {
                    Mode::Kanji => "漢　字",
                    _ => m.name(),
                };
                if ui.button(check(app.mode == *m, &format!("{label}({})    Ctrl+F{}", i + 1, i + 1))).clicked() {
                    app.set_mode(*m);
                    ui.close();
                }
            }
            ui.separator();
            if ui.add_enabled(!busy, egui::Button::new(check(false, "苦手語句練習(N)...   Ctrl+N"))).clicked() {
                app.open_nigate();
                ui.close();
            }
        });
        ui.add_enabled_ui(!busy, |ui| {
            menu(ui, "目標設定(M)", |ui| {
                use crate::settings::Target;
                let cur_target = app.settings.target(app.mode);
                if ui.button(check(cur_target == Target::None, "なし(N)")).clicked() {
                    app.settings.set_target(app.mode, Target::None);
                    app.reset_screen();
                    app.save_settings();
                    ui.close();
                }
                ui.separator();
                // 段階的解放 (frmMain.proc_55312C): 最高記録より 2 段以上速いレベルは選べず、
                // 今のレベルの直前にだけ区切り線が出る。記録なしは 999.9 秒扱いで J だけ選べる
                let best_t = app.store.best(app.mode, MissFilter::All).unwrap_or(999.9);
                let mut level_item = |ui: &mut egui::Ui, name: &str, last: bool| {
                    let t = Target::Level(name.to_string());
                    let on = cur_target == t;
                    let enabled = !crate::stats::target_locked(name, best_t);
                    if ui.add_enabled(enabled, egui::Button::new(check(on, &format!("レベル - {name}")))).clicked() {
                        app.settings.set_target(app.mode, t);
                        app.reset_screen();
                        app.save_settings();
                        ui.close();
                    }
                    // サブメニュー最後の ZJ / XJ / SJ の線はサブメニューの外に出る
                    if !last && crate::stats::target_line_after(name, best_t) {
                        ui.separator();
                    }
                };
                let line = |ui: &mut egui::Ui, name: &str| {
                    if crate::stats::target_line_after(name, best_t) {
                        ui.separator();
                    }
                };
                let sub_on = |name: &str| !crate::stats::target_locked(name, best_t);
                // 元のメニューは S の中に X、X の中に Z が入れ子になっている。
                // サブメニューの区切り線 (mnuMokuHyouLineZZ / XX / S) はサブメニューの直後
                ui.add_enabled_ui(sub_on("SJ"), |ui| {
                    menu(ui, "    レベル - S", |ui| {
                        ui.add_enabled_ui(sub_on("XJ"), |ui| {
                            menu(ui, "    レベル - X", |ui| {
                                ui.add_enabled_ui(sub_on("ZJ"), |ui| {
                                    menu(ui, "    レベル - Z", |ui| {
                                        for n in ["ZS", "ZA", "ZB", "ZC", "ZD", "ZE", "ZF", "ZG", "ZH", "ZI"] {
                                            level_item(ui, n, false);
                                        }
                                        level_item(ui, "ZJ", true);
                                    });
                                });
                                line(ui, "ZJ");
                                for n in ["XX", "XS", "XA", "XB", "XC", "XD", "XE", "XF", "XG", "XH", "XI"] {
                                    level_item(ui, n, false);
                                }
                                level_item(ui, "XJ", true);
                            });
                        });
                        line(ui, "XJ");
                        for n in ["SS", "SA", "SB", "SC", "SD", "SE", "SF", "SG", "SH", "SI"] {
                            level_item(ui, n, false);
                        }
                        level_item(ui, "SJ", true);
                    });
                });
                line(ui, "SJ");
                for n in ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J"] {
                    level_item(ui, n, false);
                }
                ui.separator();
                let best = app.store.best(app.mode, MissFilter::All);
                let best_items = [
                    (Target::Best, "自己ベスト(K)"),
                    (Target::BestMinus05, "ベスト(-)0.5秒(1)"),
                    (Target::BestMinus10, "ベスト(-)1.0秒(2)"),
                    (Target::BestMinus20, "ベスト(-)2.0秒(3)"),
                ];
                for (t, label) in best_items {
                    let on = cur_target == t;
                    if ui.add_enabled(best.is_some(), egui::Button::new(check(on, label))).clicked() {
                        app.settings.set_target(app.mode, t);
                        app.reset_screen();
                        app.save_settings();
                        ui.close();
                    }
                }
            });
            menu(ui, "結果表示(K)", |ui| {
                let has_any = app.store.completed(app.mode).next().is_some();
                let has_few = app.store.top(app.mode, 1, MissFilter::OneToFour).first().is_some();
                let has_nomiss = app.store.top(app.mode, 1, MissFilter::NoMiss).first().is_some();
                // 見出しはモードごとに変わる (frmMain.proc_557108: mnuTopL / mnuTop99 の Caption)
                let mode_label = app.mode.label();
                if ui.add_enabled(has_any, egui::Button::new(format!("{mode_label}トップ15(T)...             F5"))).clicked() {
                    app.open_top15(false);
                    ui.close();
                }
                if ui.add_enabled(has_any, egui::Button::new(format!("{mode_label}トップ99出力(Q)       Ctrl+F5"))).clicked() {
                    app.export_top99();
                    ui.close();
                }
                if ui.add_enabled(has_any, egui::Button::new("カナ別成績(K)")).clicked() {
                    app.view.kana.open();
                    app.windows.kana = true;
                    ui.close();
                }
                ui.separator();
                use crate::detail::Kind;
                let filters = [
                    ("前回の記録詳細(S)          Ctrl+S", Kind::Last, has_any),
                    ("最高記録詳細(B)             Ctrl+B", Kind::Best, has_any),
                    ("１-４ミス最高記録詳細(F)  Ctrl+F", Kind::FewMiss, has_few),
                    ("ノーミス最高記録詳細(O)    Ctrl+O", Kind::NoMiss, has_nomiss),
                ];
                for (label, k, enabled) in filters {
                    if ui.add_enabled(enabled, egui::Button::new(label)).clicked() {
                        app.open_detail(k);
                        ui.close();
                    }
                }
                ui.separator();
                if ui.button("総合成績(G)                  F6").clicked() {
                    app.open_sougou();
                    ui.close();
                }
                // 画面サイズ「最小」では日別練習履歴・月別起動履歴が使えない (proc_551C48)
                let big = !app.settings.is_smallest();
                for (flag, label, on) in [
                    (&mut app.windows.daily, "練習実績(R)                  F7", true),
                    (&mut app.windows.history, "日別練習履歴(D)      Ctrl+F7", big),
                    (&mut app.windows.sessions, "月別起動履歴(M)     Shift+F7", big),
                ] {
                    if ui.add_enabled(on, egui::Button::new(label)).clicked() {
                        *flag = true;
                        ui.close();
                    }
                }
            });
            menu(ui, "オプション(O)", |ui| {
                let s = &mut app.settings;
                let mut changed = false;
                let mut font_changed = false;
                if ui.button(if s.key_guide { "キーのガイドを閉じる(G)" } else { "キーのガイドを表示(G)" }).clicked() {
                    s.key_guide = !s.key_guide;
                    changed = true;
                    ui.close();
                }
                ui.separator();
                menu(ui, "文字・画面サイズ設定(S)", |ui| {
                    // 原版の 5 段階 (mnuPoint(1〜5)。proc_54CD78 などでフォームを 9840×5430 twips の何倍にするか)。
                    // 「小」が 100%。下の 125% / 150% / 200% は Mac 版で足した倍率
                    let steps: [(f32, &str); 5] = [
                        (1.357, "最大(G)  136%"),
                        (1.286, "大(L)    129%"),
                        (1.143, "中(M)    114%"),
                        (1.0, "小(S)    100%"),
                        (0.931, "最小(A)   93%"),
                    ];
                    let mut item = |ui: &mut egui::Ui, z: f32, l: &str| {
                        if ui.button(check((s.zoom - z).abs() < 1e-3, l)).clicked() {
                            s.zoom = z;
                            changed = true;
                            ui.close();
                        }
                    };
                    for (z, l) in steps {
                        item(ui, z, l);
                    }
                    ui.separator();
                    for (z, l) in [(1.25, "125%"), (1.5, "150%"), (2.0, "200%")] {
                        item(ui, z, l);
                    }
                });
                // フォント設定 (mnuFont): OS に書体があるものだけ選べる
                menu(ui, "フォント設定(F)", |ui| {
                    for (i, l) in crate::fonts::FONT_SETS.iter().enumerate() {
                        let i = i as u8;
                        if ui.add_enabled(crate::fonts::available(i), egui::Button::new(check(s.font_set == i, l))).clicked() {
                            s.font_set = i;
                            font_changed = true;
                            changed = true;
                            ui.close();
                        }
                    }
                });
                menu(ui, "スキン(L)", |ui| {
                    use crate::classic::Skin;
                    for (v, l) in [(Skin::Modern, "モダン(M)"), (Skin::Classic, "クラシック(C)")] {
                        if ui.button(check(s.skin == v, l)).clicked() {
                            s.skin = v;
                            crate::app::apply_skin(ui.ctx(), v);
                            changed = true;
                            ui.close();
                        }
                    }
                });
                menu(ui, "流れる文字設定(B)", |ui| {
                    for (v, l) in [(true, "流れる文字を表示する(Y)"), (false, "流れる文字を表示しない(N)")] {
                        if ui.button(check(s.flow_box == v, l)).clicked() {
                            s.flow_box = v;
                            changed = true;
                            ui.close();
                        }
                    }
                });
                menu(ui, "カウントダウン設定(C)", |ui| {
                    for (n, l) in [(3, "３秒後にスタート(3)"), (2, "２秒後にスタート(2)"), (1, "１秒後にスタート(1)"), (0, "すぐにスタート(0)")] {
                        if ui.button(check(s.countdown == n, l)).clicked() {
                            s.countdown = n;
                            changed = true;
                            ui.close();
                        }
                    }
                });
                menu(ui, "結果表示設定(K)", |ui| {
                    for (v, l) in [(true, "一回ごとに詳細を表示する(Y)"), (false, "一回ごとに詳細を表示しない(N)")] {
                        if ui.button(check(s.show_detail == v, l)).clicked() {
                            s.show_detail = v;
                            changed = true;
                            ui.close();
                        }
                    }
                });
                menu(ui, "キーのガイド設定(D)", |ui| {
                    for (v, l) in [(false, "全文字ガイドする(A)"), (true, "ミスした文字だけガイドする(M)")] {
                        if ui.button(check(s.key_guide_miss_only == v, l)).clicked() {
                            s.key_guide_miss_only = v;
                            changed = true;
                            ui.close();
                        }
                    }
                });
                menu(ui, "ミスの音設定(O)", |ui| {
                    for (v, l) in [(true, "音を出す(Y)"), (false, "音を出さない(N)")] {
                        if ui.button(check(s.miss_beep == v, l)).clicked() {
                            s.miss_beep = v;
                            changed = true;
                            ui.close();
                        }
                    }
                    // 音の種類 (移植版で足したもの)。選ぶと一度鳴らす
                    ui.separator();
                    for k in MissSound::ALL {
                        if ui.button(check(s.miss_sound == k, k.label())).clicked() {
                            s.miss_sound = k;
                            s.miss_beep = true;
                            shell::beep(k);
                            changed = true;
                            ui.close();
                        }
                    }
                });
                menu(ui, "Esc等履歴設定(E)", |ui| {
                    for (v, l) in [(true, "中断した記録も保存する(Y)"), (false, "中断した記録は保存しない(N)")] {
                        if ui.button(check(s.save_aborted == v, l)).clicked() {
                            s.save_aborted = v;
                            changed = true;
                            ui.close();
                        }
                    }
                });
                menu(ui, "TOP99保存設定(T)", |ui| {
                    for (v, l) in [(false, "常に上書き保存する(U)"), (true, "日付単位で保存する(H)")] {
                        if ui.button(check(s.top99_by_date == v, l)).clicked() {
                            s.top99_by_date = v;
                            changed = true;
                            ui.close();
                        }
                    }
                });
                ui.separator();
                // mnuQQ の下: 経過タイム等表示設定 / ローマ字表示設定 / 目標インジケーター設定
                if ui.button("経過タイム等表示設定(Q)...").clicked() {
                    app.windows.keika = true;
                    ui.close();
                }
                if ui.button("ローマ字表示設定(R)...").clicked() {
                    app.windows.romaji = true;
                    ui.close();
                }
                if ui.button("目標インジケーター設定(M)...").clicked() {
                    app.windows.indicator = true;
                    ui.close();
                }
                if ui.button("苦手語句設定(N)...").clicked() {
                    app.open_nigate_settei();
                    ui.close();
                }
                if ui.button("ミス制限設定(U)...").clicked() {
                    app.windows.miss = true;
                    ui.close();
                }
                // Rust 版だけの項目 (データの保存先・ミス中断の専用保存など) をまとめた画面
                ui.separator();
                if ui.button("その他の設定...").clicked() {
                    app.windows.settings = true;
                    ui.close();
                }
                if font_changed {
                    app.font_paths = crate::fonts::install(ui.ctx(), app.store.dir(), app.settings.font_set);
                }
                if changed {
                    app.save_settings();
                }
            });
            menu(ui, "ヘルプ(H)", |ui| {
                if ui.button("ReadMe(R)").clicked() {
                    app.open_readme();
                    ui.close();
                }
                if ui.button("このソフトについて").clicked() {
                    app.windows.about = true;
                    ui.close();
                }
            });
        });
    });
}

pub fn windows(app: &mut App, ctx: &egui::Context) {
    if app.settings.key_guide {
        let running = app.trial.as_ref().filter(|_| app.phase == Phase::Running);
        let need_bs = running.is_some_and(|t| t.waiting_backspace());
        // BS モードでミスしたときは、打つべき文字のキーと BS キー (Key(51)) の両方を点ける
        // (Form_KeyPress: ミスだけガイドなら g_63006C のキー、BS モードなら Key(51))
        let next = if app.settings.key_guide_miss_only {
            running.filter(|t| t.cur_missed || need_bs).and_then(|t| t.next_char())
        } else {
            running.and_then(|t| t.next_char())
        };
        // KeyGuid.Form_Load: メイン画面と同じ左端、メイン画面のクライアント y = 5040 (Label6) の高さに、
        // 最前面 (SetWindowPos HWND_TOPMOST) で開く。打鍵の邪魔をしないようフォーカスは取らない
        let at = *app.view.key_guide_at.get_or_insert_with(|| {
            let inner = ctx.input(|i| i.viewport().inner_rect).unwrap_or(egui::Rect::ZERO);
            inner.min + Vec2::new(0.0, 24.0 + 5040.0 / 15.0)
        });
        let builder = egui::ViewportBuilder::default()
            .with_title("キーのガイド")
            .with_inner_size(Vec2::new(4635.0 / 15.0, 1665.0 / 15.0))
            .with_position(at)
            .with_resizable(false)
            .with_minimize_button(false)
            .with_maximize_button(false)
            .with_active(false)
            .with_window_level(egui::WindowLevel::AlwaysOnTop);
        let mut close = false;
        ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("twelljr-keyguide"), builder, |ui, _class| {
            if ui.input(|i| i.viewport().close_requested()) {
                close = true;
            }
            egui::CentralPanel::default().frame(egui::Frame::NONE.fill(Color32::from_rgb(0xF0, 0xF0, 0xF0))).show(ui, |ui| {
                key_guide(ui, next, need_bs);
            });
        });
        if close {
            app.settings.key_guide = false;
            app.save_settings();
        }
    } else {
        app.view.key_guide_at = None;
    }
    crate::ranking::show(app, ctx);
    crate::detail::show(app, ctx);
    crate::heavy::show(app, ctx);
    crate::sougou::show(app, ctx);
    crate::history::show(app, ctx);
    crate::nigate::show(app, ctx);
    crate::nigate::show_settei(app, ctx);
    crate::kana::show(app, ctx);
    crate::reference::show(app, ctx);
    settings(app, ctx);
    keika(app, ctx);
    indicator(app, ctx);
    miss(app, ctx);
    romaji(app, ctx);
    about(app, ctx);
    if let Some(msg) = app.view.info.clone() {
        let mut open = true;
        egui::Window::new("お知らせ").open(&mut open).collapsible(false).show(ctx, |ui| {
            ui.label(msg);
        });
        if !open {
            app.view.info = None;
        }
    }
}

fn settings(app: &mut App, ctx: &egui::Context) {
    let mut open = app.windows.settings;
    let mut changed = false;
    egui::Window::new("設定").open(&mut open).show(ctx, |ui| {
        let s = &mut app.settings;
        ui.label(RichText::new("ローマ字の表示 (どの表記でも入力できます)").strong());
        egui::Grid::new("romaji").show(ui, |ui| {
            let r = &mut s.romaji;
            ui.label("じ");
            changed |= ui.radio_value(&mut r.ji, false, "zi").changed();
            changed |= ui.radio_value(&mut r.ji, true, "ji").changed();
            ui.end_row();
            ui.label("ふ");
            changed |= ui.radio_value(&mut r.fu, false, "hu").changed();
            changed |= ui.radio_value(&mut r.fu, true, "fu").changed();
            ui.end_row();
            ui.label("しゃ");
            changed |= ui.radio_value(&mut r.sha, false, "sya").changed();
            changed |= ui.radio_value(&mut r.sha, true, "sha").changed();
            ui.end_row();
            ui.label("か・く・こ");
            changed |= ui.radio_value(&mut r.ca, false, "ka").changed();
            changed |= ui.radio_value(&mut r.ca, true, "ca").changed();
            ui.end_row();
            ui.label("ちゃ行");
            changed |= ui.radio_value(&mut r.cha, 0, "tya").changed();
            changed |= ui.radio_value(&mut r.cha, 1, "cha").changed();
            changed |= ui.radio_value(&mut r.cha, 2, "cya").changed();
            ui.end_row();
            ui.label("ウォ");
            changed |= ui.radio_value(&mut r.who, 0, "who").changed();
            changed |= ui.radio_value(&mut r.who, 1, "ulo").changed();
            changed |= ui.radio_value(&mut r.who, 2, "uxo").changed();
            ui.end_row();
            ui.label("んな の ん");
            changed |= ui.radio_value(&mut r.xn, false, "nn").changed();
            changed |= ui.radio_value(&mut r.xn, true, "xn").changed();
            ui.end_row();
        });
        changed |= ui.checkbox(&mut s.uppercase, "ローマ字を大文字で表示").changed();
        ui.separator();
        ui.label(RichText::new("ミス制限").strong());
        ui.horizontal(|ui| {
            changed |= ui.add(egui::Slider::new(&mut s.miss_limit, 0..=99).text("回を超えたら中断 (99 = 100回目で中断)")).changed();
        });
        changed |= ui.checkbox(&mut s.save_miss_aborts, "ミスで中断した記録を専用に保存する (records_*.json の miss_aborts)").changed();
        changed |= ui.checkbox(&mut s.backspace_mode, "ミスしたら BackSpace を押すまで進めない (記録に * が付きます)").changed();
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("カウントダウン");
            for (n, label) in [(0, "すぐにスタート"), (1, "1 秒"), (2, "2 秒"), (3, "3 秒")] {
                changed |= ui.radio_value(&mut s.countdown, n, label).changed();
            }
        });
        changed |= ui.checkbox(&mut s.save_aborted, "中断した記録も日別練習履歴に保存する").changed();
        ui.horizontal(|ui| {
            changed |= ui.checkbox(&mut s.miss_beep, "ミスしたら音を出す").changed();
            // 音の種類は多いので、横に並べず選ぶ欄にする。選ぶと一度鳴らす
            egui::ComboBox::from_id_salt("miss_sound").selected_text(s.miss_sound.label()).show_ui(ui, |ui| {
                for k in MissSound::ALL {
                    if ui.selectable_value(&mut s.miss_sound, k, k.label()).clicked() {
                        shell::beep(k);
                        changed = true;
                    }
                }
            });
        });
        changed |= ui.checkbox(&mut s.key_guide, "キーのガイドを表示").changed();
        changed |= ui.checkbox(&mut s.key_guide_miss_only, "ミスした文字だけキーガイドに表示する").changed();
        ui.separator();
        ui.label(RichText::new("目標インジケーター (1 マスあたりの秒数)").strong());
        ui.horizontal(|ui| {
            ui.label("先行 (青):");
            if ui.add(egui::DragValue::new(&mut s.indicator_ahead_step).range(0.1..=2.0).speed(0.1).fixed_decimals(1).suffix(" 秒")).changed() {
                s.indicator_ahead_step = (s.indicator_ahead_step * 10.0).round() / 10.0;
                changed = true;
            }
            ui.label("遅れ (黄・赤):");
            if ui.add(egui::DragValue::new(&mut s.indicator_behind_step).range(0.1..=2.0).speed(0.1).fixed_decimals(1).suffix(" 秒")).changed() {
                s.indicator_behind_step = (s.indicator_behind_step * 10.0).round() / 10.0;
                changed = true;
            }
        });
        ui.separator();
        ui.label(RichText::new("計測中の非表示設定").strong());
        ui.horizontal(|ui| {
            changed |= ui.checkbox(&mut s.hide_elapsed, "経過タイムを隠す").changed();
            changed |= ui.checkbox(&mut s.hide_laps, "ラップを隠す").changed();
            changed |= ui.checkbox(&mut s.hide_misses, "ミス数を隠す").changed();
        });
        changed |= ui.checkbox(&mut s.top99_by_date, "TOP99 を日付単位のファイル名で保存する").changed();
        ui.separator();
        ui.label(RichText::new(format!("データの保存先: {}", app.store.dir().display())).size(11.0).color(GRAY));
    });
    if changed {
        app.save_settings();
    }
    app.windows.settings = open;
}

/// OK / キャンセルの行。Enter は OK、Esc はキャンセル (Command2 が Cancel ボタン)
fn ok_cancel(ui: &mut egui::Ui) -> Option<bool> {
    let mut r = None;
    ui.horizontal(|ui| {
        ui.add_space(60.0);
        if ui.add_sized([65.0, 25.0], egui::Button::new("OK")).clicked() {
            r = Some(true);
        }
        ui.add_space(14.0);
        if ui.add_sized([65.0, 25.0], egui::Button::new("ｷｬﾝｾﾙ")).clicked() {
            r = Some(false);
        }
    });
    if r.is_none() {
        ui.input(|i| {
            if i.key_pressed(egui::Key::Escape) {
                r = Some(false);
            } else if i.key_pressed(egui::Key::Enter) {
                r = Some(true);
            }
        });
    }
    r
}

/// 経過タイム等表示設定 (frmKeikaTime): 経過タイム・経過ラップタイム・経過ミス回数を「表示する / 表示しない」
fn keika(app: &mut App, ctx: &egui::Context) {
    if !app.windows.keika {
        app.view.keika_draft = None;
        return;
    }
    let s = &app.settings;
    let d = app.view.keika_draft.get_or_insert([!s.hide_elapsed, !s.hide_laps, !s.hide_misses]);
    let mut result = None;
    egui::Window::new("経過タイム等表示設定")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            for (k, title) in ["経過タイム", "経過ラップタイム", "経過ミス回数"].iter().enumerate() {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_width(190.0);
                    ui.label(*title);
                    ui.horizontal(|ui| {
                        ui.add_space(12.0);
                        ui.radio_value(&mut d[k], true, "表示する");
                        ui.add_space(20.0);
                        ui.radio_value(&mut d[k], false, "表示しない");
                    });
                });
            }
            ui.add_space(6.0);
            result = ok_cancel(ui);
        });
    if let Some(ok) = result {
        if ok {
            let [a, b, c] = *d;
            app.settings.hide_elapsed = !a;
            app.settings.hide_laps = !b;
            app.settings.hide_misses = !c;
            app.save_settings();
        }
        app.windows.keika = false;
        app.view.keika_draft = None;
    }
}

/// 設定ダイアログの数値欄の検査 (frmMiss.proc_513874 / frmIndicator.proc_51A780):
/// 文字数が多過ぎる・空・範囲外ならエラー。数値でなければ「数値を入れてください。」
fn check_num(t: &str, max_len: usize, lo: f64, hi: f64, range_msg: &'static str) -> Result<f64, &'static str> {
    let n = t.chars().count();
    match t.trim().parse::<f64>() {
        Err(_) => Err("数値を入れてください。"),
        Ok(v) if n > max_len || n < 1 || v < lo || v > hi => Err(range_msg),
        Ok(v) => Ok(v),
    }
}

/// 説明の行 (Label2 / Label3)。エラー時は赤 (ForeColor 255) でエラー文に変わる。通常は &H800000 (紺)
fn hint(ui: &mut egui::Ui, normal: &str, err: Option<&str>) {
    let (t, c) = match err {
        Some(e) => (e, Color32::from_rgb(0xFF, 0, 0)),
        None => (normal, Color32::from_rgb(0, 0, 0x80)),
    };
    ui.label(RichText::new(t).color(c));
}

const INDICATOR_RANGE: &str = "0.1秒 ～ 2.0秒（小数点第１位まで）の間で設定してください。";
const MISS_RANGE: &str = "0回 ～ 99回の間で設定してください。";

/// 目標インジケーター設定 (frmIndicator): 1 ブロックが目標との差何秒か (0.1〜2.0 秒、小数第 1 位まで)
fn indicator(app: &mut App, ctx: &egui::Context) {
    if !app.windows.indicator {
        app.view.indicator_draft = None;
        return;
    }
    let s = &app.settings;
    let d = app
        .view
        .indicator_draft
        .get_or_insert_with(|| (format!("{:.1}", s.indicator_ahead_step), format!("{:.1}", s.indicator_behind_step), None));
    let mut result = None;
    egui::Window::new("目標インジケーター設定")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            ui.set_width(270.0);
            ui.label("目標インジケーターによって、目標スピードと現在のスピードとの差をリアルタイムで確認することができます。");
            ui.label("インジケーターの１ブロックが、目標との差何秒に相当するかを設定します。");
            egui::Frame::group(ui.style()).show(ui, |ui| {
                hint(ui, INDICATOR_RANGE, d.2);
                // Shape1: 先行は青 4 マス、遅れは黄 2 マス + 赤 2 マス (frmIndicator の見本)
                let blocks = |ui: &mut egui::Ui, cols: [Color32; 4]| {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(40.0, 10.0), Sense::hover());
                    for (i, c) in cols.iter().enumerate() {
                        let b = egui::Rect::from_min_size(r.min + Vec2::new(10.0 * i as f32, 0.0), Vec2::splat(9.0));
                        ui.painter().rect_filled(b, 0.0, *c);
                        ui.painter().rect_stroke(b, 0.0, egui::Stroke::new(1.0, Color32::from_gray(0x80)), egui::StrokeKind::Inside);
                    }
                };
                let blue = Color32::from_rgb(0, 0, 0xFF);
                let (yellow, red) = (Color32::from_rgb(0xFF, 0xFF, 0), Color32::from_rgb(0xFF, 0, 0));
                for (k, label, cols, def) in [
                    (0, "目標を上回っている場合", [blue; 4], "（デフォルトは 0.5秒）"),
                    (1, "目標を下回っている場合", [yellow, yellow, red, red], "（デフォルトは 1.0秒）"),
                ] {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(label);
                        let t = if k == 0 { &mut d.0 } else { &mut d.1 };
                        ui.add(egui::TextEdit::singleline(t).desired_width(45.0));
                        ui.label("秒");
                    });
                    ui.horizontal(|ui| {
                        blocks(ui, cols);
                        ui.label(def);
                    });
                }
            });
            ui.add_space(6.0);
            result = ok_cancel(ui);
        });
    match result {
        Some(true) => {
            // Text1 を確かめて保存してから Text2 (原版も Text1 だけ先に g_6300A4 へ入る)
            match check_num(&d.0, 3, 0.1, 2.0, INDICATOR_RANGE) {
                Err(e) => {
                    d.0.clear();
                    d.2 = Some(e);
                }
                Ok(a) => {
                    app.settings.indicator_ahead_step = (a * 10.0).round() / 10.0;
                    match check_num(&d.1, 3, 0.1, 2.0, INDICATOR_RANGE) {
                        Err(e) => {
                            d.1.clear();
                            d.2 = Some(e);
                        }
                        Ok(b) => {
                            app.settings.indicator_behind_step = (b * 10.0).round() / 10.0;
                            app.windows.indicator = false;
                        }
                    }
                    app.save_settings();
                }
            }
        }
        Some(false) => app.windows.indicator = false,
        None => {}
    }
}

/// ミス制限設定 (frmMiss): ミスできる回数の上限 (0〜99) と BackSpace を使うか
fn miss(app: &mut App, ctx: &egui::Context) {
    if !app.windows.miss {
        app.view.miss_draft = None;
        return;
    }
    let s = &app.settings;
    let d = app.view.miss_draft.get_or_insert_with(|| (s.miss_limit.to_string(), s.backspace_mode, None));
    let mut result = None;
    egui::Window::new("ミス制限設定")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            ui.set_width(270.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.label("ミスできる回数の上限を設定します。");
                hint(ui, MISS_RANGE, d.2);
                ui.horizontal(|ui| {
                    ui.label("デフォルトは 99回です。");
                    ui.add(egui::TextEdit::singleline(&mut d.0).desired_width(45.0));
                    ui.label("回");
                });
            });
            ui.checkbox(&mut d.1, "ミスした時 [BackSpace] を使用します。");
            ui.add_space(6.0);
            result = ok_cancel(ui);
        });
    match result {
        Some(true) => match check_num(&d.0, 2, 0.0, 99.0, MISS_RANGE) {
            Err(e) => {
                d.0.clear();
                d.2 = Some(e);
            }
            Ok(v) => {
                app.settings.miss_limit = v as u32;
                app.settings.backspace_mode = d.1;
                app.save_settings();
                app.windows.miss = false;
            }
        },
        Some(false) => app.windows.miss = false,
        None => {}
    }
}

/// ローマ字表示設定 (frmSetting)。配置は forms.txt の twips のまま。
/// 選べない 28 カナ (シ・ツ・チ・ジャ行・ウィ・ファ・フィ) は既定の表記に固定して紺で出す
fn romaji(app: &mut App, ctx: &egui::Context) {
    if !app.windows.romaji {
        app.view.romaji_draft = None;
        return;
    }
    let s = &app.settings;
    let d = app.view.romaji_draft.get_or_insert((s.romaji, s.uppercase));
    let mut result = None;
    let builder = egui::ViewportBuilder::default()
        .with_title("ローマ字表示設定")
        .with_inner_size(Vec2::new(9840.0 / 15.0, 5520.0 / 15.0))
        .with_resizable(false)
        .with_minimize_button(false)
        .with_maximize_button(false);
    ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("twelljr-romaji"), builder, |vui, _class| {
        if vui.input(|i| i.viewport().close_requested()) {
            result = Some(false);
        }
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(Color32::from_rgb(0xF0, 0xF0, 0xF0))).show(vui, |ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(9840.0 / 15.0, 5520.0 / 15.0), Sense::hover());
            let at = |x: f32, y: f32, w: f32, h: f32| egui::Rect::from_min_size(rect.min + Vec2::new(x / 15.0, y / 15.0), Vec2::new(w / 15.0, h / 15.0));
            let gothic = |pt: f32| egui::FontFamily::Name(crate::fonts::GOTHIC.into()).pipe_font(pt);
            let red = Color32::from_rgb(0xC0, 0, 0);
            let navy = Color32::from_rgb(0, 0, 0x80);
            let p = ui.painter().clone();
            let text = |x: f32, y: f32, t: &str, pt: f32, c: Color32| {
                p.text(rect.min + Vec2::new(x / 15.0, y / 15.0), egui::Align2::LEFT_TOP, t, gothic(pt), c);
            };
            text(360.0, 240.0, "下に掲げるカナ（28個）は、表示されるローマ字に係わりなく、いずれの入力も可能です。", 9.0, Color32::from_rgb(0, 0, 0xC0));
            let upper = d.1;
            let case = |t: &str| if upper { t.to_string() } else { t.to_lowercase() };
            // 枠 (Frame)。選べるものは見出しが赤
            let frame = |ui: &mut egui::Ui, x: f32, y: f32, w: f32, h: f32, title: &str, selectable: bool| {
                let r = at(x, y + 90.0, w, h - 90.0);
                ui.painter().rect_stroke(r, 0.0, egui::Stroke::new(1.0, Color32::from_gray(0xA0)), egui::StrokeKind::Inside);
                let g = ui.painter().layout_no_wrap(title.to_string(), gothic(12.0), if selectable { red } else { Color32::BLACK });
                let tr = egui::Rect::from_min_size(r.min + Vec2::new(6.0, -g.size().y / 2.0), g.size() + Vec2::new(4.0, 0.0));
                ui.painter().rect_filled(tr, 0.0, Color32::from_rgb(0xF0, 0xF0, 0xF0));
                ui.painter().galley(tr.min + Vec2::new(2.0, 0.0), g, Color32::BLACK);
            };
            // 選べない枠: 固定の表記を 1 行だけ紺で
            let fixed = |ui: &mut egui::Ui, x: f32, y: f32, w: f32, h: f32, title: &str, opts: &[&str], on: usize| {
                frame(ui, x, y, w, h, title, false);
                for (i, o) in opts.iter().enumerate() {
                    let r = at(x + 240.0, y + 330.0 + 270.0 * i as f32, w - 300.0, 225.0);
                    let t = RichText::new(case(o)).font(gothic(11.25)).color(if i == on { navy } else { Color32::GRAY });
                    ui.put(r, egui::RadioButton::new(i == on, t));
                }
            };
            fixed(ui, 255.0, 540.0, 1170.0, 1005.0, "シ", &["SI", "SHI"], 0);
            fixed(ui, 4080.0, 540.0, 1170.0, 1005.0, "ツ", &["TU", "TSU"], 0);
            fixed(ui, 2805.0, 540.0, 1170.0, 1005.0, "チ", &["TI", "CHI"], 0);
            fixed(ui, 255.0, 2940.0, 2940.0, 1275.0, "ジャ ジュ ジェ ジョ", &["ZYA ZYU ZYE ZYO", "JA  JU  JE  JO", "JYA JYU JYE JYO"], 1);
            fixed(ui, 5355.0, 1740.0, 1755.0, 1005.0, "ウィ ウェ", &["WHI WHE", "WI  WE"], 1);
            fixed(ui, 7210.0, 1740.0, 1755.0, 1005.0, "ファ フォ", &["FWA FWO", "FA  FO"], 1);
            fixed(ui, 6345.0, 2940.0, 1770.0, 1275.0, "フィ フェ", &["FWI FWE", "FI  FE", "FYI FYE"], 1);
            // 選べる枠
            let r = &mut d.0;
            let pick = |ui: &mut egui::Ui, x: f32, y: f32, w: f32, h: f32, title: &str, opts: &[&str], cur: &mut u8| {
                frame(ui, x, y, w, h, title, true);
                for (i, o) in opts.iter().enumerate() {
                    let rr = at(x + 240.0, y + 330.0 + 270.0 * i as f32, w - 300.0, 225.0);
                    let t = RichText::new(case(o)).font(gothic(11.25)).color(Color32::BLACK);
                    if ui.put(rr, egui::RadioButton::new(*cur == i as u8, t)).clicked() {
                        *cur = i as u8;
                    }
                }
            };
            let b = |v: &mut bool, f: &mut dyn FnMut(&mut u8)| {
                let mut n = *v as u8;
                f(&mut n);
                *v = n == 1;
            };
            b(&mut r.ji, &mut |n| pick(ui, 1530.0, 540.0, 1170.0, 1005.0, "ジ", &["ZI", "JI"], n));
            b(&mut r.fu, &mut |n| pick(ui, 5355.0, 540.0, 1170.0, 1005.0, "フ", &["HU", "FU"], n));
            b(&mut r.xn, &mut |n| pick(ui, 6630.0, 540.0, 1170.0, 1005.0, "ン", &["NN", "XN"], n));
            b(&mut r.sha, &mut |n| pick(ui, 255.0, 1740.0, 2940.0, 1005.0, "シャ シュ シェ ショ", &["SYA SYU SYE SYO", "SHA SHU SHE SHO"], n));
            b(&mut r.ca, &mut |n| pick(ui, 3300.0, 1740.0, 1950.0, 1005.0, "カ ク コ", &["KA KU KO", "CA CU CO"], n));
            pick(ui, 3300.0, 2940.0, 2940.0, 1275.0, "チャ チュ チェ チョ", &["TYA TYU TYE TYO", "CHA CHU CHE CHO", "CYA CYU CYE CYO"], &mut r.cha);
            pick(ui, 8220.0, 2940.0, 1320.0, 1275.0, "ウォ", &["WHO", "ULO", "UXO"], &mut r.who);
            // 大文字 / 小文字 (Shape1 の太枠の中)
            ui.painter().rect_stroke(at(8055.0, 660.0, 1470.0, 870.0), 0.0, egui::Stroke::new(2.0, Color32::BLACK), egui::StrokeKind::Inside);
            for (i, l) in ["大文字", "小文字"].iter().enumerate() {
                let rr = at(8280.0, 840.0 + 265.0 * i as f32, 1005.0, 300.0);
                if ui.put(rr, egui::RadioButton::new(d.1 == (i == 0), RichText::new(*l).font(gothic(9.75)).strong())).clicked() {
                    d.1 = i == 0;
                }
            }
            text(240.0, 4440.0, "「ジ」「フ」「ン」「シャシュシェショ」「カクコ」「チャチュチェチョ」「ウォ」については", 9.0, red);
            text(240.0, 4620.0, "表示する文字を選択してください。", 9.0, red);
            text(1920.0, 4800.0, "その他のカナの表示は青色のローマ字に固定です。", 9.0, navy);
            text(300.0, 5040.0, "「ン」に関しては、続く文字が 子音の N と Y の時および母音の時に NN (XN)、", 8.0, Color32::BLACK);
            text(300.0, 5220.0, "通常は N で表示されます。小さいカナは「ウォ」の「ォ」以外単独では打ちません。", 8.0, Color32::BLACK);
            let ok = ui.put(at(7350.0, 5040.0, 975.0, 375.0), egui::Button::new("OK")).clicked();
            let cancel = ui.put(at(8550.0, 5040.0, 975.0, 375.0), egui::Button::new("ｷｬﾝｾﾙ")).clicked();
            ui.input(|i| {
                if cancel || i.key_pressed(egui::Key::Escape) {
                    result = Some(false);
                } else if ok || i.key_pressed(egui::Key::Enter) {
                    result = Some(true);
                }
            });
        });
    });
    if let Some(ok) = result {
        if ok {
            let (r, upper) = *d;
            app.settings.romaji = r;
            app.settings.uppercase = upper;
            app.save_settings();
        }
        app.windows.romaji = false;
        app.view.romaji_draft = None;
    }
}

trait PipeFont {
    fn pipe_font(self, pt: f32) -> FontId;
}
impl PipeFont for egui::FontFamily {
    fn pipe_font(self, pt: f32) -> FontId {
        FontId::new(pt * 96.0 / 72.0, self)
    }
}

fn about(app: &mut App, ctx: &egui::Context) {
    let mut open = app.windows.about;
    egui::Window::new("このソフトについて").open(&mut open).show(ctx, |ui| {
        ui.label(RichText::new(concat!("TWellJR for Rust ver", env!("TWELLJR_VERSION"))).size(20.0).strong());
        if !env!("TWELLJR_COMMIT").is_empty() {
            ui.label(RichText::new(concat!("コミット ", env!("TWELLJR_COMMIT"))).color(egui::Color32::GRAY));
        }
        ui.label("タイプウェル国語Ｒ ver2.2.3 (坂口 友樹 / GANGAS) の動作を解析して作り直した移植版です。");
        ui.label("語句データと判定ロジックは元のソフトから取り出したものです。全国ランキング機能は省いています。");
        ui.separator();
        ui.label(format!("データの保存先: {}", app.store.dir().display()));
        ui.label(format!(
            "フォント: {}",
            if app.font_paths.is_empty() { "(見つかりません)".to_string() } else { app.font_paths.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(" / ") }
        ));
    });
    app.windows.about = open;
}

/// キーのガイド: 次に打つキー (または BackSpace 待ち時の BS) を強調表示
/// キーのガイド (KeyGuid)。キーの位置・大きさ・指別の色は forms.txt の Key(0〜51) のまま (twips)
pub fn key_guide(ui: &mut egui::Ui, next: Option<char>, need_bs: bool) {
    // 指別の色 (VB の &H00BBGGRR)
    const C: [u32; 8] = [0xBAF0F3, 0xA7F1C1, 0xCDE191, 0xD3BA89, 0xF4AEDE, 0x80C0FF, 0xA7B6EF, 0xCEADFC];
    fn vb(c: u32) -> Color32 {
        Color32::from_rgb((c & 0xFF) as u8, (c >> 8 & 0xFF) as u8, (c >> 16) as u8)
    }
    // (文字, 表示, 左, 上, 幅, 色) 。色 None はボタンの地の色
    type Key<'a> = (char, &'a str, f32, f32, f32, Option<u32>);
    let mut keys: Vec<Key> = Vec::new();
    let finger_num = [0, 1, 2, 3, 3, 4, 4, 5, 6, 7, 7, 7, 7];
    for (i, c) in "1234567890-^\\".chars().enumerate() {
        keys.push((c, "", 240.0 + 300.0 * i as f32, 120.0, 255.0, Some(C[finger_num[i]])));
    }
    let finger_row = [0, 1, 2, 3, 3, 4, 4, 5, 6, 7, 7, 7];
    for (i, c) in "qwertyuiop@[".chars().enumerate() {
        keys.push((c, "", 360.0 + 300.0 * i as f32, 420.0, 255.0, Some(C[finger_row[i]])));
    }
    for (i, c) in "asdfghjkl;:]".chars().enumerate() {
        keys.push((c, "", 480.0 + 300.0 * i as f32, 720.0, 255.0, Some(C[finger_row[i]])));
    }
    // Key(47) は「ろ」(\_) のキーで表示なし
    for (i, c) in "zxcvbnm,./\u{0}".chars().enumerate() {
        keys.push((c, if c == '\u{0}' { " " } else { "" }, 600.0 + 300.0 * i as f32, 1020.0, 255.0, Some(C[finger_row[i]])));
    }
    keys.push(('\u{1}', " ", 120.0, 1020.0, 435.0, None)); // 左 Shift (Key 48)
    keys.push(('\u{2}', " ", 3900.0, 1020.0, 435.0, None)); // 右 Shift (Key 49)
    keys.push((' ', " ", 1800.0, 1320.0, 855.0, None)); // スペース (Key 50)
    keys.push(('\u{8}', "BS", 4140.0, 120.0, 360.0, Some(0xFFFFFF))); // Key 51

    let (rect, _) = ui.allocate_exact_size(Vec2::new(4620.0 / 15.0, 1665.0 / 15.0), Sense::hover());
    let p = ui.painter();
    let face = Color32::from_rgb(0xF0, 0xF0, 0xF0);
    let next = next.map(|c| if c == '_' { ' ' } else { c });
    // Module1.proc_52F7B4: 大文字・$・' は反対の手の Shift も点ける (左手の文字は右 Shift = Key 49)
    let (next, shift) = match next {
        Some(c) if c.is_ascii_uppercase() => (Some(c.to_ascii_lowercase()), Some(if "HIJKLMNOPUY".contains(c) { '\u{1}' } else { '\u{2}' })),
        Some('$') => (Some('4'), Some('\u{2}')),
        Some('\'') => (Some('7'), Some('\u{1}')),
        other => (other, None),
    };
    for (c, label, x, y, w, col) in keys {
        let r = egui::Rect::from_min_size(rect.min + Vec2::new(x / 15.0, y / 15.0), Vec2::new(w / 15.0, 255.0 / 15.0));
        let hit = match c {
            '\u{8}' => need_bs,
            '\u{1}' | '\u{2}' => shift == Some(c),
            _ => next == Some(c),
        };
        p.rect_filled(r, 0.0, if hit { RED } else { col.map_or(face, vb) });
        p.rect_stroke(r, 0.0, egui::Stroke::new(1.0, Color32::from_gray(110)), egui::StrokeKind::Inside);
        let text = if label.is_empty() { c.to_ascii_uppercase().to_string() } else { label.trim().to_string() };
        if !text.is_empty() {
            let fid = FontId::new(9.0 * 96.0 / 72.0, egui::FontFamily::Name(crate::fonts::PGOTHIC.into()));
            p.text(r.center(), Align2::CENTER_CENTER, text, fid, if hit { Color32::WHITE } else { Color32::BLACK });
        }
    }
}

#[cfg(test)]
mod check_num_tests {
    use super::*;
    #[test]
    fn check_num_like_original() {
        assert_eq!(check_num("99", 2, 0.0, 99.0, MISS_RANGE), Ok(99.0));
        assert_eq!(check_num("100", 2, 0.0, 99.0, MISS_RANGE), Err(MISS_RANGE));
        assert_eq!(check_num("ab", 2, 0.0, 99.0, MISS_RANGE), Err("数値を入れてください。"));
        assert_eq!(check_num("", 2, 0.0, 99.0, MISS_RANGE), Err("数値を入れてください。"));
        assert_eq!(check_num("0.5", 3, 0.1, 2.0, INDICATOR_RANGE), Ok(0.5));
        // 3 文字を超える (小数第 2 位) は範囲外の扱い
        assert_eq!(check_num("0.55", 3, 0.1, 2.0, INDICATOR_RANGE), Err(INDICATOR_RANGE));
        assert_eq!(check_num("2.1", 3, 0.1, 2.0, INDICATOR_RANGE), Err(INDICATOR_RANGE));
    }
}
