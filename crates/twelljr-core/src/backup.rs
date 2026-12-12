//! 記録の引き継ぎ・バックアップ (原版にない機能)。データフォルダの中身をまるごと ZIP 1 つにまとめ、ZIP から戻す。
//!
//! ZIP の中は "TWellJR/" フォルダの下にデータフォルダと同じ並びで入れる。展開すればそのままデスクトップ版の
//! データフォルダとして使え、逆にデスクトップ版のデータフォルダを OS の機能で圧縮したものも読み込める
//! (どの階層にあっても、settings.json・sessions.json・records_*.json のあるフォルダを探して、そこから下を戻す)。
//!
//! 戻すときは、今のデータフォルダのファイルをバックアップの中身で置き換える (バックアップにないファイルは消す)。

use crate::records::ModeData;
use crate::words::Mode;
use std::io;
use std::path::Path;

/// ZIP の中のフォルダ名
pub const ROOT: &str = "TWellJR";

/// 読み込む ZIP の、展開したあとの大きさの上限 (壊れた ZIP や、記録でない大きなファイルを取り違えたとき用)
const MAX_TOTAL: u64 = 1 << 30;

/// バックアップに入れない・戻さないファイル (多重起動の確認用のロック、書きかけの一時ファイル、OS が作るファイル)
fn skipped(rel: &str) -> bool {
    let name = rel.rsplit('/').next().unwrap_or(rel);
    rel.split('/').any(|c| c == "__MACOSX")
        || name == "twelljr.lock"
        || name == ".DS_Store"
        || name == "Thumbs.db"
        || name == "desktop.ini"
        || name.starts_with("._")
        || name.ends_with(".tmp")
}

/// データフォルダの記録だと分かるファイル (ZIP の中でデータフォルダを探す目印)
fn is_marker(name: &str) -> bool {
    name == "settings.json" || name == "sessions.json" || Mode::ALL.iter().any(|m| name == format!("records_{}.json", m.file_key()))
}

/// バックアップの中身: データフォルダからの相対パス ("/" 区切り) と中身
pub type Files = Vec<(String, Vec<u8>)>;

/// データフォルダのファイルをすべて読む
pub fn collect(dir: &Path) -> io::Result<Files> {
    let mut out = Vec::new();
    for rel in crate::vfs::list_files(dir) {
        if skipped(&rel) {
            continue;
        }
        out.push((rel.clone(), crate::vfs::read(&dir.join(&rel))?));
    }
    Ok(out)
}

/// データフォルダのファイルを files で置き換える。先に書いてから、files にないファイルを消す
/// (途中で書けなくなっても、今の記録が消えたままにはならないように)
pub fn restore(dir: &Path, files: &Files) -> io::Result<()> {
    crate::vfs::create_dir_all(dir)?;
    for (rel, bytes) in files {
        let p = dir.join(rel);
        if let Some(parent) = p.parent() {
            crate::vfs::create_dir_all(parent)?;
        }
        crate::vfs::write(&p, bytes)?;
    }
    for rel in crate::vfs::list_files(dir) {
        if !skipped(&rel) && !files.iter().any(|(r, _)| *r == rel) {
            crate::vfs::remove_file(&dir.join(&rel))?;
        }
    }
    Ok(())
}

/// バックアップのファイル名 (TWellJR-backup-20261213-1530.zip)。before は戻す前に今の記録を残すとき
pub fn file_name(now: chrono::NaiveDateTime, before: bool) -> String {
    let what = if before { "before-restore" } else { "backup" };
    format!("TWellJR-{what}-{}.zip", now.format("%Y%m%d-%H%M%S"))
}

// ---- ZIP ----

fn dos_time(t: chrono::NaiveDateTime) -> (u16, u16) {
    use chrono::{Datelike, Timelike};
    let date = ((t.year().clamp(1980, 2107) - 1980) as u16) << 9 | (t.month() as u16) << 5 | t.day() as u16;
    let time = (t.hour() as u16) << 11 | (t.minute() as u16) << 5 | (t.second() / 2) as u16;
    (time, date)
}

