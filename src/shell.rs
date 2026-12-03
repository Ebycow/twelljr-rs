//! OS との連携。

use std::path::Path;
use std::process::Command;

/// ファイルを OS の既定アプリで開く (原版の ShellExecute "open")。失敗しても何もしない
pub fn open(p: &Path) {
    #[cfg(target_os = "macos")]
    let r = Command::new("open").arg(p).spawn();
    #[cfg(target_os = "windows")]
    let r = Command::new("cmd").args(["/C", "start", ""]).arg(p).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let r = Command::new("xdg-open").arg(p).spawn();
    let _ = r;
}

/// OS 標準の警告音を鳴らす (原版の VB `Beep` = rtcBeep)。待たずに戻る
pub fn beep() {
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
