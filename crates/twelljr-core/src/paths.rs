//! データフォルダと多重起動の確認。

use std::path::{Path, PathBuf};

/// 記録を置くフォルダ。実行ファイルの隣に "TWellJR-data" フォルダがあればそれを使う (ポータブル運用)。
/// なければ OS のユーザーデータフォルダ (macOS: ~/Library/Application Support/TWellJR)。
/// Web 版はメモリ上のファイル (vfs) の "/TWellJR"
#[cfg(target_arch = "wasm32")]
pub fn data_dir() -> PathBuf {
    PathBuf::from("/TWellJR")
}

#[cfg(not(target_arch = "wasm32"))]
pub fn data_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let p = dir.join("TWellJR-data");
        if p.is_dir() {
            return p;
        }
    }
    directories::ProjectDirs::from("", "", "TWellJR")
        .map(|d| d.data_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("TWellJR-data"))
}

/// 同じデータフォルダを使う TWellJR がもう動いていれば None。動いている間は返したファイルのロックを持ち続ける
/// (原版は App.PrevInstance で調べる。移植版は記録ファイルを守るためデータフォルダ単位にする)。
/// egui 版と Tauri 版も同じロックを使うので、同時には動かない
#[cfg(not(target_arch = "wasm32"))]
pub fn single_instance(dir: &Path) -> Option<Option<std::fs::File>> {
    let _ = std::fs::create_dir_all(dir);
    let Ok(f) = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(dir.join("twelljr.lock")) else {
        // ロックファイルを作れない (読み取り専用など) ときは調べずに起動する
        return Some(None);
    };
    match f.try_lock() {
        Ok(()) => Some(Some(f)),
        Err(std::fs::TryLockError::WouldBlock) => None,
        Err(_) => Some(None),
    }
}

/// ヘルプの ReadMe (frmMain.mnuReadMe_Click): 実行ファイルの隣の ReadMe.txt。
/// macOS の .app では Contents/Resources、ポータブルでなければデータフォルダも探す。Web 版にはない
#[cfg(target_arch = "wasm32")]
pub fn readme(_: &Path) -> Option<PathBuf> {
    None
}

#[cfg(not(target_arch = "wasm32"))]
pub fn readme(data_dir: &Path) -> Option<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(d) = exe.parent()
    {
        dirs.push(d.to_path_buf());
        dirs.push(d.join("../Resources"));
    }
    dirs.push(data_dir.to_path_buf());
    dirs.iter().map(|d| d.join("ReadMe.txt")).find(|p| p.is_file())
}
