//! 別窓 (OS の窓) を開く・閉じる。窓のラベルで画面 (ui/src/screens) を選ぶ。

use tauri::{AppHandle, Manager, Runtime, WebviewUrl, WebviewWindowBuilder};
use twelljr_app::win::Win;

/// 別窓を開く (開いていれば前に出す)。
/// 同期コマンドの中で窓を作ると Windows で止まるので、非同期のタスクで作る
pub fn open<R: Runtime>(app: &AppHandle<R>, w: Win, extra: (f64, f64), zoom: f64) {
    if let Some(win) = app.get_webview_window(w.label()) {
        let _ = win.set_focus();
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let (width, height) = w.size();
        let b = WebviewWindowBuilder::new(&app, w.label(), WebviewUrl::App("index.html".into()))
            .title(w.title())
            .inner_size(width * zoom + extra.0, height * zoom + extra.1)
            .resizable(false)
            .maximizable(false)
            .minimizable(false)
            .focused(w.modal());
        if let Ok(win) = b.build() {
            let _ = win.set_zoom(zoom);
            // Windows / Linux は窓ごとにメニューバーを持つ。別窓には付けない
            #[cfg(not(target_os = "macos"))]
            let _ = win.remove_menu();
        }
    });
}

pub fn close<R: Runtime>(app: &AppHandle<R>, w: Win) {
    if let Some(win) = app.get_webview_window(w.label()) {
        let _ = win.close();
    }
}
