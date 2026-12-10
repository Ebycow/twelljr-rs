//! TWellJR — タイプウェル国語Ｒ (ver2.2.3) の移植 (Tauri 版)。
//! 判定・記録・集計は twelljr-core、画面は ui/ (HTML/CSS) にある。ここは両者のつなぎ。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod menu;
mod screens;

use twelljr_app::menu as menu_def;
use twelljr_app::state::{Core, Effect, KeyReply, MainView, Press};
use twelljr_app::views;
use twelljr_app::win::Win;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, RunEvent, State, WebviewUrl, WebviewWindowBuilder, WindowEvent};

/// メイン画面のクライアントの大きさ (twips 9840×5430 / 15)
const MAIN_W: f64 = 9840.0 / 15.0;
const MAIN_H: f64 = 5430.0 / 15.0;
/// コンパクトモード (twips 5400×1065)
const COMPACT_W: f64 = 5400.0 / 15.0;
const COMPACT_H: f64 = 1065.0 / 15.0;
/// Linux (GTK) はメニューバーが窓の中に入るので、その分だけ窓を高くする
#[cfg(target_os = "linux")]
const MENU_H: f64 = 26.0;
#[cfg(not(target_os = "linux"))]
const MENU_H: f64 = 0.0;

pub struct Shared {
    core: Mutex<Core>,
    /// 今出しているメニューバーの中身
    menu: Mutex<Option<Vec<menu_def::Item>>>,
    /// 今の窓の大きさを決めたときの (拡大率, コンパクトモード)
    applied: Mutex<Option<(f32, bool)>>,
    /// 指定した大きさと、実際に WebView に見えている大きさの差 (論理 px)。
    /// macOS の新しい版ではタイトルバーまで「内側」に数えられ、そのぶん画面が狭くなるので、画面側で測って足す
    extra: Mutex<(f64, f64)>,
    /// 別窓へ最後に送った中身 (窓のラベル → JSON)。変わったときだけ送る
    sent: Mutex<HashMap<String, String>>,
    /// メインの窓の大きさを変えた回数。変え終わったか (止まってから次の変更がないか) を見る
    resize_gen: AtomicU64,
}

/// 拡大率の範囲 (メニューの「最小」93% より少し下まで)
const MIN_ZOOM: f64 = 0.9;
const MAX_ZOOM: f64 = 3.0;

/// メイン画面の拡大前の大きさ (メニューバーを除く)
fn base_size(compact: bool) -> (f64, f64) {
    if compact { (COMPACT_W, COMPACT_H) } else { (MAIN_W, MAIN_H) }
}

/// 状態を変えたあと: メニューバー・タイトル・窓の大きさ・別窓を合わせる
fn sync(app: &AppHandle, sh: &Shared, c: &mut Core) {
    menu::install(app, c, &mut sh.menu.lock().unwrap());
    let Some(w) = app.get_webview_window("main") else { return };
    let _ = w.set_title(&c.title());
    let z = c.settings.zoom.clamp(MIN_ZOOM as f32, MAX_ZOOM as f32);
    let key = (z, c.settings.compact);
    let mut applied = sh.applied.lock().unwrap();
    if *applied != Some(key) {
        let zoom_changed = applied.is_none_or(|(old, _)| old != z);
        *applied = Some(key);
        let (bw, bh) = base_size(c.settings.compact);
        let menu_h = if c.settings.compact { 0.0 } else { MENU_H };
        let _ = w.set_zoom(z as f64);
        let (ew, eh) = *sh.extra.lock().unwrap();
        let _ = w.set_min_size(Some(LogicalSize::new(bw * MIN_ZOOM + ew, bh * MIN_ZOOM + menu_h + eh)));
        let _ = w.set_size(LogicalSize::new(bw * z as f64 + ew, bh * z as f64 + menu_h + eh));
        // 開いている別窓も同じ拡大率にする
        if zoom_changed {
            for sw in Win::ALL {
                if let Some(win) = app.get_webview_window(sw.label()) {
                    let (bw, bh) = sw.size();
                    let _ = win.set_zoom(z as f64);
                    let _ = win.set_size(LogicalSize::new(bw * z as f64 + ew, bh * z as f64 + eh));
                }
            }
        }
    }
    drop(applied);
    push_screens(app, sh, c);
    // キーのガイドは設定に合わせて出す・閉じる
    let shown = app.get_webview_window(Win::KeyGuide.label()).is_some();
    if c.settings.key_guide && !shown {
        screens::open(app, Win::KeyGuide, *sh.extra.lock().unwrap(), z as f64);
    } else if !c.settings.key_guide && shown {
        screens::close(app, Win::KeyGuide);
    }
}

