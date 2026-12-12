//! TWellJR (タイプウェル国語Ｒ ver2.2.3 の移植) の画面を持たない部分。
//!
//! 判定エンジン・語句データ・設定・記録の保存と集計をまとめる。画面は
//! `twelljr-tauri` (Tauri 版) と `twelljr-web` (Web 版) がそれぞれ持つ。

pub mod backup;
pub mod detail;
pub mod dtld;
pub mod fonts;
pub mod engine;
pub mod heavy;
pub mod history;
pub mod kana;
pub mod nigate;
pub mod paths;
pub mod practice;
pub mod ranking;
pub mod records;
pub mod reference;
pub mod settings;
pub mod shell;
pub mod sound;
pub mod sougou;
pub mod stats;
pub mod top99;
pub mod vfs;
pub mod words;
