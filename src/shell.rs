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
