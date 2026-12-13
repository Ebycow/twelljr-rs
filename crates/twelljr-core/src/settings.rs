//! 設定。元ソフトのグローバル変数との対応をコメントに残す。

use crate::stats;
use crate::words::Mode;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// 目標設定 (元ソフトの m196 / m200 相当。モードごとに保持する)
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum Target {
    #[default]
    None,
    /// レベル目標 ("ZS"〜"J")
    Level(String),
    /// 自己ベスト (m200 = 1)
    Best,
    /// ベスト(-) 0.5秒 (m200 = 2)
    BestMinus05,
    /// ベスト(-) 1.0秒 (m200 = 3)
    BestMinus10,
    /// ベスト(-) 2.0秒 (m200 = 4)
    BestMinus20,
}

impl Target {
    /// 目標タイム合計 (秒、m196 * 8 相当)。この秒数未満で目標達成。
    pub fn target_secs(&self, best: Option<f64>) -> Option<f64> {
        match self {
            Target::None => None,
            Target::Level(name) => stats::LEVELS.iter().find(|(_, n)| *n == name).map(|(lim, _)| *lim),
            Target::Best => best,
            Target::BestMinus05 => best.map(|b| b - 0.5).filter(|&v| v > 0.0),
            Target::BestMinus10 => best.map(|b| b - 1.0).filter(|&v| v > 0.0),
            Target::BestMinus20 => best.map(|b| b - 2.0).filter(|&v| v > 0.0),
        }
    }

    /// メイン画面の目標表示 (Label8)
    pub fn caption(&self) -> Option<String> {
        match self {
            Target::None => None,
            Target::Level(n) => Some(format!("目標 -- {n}")),
            Target::Best => Some("目標 - 自己ベスト".into()),
            Target::BestMinus05 => Some("目標 - ベスト(-) 0.5秒".into()),
            Target::BestMinus10 => Some("目標 - ベスト(-) 1.0秒".into()),
            Target::BestMinus20 => Some("目標 - ベスト(-) 2.0秒".into()),
        }
    }

    /// 目標表示ホバー時のツールチップ (Label8.ToolTipText)
    pub fn tooltip(&self, secs: f64) -> String {
        match self {
            Target::Level(_) => format!("{secs:.1}秒未満"),
            _ => format!("{:.3}秒", (secs - 0.001).max(0.0)),
        }
    }

    /// 旧バージョンの settings.json に保存されていた target_label からの変換
    fn from_legacy_label(label: &str) -> Self {
        match label {
            "" => Target::None,
            "自己ベスト(K)" => Target::Best,
            "ベスト(-)0.5秒(1)" => Target::BestMinus05,
            "ベスト(-)1.0秒(2)" => Target::BestMinus10,
            "ベスト(-)2.0秒(3)" => Target::BestMinus20,
            s => match s.strip_prefix("レベル ") {
                Some(name) if stats::LEVELS.iter().any(|(_, n)| *n == name) => Target::Level(name.to_string()),
                _ => Target::None,
            },
        }
    }
}

/// 画面の見た目 (スキン) のうち部品の形。配置・フォント・判定は共通で、部品の描き方だけが変わる。
/// 色は [`Settings::palette`] で別に選ぶ
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Skin {
    /// 細枠・角丸・落ち着いた配色 (既定)。試作でなくした「ポップ」(Pop) はこれとして読む
    #[default]
    #[serde(alias = "Pop")]
    Modern,
    /// 元ソフトどおりの 3D 枠と原色
    Classic,
    /// 枠を描かず、面の濃淡だけで分ける
    Flat,
    /// 光と影で部品を浮き出させ、欄を彫り込む
    Emboss,
}

impl Skin {
    pub const ALL: [Skin; 4] = [Skin::Modern, Skin::Classic, Skin::Flat, Skin::Emboss];

    /// メニューなどで使う id (小文字)
    pub fn id(self) -> &'static str {
        match self {
            Skin::Modern => "modern",
            Skin::Classic => "classic",
            Skin::Flat => "flat",
            Skin::Emboss => "emboss",
        }
    }

    pub fn from_id(s: &str) -> Option<Skin> {
        Skin::ALL.into_iter().find(|k| k.id() == s)
    }
}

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