/// 開いている別窓の中身を作り、前に送ったものと違えば送る ("screen" イベント)
fn push_screens(app: &AppHandle, sh: &Shared, c: &mut Core) {
    for w in Win::ALL {
        let Some(win) = app.get_webview_window(w.label()) else { continue };
        let Some(v) = views::screen(c, w) else { continue };
        let text = v.to_string();
        {
            let mut sent = sh.sent.lock().unwrap();
            if sent.get(w.label()) == Some(&text) {
                continue;
            }
            sent.insert(w.label().to_string(), text);
        }
        retitle(&win, &v);
        let _ = app.emit_to(w.label(), "screen", v);
    }
}

/// 中身でタイトルが変わる窓 (記録詳細の「前回の記録詳細 〔 … 〕」など)
fn retitle(win: &tauri::WebviewWindow, v: &serde_json::Value) {
    if let Some(t) = v["body"]["title"].as_str() {
        let _ = win.set_title(t);
    }
}

/// 状態を変え、そのあとのこと (窓を開くなど) をして、メイン画面の新しい中身を返す
fn run(app: &AppHandle, sh: &Shared, f: impl FnOnce(&mut Core) -> Effect) -> MainView {
    let eff = f(&mut sh.core.lock().unwrap());
    apply(app, sh, eff);
    let mut c = sh.core.lock().unwrap();
    sync(app, sh, &mut c);
    c.view()
}

/// 別窓から状態を変えたとき: メイン画面にも新しい中身を送る
fn run_emit(app: &AppHandle, sh: &Shared, f: impl FnOnce(&mut Core) -> Effect) {
    let view = run(app, sh, f);
    let _ = app.emit_to("main", "view", view);
}

fn apply(app: &AppHandle, sh: &Shared, eff: Effect) {
    match eff {
        Effect::None => {}
        Effect::Open(w) => {
            if w.modal() {
                sh.core.lock().unwrap().window_opened(w);
            }
            let z = sh.core.lock().unwrap().settings.zoom.clamp(MIN_ZOOM as f32, MAX_ZOOM as f32) as f64;
            screens::open(app, w, *sh.extra.lock().unwrap(), z);
        }
        Effect::Close(w) => screens::close(app, w),
        Effect::Replace(from, to) => {
            apply(app, sh, Effect::Open(to));
            screens::close(app, from);
        }
        Effect::ContextMenu => {
            // F11 なら流れる文字の枠のあたり (元は通常モードは Label1(0)、コンパクトモードは Picture1 の左上)
            let compact = sh.core.lock().unwrap().settings.compact;
            let at = if compact { (6.0, 6.0) } else { (MAIN_W * 0.2, MAIN_H / 2.0) };
            popup(app, sh, at);
        }
        Effect::Quit => quit(app),
    }
}

