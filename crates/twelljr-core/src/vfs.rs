//! 記録・設定のファイルの読み書き。デスクトップは OS のファイル、Web 版はメモリ上のファイルにする。
//!
//! Web 版のファイルはページを開いたときに IndexedDB から [`put`] で入れ、書いたものは [`take_dirty`] で
//! 取り出して画面側が IndexedDB に書き戻す。パスは "/" 区切りの文字列をそのままキーにする。

use std::io;
use std::path::Path;
use std::time::SystemTime;

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use super::*;

    pub fn read(p: &Path) -> io::Result<Vec<u8>> {
        std::fs::read(p)
    }

    pub fn write(p: &Path, b: &[u8]) -> io::Result<()> {
        std::fs::write(p, b)
    }

    pub fn append(p: &Path, b: &[u8]) -> io::Result<()> {
        use std::io::Write;
        std::fs::OpenOptions::new().create(true).append(true).open(p)?.write_all(b)
    }

    pub fn rename(from: &Path, to: &Path) -> io::Result<()> {
        std::fs::rename(from, to)
    }

    pub fn create_dir_all(p: &Path) -> io::Result<()> {
        std::fs::create_dir_all(p)
    }

    pub fn exists(p: &Path) -> bool {
        p.exists()
    }

    pub fn modified(p: &Path) -> Option<SystemTime> {
        std::fs::metadata(p).and_then(|m| m.modified()).ok()
    }

    pub fn remove_file(p: &Path) -> io::Result<()> {
        std::fs::remove_file(p)
    }

    /// dir の下のファイル (サブフォルダの中も) を、dir からの "/" 区切りの相対パスで返す
    pub fn list_files(dir: &Path) -> Vec<String> {
        fn walk(base: &Path, rel: &str, out: &mut Vec<String>) {
            let Ok(rd) = std::fs::read_dir(base.join(rel)) else { return };
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                let r = if rel.is_empty() { name } else { format!("{rel}/{name}") };
                match e.file_type() {
                    Ok(t) if t.is_dir() => walk(base, &r, out),
                    Ok(t) if t.is_file() => out.push(r),
                    _ => {}
                }
            }
        }
        let mut out = Vec::new();
        walk(dir, "", &mut out);
        out.sort();
        out
    }

    /// 読み取り専用なら外す (原版の rtcSetFileAttr(..., 0))
    pub fn clear_readonly(p: &Path) {
        if let Ok(meta) = std::fs::metadata(p) {
            let mut perm = meta.permissions();
            if perm.readonly() {
                #[allow(clippy::permissions_set_readonly_false)]
                perm.set_readonly(false);
                let _ = std::fs::set_permissions(p, perm);
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod imp {
    use super::*;
    use std::cell::RefCell;
    use std::collections::{BTreeMap, BTreeSet};

    #[derive(Default)]
    struct Fs {
        files: BTreeMap<String, Vec<u8>>,
        /// 更新日時 (UNIX 時刻のミリ秒)。ドロップしたファイルだけ持つ
        mtime: BTreeMap<String, f64>,
        /// 書いた・消したファイル。画面側が IndexedDB に書き戻す
        dirty: BTreeSet<String>,
    }

    thread_local! {
        static FS: RefCell<Fs> = RefCell::default();
    }

    fn key(p: &Path) -> String {
        p.to_string_lossy().replace('\\', "/")
    }

    fn not_found() -> io::Error {
        io::Error::new(io::ErrorKind::NotFound, "ファイルがありません")
    }

    pub fn read(p: &Path) -> io::Result<Vec<u8>> {
        FS.with_borrow(|fs| fs.files.get(&key(p)).cloned()).ok_or_else(not_found)
    }

    pub fn write(p: &Path, b: &[u8]) -> io::Result<()> {
        let k = key(p);
        FS.with_borrow_mut(|fs| {
            fs.files.insert(k.clone(), b.to_vec());
            fs.mtime.remove(&k);
            fs.dirty.insert(k);
        });
        Ok(())
    }

    pub fn append(p: &Path, b: &[u8]) -> io::Result<()> {
        let k = key(p);
        FS.with_borrow_mut(|fs| {
            fs.files.entry(k.clone()).or_default().extend_from_slice(b);
            fs.dirty.insert(k);
        });
        Ok(())
    }

    pub fn rename(from: &Path, to: &Path) -> io::Result<()> {
        let (f, t) = (key(from), key(to));
        FS.with_borrow_mut(|fs| {
            let b = fs.files.remove(&f).ok_or_else(not_found)?;
            fs.files.insert(t.clone(), b);
            fs.dirty.insert(f);
            fs.dirty.insert(t);
            Ok(())
        })
    }

    /// フォルダは持たない (ファイルのパスに含まれるだけ)
    pub fn create_dir_all(_: &Path) -> io::Result<()> {
        Ok(())
    }

    pub fn exists(p: &Path) -> bool {
        FS.with_borrow(|fs| fs.files.contains_key(&key(p)))
    }

    pub fn modified(p: &Path) -> Option<SystemTime> {
        let ms = FS.with_borrow(|fs| fs.mtime.get(&key(p)).copied())?;
        Some(SystemTime::UNIX_EPOCH + std::time::Duration::from_millis(ms.max(0.0) as u64))
    }

    pub fn remove_file(p: &Path) -> io::Result<()> {
        let k = key(p);
        FS.with_borrow_mut(|fs| {
            fs.files.remove(&k).ok_or_else(not_found)?;
            fs.mtime.remove(&k);
            fs.dirty.insert(k);
            Ok(())
        })
    }

    /// dir の下のファイルを、dir からの "/" 区切りの相対パスで返す
    pub fn list_files(dir: &Path) -> Vec<String> {
        let prefix = format!("{}/", key(dir).trim_end_matches('/'));
        FS.with_borrow(|fs| fs.files.keys().filter_map(|k| k.strip_prefix(&prefix)).map(str::to_string).collect())
    }

    pub fn clear_readonly(_: &Path) {}

    /// 保存しておいたファイルを入れる (書き戻す対象にはしない)。mtime は UNIX 時刻のミリ秒
    pub fn put(path: &str, b: Vec<u8>, mtime: Option<f64>) {
        FS.with_borrow_mut(|fs| {
            fs.files.insert(path.to_string(), b);
            match mtime {
                Some(t) => fs.mtime.insert(path.to_string(), t),
                None => fs.mtime.remove(path),
            };
        });
    }

    /// ファイルを消す (書き戻す対象にもしない。ドロップしたファイルの後始末)
    pub fn forget(path: &str) {
        FS.with_borrow_mut(|fs| {
            fs.files.remove(path);
            fs.mtime.remove(path);
        });
    }

    /// 前に呼んでから書いた・消したファイル。消したものは None
    pub fn take_dirty() -> Vec<(String, Option<Vec<u8>>)> {
        FS.with_borrow_mut(|fs| {
            let dirty = std::mem::take(&mut fs.dirty);
            dirty.into_iter().map(|k| (k.clone(), fs.files.get(&k).cloned())).collect()
        })
    }

    /// 入っているファイルの一覧 (記録の書き出し用)
    pub fn list() -> Vec<String> {
        FS.with_borrow(|fs| fs.files.keys().cloned().collect())
    }
}

pub use imp::*;

pub fn read_to_string(p: &Path) -> io::Result<String> {
    String::from_utf8(read(p)?).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}
