//! OS のメニュー。twelljr-app の [`Item`] の木を muda のメニューにする。
//! 前回と同じ中身なら作り直さない。

use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, MenuItemKind, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Runtime};
use twelljr_app::menu::{Item, bar};
use twelljr_app::state::Core;

/// 「(X)」を原版の「(&X)」にする (Windows / Linux ではアクセスキーになり、macOS では & が消える)
fn mnemonic(text: &str) -> String {
    let c: Vec<char> = text.chars().collect();
    for i in (0..c.len().saturating_sub(2)).rev() {
        if c[i] == '(' && c[i + 2] == ')' && c[i + 1].is_ascii_alphanumeric() {
            let mut out: String = c[..=i].iter().collect();
            out.push('&');
            out.extend(&c[i + 1..]);
            return out;
        }
    }
    text.to_string()
}

/// 項目の木を OS のメニュー項目にする
fn realize<R: Runtime>(app: &AppHandle<R>, items: &[Item]) -> tauri::Result<Vec<MenuItemKind<R>>> {
    let mut out = Vec::new();
    for it in items {
        out.push(match it {
            Item::Sep => MenuItemKind::Predefined(PredefinedMenuItem::separator(app)?),
            Item::Act(id, text, on, key) => MenuItemKind::MenuItem(MenuItem::with_id(app, id.as_str(), mnemonic(text), *on, *key)?),
            Item::Check(id, text, on, checked) => {
                MenuItemKind::Check(CheckMenuItem::with_id(app, id.as_str(), mnemonic(text), *on, *checked, None::<&str>)?)
            }
            Item::Sub(text, on, items) => {
                let kids = realize(app, items)?;
                let refs: Vec<&dyn IsMenuItem<R>> = kids.iter().map(|k| k as &dyn IsMenuItem<R>).collect();
                MenuItemKind::Submenu(Submenu::with_items(app, mnemonic(text), *on, &refs)?)
            }
        });
    }
    Ok(out)
}

pub fn build<R: Runtime>(app: &AppHandle<R>, items: &[Item]) -> tauri::Result<Menu<R>> {
    let kids = realize(app, items)?;
    let refs: Vec<&dyn IsMenuItem<R>> = kids.iter().map(|k| k as &dyn IsMenuItem<R>).collect();
    Menu::with_items(app, &refs)
}

/// macOS はメニューが画面上端に 1 つだけなので、先頭にアプリのメニュー、ファイルの後ろに編集メニュー (メモ欄のコピー・貼り付け) を足す
#[cfg(target_os = "macos")]
fn mac_extras<R: Runtime>(app: &AppHandle<R>, menu: &Menu<R>) -> tauri::Result<()> {
    let app_menu = Submenu::with_items(
        app,
        "TWellJR",
        true,
        &[
            &MenuItem::with_id(app, "win:about", "このソフトについて", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::hide(app, Some("TWellJR を隠す"))?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "quit", "TWellJR を終了", true, Some("Cmd+Q"))?,
        ],
    )?;
    menu.prepend(&app_menu)?;
    let edit = Submenu::with_items(
        app,
        "編集(E)",
        true,
        &[
            &PredefinedMenuItem::undo(app, Some("取り消す"))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, Some("切り取り"))?,
            &PredefinedMenuItem::copy(app, Some("コピー"))?,
            &PredefinedMenuItem::paste(app, Some("貼り付け"))?,
            &PredefinedMenuItem::select_all(app, Some("すべてを選択"))?,
        ],
    )?;
    // ファイル (アプリのメニューの次) の後ろ。コンパクトモードはメニューが空なので末尾
    let at = menu.items()?.len().min(2);
    menu.insert(&edit, at)?;
    Ok(())
}

/// メニューバーを今の状態に合わせる。前回と同じ中身なら何もしない。
/// コンパクトモードはメニューバーを隠す (macOS はアプリと編集のメニューだけにする)
pub fn install<R: Runtime>(app: &AppHandle<R>, c: &Core, last: &mut Option<Vec<Item>>) {
    let items = if c.settings.compact { Vec::new() } else { bar(c) };
    if last.as_ref() == Some(&items) {
        return;
    }
    *last = Some(items.clone());
    let Some(main) = tauri::Manager::get_webview_window(app, "main") else { return };
    let Ok(menu) = build(app, &items) else { return };
    #[cfg(target_os = "macos")]
    {
        let _ = main;
        let _ = mac_extras(app, &menu);
        let _ = app.set_menu(menu);
    }
    #[cfg(not(target_os = "macos"))]
    {
        if items.is_empty() {
            let _ = main.remove_menu();
        } else {
            let _ = main.set_menu(menu);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mnemonics_like_original() {
        assert_eq!(mnemonic("ファイル(F)"), "ファイル(&F)");
        assert_eq!(mnemonic("ベスト(-)0.5秒(1)"), "ベスト(-)0.5秒(&1)");
        assert_eq!(mnemonic("苦手語句練習(N)..."), "苦手語句練習(&N)...");
        assert_eq!(mnemonic("やり直し          Esc"), "やり直し          Esc");
    }
}
