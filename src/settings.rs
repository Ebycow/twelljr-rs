//! 設定。元ソフトのグローバル変数との対応をコメントに残す。

use serde::{Deserialize, Serialize};

/// ローマ字表記の好み (frmSetting の OptJi/OptFu/OptSha/OptWho/OptN/OptKa/OptCha)
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct RomajiPrefs {
    /// g_6300B1: じ を ji で表示 (既定 zi)
    pub ji: bool,
    /// g_6300B4: ふ を fu で表示 (既定 hu)
    pub fu: bool,
    /// g_6300B5: しゃ行を sha で表示 (既定 sya)
    pub sha: bool,
    /// g_6300B7: ウォ等の表記 0=who 1=ulo 2=uxo
    pub who: u8,
    /// g_6300B8: 「んな」の ん を xn で表示
    pub xn: bool,
    /// g_6300B9: か行(か・く・こ)を c で表示
    pub ca: bool,
    /// g_6300BB: ち・ちゃ行 0=ti/tya 1=chi/cha 2=chi/cya
    pub cha: u8,
}

impl Default for RomajiPrefs {
    fn default() -> Self {
        RomajiPrefs {
            ji: false,
            fu: false,
            sha: false,
            who: 0,
            xn: false,
            ca: false,
            cha: 0,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub romaji: RomajiPrefs,
    /// g_6300D0(9) = 0 のとき大文字表示
    pub uppercase: bool,
    /// g_6300D0(1): ミス制限。この回数を超えると中断。99 = 実質無制限扱いの既定値
    pub miss_limit: u32,
    /// g_6300C6: ミスしたら BackSpace を押すまで先に進めない
    pub backspace_mode: bool,
    /// m540: カウントダウン秒数 (1〜4)
    pub countdown: u32,
    /// g_630092 = 0 でミス時にビープ
    pub miss_beep: bool,
    /// 目標 (1ラップあたりの秒数, m196)。None = 目標なし
    pub target_lap: Option<f64>,
    pub target_label: String,
    /// キーのガイド表示 (g_63004C)
    pub key_guide: bool,
    /// 練習で中断した記録も履歴に残す
    pub save_aborted: bool,
    /// 苦手語句の判定: 最近の平均 (秒/打) がこの倍率 × 全体平均 を超える
    pub weak_ratio: f64,
    /// 苦手語句の判定: 最近10回のうちこの回数以上ミスした
    pub weak_miss: u32,
    pub last_mode: crate::words::Mode,
    /// 流れる文字を表示する (mnuBigY / mnuBigN)
    pub flow_box: bool,
    /// 一回ごとに詳細を表示する (mnuHyoujiAri / mnuHyoujiNshi)
    pub show_detail: bool,
    /// 画面の拡大率
    pub zoom: f32,
    /// 記録詳細の [F1] 表示切替 (g_6300D0(5)): 0 = 語句, 1 = グラフ, 2 = 速度メーター
    pub detail_view: u8,
    /// 記録詳細の平均を 秒/打 で表示 (g_6300D0(100) = 1)。false は 打/秒 [F3]
    pub detail_per_key: bool,
    /// 記録詳細のグラフに安定度を表示 (g_6300D0(101) = 1) [F4]
    pub detail_stability: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            romaji: RomajiPrefs::default(),
            uppercase: true,
            miss_limit: 99,
            backspace_mode: false,
            countdown: 3,
            miss_beep: true,
            target_lap: None,
            target_label: String::new(),
            key_guide: false,
            save_aborted: false,
            weak_ratio: 1.3,
            weak_miss: 3,
            last_mode: crate::words::Mode::Kihon,
            flow_box: true,
            show_detail: true,
            zoom: 1.0,
            detail_view: 0,
            detail_per_key: false,
            detail_stability: false,
        }
    }
}
