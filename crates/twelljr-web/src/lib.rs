//! TWellJR の Web 版。twelljr-app の [`Core`] を WebAssembly にして、Tauri 版 (src-tauri/src/main.rs) の
//! コマンドと同じ名前・同じ JSON を返す関数を出す。画面 (ui/src/backend/web.ts) は戻り値の JSON 文字列を読む。
//!
//! Tauri 版が窓を開く・メニューを出す・終了するところは、[`take_effects`] で画面側に渡す。
//! 記録・設定のファイルは twelljr-core の vfs にあり、画面側が IndexedDB と行き来させる ([`put_file`] / [`take_dirty`])。
//!
//! 中身は wasm32 のときだけ (`cargo check --workspace` などでデスクトップ向けにビルドしても空になる)。
#![cfg(target_arch = "wasm32")]

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use twelljr_app::menu;
use twelljr_app::state::{Core, Effect, KeyReply, Press};
use twelljr_app::views;
use twelljr_app::win::Win;
use twelljr_core::sound::{LapSound, Level, MissSound, Tone, TypeSound};
use twelljr_core::vfs;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    /// ミスの音 (画面側が globalThis.twelljrHost に置く)。id は MissSound::id、pitch・volume (高さ・大きさ) は Level::id。
    /// 音の中身は [`miss_sound_wav`] で取る
    #[wasm_bindgen(js_namespace = twelljrHost, js_name = beep)]
    fn host_beep(id: &str, pitch: &str, volume: &str);
    /// タイプ音 (id は TypeSound::id、variant は作り分けの番号)。音の中身は [`type_sound_wav`] で取る
    #[wasm_bindgen(js_namespace = twelljrHost, js_name = click)]
    fn host_click(id: &str, pitch: &str, volume: &str, variant: usize);
    /// ラップの音 (id は LapSound::id)。音の中身は [`lap_sound_wav`] で取る
    #[wasm_bindgen(js_namespace = twelljrHost, js_name = lap)]
    fn host_lap(id: &str, pitch: &str, volume: &str);
    /// ファイルをダウンロードさせる (TOP99 出力など、デスクトップ版がファイルを開くところ)
    #[wasm_bindgen(js_namespace = twelljrHost, js_name = download)]
    fn host_download(name: &str, bytes: &[u8]);
}

thread_local! {
    static CORE: RefCell<Option<Core>> = const { RefCell::new(None) };
    /// 画面側にしてほしいこと ({ open: label } / { close: label } / { replace: [from, to] } / { contextMenu: true } / { quit: true })
    static EFFECTS: RefCell<Vec<serde_json::Value>> = const { RefCell::new(Vec::new()) };
}

fn json<T: serde::Serialize>(v: &T) -> String {
    serde_json::to_string(v).unwrap_or_else(|_| "null".into())
}

fn with<R>(f: impl FnOnce(&mut Core) -> R) -> R {
    CORE.with_borrow_mut(|c| f(c.as_mut().expect("boot を先に呼ぶこと")))
}

fn push(v: serde_json::Value) {
    EFFECTS.with_borrow_mut(|e| e.push(v));
}

/// Tauri 版の apply と同じ。窓を開く・閉じるは画面の切り替えにする
fn apply(c: &mut Core, eff: Effect) {
    match eff {
        Effect::None => {}
        // キーのガイドはメイン画面の中に出す (F-08)。別の画面にはしない
        Effect::Open(Win::KeyGuide) => {}
        Effect::Open(w) => {
            if w.modal() {
                c.window_opened(w);
            }
            push(serde_json::json!({ "open": w.label() }));
        }
        Effect::Close(w) => push(serde_json::json!({ "close": w.label() })),
        Effect::Replace(from, to) => {
            if to.modal() {
                c.window_opened(to);
            }
            push(serde_json::json!({ "replace": [from.label(), to.label()] }));
        }
        Effect::ContextMenu => push(serde_json::json!({ "contextMenu": true })),
        Effect::Quit => {
            c.shut_down(None);
            push(serde_json::json!({ "quit": true }));
        }
    }
}

/// 状態を変え、そのあとのことを積んで、メイン画面の新しい中身を返す
fn run(f: impl FnOnce(&mut Core) -> Effect) -> String {
    with(|c| {
        let eff = f(c);
        apply(c, eff);
        json(&c.view())
    })
}

fn beep(k: MissSound, t: Tone) {
    host_beep(k.id(), t.pitch.id(), t.volume.id());
}

fn click(k: TypeSound, t: Tone, variant: usize) {
    host_click(k.id(), t.pitch.id(), t.volume.id(), variant);
}