/// Web 版で固定できるメイン画面の幅 (px)
pub const WEB_WIDTH_MIN: u32 = 400;
pub const WEB_WIDTH_MAX: u32 = 3840;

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
    /// m540: カウントダウン秒数 (0〜3)
    pub countdown: u32,
    /// g_630092 = 0 でミス時にビープ
    pub miss_beep: bool,
    /// ミスの音の種類 (移植版で足した設定。原版は OS の警告音だけ)
    pub miss_sound: crate::sound::MissSound,
    /// タイプ音 (移植版で足した設定。正しく打ったキーごとに鳴らす)。既定は鳴らさない
    pub type_sound: crate::sound::TypeSound,
    /// ラップの音 (移植版で足した設定。50 打ごとのラップを通過したときに鳴らす)。既定は鳴らさない
    pub lap_sound: crate::sound::LapSound,
    /// ミスの音・タイプ音・ラップの音の高さと大きさ (5 段階。移植版で足した設定。「音の設定」の窓で選ぶ)。
    /// ラップの音の高さ (lap_pitch) だけは前の版からある
    pub miss_pitch: crate::sound::Level,
    pub miss_volume: crate::sound::Level,
    pub type_pitch: crate::sound::Level,
    pub type_volume: crate::sound::Level,
    pub lap_pitch: crate::sound::Level,
    pub lap_volume: crate::sound::Level,
    /// フォント設定 (g_6300EC): 0 = ゴシック、1 = 明朝、2 = UI Gothic
    #[serde(default)]
    pub font_set: u8,
    /// モードごとの目標設定 (m196 / m200)
    pub targets: BTreeMap<Mode, Target>,
    /// 旧 settings.json からの移行用 (読み込み専用)
    #[serde(default, rename = "target_label", skip_serializing)]
    legacy_target_label: String,
    /// 目標インジケーターの 1 マス秒数 (g_6300A4 / g_6300A8: 0.1〜2.0 秒)
    pub indicator_ahead_step: f64,
    pub indicator_behind_step: f64,
    /// キーのガイド表示 (g_63004C)
    pub key_guide: bool,
    /// ミスした文字だけキーガイドに表示する (g_630090 = 255)
    pub key_guide_miss_only: bool,
    /// 計測中の非表示設定 (frmKeikaTime: g_6300D0(11..=13))
    pub hide_elapsed: bool,
    pub hide_laps: bool,
    pub hide_misses: bool,
    /// TOP99 出力を日付単位で保存する (g_6300C2 = 255)。false は常に上書き
    pub top99_by_date: bool,
    /// 練習で中断した記録も履歴に残す
    pub save_aborted: bool,
    /// ミスで中断した記録を専用に残す (本家にない追加機能)
    pub save_miss_aborts: bool,
    /// 画面の見た目 (部品の形: モダン / クラシック / フラット)
    pub skin: Skin,
    /// 画面の配色 (Tauri 版・Web 版)。ui/src/skins/palettes.ts の id。"" は形ごとの既定、
    /// "custom:#rrggbb:#rrggbb" は自分で選んだ地の色と差し色
    pub palette: String,
    /// Web 版のページの背景 (画面の外)。ui/src/skins/backdrops.ts の id か "#rrggbb"。"" は配色に合わせる。
    /// "image" は自分で選んだ画像 (画像そのものはブラウザの IndexedDB に置き、設定には入れない)
    pub page_bg: String,
    /// 苦手語句の閾値 (g_6300A0): 1 位の記録の 秒/打 よりこの秒数以上遅い語を苦手語句にする (0.01〜0.50)
    pub weak_threshold: f32,
    pub last_mode: crate::words::Mode,
    /// 流れる文字を表示する (mnuBigY / mnuBigN)
    pub flow_box: bool,
    /// 一回ごとに詳細を表示する (mnuHyoujiAri / mnuHyoujiNshi)
    pub show_detail: bool,
    /// 画面の拡大率
    pub zoom: f32,
    /// Web 版の画面の大きさの決め方 (移植版だけ): 0 = 文字・画面サイズの割合でブラウザの窓に収める、
    /// 1 = 窓の横幅に合わせる、2 = 窓の縦幅に合わせる、3 = 幅を web_width に固定する。
    /// 0 のほかは zoom を使わない (デスクトップ版では使わない)
    pub web_fit: u8,
    /// Web 版で幅を固定するときのメイン画面の幅 (px。WEB_WIDTH_MIN〜WEB_WIDTH_MAX)
    pub web_width: u32,
    /// コンパクトモード (g_6300D0(103) = 1)
    pub compact: bool,
    /// メイン画面の位置 (前回終了したときの左上。拡大率 1 の論理座標)。元の frmMain は Left / Top を保存する
    pub window_pos: Option<[f32; 2]>,
    /// 記録詳細の [F1] 表示切替 (g_6300D0(5)): 0 = 語句, 1 = グラフ, 2 = 速度メーター
    pub detail_view: u8,
    /// 記録詳細の平均を 秒/打 で表示 (g_6300D0(100) = 1)。false は 打/秒 [F3]
    pub detail_per_key: bool,
    /// 記録詳細のグラフに安定度を表示 (g_6300D0(101) = 1) [F4]
    pub detail_stability: bool,
    /// 日別練習履歴を全種目で開く (g_6300D0(2) = 0)。false なら今のモードで開く
    pub history_all: bool,
    /// 日別練習履歴の並び順 (List4 の行): 0 = 時刻昇順, 1 = 時刻降順, 2 = タイム順 (g_6300D0(3))
    pub history_sort: u8,
    /// 月別起動履歴の並び順 (List2 の行): 0 = 日付昇順, 1 = 日付降順, 2 = 使用時間順,
    /// 3 = 打切回数順, 4 = Esc 回数順 (g_6300D0(4))
    pub boot_sort: u8,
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
            miss_sound: Default::default(),
            type_sound: Default::default(),
            lap_sound: Default::default(),
            miss_pitch: Default::default(),
            miss_volume: Default::default(),
            type_pitch: Default::default(),
            type_volume: Default::default(),
            lap_pitch: Default::default(),
            lap_volume: Default::default(),
            font_set: 0,
            targets: BTreeMap::new(),
            legacy_target_label: String::new(),
            indicator_ahead_step: 0.5,
            indicator_behind_step: 1.0,
            key_guide: false,
            key_guide_miss_only: false,
            hide_elapsed: false,
            hide_laps: false,
            hide_misses: false,
            top99_by_date: false,
            save_aborted: false,
            save_miss_aborts: true,
            skin: Default::default(),
            palette: String::new(),
            page_bg: String::new(),
            weak_threshold: crate::nigate::DEFAULT_THRESHOLD,
            last_mode: crate::words::Mode::Kihon,
            flow_box: true,
            show_detail: true,
            zoom: 1.0,
            web_fit: 0,
            web_width: 1024,
            compact: false,
            window_pos: None,
            detail_view: 0,
            detail_per_key: false,
            detail_stability: false,
            history_all: true,
            history_sort: 1,
            boot_sort: 1,
        }
    }
}