fn u16le(v: &mut Vec<u8>, x: u16) {
    v.extend_from_slice(&x.to_le_bytes());
}

fn u32le(v: &mut Vec<u8>, x: u32) {
    v.extend_from_slice(&x.to_le_bytes());
}

/// ファイルを ZIP にする (Deflate で縮み、名前は UTF-8)。中は ROOT フォルダの下に入れる
pub fn to_zip(files: &Files, now: chrono::NaiveDateTime) -> io::Result<Vec<u8>> {
    let too_big = || io::Error::other("バックアップが大きすぎます (4GB まで)");
    let (time, date) = dos_time(now);
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (rel, bytes) in files {
        let name = format!("{ROOT}/{rel}");
        let crc = crc32fast::hash(bytes);
        let deflated = miniz_oxide::deflate::compress_to_vec(bytes, 6);
        // 縮まないものはそのまま入れる
        let (method, body): (u16, &[u8]) = if deflated.len() < bytes.len() { (8, &deflated) } else { (0, bytes) };
        let size = u32::try_from(bytes.len()).map_err(|_| too_big())?;
        let csize = u32::try_from(body.len()).map_err(|_| too_big())?;
        let offset = u32::try_from(out.len()).map_err(|_| too_big())?;
        let name_len = u16::try_from(name.len()).map_err(|_| io::Error::other("ファイル名が長すぎます"))?;
        // ローカルファイルヘッダ
        u32le(&mut out, 0x0403_4b50);
        u16le(&mut out, 20); // 展開に要る版 2.0
        u16le(&mut out, 0x0800); // 名前は UTF-8
        u16le(&mut out, method);
        u16le(&mut out, time);
        u16le(&mut out, date);
        u32le(&mut out, crc);
        u32le(&mut out, csize);
        u32le(&mut out, size);
        u16le(&mut out, name_len);
        u16le(&mut out, 0);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(body);
        // セントラルディレクトリ (作った OS は Unix とし、ファイルの属性を rw-r--r-- にする)
        u32le(&mut central, 0x0201_4b50);
        u16le(&mut central, 3 << 8 | 20);
        u16le(&mut central, 20);
        u16le(&mut central, 0x0800);
        u16le(&mut central, method);
        u16le(&mut central, time);
        u16le(&mut central, date);
        u32le(&mut central, crc);
        u32le(&mut central, csize);
        u32le(&mut central, size);
        u16le(&mut central, name_len);
        u16le(&mut central, 0); // 拡張フィールド
        u16le(&mut central, 0); // コメント
        u16le(&mut central, 0); // ディスク番号
        u16le(&mut central, 0); // 内部属性
        u32le(&mut central, 0o100644 << 16);
        u32le(&mut central, offset);
        central.extend_from_slice(name.as_bytes());
    }
    let count = u16::try_from(files.len()).map_err(|_| io::Error::other("ファイルが多すぎます"))?;
    let cd_offset = u32::try_from(out.len()).map_err(|_| too_big())?;
    let cd_size = u32::try_from(central.len()).map_err(|_| too_big())?;
    out.extend_from_slice(&central);
    u32le(&mut out, 0x0605_4b50);
    u16le(&mut out, 0);
    u16le(&mut out, 0);
    u16le(&mut out, count);
    u16le(&mut out, count);
    u32le(&mut out, cd_size);
    u32le(&mut out, cd_offset);
    u16le(&mut out, 0);
    Ok(out)
}

