//! メイン画面から開く画面の種類。デスクトップ版は別窓 (窓のラベルで画面を選ぶ)、Web 版は画面の切り替えで出す。

use serde::{Deserialize, Serialize};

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
    /// 移植版だけ: スキン (部品の形・配色・Web 版のページの背景) を選ぶ
    Skin,
    /// 移植版だけ: ミスの音・タイプ音・ラップの音の種類・高さ・大きさを選ぶ
    Sound,
    /// 移植版だけ: Web 版のメイン画面の幅を数値で固定する
    WebSize,
    /// このソフトについて
    About,
}

impl Win {
    pub const ALL: [Win; 21] = [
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
        Win::Skin,
        Win::Sound,
        Win::WebSize,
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
            Win::Skin => "skin",
            Win::Sound => "sound",
            Win::WebSize => "web_size",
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
            Win::Skin => "スキンの設定",
            Win::Sound => "音の設定",
            Win::WebSize => "画面の幅",
            Win::About => "このソフトについて",
        }
    }

    /// 開いている間メイン画面のキー操作を止めるか (キーのガイドだけは練習中も出しておく)
    pub fn modal(self) -> bool {
        self != Win::KeyGuide
    }

    /// クライアントの大きさ (px)。原版の ClientSize (twips)。移植版だけの画面は作ったときの大きさ
    pub fn size(self) -> (f64, f64) {
        match self {
            Win::Detail | Win::Top15 | Win::Daily | Win::Romaji | Win::Kana | Win::Nigate => (9840.0 / 15.0, 5715.0 / 15.0),
            Win::History | Win::Sessions | Win::Heavy => (9840.0 / 15.0, 5760.0 / 15.0),
            Win::Sougou => (8310.0 / 15.0, 4440.0 / 15.0),
            Win::KeyGuide => (4620.0 / 15.0, 1665.0 / 15.0),
            Win::Miss => (4545.0 / 15.0, 2625.0 / 15.0),
            Win::Indicator => (4575.0 / 15.0, 4665.0 / 15.0),
            Win::Keika => (3600.0 / 15.0, 3390.0 / 15.0),
            Win::NigateSettei | Win::WebSize => (4575.0 / 15.0, 2850.0 / 15.0),
            Win::About => (6600.0 / 15.0, 3000.0 / 15.0),
            Win::Reference => (6225.0 / 15.0, 4125.0 / 15.0),
            Win::Settings => (6600.0 / 15.0, 4995.0 / 15.0),
            Win::Skin => (9840.0 / 15.0, 6300.0 / 15.0),
            Win::Sound => (6600.0 / 15.0, 4875.0 / 15.0),
        }
    }
}