impl Settings {
    /// ミスの音の高さと大きさ
    pub fn miss_tone(&self) -> crate::sound::Tone {
        crate::sound::Tone { pitch: self.miss_pitch, volume: self.miss_volume }
    }

    /// タイプ音の高さと大きさ
    pub fn type_tone(&self) -> crate::sound::Tone {
        crate::sound::Tone { pitch: self.type_pitch, volume: self.type_volume }
    }

    /// ラップの音の高さと大きさ
    pub fn lap_tone(&self) -> crate::sound::Tone {
        crate::sound::Tone { pitch: self.lap_pitch, volume: self.lap_volume }
    }

    /// 文字・画面サイズが原版の「最小」(93.1%) か。
    /// 窓の大きさを変えて決まった倍率や、Web 版で窓の横幅・縦幅に合わせているときは当てはめない (メニューで「最小」を選んだときの倍率だけ)
    pub fn is_smallest(&self) -> bool {
        self.web_fit == 0 && (self.zoom - 0.931).abs() < 1e-3
    }

    /// データフォルダの settings.json を読む (なければ既定値)
    pub fn load(dir: &std::path::Path) -> Settings {
        let mut s: Settings = crate::vfs::read_to_string(&dir.join("settings.json"))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        s.migrate();
        s
    }

