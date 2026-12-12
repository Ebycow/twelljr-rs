//! TWellJR の画面に依らない部分。デスクトップ版 (src-tauri) と Web 版で共用する。
//!
//! * [`state`] … メイン画面の状態と練習の流れ ([`state::Core`])
//! * [`menu`] … メニューバーと右クリックメニューの定義
//! * [`win`] … メイン画面から開く画面の種類
//! * [`views`] … 別の画面へ送る中身
//! * [`nigate`] … 苦手語句練習の進行
//! * [`backup`] … 記録の引き継ぎ・バックアップ (ZIP の保存と、ZIP から戻す)
//!
//! 判定・記録・集計そのものは twelljr-core にある。

pub mod backup;
pub mod menu;
pub mod nigate;
pub mod state;
pub mod views;
pub mod win;