fn lap(k: LapSound, t: Tone) {
    host_lap(k.id(), t.pitch.id(), t.volume.id());
}

/// 高さ・大きさの id (Level::id。知らない id は「ふつう」)
fn tone(pitch: &str, volume: &str) -> Tone {
    Tone { pitch: Level::from_id(pitch).unwrap_or_default(), volume: Level::from_id(volume).unwrap_or_default() }
}

/// ラップの音の WAV (画面側が音・高さ・大きさごとに一度だけ取って持っておく)。鳴らさない設定は空
#[wasm_bindgen]
pub fn lap_sound_wav(id: &str, pitch: &str, volume: &str) -> Vec<u8> {
    LapSound::from_id(id).and_then(|k| k.wav(tone(pitch, volume))).unwrap_or_default()
}

/// タイプ音の WAV (画面側が音・高さ・大きさ・作り分けごとに一度だけ取って持っておく)。鳴らさない設定は空
#[wasm_bindgen]
pub fn type_sound_wav(id: &str, pitch: &str, volume: &str, variant: usize) -> Vec<u8> {
    TypeSound::from_id(id).and_then(|k| k.wav(tone(pitch, volume), variant)).unwrap_or_default()
}

/// 設定で選んでいるミスの音 ([id, 高さ, 大きさ]。画面側が起動時に読み込んでおく)
#[wasm_bindgen]
pub fn miss_sound() -> Vec<String> {
    with(|c| {
        let t = c.settings.miss_tone();
        vec![c.settings.miss_sound.effective().id().to_string(), t.pitch.id().to_string(), t.volume.id().to_string()]
    })
}

/// ミスの音の WAV (画面側が音・高さ・大きさごとに一度だけ取って持っておく)。Web 版にない音 (OS の警告音) は「ピッ」
#[wasm_bindgen]
pub fn miss_sound_wav(id: &str, pitch: &str, volume: &str) -> Vec<u8> {
    MissSound::from_id(id).unwrap_or(MissSound::Pi).effective().wav(tone(pitch, volume)).unwrap_or_default()
}

fn open(p: &Path) {
    if let Ok(b) = vfs::read(p) {
        let name = p.file_name().map_or_else(|| "twelljr.txt".into(), |n| n.to_string_lossy().into_owned());
        host_download(&name, &b);
    }
}

/// 保存しておいたファイルを入れる。boot の前に呼ぶ
#[wasm_bindgen]
pub fn put_file(path: &str, bytes: Vec<u8>) {
    vfs::put(path, bytes, None);
}

/// 前に呼んでから書いた・消したファイル: [[path, Uint8Array | null], ...]
#[wasm_bindgen]
pub fn take_dirty() -> js_sys::Array {
    let out = js_sys::Array::new();
    for (path, bytes) in vfs::take_dirty() {
        let data: JsValue = bytes.map_or(JsValue::NULL, |b| js_sys::Uint8Array::from(&b[..]).into());
        out.push(&js_sys::Array::of2(&JsValue::from_str(&path), &data));
    }
    out
}

/// 起動 (Tauri 版の setup)。初回起動ならローマ字表示設定を開く。
/// デスクトップ版は終了するときに設定を書くが、ブラウザはページを閉じるときの書き込みが残らないことがあるので、ここで書いておく
#[wasm_bindgen]
pub fn boot() {
    twelljr_core::shell::set_web_hooks(twelljr_core::shell::WebHooks { beep, click, lap, open });
    let mut core = Core::new(twelljr_core::paths::data_dir());
    if core.first_run {
        core.save_settings();
        apply(&mut core, Effect::Open(Win::Romaji));
    }
    CORE.with_borrow_mut(|c| *c = Some(core));
}

/// 画面側にしてほしいこと (JSON の配列)
#[wasm_bindgen]
pub fn take_effects() -> String {
    json(&EFFECTS.with_borrow_mut(std::mem::take))
}

#[wasm_bindgen]
pub fn main_view() -> String {
    with(|c| json(&c.view()))
}

/// メイン画面のタイトル
#[wasm_bindgen]
pub fn title() -> String {
    with(|c| c.title())
}

/// 別の画面のタイトル
#[wasm_bindgen]
pub fn window_title(label: &str) -> String {
    Win::from_label(label).map_or_else(String::new, |w| w.title().to_string())
}

#[wasm_bindgen]
pub fn start() -> String {
    run(|c| {
        c.start();
        Effect::None
    })
}

#[wasm_bindgen]
pub fn go() -> String {
    run(|c| {
        c.go();
        Effect::None
    })
}