fn rd16(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn rd32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

/// ZIP の中のファイル (フォルダは除く): ZIP の中のパスと中身
fn unzip(b: &[u8]) -> Result<Files, String> {
    const BROKEN: &str = "ZIP ファイルが壊れています。";
    let not_zip = || "ZIP ファイルではありません。TWellJR のバックアップ (.zip) を選んでください。".to_string();
    // 終端レコードを後ろから探す (後ろにコメントが付いていることがある)
    let lo = b.len().saturating_sub(22 + 0xFFFF);
    let eocd = (lo..=b.len().saturating_sub(22)).rev().find(|&i| rd32(b, i) == Some(0x0605_4b50)).ok_or_else(not_zip)?;
    let count = rd16(b, eocd + 10).ok_or(BROKEN)? as usize;
    let cd_offset = rd32(b, eocd + 16).ok_or(BROKEN)?;
    if count == 0xFFFF || cd_offset == 0xFFFF_FFFF {
        return Err("大きすぎる ZIP (ZIP64) は読み込めません。".into());
    }
    let mut at = cd_offset as usize;
    let mut out = Vec::new();
    let mut total = 0u64;
    for _ in 0..count {
        if rd32(b, at) != Some(0x0201_4b50) {
            return Err(BROKEN.into());
        }
        let flags = rd16(b, at + 8).ok_or(BROKEN)?;
        let method = rd16(b, at + 10).ok_or(BROKEN)?;
        let crc = rd32(b, at + 16).ok_or(BROKEN)?;
        let csize = rd32(b, at + 20).ok_or(BROKEN)? as usize;
        let size = rd32(b, at + 24).ok_or(BROKEN)? as usize;
        let name_len = rd16(b, at + 28).ok_or(BROKEN)? as usize;
        let extra_len = rd16(b, at + 30).ok_or(BROKEN)? as usize;
        let comment_len = rd16(b, at + 32).ok_or(BROKEN)? as usize;
        let local = rd32(b, at + 42).ok_or(BROKEN)? as usize;
        let raw_name = b.get(at + 46..at + 46 + name_len).ok_or(BROKEN)?;
        at += 46 + name_len + extra_len + comment_len;
        // 名前: UTF-8 の印があるか UTF-8 として読めればそのまま、なければ Windows の日本語 (Shift_JIS)
        let name = match std::str::from_utf8(raw_name) {
            Ok(s) => s.to_string(),
            Err(_) if flags & 0x0800 != 0 => return Err(BROKEN.into()),
            Err(_) => encoding_rs::SHIFT_JIS.decode_without_bom_handling(raw_name).0.into_owned(),
        }
        .replace('\\', "/");
        if name.ends_with('/') {
            continue;
        }
        if flags & 1 != 0 {
            return Err("パスワード付きの ZIP は読み込めません。".into());
        }
        if csize == 0xFFFF_FFFF || size == 0xFFFF_FFFF {
            return Err("大きすぎる ZIP (ZIP64) は読み込めません。".into());
        }
        total += size as u64;
        if total > MAX_TOTAL {
            return Err("ZIP の中身が大きすぎます。".into());
        }
        if rd32(b, local) != Some(0x0403_4b50) {
            return Err(BROKEN.into());
        }
        let start = local + 30 + rd16(b, local + 26).ok_or(BROKEN)? as usize + rd16(b, local + 28).ok_or(BROKEN)? as usize;
        let body = b.get(start..start + csize).ok_or(BROKEN)?;
        let data = match method {
            0 => body.to_vec(),
            8 => miniz_oxide::inflate::decompress_to_vec_with_limit(body, size).map_err(|_| BROKEN.to_string())?,
            _ => return Err("この ZIP の圧縮方式には対応していません。".into()),
        };
        if data.len() != size || crc32fast::hash(&data) != crc {
            return Err(BROKEN.into());
        }
        out.push((name, data));
    }
    Ok(out)
}

/// ZIP からバックアップの中身を取り出す。データフォルダにあたるフォルダを探し、その下のファイルをそこからの相対パスにする。
/// 記録のファイルが読めなければ、戻すと記録が消えてしまうので受け付けない
pub fn from_zip(b: &[u8]) -> Result<Files, String> {
    let entries = unzip(b)?;
    // パスの部品に "." や ".." があるもの、空の部品があるもの (先頭の "/" など) は使わない
    let parts = |n: &str| -> Option<Vec<String>> {
        let v: Vec<String> = n.split('/').map(str::to_string).collect();
        v.iter().all(|c| !c.is_empty() && c != "." && c != "..").then_some(v)
    };
    let entries: Vec<(Vec<String>, Vec<u8>)> = entries.into_iter().filter(|(n, _)| !skipped(n)).filter_map(|(n, d)| Some((parts(&n)?, d))).collect();
    // 目印のファイルのうち、いちばん浅いところにあるもののフォルダをデータフォルダとする
    let root = entries
        .iter()
        .filter(|(p, _)| p.last().is_some_and(|n| is_marker(n)))
        .map(|(p, _)| p[..p.len() - 1].to_vec())
        .min_by_key(Vec::len)
        .ok_or("TWellJR の記録が見つかりません。TWellJR のバックアップ (.zip) を選んでください。")?;
    let files: Files = entries.into_iter().filter(|(p, _)| p.len() > root.len() && p.starts_with(&root)).map(|(p, d)| (p[root.len()..].join("/"), d)).collect();
    for (rel, bytes) in &files {
        let ok = if rel == "settings.json" {
            serde_json::from_slice::<serde_json::Value>(bytes).is_ok_and(|v| v.is_object())
        } else if rel == "sessions.json" {
            serde_json::from_slice::<Vec<crate::records::Session>>(bytes).is_ok()
        } else if is_marker(rel) {
            serde_json::from_slice::<ModeData>(bytes).is_ok()
        } else {
            true
        };
        if !ok {
            return Err(format!("{rel} が読めません。バックアップが壊れているかもしれません。"));
        }
    }
    Ok(files)
}

/// バックアップに入っている記録の数 (戻す前の確認に出す)
#[derive(Debug, Default, PartialEq)]
pub struct Counts {
    /// モードごとの (練習回数, 完走した回数)。Mode::ALL の順
    pub modes: [(usize, usize); 4],
    /// 起動の記録の数
    pub sessions: usize,
    pub has_settings: bool,
}

impl Counts {
    pub fn of(files: &Files) -> Counts {
        let get = |name: &str| files.iter().find(|(r, _)| r == name).map(|(_, b)| b.as_slice());
        let mut c = Counts { has_settings: get("settings.json").is_some(), ..Default::default() };
        for (i, m) in Mode::ALL.iter().enumerate() {
            if let Some(d) = get(&format!("records_{}.json", m.file_key())).and_then(|b| serde_json::from_slice::<ModeData>(b).ok()) {
                c.modes[i] = (d.trials.len(), d.trials.iter().filter(|t| t.time.is_some()).count());
            }
        }
        c.sessions = get("sessions.json").and_then(|b| serde_json::from_slice::<Vec<serde_json::Value>>(b).ok()).map_or(0, |v| v.len());
        c
    }
}

/// Base64 (画面からファイルの中身を JSON で受け取るとき)。"data:...;base64," が付いていれば外す
pub fn decode_base64(s: &str) -> Option<Vec<u8>> {
    let s = s.split_once(";base64,").map_or(s, |(_, b)| b);
    let val = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return None,
        } as u32)
    };
    let digits: Vec<u8> = s.bytes().filter(|c| !c.is_ascii_whitespace() && *c != b'=').collect();
    if digits.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::with_capacity(digits.len() * 3 / 4);
    for chunk in digits.chunks(4) {
        let mut n = 0u32;
        for (i, &c) in chunk.iter().enumerate() {
            n |= val(c)? << (18 - 6 * i);
        }
        out.extend_from_slice(&n.to_be_bytes()[1..chunk.len()]);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now() -> chrono::NaiveDateTime {
        chrono::NaiveDate::from_ymd_opt(2026, 12, 13).unwrap().and_hms_opt(15, 30, 4).unwrap()
    }

    fn sample() -> Files {
        vec![
            ("settings.json".into(), br#"{"zoom":1.0}"#.to_vec()),
            ("sessions.json".into(), b"[]".to_vec()),
            ("records_KHJY.json".into(), br#"{"trials":[]}"#.to_vec()),
            ("JR起動ログ/2612Boot.txt".into(), "2026/12/13 起動\r\n".repeat(50).into_bytes()),
        ]
    }

    #[test]
    fn zip_round_trip() {
        let z = to_zip(&sample(), now()).unwrap();
        assert_eq!(from_zip(&z).unwrap(), sample());
        // 中は TWellJR フォルダの下
        assert!(unzip(&z).unwrap().iter().all(|(n, _)| n.starts_with("TWellJR/")));
    }

    #[test]
    fn finds_data_folder_at_any_depth_and_skips_os_files() {
        let files: Files = vec![
            ("Application Support/TWellJR/settings.json".into(), b"{}".to_vec()),
            ("Application Support/TWellJR/JRTOP99/a.txt".into(), b"x".to_vec()),
            ("Application Support/TWellJR/.DS_Store".into(), b"x".to_vec()),
            ("Application Support/TWellJR/twelljr.lock".into(), Vec::new()),
            ("Application Support/other.txt".into(), b"x".to_vec()),
            ("__MACOSX/Application Support/TWellJR/._settings.json".into(), b"x".to_vec()),
        ];
        // to_zip は ROOT を付けるので、それごと外した形で比べる
        let got = from_zip(&to_zip(&files, now()).unwrap()).unwrap();
        assert_eq!(got, vec![("settings.json".to_string(), b"{}".to_vec()), ("JRTOP99/a.txt".to_string(), b"x".to_vec())]);
    }

    #[test]
    fn rejects_non_backup() {
        assert!(from_zip(b"hello").is_err());
        let z = to_zip(&vec![("readme.txt".into(), b"x".to_vec())], now()).unwrap();
        assert!(from_zip(&z).unwrap_err().contains("見つかりません"));
        let z = to_zip(&vec![("records_KNJ.json".into(), b"{broken".to_vec())], now()).unwrap();
        assert!(from_zip(&z).unwrap_err().contains("records_KNJ.json"));
        let z = to_zip(&vec![("../settings.json".into(), b"{}".to_vec())], now()).unwrap();
        // ROOT/../settings.json は使わない
        assert!(from_zip(&z).is_err());
    }

    #[test]
    fn detects_corruption() {
        let mut z = to_zip(&sample(), now()).unwrap();
        // 1 つ目のファイルの中身を書き換える (ローカルヘッダ 30 バイト + 名前のあと)
        let at = 30 + "TWellJR/settings.json".len();
        z[at] ^= 0xFF;
        assert!(from_zip(&z).is_err());
    }

    #[test]
    fn counts_records() {
        let files: Files = vec![
            ("settings.json".into(), b"{}".to_vec()),
            ("sessions.json".into(), b"[{},{}]".to_vec()),
        ];
        let c = Counts::of(&files);
        assert_eq!(c, Counts { modes: [(0, 0); 4], sessions: 2, has_settings: true });
    }

    #[test]
    fn base64() {
        assert_eq!(decode_base64("data:application/zip;base64,SGVsbG8=").unwrap(), b"Hello");
        assert_eq!(decode_base64("SGVsbG8h").unwrap(), b"Hello!");
        assert_eq!(decode_base64("SGk").unwrap(), b"Hi");
        assert_eq!(decode_base64("").unwrap(), b"");
        assert!(decode_base64("S").is_none());
        assert!(decode_base64("SG*k").is_none());
    }

    #[test]
    fn file_names() {
        assert_eq!(file_name(now(), false), "TWellJR-backup-20261213-153004.zip");
        assert_eq!(file_name(now(), true), "TWellJR-before-restore-20261213-153004.zip");
    }
}
