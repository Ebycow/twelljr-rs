//! 記録の引き継ぎ・バックアップ (その他の設定の画面から)。ZIP の形は twelljr-core の backup にある。
//!
//! 戻すときは 2 段: 選んだ ZIP を [`Core::backup_check`] で確かめて中身を見せ、「置き換える」で [`Core::backup_restore`]。
//! 置き換える前に今の記録も ZIP にして渡すので、間違えて戻しても元に戻せる。

use crate::state::Core;
use chrono::Local;
use serde_json::{Value, json};
use twelljr_core::backup::{self, Counts};
use twelljr_core::words::Mode;

impl Core {
    /// 今の記録と設定を ZIP にして渡す (デスクトップ版は「ダウンロード」フォルダ、Web 版はダウンロード)。
    /// 渡した先 (Web 版はファイル名) か、失敗したときの説明
    pub fn backup_save(&mut self, before_restore: bool) -> Result<String, String> {
        self.save_settings();
        let dir = self.store.dir().to_path_buf();
        let files = backup::collect(&dir).map_err(|e| format!("記録を読めませんでした: {e}"))?;
        let now = Local::now().naive_local();
        let zip = backup::to_zip(&files, now).map_err(|e| e.to_string())?;
        twelljr_core::shell::save_file(&backup::file_name(now, before_restore), &zip).map_err(|e| format!("バックアップを保存できませんでした: {e}"))
    }

    /// 選んだ ZIP を確かめる。読めれば中身を覚えておき、今の記録と並べた数を返す。
    /// { ok: true, rows: [[モード, 練習回数, 完走, 今の練習回数, 今の完走], ...], sessions, curSessions, settings } か { error }
    pub fn backup_check(&mut self, zip: &[u8]) -> Value {
        self.restore_pending = None;
        let files = match backup::from_zip(zip) {
            Ok(f) => f,
            Err(e) => return json!({ "error": e }),
        };
        let c = Counts::of(&files);
        let rows: Vec<Value> = Mode::ALL
            .iter()
            .zip(c.modes)
            .map(|(&m, (n, done))| {
                let cur = &self.store.modes[&m].trials;
                json!([m.name(), n, done, cur.len(), cur.iter().filter(|t| t.time.is_some()).count()])
            })
            .collect();
        self.restore_pending = Some(files);
        json!({ "ok": true, "rows": rows, "sessions": c.sessions, "curSessions": self.store.sessions.len(), "settings": c.has_settings })
    }

    /// 選んだ ZIP の中身で記録と設定を置き換える。先に今の記録を ZIP にして渡し、それができなければ置き換えない。
    /// 置き換えたら記録・設定を読み直す (開いている画面と、今回の起動の記録はそのまま)
    pub fn backup_restore(&mut self) -> Result<(), String> {
        let files = self.restore_pending.take().ok_or("バックアップをもう一度選んでください。")?;
        self.backup_save(true).map_err(|e| format!("{e}\n今の記録を残せないので、置き換えませんでした。"))?;
        let dir = self.store.dir().to_path_buf();
        backup::restore(&dir, &files).map_err(|e| format!("記録を書き込めませんでした: {e}"))?;
        let open_windows = std::mem::take(&mut self.open_windows);
        let mut session = self.store.current_session.clone();
        let mut next = Core::new(dir);
        // 同じ起動のうちに取ったバックアップなら今回の起動の記録が入っているので、二重にしない
        next.store.sessions.retain(|s| s.start != session.start);
        session.end = Local::now().naive_local();
        next.store.current_session = session;
        next.open_windows = open_windows;
        next.first_run = false;
        *self = next;
        self.message("バックアップから記録と設定を戻しました。", false);
        Ok(())
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::win::Win;

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("twelljr-backup-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn check_then_restore_replaces_data() {
        // 戻すほうの記録: ローマ字表示設定を変えた settings.json と、よそのファイル
        let src = temp_dir("src");
        let mut a = Core::new(src.clone());
        a.settings.countdown = 1;
        a.save_settings();
        std::fs::create_dir_all(src.join("JRTOP99")).unwrap();
        std::fs::write(src.join("JRTOP99/top.txt"), "top").unwrap();
        let zip = backup::to_zip(&backup::collect(&src).unwrap(), Local::now().naive_local()).unwrap();

        let dst = temp_dir("dst");
        let mut b = Core::new(dst.clone());
        b.save_settings();
        std::fs::write(dst.join("old.txt"), "old").unwrap();
        b.open_windows.insert(Win::Settings);
        let v = b.backup_check(&zip);
        assert_eq!(v["ok"], true, "{v}");
        assert_eq!(v["rows"].as_array().unwrap().len(), 4);
        // ここでは「置き換える前の記録」をダウンロードフォルダに書いてしまうので、中身だけ置き換えて確かめる
        let files = b.restore_pending.take().unwrap();
        backup::restore(&dst, &files).unwrap();
        assert_eq!(std::fs::read_to_string(dst.join("JRTOP99/top.txt")).unwrap(), "top");
        assert!(!dst.join("old.txt").exists());
        assert_eq!(Core::new(dst.clone()).settings.countdown, 1);

        assert!(b.backup_check(b"not a zip")["error"].is_string());
        assert!(b.restore_pending.is_none());
        let _ = std::fs::remove_dir_all(&src);
        let _ = std::fs::remove_dir_all(&dst);
    }
}
