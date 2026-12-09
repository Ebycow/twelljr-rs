//! OS との連携。Web 版は画面側に任せる ([`set_web_hooks`])。

use std::path::Path;
#[cfg(not(target_arch = "wasm32"))]
use std::process::Command;

/// Web 版: 音を鳴らす・ファイルを開く (ダウンロードさせる) 処理。画面側 (twelljr-web) が起動時に渡す
#[cfg(target_arch = "wasm32")]
pub struct WebHooks {
    pub beep: fn(),
    pub open: fn(&Path),
}

#[cfg(target_arch = "wasm32")]
static HOOKS: std::sync::OnceLock<WebHooks> = std::sync::OnceLock::new();

#[cfg(target_arch = "wasm32")]
pub fn set_web_hooks(h: WebHooks) {
    let _ = HOOKS.set(h);
}

/// ファイルを OS の既定アプリで開く (原版の ShellExecute "open")。失敗しても何もしない。
/// Web 版はブラウザにダウンロードさせる
pub fn open(p: &Path) {
    #[cfg(target_arch = "wasm32")]
    if let Some(h) = HOOKS.get() {
        (h.open)(p);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        #[cfg(target_os = "macos")]
        let r = Command::new("open").arg(p).spawn();
        #[cfg(target_os = "windows")]
        let r = Command::new("cmd").args(["/C", "start", ""]).arg(p).spawn();
        #[cfg(all(unix, not(target_os = "macos")))]
        let r = Command::new("xdg-open").arg(p).spawn();
        let _ = r;
    }
}

/// OS 標準の警告音を鳴らす (原版の VB `Beep` = rtcBeep)。待たずに戻る
pub fn beep() {
    #[cfg(target_arch = "wasm32")]
    if let Some(h) = HOOKS.get() {
        (h.beep)();
    }
    #[cfg(target_os = "macos")]
    {
        // AppKit は eframe (winit) がすでにリンクしている
        #[link(name = "AppKit", kind = "framework")]
        unsafe extern "C" {
            fn NSBeep();
        }
        unsafe { NSBeep() };
    }
    #[cfg(target_os = "windows")]
    {
        #[link(name = "user32")]
        unsafe extern "system" {
            fn MessageBeep(u_type: u32) -> i32;
        }
        // MB_OK: 「一般の警告音」
        unsafe { MessageBeep(0) };
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        // Linux には共通の API がないので、デスクトップのサウンドテーマの bell を鳴らす
        std::thread::spawn(|| {
            if Command::new("canberra-gtk-play").args(["-i", "bell"]).status().is_err() {
                use std::io::Write;
                let _ = std::io::stderr().write_all(b"\x07");
            }
        });
    }
}
