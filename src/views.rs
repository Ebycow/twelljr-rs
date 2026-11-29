//! メニューと各種ウィンドウ (TOP15・記録詳細・総合成績・練習実績・日別練習履歴・
//! 月別起動履歴・苦手語句・カナ別成績・設定)。

use crate::app::{App, BLUE, GRAY, Phase, RED};
use crate::engine::LEN;
use crate::records::{MissFilter, TrialRecord};
use crate::stats;
use crate::words::Mode;
use chrono::{Datelike, NaiveDate};
use eframe::egui::{self, Align2, Color32, FontId, RichText, Sense, Vec2};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct ViewState {
    pub top: crate::ranking::State,
    pub sougou: crate::sougou::State,
    pub daily_mode: Option<Mode>,
    pub history_day: Option<NaiveDate>,
    pub history_sort: u8,
    pub history_mode: Option<Mode>,
    pub kana_mode: Option<Mode>,
    pub detail: crate::detail::State,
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
                if ui.button(check(app.mode == *m && app.weak_pool.is_none(), &format!("{label}({})    Ctrl+F{}", i + 1, i + 1))).clicked() {
                    app.set_mode(*m);
                    ui.close();
                }
            }
            ui.separator();
            if ui.add_enabled(!busy, egui::Button::new(check(app.weak_pool.is_some(), "苦手語句練習(N)...   Ctrl+N"))).clicked() {
                app.windows.weak = true;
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
                let mut level_item = |ui: &mut egui::Ui, name: &str| {
                    let t = Target::Level(name.to_string());
                    let on = cur_target == t;
                    if ui.button(check(on, &format!("レベル - {name}"))).clicked() {
                        app.settings.set_target(app.mode, t);
                        app.reset_screen();
                        app.save_settings();
                        ui.close();
                    }
                };
                // 元のメニューは S の中に X、X の中に Z が入れ子になっている
                menu(ui, "    レベル - S", |ui| {
                    menu(ui, "    レベル - X", |ui| {
                        menu(ui, "    レベル - Z", |ui| {
                            for n in ["ZS", "ZA", "ZB", "ZC", "ZD", "ZE", "ZF", "ZG", "ZH", "ZI", "ZJ"] {
                                level_item(ui, n);
                            }
                        });
                        ui.separator();
                        for n in ["XX", "XS", "XA", "XB", "XC", "XD", "XE", "XF", "XG", "XH", "XI", "XJ"] {
                            level_item(ui, n);
                        }
                    });
                    ui.separator();
                    for n in ["SS", "SA", "SB", "SC", "SD", "SE", "SF", "SG", "SH", "SI", "SJ"] {
                        level_item(ui, n);
                    }
                });
                ui.separator();
                for n in ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J"] {
                    level_item(ui, n);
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
                if ui.add_enabled(has_any, egui::Button::new("トップ15(T)...             F5")).clicked() {
                    app.open_top15(false);
                    ui.close();
                }
                if ui.add_enabled(has_any, egui::Button::new("トップ99(Q)              Ctrl+F5")).clicked() {
                    app.export_top99();
                    ui.close();
                }
                if ui.add_enabled(has_any, egui::Button::new("カナ別成績(K)")).clicked() {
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
                for (flag, label) in [
                    (&mut app.windows.daily, "練習実績(R)                  F7"),
                    (&mut app.windows.history, "日別練習履歴(D)      Ctrl+F7"),
                    (&mut app.windows.sessions, "月別起動履歴(M)     Shift+F7"),
                ] {
                    if ui.button(label).clicked() {
                        *flag = true;
                        ui.close();
                    }
                }
            });
            menu(ui, "オプション(O)", |ui| {
                let s = &mut app.settings;
                let mut changed = false;
                if ui.button(if s.key_guide { "キーのガイドを閉じる(G)" } else { "キーのガイドを表示(G)" }).clicked() {
                    s.key_guide = !s.key_guide;
                    changed = true;
                    ui.close();
                }
                menu(ui, "    キーのガイド設定", |ui| {
                    for (v, l) in [(false, "全部の文字をガイドする"), (true, "ミスした文字だけガイドする")] {
                        if ui.button(check(s.key_guide_miss_only == v, l)).clicked() {
                            s.key_guide_miss_only = v;
                            changed = true;
                            ui.close();
                        }
                    }
                });
                ui.separator();
                menu(ui, "文字・画面サイズ設定(S)", |ui| {
                    for (z, l) in [(1.0, "通常 (100%)"), (1.25, "125%"), (1.5, "150%"), (2.0, "200%")] {
                        if ui.button(check((s.zoom - z).abs() < 1e-3, l)).clicked() {
                            s.zoom = z;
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
                menu(ui, "Esc等履歴設定(E)", |ui| {
                    for (v, l) in [(true, "中断した記録も保存する(Y)"), (false, "中断した記録は保存しない(N)")] {
                        if ui.button(check(s.save_aborted == v, l)).clicked() {
                            s.save_aborted = v;
                            changed = true;
                            ui.close();
                        }
                    }
                });
                menu(ui, "TOP99出力設定(Q)", |ui| {
                    for (v, l) in [(false, "常に上書き保存する"), (true, "日付単位で保存する")] {
                        if ui.button(check(s.top99_by_date == v, l)).clicked() {
                            s.top99_by_date = v;
                            changed = true;
                            ui.close();
                        }
                    }
                });
                ui.separator();
                if ui.button("ローマ字表示設定(R)...").clicked() {
                    app.windows.settings = true;
                    ui.close();
                }
                if ui.button("苦手語句設定(N)...").clicked() {
                    app.windows.weak = true;
                    ui.close();
                }
                if ui.button("ミス制限設定(U)...").clicked() {
                    app.windows.settings = true;
                    ui.close();
                }
                if changed {
                    app.save_settings();
                }
            });
            menu(ui, "ヘルプ(H)", |ui| {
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
        let next = if need_bs {
            None
        } else if app.settings.key_guide_miss_only {
            running.filter(|t| t.cur_missed).and_then(|t| t.next_char())
        } else {
            running.and_then(|t| t.next_char())
        };
        let mut open = true;
        egui::Window::new("キーのガイド").open(&mut open).resizable(false).show(ctx, |ui| key_guide(ui, next, need_bs));
        if !open {
            app.settings.key_guide = false;
            app.save_settings();
        }
    }
    crate::ranking::show(app, ctx);
    crate::detail::show(app, ctx);
    crate::sougou::show(app, ctx);
    daily(app, ctx);
    history(app, ctx);
    sessions(app, ctx);
    weak(app, ctx);
    kana(app, ctx);
    settings(app, ctx);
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

fn mode_tabs(ui: &mut egui::Ui, sel: &mut Mode) {
    ui.horizontal(|ui| {
        for m in Mode::ALL {
            ui.selectable_value(sel, m, m.name());
        }
    });
}

fn daily(app: &mut App, ctx: &egui::Context) {
    if !app.windows.daily {
        app.view.daily_mode = None;
        return;
    }
    let mut open = app.windows.daily;
    let mut mode = app.view.daily_mode.unwrap_or(app.mode);
    egui::Window::new("練習実績").open(&mut open).default_height(500.0).show(ctx, |ui| {
        mode_tabs(ui, &mut mode);
        ui.separator();
        let days = app.store.daily(mode);
        let best = app.store.best(mode, MissFilter::All);
        egui::ScrollArea::vertical().max_height(480.0).show(ui, |ui| {
            egui::Grid::new("daily").striped(true).show(ui, |ui| {
                for h in ["日付", "最高タイム", "レベル", "練習回数"] {
                    ui.label(RichText::new(h).strong());
                }
                ui.end_row();
                for (d, b, n, rec) in days.iter().rev().take(360) {
                    let color = match (rec, b, best) {
                        (true, Some(t), Some(bt)) if stats::ms(*t) == stats::ms(bt) => RED,
                        (true, _, _) => BLUE,
                        _ => Color32::BLACK,
                    };
                    ui.label(RichText::new(d.format("%Y/%m/%d").to_string()).color(color));
                    ui.label(RichText::new(b.map(|t| format!("{:.3}", stats::round_ms(t))).unwrap_or("-".into())).color(color).monospace());
                    ui.label(RichText::new(b.map(|t| stats::level(stats::round_ms(t))).unwrap_or("")).color(color));
                    ui.label(format!("{}", n));
                    ui.end_row();
                }
            });
        });
        ui.label(RichText::new("赤: 現在の最高記録を出した日 / 青: 自己記録を更新した日").size(11.0).color(GRAY));
    });
    app.windows.daily = open;
    app.view.daily_mode = if open { Some(mode) } else { None };
}

fn history(app: &mut App, ctx: &egui::Context) {
    if !app.windows.history {
        app.view.history_day = None;
        return;
    }
    let mut open = app.windows.history;
    let mut days: Vec<NaiveDate> = Mode::ALL
        .iter()
        .flat_map(|m| app.store.modes[m].trials.iter().map(|t| t.date.date()))
        .collect();
    days.sort();
    days.dedup();
    let mut day = app.view.history_day.or(days.last().copied());
    let mut sort = app.view.history_sort;
    let mut mode = app.view.history_mode;
    egui::Window::new("日別練習履歴").open(&mut open).default_width(700.0).show(ctx, |ui| {
        if days.is_empty() {
            ui.label("記録がありません。");
            return;
        }
        ui.horizontal(|ui| {
            let i = day.and_then(|d| days.iter().position(|x| *x == d)).unwrap_or(days.len() - 1);
            if ui.add_enabled(i > 0, egui::Button::new("◀")).clicked() {
                day = Some(days[i - 1]);
            }
            ui.label(RichText::new(day.unwrap().format("%Y/%m/%d").to_string()).strong());
            if ui.add_enabled(i + 1 < days.len(), egui::Button::new("▶")).clicked() {
                day = Some(days[i + 1]);
            }
            ui.separator();
            ui.selectable_value(&mut mode, None, "全モード");
            for m in Mode::ALL {
                ui.selectable_value(&mut mode, Some(m), m.short());
            }
            ui.separator();
            ui.selectable_value(&mut sort, 0, "時刻昇順");
            ui.selectable_value(&mut sort, 1, "時刻降順");
            ui.selectable_value(&mut sort, 2, "タイム順");
        });
        let d = day.unwrap();
        let mut rows: Vec<&TrialRecord> = Mode::ALL
            .iter()
            .filter(|m| mode.is_none_or(|x| x == **m))
            .flat_map(|m| app.store.modes[m].trials.iter())
            .filter(|t| t.date.date() == d)
            .collect();
        match sort {
            0 => rows.sort_by_key(|r| r.date),
            1 => rows.sort_by_key(|r| std::cmp::Reverse(r.date)),
            _ => rows.sort_by(|a, b| a.time.unwrap_or(f64::MAX).partial_cmp(&b.time.unwrap_or(f64::MAX)).unwrap()),
        }
        egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
            egui::Grid::new("hist").striped(true).show(ui, |ui| {
                for h in ["時刻", "モード", "タイム", "Lv", "ミス", "Top", "Worst", "Stable"] {
                    ui.label(RichText::new(h).strong());
                }
                ui.end_row();
                for r in rows {
                    ui.label(r.date.format("%H:%M:%S").to_string());
                    ui.label(r.mode.short());
                    match r.time {
                        Some(t) => {
                            ui.label(RichText::new(format!("{:.3}", t)).monospace());
                            ui.label(stats::level(t));
                        }
                        None => {
                            ui.label("中断");
                            ui.label("");
                        }
                    }
                    ui.label(format!("{}", r.misses));
                    match r.speeds() {
                        Some((a, b)) => {
                            ui.label(format!("{:.0}", a));
                            ui.label(format!("{:.0}", b));
                        }
                        None => {
                            ui.label("");
                            ui.label("");
                        }
                    }
                    ui.label(if r.laps.len() == 8 { format!("{:.1}", stats::stability(&r.laps)) } else { String::new() });
                    ui.end_row();
                }
            });
        });
        if ui.button("CSV に書き出す").clicked() {
            let res = export_csv(app, d);
            app.view.info = Some(match res {
                Ok(p) => format!("出力しました: {}", p.display()),
                Err(e) => format!("出力に失敗しました: {e}"),
            });
        }
    });
    app.windows.history = open;
    app.view.history_day = if open { day } else { None };
    app.view.history_sort = sort;
    app.view.history_mode = mode;
}

fn export_csv(app: &App, d: NaiveDate) -> std::io::Result<std::path::PathBuf> {
    let dir = app.store.dir().join("JR全履歴");
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(format!("{}.txt", d.format("%y%m%d")));
    let mut s = String::from("time,mode,total,miss,lap1,lap2,lap3,lap4,lap5,lap6,lap7,lap8\r\n");
    for m in Mode::ALL {
        for r in app.store.modes[&m].trials.iter().filter(|t| t.date.date() == d) {
            s += &format!(
                "{},{},{},{},{}\r\n",
                r.date.format("%H:%M:%S"),
                m.short(),
                r.time.map(|t| format!("{:.3}", t)).unwrap_or("-".into()),
                r.misses,
                r.laps.iter().map(|l| format!("{:.3}", l)).collect::<Vec<_>>().join(",")
            );
        }
    }
    std::fs::write(&path, s)?;
    Ok(path)
}

fn sessions(app: &mut App, ctx: &egui::Context) {
    let mut open = app.windows.sessions;
    egui::Window::new("月別起動履歴").open(&mut open).show(ctx, |ui| {
        let mut all = app.store.sessions.clone();
        let mut cur = app.store.current_session.clone();
        cur.end = chrono::Local::now().naive_local();
        all.push(cur);
        let mut months: BTreeMap<(i32, u32), Vec<&crate::records::Session>> = BTreeMap::new();
        for s in &all {
            months.entry((s.start.year(), s.start.month())).or_default().push(s);
        }
        egui::ScrollArea::vertical().max_height(480.0).show(ui, |ui| {
            for ((y, m), list) in months.iter().rev() {
                let total: i64 = list.iter().map(|s| (s.end - s.start).num_seconds()).sum();
                let completed: u32 = list.iter().map(|s| s.completed).sum();
                egui::CollapsingHeader::new(format!(
                    "{y}年{m}月   起動 {} 回  使用 {}時間{}分  打ち切り {} 回",
                    list.len(),
                    total / 3600,
                    total / 60 % 60,
                    completed
                ))
                .show(ui, |ui| {
                    egui::Grid::new(format!("s{y}{m}")).striped(true).show(ui, |ui| {
                        for h in ["起動", "終了", "使用時間", "打ち切り", "中断"] {
                            ui.label(RichText::new(h).strong());
                        }
                        ui.end_row();
                        for s in list {
                            let d = (s.end - s.start).num_seconds();
                            ui.label(s.start.format("%m/%d %H:%M").to_string());
                            ui.label(s.end.format("%H:%M").to_string());
                            ui.label(format!("{}:{:02}:{:02}", d / 3600, d / 60 % 60, d % 60));
                            ui.label(format!("{}", s.completed));
                            ui.label(format!("{}", s.trials.saturating_sub(s.completed)));
                            ui.end_row();
                        }
                    });
                });
            }
        });
    });
    app.windows.sessions = open;
}

fn weak(app: &mut App, ctx: &egui::Context) {
    let mut open = app.windows.weak;
    let mut start = false;
    let mode = app.mode;
    egui::Window::new("苦手語句").open(&mut open).default_width(420.0).show(ctx, |ui| {
        ui.label(RichText::new(mode.name()).strong());
        ui.horizontal(|ui| {
            ui.label("平均の");
            if ui.add(egui::DragValue::new(&mut app.settings.weak_ratio).range(1.0..=3.0).speed(0.05)).changed() {
                app.save_settings();
            }
            ui.label("倍より遅い、または最近10回で");
            if ui.add(egui::DragValue::new(&mut app.settings.weak_miss).range(1..=10)).changed() {
                app.save_settings();
            }
            ui.label("回以上ミス");
        });
        let list = app.store.weak_words(mode, app.settings.weak_ratio, app.settings.weak_miss);
        ui.label(format!("苦手語句 {} 語", list.len()));
        egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
            egui::Grid::new("weak").striped(true).show(ui, |ui| {
                for h in ["語句", "ローマ字", "秒/打", "ミス", "回数"] {
                    ui.label(RichText::new(h).strong());
                }
                ui.end_row();
                let words = app.db.words(mode);
                for (w, avg, miss, n) in &list {
                    ui.label(&words[*w].display);
                    ui.label(RichText::new(words[*w].romaji_for(app.settings.romaji.cha)).monospace());
                    ui.label(format!("{:.3}", avg));
                    ui.label(RichText::new(format!("{miss}")).color(if *miss > 0 { RED } else { Color32::BLACK }));
                    ui.label(format!("{n}"));
                    ui.end_row();
                }
            });
        });
        ui.separator();
        ui.horizontal(|ui| {
            if ui.add_enabled(list.len() >= 2, egui::Button::new("苦手語句だけで練習する")).clicked() {
                app.weak_pool = Some(list.iter().map(|x| x.0).collect());
                start = true;
            }
            if app.weak_pool.is_some() && ui.button("通常練習に戻る").clicked() {
                app.weak_pool = None;
                start = true;
            }
        });
        ui.label(RichText::new("苦手語句練習の記録も通常の記録として保存されます。最近10回の平均で判定し、克服すると一覧から消えます。").size(11.0).color(GRAY));
    });
    app.windows.weak = open && !start;
    if start {
        app.phase = Phase::Idle;
        app.trial = None;
    }
}

/// カナ別成績の集計: 新しい打鍵から順に母音別 (最近200)・行別 (最近100)・カナ別 (最近50) を集める
fn collect_kana_stats<'a>(
    trials: impl Iterator<Item = &'a TrialRecord>,
) -> (BTreeMap<char, Vec<f64>>, BTreeMap<String, Vec<f64>>, BTreeMap<String, Vec<f64>>) {
    let mut vowel: BTreeMap<char, Vec<f64>> = BTreeMap::new();
    let mut row: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    let mut by_syl: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for r in trials {
        let text: Vec<char> = r.text.chars().collect();
        let d = r.durations();
        for (s, a, b) in syllables(&text).into_iter().rev() {
            let t: f64 = d[a..b.min(d.len())].iter().sum::<f64>() / (b - a) as f64;
            let last = s.chars().last().unwrap();
            if "aiueo".contains(last) {
                let vv = vowel.entry(last).or_default();
                if vv.len() < 200 {
                    vv.push(t);
                }
                let cons: String = s.chars().take_while(|c| !"aiueo".contains(*c)).collect();
                let rv = row.entry(if cons.is_empty() { "あ".into() } else { cons }).or_default();
                if rv.len() < 100 {
                    rv.push(t);
                }
            }
            let sv = by_syl.entry(s).or_default();
            if sv.len() < 50 {
                sv.push(t);
            }
        }
    }
    (vowel, row, by_syl)
}