    /// データフォルダの settings.json に書く
    pub fn save(&self, dir: &std::path::Path) {
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let _ = crate::vfs::write(&dir.join("settings.json"), s.as_bytes());
        }
    }

    /// 旧形式 (target_label / target_lap) で保存された設定をモード別の targets へ移行する
    pub fn migrate(&mut self) {
        if self.targets.is_empty() && !self.legacy_target_label.is_empty() {
            let t = Target::from_legacy_label(&self.legacy_target_label);
            if t != Target::None {
                self.targets.insert(self.last_mode, t);
            }
        }
        self.legacy_target_label.clear();
        self.countdown = self.countdown.min(3);
        self.indicator_ahead_step = self.indicator_ahead_step.clamp(0.1, 2.0);
        self.indicator_behind_step = self.indicator_behind_step.clamp(0.1, 2.0);
        if !(0.01..=0.5).contains(&self.weak_threshold) {
            self.weak_threshold = crate::nigate::DEFAULT_THRESHOLD;
        }
    }

    pub fn target(&self, mode: Mode) -> Target {
        self.targets.get(&mode).cloned().unwrap_or(Target::None)
    }

    pub fn set_target(&mut self, mode: Mode, target: Target) {
        if target == Target::None {
            self.targets.remove(&mode);
        } else {
            self.targets.insert(mode, target);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skin_pop_reads_as_modern() {
        // 試作でなくした「ポップ」で保存した設定も、ほかの設定を失わずに読める
        let s: Settings = serde_json::from_str(r#"{"skin":"Pop","miss_limit":5}"#).unwrap();
        assert_eq!(s.skin, Skin::Modern);
        assert_eq!(s.miss_limit, 5);
    }

    /// 前の版の設定 (ラップの音の高さだけがある) も読め、ほかの高さ・大きさはふつう
    #[test]
    fn sound_tones_from_older_settings() {
        use crate::sound::{Level, Tone};
        let s: Settings = serde_json::from_str(r#"{"lap_sound":"bell","lap_pitch":"high"}"#).unwrap();
        assert_eq!(s.lap_tone(), Tone { pitch: Level::High, volume: Level::Normal });
        assert_eq!(s.miss_tone(), Tone::NORMAL);
        assert_eq!(s.type_tone(), Tone::NORMAL);
        let v = serde_json::to_value(&s).unwrap();
        assert_eq!(v["lap_pitch"], "high");
        assert_eq!(v["miss_volume"], "normal");
    }

    #[test]
    fn target_secs_tracks_current_best() {
        assert_eq!(Target::Best.target_secs(Some(60.0)), Some(60.0));
        assert_eq!(Target::Best.target_secs(Some(55.123)), Some(55.123));
        assert_eq!(Target::Best.target_secs(None), None);
        assert_eq!(Target::BestMinus05.target_secs(Some(60.0)), Some(59.5));
        assert_eq!(Target::BestMinus10.target_secs(Some(60.0)), Some(59.0));
        assert_eq!(Target::BestMinus20.target_secs(Some(60.0)), Some(58.0));
        assert_eq!(Target::Level("SS".into()).target_secs(None), Some(56.0));
        assert_eq!(Target::Level("ZS".into()).target_secs(None), Some(10.0));
        assert_eq!(Target::None.target_secs(Some(50.0)), None);
    }

    #[test]
    fn migrate_legacy_target_label() {
        let json = r#"{"last_mode":"Kanji","target_lap":8.5,"target_label":"自己ベスト(K)"}"#;
        let mut s: Settings = serde_json::from_str(json).unwrap();
        s.migrate();
        assert_eq!(s.target(Mode::Kanji), Target::Best);
        assert_eq!(s.target(Mode::Kihon), Target::None);

        let json = r#"{"last_mode":"Kihon","target_lap":6.999,"target_label":"レベル SS"}"#;
        let mut s: Settings = serde_json::from_str(json).unwrap();
        s.migrate();
        assert_eq!(s.target(Mode::Kihon), Target::Level("SS".into()));
    }
}