/// メインの窓の大きさを利用者が変えたとき。変えている間は窓に収まる拡大率で描き、変え終わったら (0.3 秒止まったら)
/// 大きく変えた向き (幅か高さ) に合わせて拡大率を決め、窓を画面の縦横比に直す
fn main_resized(app: &AppHandle, sh: &Shared) {
    let Some(w) = app.get_webview_window("main") else { return };
    let (Ok(size), Ok(sf)) = (w.inner_size(), w.scale_factor()) else { return };
    let s = size.to_logical::<f64>(sf);
    let (zw, zh, z0) = {
        let c = sh.core.lock().unwrap();
        let (bw, bh) = base_size(c.settings.compact);
        let menu_h = if c.settings.compact { 0.0 } else { MENU_H };
        let (ew, eh) = *sh.extra.lock().unwrap();
        ((s.width - ew) / bw, (s.height - menu_h - eh) / bh, c.settings.zoom.clamp(MIN_ZOOM as f32, MAX_ZOOM as f32) as f64)
    };
    // 決めた大きさのまま (こちらで set_size したときも来る)
    if (zw - z0).abs() < 0.005 && (zh - z0).abs() < 0.005 {
        return;
    }
    let _ = w.set_zoom(zw.min(zh).clamp(MIN_ZOOM, MAX_ZOOM));
    let seq = sh.resize_gen.fetch_add(1, Ordering::Relaxed) + 1;
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        let a = app.clone();
        let _ = app.run_on_main_thread(move || {
            let Some(sh) = a.try_state::<Shared>() else { return };
            if sh.resize_gen.load(Ordering::Relaxed) != seq {
                return;
            }
            let mut z = if (zw - z0).abs() >= (zh - z0).abs() { zw } else { zh };
            // 画面 (モニター) からはみ出さない大きさまで
            let mut c = sh.core.lock().unwrap();
            if let Some(m) = a.get_webview_window("main").and_then(|w| w.current_monitor().ok().flatten()) {
                let ms = m.size().to_logical::<f64>(m.scale_factor());
                let (bw, bh) = base_size(c.settings.compact);
                let menu_h = if c.settings.compact { 0.0 } else { MENU_H };
                let (ew, eh) = *sh.extra.lock().unwrap();
                z = z.min((ms.width - ew) / bw).min((ms.height - menu_h - eh - 40.0) / bh);
            }
            c.settings.zoom = z.clamp(MIN_ZOOM, MAX_ZOOM) as f32;
            *sh.applied.lock().unwrap() = None;
            sync(&a, &sh, &mut c);
            let _ = a.emit_to("main", "view", c.view());
        });
    });
}

/// 右クリックメニューを出す。メニューを出している間は状態の鍵を持たない (選んだ項目は on_menu_event に来る)
fn popup(app: &AppHandle, sh: &Shared, (x, y): (f64, f64)) {
    let items = {
        let c = sh.core.lock().unwrap();
        menu_def::context(&c)
    };
    let (Some(items), Some(w)) = (items, app.get_webview_window("main")) else { return };
    let z = sh.core.lock().unwrap().settings.zoom.clamp(MIN_ZOOM as f32, MAX_ZOOM as f32) as f64;
    if let Ok(m) = menu::build(app, &items) {
        let _ = w.popup_menu_at(&m, LogicalPosition::new(x * z, y * z));
    }
}

/// 終了 (frmMain.Form_Unload): 計測中なら中断として数え、記録と設定を書いてから終わる
fn quit(app: &AppHandle) {
    shut_down(app);
    app.exit(0);
}

fn shut_down(app: &AppHandle) {
    let Some(sh) = app.try_state::<Shared>() else { return };
    // 前回の位置に出すため、拡大率 1 の論理座標で覚える
    let pos = app.get_webview_window("main").and_then(|w| {
        let sf = w.scale_factor().ok()?;
        let p = w.outer_position().ok()?;
        Some([(p.x as f64 / sf) as f32, (p.y as f64 / sf) as f32])
    });
    sh.core.lock().unwrap().shut_down(pos);
}

type S<'a> = State<'a, Shared>;

#[tauri::command]
fn main_view(sh: S) -> MainView {
    sh.core.lock().unwrap().view()
}

/// READY ボタン
#[tauri::command]
fn start(app: AppHandle, sh: S) -> MainView {
    run(&app, &sh, |c| {
        c.start();
        Effect::None
    })
}

/// カウントダウンが終わった
#[tauri::command]
fn go(app: AppHandle, sh: S) -> MainView {
    run(&app, &sh, |c| {
        c.go();
        Effect::None
    })
}

/// 1 打鍵。ch = None は BackSpace。ms は GO からのミリ秒 (KeyboardEvent.timeStamp から測る)
#[tauri::command]
fn key(app: AppHandle, sh: S, ch: Option<char>, ms: f64) -> KeyReply {
    let press = sh.core.lock().unwrap().press(ch, ms);
    match press {
        Press::Ended => KeyReply { now: None, view: Some(run(&app, &sh, |_| Effect::None)) },
        Press::Continue(now) => {
            if let Some(n) = &now {
                let _ = app.emit_to(Win::KeyGuide.label(), "trial-now", n);
            }
            KeyReply { now, view: None }
        }
    }
}