/// カナ別成績: 出題ローマ字を音節に分け、母音別 (最近200)・行別 (最近100)・カナ別 (最近50) の平均 秒/打
fn kana(app: &mut App, ctx: &egui::Context) {
    if !app.windows.kana {
        app.view.kana_mode = None;
        return;
    }
    let mut open = app.windows.kana;
    let mut mode = app.view.kana_mode.unwrap_or(app.mode);
    egui::Window::new("カナ別成績").open(&mut open).default_width(640.0).show(ctx, |ui| {
        mode_tabs(ui, &mut mode);
        ui.separator();
        let (vowel, row, by_syl) = collect_kana_stats(app.store.completed(mode).rev());
        let avg = |v: &[f64]| -> (f64, usize) { (v.iter().sum::<f64>() / v.len() as f64, v.len()) };
        let bar = |ui: &mut egui::Ui, label: &str, val: f64, n: usize, maxv: f64| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{:<5}", label)).monospace());
                ui.label(RichText::new(format!("{:.3}", val)).monospace());
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(200.0, 10.0), Sense::hover());
                ui.painter().rect_filled(
                    egui::Rect::from_min_size(rect.min, Vec2::new(200.0 * (val / maxv) as f32, 10.0)),
                    0.0,
                    BLUE,
                );
                resp.on_hover_text(format!("サンプル数 {n}"));
            });
        };
        if by_syl.is_empty() {
            ui.label("記録がありません。");
            return;
        }
        ui.columns(3, |cols| {
            cols[0].label(RichText::new("母音別 (最近200)").strong());
            let vs: Vec<_> = vowel.iter().map(|(k, v)| (k.to_string(), avg(v))).collect();
            let m = vs.iter().map(|x| x.1.0).fold(0.0, f64::max);
            for (k, (a, n)) in vs {
                bar(&mut cols[0], &k, a, n, m);
            }
            cols[1].label(RichText::new("行別 (最近100)").strong());
            let rs: Vec<_> = row.iter().map(|(k, v)| (k.clone(), avg(v))).collect();
            let m = rs.iter().map(|x| x.1.0).fold(0.0, f64::max);
            egui::ScrollArea::vertical().id_salt("row").max_height(380.0).show(&mut cols[1], |ui| {
                for (k, (a, n)) in rs {
                    bar(ui, &k, a, n, m);
                }
            });
            cols[2].label(RichText::new("カナ別 (最近50)").strong());
            let mut ks: Vec<_> = by_syl.iter().map(|(k, v)| (k.clone(), avg(v))).collect();
            ks.sort_by(|a, b| b.1.0.partial_cmp(&a.1.0).unwrap());
            let m = ks.iter().map(|x| x.1.0).fold(0.0, f64::max);
            egui::ScrollArea::vertical().id_salt("kana").max_height(380.0).show(&mut cols[2], |ui| {
                for (k, (a, n)) in ks {
                    bar(ui, &k, a, n, m);
                }
            });
        });
        ui.label(RichText::new("グラフは各欄で一番遅いタイムを 1 とした相対値です。").size(11.0).color(GRAY));
    });
    app.windows.kana = open;
    app.view.kana_mode = if open { Some(mode) } else { None };
}

