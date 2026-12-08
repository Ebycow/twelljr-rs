//! TWellJR (タイプウェル国語Ｒ ver2.2.3 の移植) の画面を持たない部分。
//!
//! 判定エンジン・語句データ・設定・記録の保存と集計をまとめる。画面は
//! `twelljr` (eframe/egui 版) と `twelljr-tauri` (Tauri 版) がそれぞれ持つ。

pub mod dtld;
pub mod engine;
pub mod history;
pub mod kana;
pub mod nigate;
pub mod paths;
pub mod practice;
pub mod records;
pub mod settings;
pub mod shell;
pub mod stats;
pub mod top99;
pub mod words;
