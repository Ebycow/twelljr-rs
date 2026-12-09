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
        let mut b = WebviewWindowBuilder::new(&app, w.label(), WebviewUrl::App("index.html".into()))
            .title(w.title())
            .inner_size(width * zoom + extra.0, height * zoom + extra.1)
            .resizable(false)
            .maximizable(false)
            .minimizable(false)
            .focused(w.modal());
        // KeyGuid.Form_Load: メイン画面と同じ左端、メイン画面のクライアント y = 5040 (Label6) の高さに、
        // 最前面 (SetWindowPos HWND_TOPMOST) で開く。打鍵の邪魔をしないようフォーカスは取らない
        if w == Win::KeyGuide {
            b = b.always_on_top(true);
            if let Some(main) = app.get_webview_window("main")
                && let (Ok(p), Ok(sf)) = (main.inner_position(), main.scale_factor())
            {
                let p = p.to_logical::<f64>(sf);
                b = b.position(p.x, p.y + 5040.0 / 15.0 * zoom);
            }
        }
        // frmReference.Form_Load: メイン画面の中央に置く
        if w == Win::Reference
            && let Some(main) = app.get_webview_window("main")
            && let (Ok(p), Ok(sz), Ok(sf)) = (main.inner_position(), main.inner_size(), main.scale_factor())
        {
            let (p, sz) = (p.to_logical::<f64>(sf), sz.to_logical::<f64>(sf));
            b = b.position(p.x + (sz.width - width * zoom) / 2.0, p.y + (sz.height - height * zoom) / 2.0);
        }
        // frmNigate: メイン画面と同じ位置に開く
        if w == Win::Nigate
            && let Some(main) = app.get_webview_window("main")
            && let (Ok(p), Ok(sf)) = (main.outer_position(), main.scale_factor())
        {
            let p = p.to_logical::<f64>(sf);
            b = b.position(p.x, p.y);
        }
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