/// ローマ字列を音節 (かな 1 文字相当) に分ける: (音節, 開始, 終了)
pub fn syllables(text: &[char]) -> Vec<(String, usize, usize)> {
    let vowel = |c: char| "aiueo".contains(c);
    let mut out = Vec::new();
    let mut i = 0;
    let n = text.len().min(LEN);
    while i < n {
        let c = text[i];
        if c == '_' {
            i += 1;
            continue;
        }
        if vowel(c) || c == '-' {
            out.push((c.to_string(), i, i + 1));
            i += 1;
            continue;
        }
        let next = text.get(i + 1).copied().unwrap_or('_');
        if c == 'n' && !vowel(next) && next != 'y' {
            out.push(("n".into(), i, i + 1));
            i += 1;
            continue;
        }
        if c == next && c != 'n' {
            out.push(("っ".into(), i, i + 1));
            i += 1;
            continue;
        }
        let mut j = i;
        while j < n && !vowel(text[j]) && text[j] != '_' && text[j] != '-' {
            j += 1;
        }
        if j < n && vowel(text[j]) {
            let s: String = text[i..=j].iter().collect();
            out.push((s, i, j + 1));
            i = j + 1;
        } else {
            i = j.max(i + 1);
        }
    }
    out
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

fn about(app: &mut App, ctx: &egui::Context) {
    let mut open = app.windows.about;
    egui::Window::new("このソフトについて").open(&mut open).show(ctx, |ui| {
        ui.label(RichText::new(concat!("TWellJR for Rust ver", env!("CARGO_PKG_VERSION"))).size(20.0).strong());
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
pub fn key_guide(ui: &mut egui::Ui, next: Option<char>, need_bs: bool) {
    const ROWS: [&str; 4] = ["1234567890-^", "qwertyuiop@[", "asdfghjkl;:]", "zxcvbnm,./"];
    // 指: 0=左小 1=左薬 2=左中 3=左人 4=右人 5=右中 6=右薬 7=右小
    fn finger(c: char) -> usize {
        match c {
            '1' | 'q' | 'a' | 'z' => 0,
            '2' | 'w' | 's' | 'x' => 1,
            '3' | 'e' | 'd' | 'c' => 2,
            '4' | '5' | 'r' | 't' | 'f' | 'g' | 'v' | 'b' => 3,
            '6' | '7' | 'y' | 'u' | 'h' | 'j' | 'n' | 'm' => 4,
            '8' | 'i' | 'k' | ',' => 5,
            '9' | 'o' | 'l' | '.' => 6,
            _ => 7,
        }
    }
    let colors = [
        Color32::from_rgb(255, 200, 200),
        Color32::from_rgb(255, 230, 180),
        Color32::from_rgb(255, 255, 180),
        Color32::from_rgb(200, 255, 200),
        Color32::from_rgb(190, 235, 255),
        Color32::from_rgb(210, 210, 255),
        Color32::from_rgb(240, 200, 255),
        Color32::from_rgb(230, 230, 230),
    ];
    let k = 30.0f32;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(14.5 * k, 5.0 * k), Sense::hover());
    let p = ui.painter();
    let next = next.map(|c| if c == '_' { ' ' } else { c });
    for (r, row) in ROWS.iter().enumerate() {
        for (i, c) in row.chars().enumerate() {
            let pos = rect.min + Vec2::new(r as f32 * k * 0.5 + i as f32 * k, r as f32 * k);
            let rr = egui::Rect::from_min_size(pos, Vec2::new(k - 3.0, k - 3.0));
            let hit = next == Some(c);
            p.rect_filled(rr, 3.0, if hit { RED } else { colors[finger(c)] });
            p.text(rr.center(), Align2::CENTER_CENTER, c.to_ascii_uppercase().to_string(), FontId::monospace(14.0), if hit { Color32::WHITE } else { Color32::BLACK });
        }
    }
    // BackSpace キー (右端)
    let bs = egui::Rect::from_min_size(rect.min + Vec2::new(12.0 * k, 0.0), Vec2::new(2.2 * k, k - 3.0));
    p.rect_filled(bs, 3.0, if need_bs { RED } else { colors[7] });
    p.text(bs.center(), Align2::CENTER_CENTER, "BS", FontId::monospace(13.0), if need_bs { Color32::WHITE } else { Color32::BLACK });

    let sp = egui::Rect::from_min_size(rect.min + Vec2::new(3.0 * k, 4.0 * k), Vec2::new(6.0 * k, k - 3.0));
    p.rect_filled(sp, 3.0, if next == Some(' ') { RED } else { Color32::from_gray(230) });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trial_with(text: &str, key_ms: Vec<u32>) -> TrialRecord {
        TrialRecord {
            mode: Mode::Kihon,
            date: chrono::Local::now().naive_local(),
            time: Some(10.0),
            laps: vec![1.25; 8],
            misses: 0,
            backspace: false,
            key_ms,
            words: vec![],
            miss_chars: vec![],
            replay: vec![],
            text: text.into(),
            kana: vec![],
            memo: String::new(),
            pat: String::new(),
            loss_ms: vec![],
            miss_limit: None,
            abort_secs: None,
        }
    }

    #[test]
    fn kana_stats_takes_recent_chronologically_not_alphabetically() {
        // 古い記録: 'a' を 200 回 (遅い 500ms)
        let old = trial_with(&"a".repeat(200), vec![500; 200]);
        // 新しい記録: 'ka' を 200 回 (速い 100ms/打)
        let recent = trial_with(&"ka".repeat(200), vec![100; 400]);
        let list = [old, recent];
        let (vowel, row, _) = collect_kana_stats(list.iter().rev());
        // 最近 200 件はすべて新しい記録の 'ka' (0.1s) のみになる
        assert_eq!(vowel[&'a'].len(), 200);
        assert!((vowel[&'a'].iter().sum::<f64>() / 200.0 - 0.1).abs() < 1e-9);
        assert_eq!(row["k"].len(), 100);
    }
}