/// 計測中の時計 (400 秒を超えたら中断)。中断したら画面の全部を返す
#[tauri::command]
fn tick(app: AppHandle, sh: S, ms: f64) -> Option<MainView> {
    let ended = sh.core.lock().unwrap().tick(ms);
    ended.then(|| run(&app, &sh, |_| Effect::None))
}

/// 打鍵以外のキー。key は KeyboardEvent.key (英字は小文字)
#[tauri::command]
fn hotkey(app: AppHandle, sh: S, key: String, ctrl: bool, shift: bool, repeat: bool) -> MainView {
    run(&app, &sh, |c| c.hotkey(&key, ctrl, shift, repeat))
}

#[tauri::command]
fn close_message(app: AppHandle, sh: S) -> MainView {
    run(&app, &sh, |c| if c.close_message() { Effect::Quit } else { Effect::None })
}

/// 順位ダイアログの OK (memo = 入力したメモ) か × (memo = None)
#[tauri::command]
fn close_rank(app: AppHandle, sh: S, memo: Option<String>) -> MainView {
    run(&app, &sh, |c| c.close_rank(memo))
}

#[tauri::command]
fn close_rank2(app: AppHandle, sh: S) -> MainView {
    run(&app, &sh, |c| {
        c.close_rank2();
        Effect::None
    })
}

/// 右クリック。x, y はメイン画面の CSS px (拡大前)
#[tauri::command]
fn context_menu(app: AppHandle, sh: S, x: f64, y: f64) {
    popup(&app, &sh, (x, y));
}

/// 画面側で測った、見えている大きさの不足 (論理 px)。窓をそのぶん大きくし、以後の窓にも足す
#[tauri::command]
fn fit_window(app: AppHandle, sh: S, window: tauri::WebviewWindow, dw: f64, dh: f64) {
    if dw.abs() < 1.0 && dh.abs() < 1.0 {
        return;
    }
    {
        let mut e = sh.extra.lock().unwrap();
        e.0 += dw;
        e.1 += dh;
    }
    if window.label() == "main" {
        *sh.applied.lock().unwrap() = None;
        let mut c = sh.core.lock().unwrap();
        sync(&app, &sh, &mut c);
    } else if let (Ok(size), Ok(sf)) = (window.inner_size(), window.scale_factor()) {
        let s = size.to_logical::<f64>(sf);
        let _ = window.set_size(LogicalSize::new(s.width + dw, s.height + dh));
    }
}

/// 別窓の今の中身 (開いたときに 1 回。あとは "screen" イベントで届く)
#[tauri::command]
fn screen_view(sh: S, window: tauri::WebviewWindow) -> Option<serde_json::Value> {
    let w = Win::from_label(window.label())?;
    let v = views::screen(&mut sh.core.lock().unwrap(), w)?;
    sh.sent.lock().unwrap().insert(w.label().to_string(), v.to_string());
    retitle(&window, &v);
    Some(v)
}

/// 別の画面での操作 (twelljr-app views::act)。画面へ返す値を返す
#[tauri::command]
fn screen_act(app: AppHandle, sh: S, window: tauri::WebviewWindow, what: String, arg: Option<serde_json::Value>) -> serde_json::Value {
    let Some(w) = Win::from_label(window.label()) else { return serde_json::Value::Null };
    let mut out = serde_json::Value::Null;
    run_emit(&app, &sh, |c| {
        let (eff, v) = views::act(c, w, &what, &arg.unwrap_or_default());
        out = v;
        eff
    });
    out
}

/// 確認用 (TWELLJR_AUTOTYPE=ミリ秒): 計測中に正しいキーをその間隔で自動で打つ
#[tauri::command]
fn autotype_ms() -> Option<f64> {
    std::env::var("TWELLJR_AUTOTYPE").ok().and_then(|v| v.parse().ok())
}

/// 「すでに起動しています。」の OK
#[tauri::command]
fn exit_app(app: AppHandle) {
    app.exit(0);
}

