//! メイン画面から開く別窓。窓のラベルで画面 (ui/src/screens) を選ぶ。

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Runtime, WebviewUrl, WebviewWindowBuilder};

/// 別窓の種類。並びは docs/porting.md の表の順
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Win {
    /// FormD: 記録詳細
    Detail,
    /// FormT: TOP15
    Top15,
    /// frmSougou: 総合成績
    Sougou,
    /// frmRireki: 練習実績
    Daily,
    /// frmAllRireki: 日別練習履歴
    History,
    /// frmKidou: 月別起動履歴
    Sessions,
    /// KeyGuid: キーのガイド (開いたままでも練習できる)
    KeyGuide,
    /// frmNigate: 苦手語句練習
    Nigate,
    /// frmNigaSettei: 苦手語句設定
    NigateSettei,
    /// frmRomeBetu: カナ別成績
    Kana,
    /// frmSetting: ローマ字表示設定
    Romaji,
    /// frmIndicator: 目標インジケーター設定
    Indicator,
    /// frmMiss: ミス制限設定
    Miss,
    /// frmKeikaTime: 経過タイム等表示設定
    Keika,
    /// frmHeavy: 補足データ
    Heavy,
    /// frmReference: 参考指標一覧
    Reference,
    /// 移植版だけの設定 (データの保存先など)
    Settings,
    /// このソフトについて
    About,
}

impl Win {
    pub const ALL: [Win; 18] = [
        Win::Detail,
        Win::Top15,
        Win::Sougou,
        Win::Daily,
        Win::History,
        Win::Sessions,
        Win::KeyGuide,
        Win::Nigate,
        Win::NigateSettei,
        Win::Kana,
        Win::Romaji,
        Win::Indicator,
        Win::Miss,
        Win::Keika,
        Win::Heavy,
        Win::Reference,
        Win::Settings,
        Win::About,
    ];

    /// 窓のラベル (画面側もこれで画面を選ぶ)
    pub fn label(self) -> &'static str {
        match self {
            Win::Detail => "detail",
            Win::Top15 => "top15",
            Win::Sougou => "sougou",
            Win::Daily => "daily",
            Win::History => "history",
            Win::Sessions => "sessions",
            Win::KeyGuide => "key_guide",
            Win::Nigate => "nigate",
            Win::NigateSettei => "nigate_settei",
            Win::Kana => "kana",
            Win::Romaji => "romaji",
            Win::Indicator => "indicator",
            Win::Miss => "miss",
            Win::Keika => "keika",
            Win::Heavy => "heavy",
            Win::Reference => "reference",
            Win::Settings => "settings",
            Win::About => "about",
        }
    }

    pub fn from_label(s: &str) -> Option<Win> {
        Win::ALL.into_iter().find(|w| w.label() == s)
    }

    pub fn title(self) -> &'static str {
        match self {
            Win::Detail => "記録詳細",
            Win::Top15 => "トップ15",
            Win::Sougou => "総合成績",
            Win::Daily => "練習実績",
            Win::History => "日別練習履歴",
            Win::Sessions => "月別起動履歴",
            Win::KeyGuide => "キーのガイド",
            Win::Nigate => "苦手語句練習",
            Win::NigateSettei => "苦手語句設定",
            Win::Kana => "カナ別成績",
            Win::Romaji => "ローマ字表示設定",
            Win::Indicator => "目標インジケーター設定",
            Win::Miss => "ミス制限設定",
            Win::Keika => "経過タイム等表示設定",
            Win::Heavy => "For Heavy User",
            Win::Reference => "Reference",
            Win::Settings => "その他の設定",
            Win::About => "このソフトについて",
        }
    }

    /// 開いている間メイン画面のキー操作を止めるか (キーのガイドだけは練習中も出しておく)
    pub fn modal(self) -> bool {
        self != Win::KeyGuide
    }

    /// クライアントの大きさ (px)。まだ移していない画面は仮の大きさ
    pub fn size(self) -> (f64, f64) {
        match self {
            Win::Detail => (9840.0 / 15.0, 5715.0 / 15.0),
            Win::KeyGuide => (4620.0 / 15.0, 1665.0 / 15.0),
            Win::About => (480.0, 220.0),
            _ => (520.0, 320.0),
        }
    }
}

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