/// 1 打鍵。ch = None は BackSpace。ms は GO からのミリ秒
#[wasm_bindgen]
pub fn key(ch: Option<String>, ms: f64) -> String {
    let ch = ch.and_then(|s| s.chars().next());
    let press = with(|c| c.press(ch, ms));
    let reply = match press {
        Press::Ended => KeyReply { now: None, view: Some(with(|c| c.view())) },
        Press::Continue(now) => KeyReply { now, view: None },
    };
    json(&reply)
}

/// 計測中の時計 (400 秒を超えたら中断)。中断したら画面の全部、続いていれば null
#[wasm_bindgen]
pub fn tick(ms: f64) -> String {
    with(|c| if c.tick(ms) { json(&c.view()) } else { "null".into() })
}

#[wasm_bindgen]
pub fn hotkey(key: &str, ctrl: bool, shift: bool, repeat: bool) -> String {
    run(|c| c.hotkey(key, ctrl, shift, repeat))
}

#[wasm_bindgen]
pub fn close_message() -> String {
    run(|c| if c.close_message() { Effect::Quit } else { Effect::None })
}

#[wasm_bindgen]
pub fn close_rank(memo: Option<String>) -> String {
    run(|c| c.close_rank(memo))
}

#[wasm_bindgen]
pub fn close_rank2() -> String {
    run(|c| {
        c.close_rank2();
        Effect::None
    })
}

/// メニューバーの中身 (コンパクトモードは空)
#[wasm_bindgen]
pub fn menu_bar() -> String {
    with(|c| json(&if c.settings.compact { Vec::new() } else { menu::bar(c) }))
}

/// 右クリックメニューの中身。出さないときは null
#[wasm_bindgen]
pub fn context_menu() -> String {
    with(|c| json(&menu::context(c)))
}

/// メニューの項目を選んだ
#[wasm_bindgen]
pub fn menu(id: &str) -> String {
    run(|c| menu::run(c, id))
}

/// 別の画面の今の中身 ({ look, body })。その画面がなければ null
#[wasm_bindgen]
pub fn screen_view(label: &str) -> String {
    with(|c| Win::from_label(label).and_then(|w| views::screen(c, w)).map_or_else(|| "null".into(), |v| v.to_string()))
}

/// 別の画面に切り替えた (ブラウザの「進む」で戻ってきたときも)
#[wasm_bindgen]
pub fn window_opened(label: &str) {
    if let Some(w) = Win::from_label(label).filter(|w| w.modal()) {
        with(|c| c.window_opened(w));
    }
}

/// 別の画面を閉じた (メイン画面に戻った)
#[wasm_bindgen]
pub fn window_closed(label: &str) -> String {
    let Some(w) = Win::from_label(label) else { return main_view() };
    run(|c| c.window_closed(w))
}

/// 別の画面での操作 (twelljr-app views::act)。arg は JSON。{ view: メイン画面, out: 画面へ返す値 } を返す
#[wasm_bindgen]
pub fn screen_act(label: &str, what: &str, arg: &str) -> String {
    let Some(w) = Win::from_label(label) else { return format!("{{\"view\":{},\"out\":null}}", main_view()) };
    let arg: serde_json::Value = serde_json::from_str(arg).unwrap_or_default();
    with(|c| {
        let (eff, out) = views::act(c, w, what, &arg);
        apply(c, eff);
        json(&serde_json::json!({ "view": c.view(), "out": out }))
    })
}

/// 外部リプレイ (Dtld*.log) のドロップ。複数なら「参照できるファイルはひとつだけです。」。
/// files は [[name, Uint8Array, lastModified], ...]
#[wasm_bindgen]
pub fn open_files(files: js_sys::Array) -> String {
    let mut paths = Vec::new();
    for f in files.iter() {
        let f = js_sys::Array::from(&f);
        let name = f.get(0).as_string().unwrap_or_default();
        let bytes = js_sys::Uint8Array::new(&f.get(1)).to_vec();
        let mtime = f.get(2).as_f64();
        let p = format!("/drop/{}", name.replace(['/', '\\'], "_"));
        vfs::put(&p, bytes, mtime);
        paths.push(PathBuf::from(p));
    }
    let view = run(|c| c.open_files(&paths, false));
    for p in &paths {
        vfs::forget(&p.to_string_lossy());
    }
    view
}

/// ページを閉じるとき (Tauri 版の終了と同じ): 計測中なら中断として数え、起動ログとセッションを書く
#[wasm_bindgen]
pub fn shut_down() {
    with(|c| c.shut_down(None));
}