fn main() {
    let dir = twelljr_core::paths::data_dir();
    let lock = twelljr_core::paths::single_instance(&dir);
    let app = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            main_view,
            start,
            go,
            key,
            tick,
            hotkey,
            close_message,
            close_rank,
            close_rank2,
            context_menu,
            fit_window,
            screen_view,
            screen_act,
            autotype_ms,
            exit_app
        ])
        .setup(move |app| {
            if lock.is_none() {
                // 同じデータフォルダを使う TWellJR がもう動いている (frmMain.Form_Load: MsgBox のあと End)
                WebviewWindowBuilder::new(app, "already", WebviewUrl::App("index.html".into()))
                    .title("タイプウェル国語Ｒ")
                    .inner_size(260.0, 90.0)
                    .resizable(false)
                    .maximizable(false)
                    .minimizable(false)
                    .center()
                    .build()?;
                return Ok(());
            }
            let core = Core::new(dir.clone());
            let compact = core.settings.compact;
            let z = core.settings.zoom.clamp(MIN_ZOOM as f32, MAX_ZOOM as f32) as f64;
            let (bw, bh) = if compact { (COMPACT_W, COMPACT_H) } else { (MAIN_W, MAIN_H + MENU_H) };
            let mut b = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title(core.title())
                .inner_size(bw * z, bh * z)
                .resizable(true)
                .maximizable(false);
            b = match core.settings.window_pos {
                Some([x, y]) if x.is_finite() && y.is_finite() => b.position(x as f64, y as f64),
                _ => b.center(),
            };
            app.manage(Shared { core: Mutex::new(core), menu: Mutex::new(None),
                applied: Mutex::new(None),
                extra: Mutex::new((0.0, 0.0)),
                sent: Mutex::new(HashMap::new()),
                resize_gen: AtomicU64::new(0),
            });
            b.build()?;
            let sh = app.state::<Shared>();
            let first_run = {
                let mut c = sh.core.lock().unwrap();
                sync(app.handle(), &sh, &mut c);
                c.first_run
            };
            // 初回起動 (原版は ComJR.twl がなく m528 = 0) ならローマ字表示設定を開く
            if first_run {
                apply(app.handle(), &sh, Effect::Open(Win::Romaji));
            }
            // コマンドラインのファイル (外部リプレイ。原版は実行ファイルへのドロップでも同じ)
            let files: Vec<std::path::PathBuf> = std::env::args_os().skip(1).map(std::path::PathBuf::from).collect();
            if !files.is_empty() {
                run(app.handle(), &sh, |c| c.open_files(&files, true));
            }
            Ok(())
        })
        .on_menu_event(|app, ev| {
            let Some(sh) = app.try_state::<Shared>() else { return };
            let view = run(app, &sh, |c| menu_def::run(c, ev.id().as_ref()));
            let _ = app.emit_to("main", "view", view);
        })
        .on_window_event(|win, ev| {
            let app = win.app_handle();
            match (win.label(), ev) {
                ("main", WindowEvent::CloseRequested { api, .. }) => {
                    api.prevent_close();
                    quit(app);
                }
                ("main", WindowEvent::Resized(_)) => {
                    let Some(sh) = app.try_state::<Shared>() else { return };
                    main_resized(app, &sh);
                }
                // 外部リプレイファイルのドロップ
                ("main", WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. })) => {
                    let Some(sh) = app.try_state::<Shared>() else { return };
                    run_emit(app, &sh, |c| c.open_files(paths, false));
                }
                (label, WindowEvent::Destroyed) => {
                    let (Some(w), Some(sh)) = (Win::from_label(label), app.try_state::<Shared>()) else { return };
                    sh.sent.lock().unwrap().remove(label);
                    run_emit(app, &sh, |c| {
                        // キーのガイドを × で閉じたら設定も閉じたことにする
                        if w == Win::KeyGuide && c.settings.key_guide {
                            c.settings.key_guide = false;
                            c.save_settings();
                        }
                        c.window_closed(w)
                    });
                }
                _ => {}
            }
        })
        .build(tauri::generate_context!())
        .expect("Tauri の初期化に失敗しました");
    app.run(|app, ev| {
        if let RunEvent::ExitRequested { .. } = ev {
            shut_down(app);
        }
    });
}
