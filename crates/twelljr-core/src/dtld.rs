//! 原版のリプレイファイル `Dtld{KHJY,KTKN,KNJ,KTWZ}.log` の読み込み (外部リプレイ)。
//!
//! 中身は frmMain の m324 (FormD では m280) と同じ型のレコード 4 件を VB の `Put` でそのまま書いたもの。
//! 0 = 前回、1 = 最高、2 = 1-4ミス最高、3 = ノーミス最高 (frmMain.proc_50F394 / proc_51201C)。
//! 1 件の並び (可変長文字列は 2 バイトの長さ + CP932 の中身):
//!
//! | 位置 (メモリ上) | 型 | 中身 |
//! |---|---|---|
//! | m0 | String × 400 | 出題のローマ字 1 文字ずつ (区切りは `_`) |
//! | m1600 | Single × 400 | 1 打ごとの ms |
//! | m3200 | Long × 400 | 位置 → 語番号 (区切りは 400) |
//! | m4800 | Single × 400 | ミスロス ms (> 0 でミス) |
//! | m6400 | String × 400 | 出題のパターン文字 (g_630028) |
//! | m8000 | Single | 合計タイム (秒) |
//! | m8004 | Single × 8 | ラップ (秒) |
//! | m8036 | Long | ミス回数 |
//! | m8040 | String × 201 | 語の表示 |
//! | m8844 | Integer (+ 2 バイト) | 保存した時点の順位 (0 始まり) |

use crate::engine::LEN;
use crate::records::{TrialRecord, WordHit};
use crate::words::Mode;
use std::path::Path;

/// 1 ファイルのレコード数
pub const RECORDS: usize = 4;
/// 外部リプレイで開くレコード (最高記録。frmMain.Form_Load で g_6300C8 = 1)
pub const BEST: usize = 1;

/// ファイル名からモードを決める (frmMain.Form_Load の Like "*DtldKHJY.log" など。大文字・小文字は問わない)
pub fn mode_of(path: &Path) -> Option<Mode> {
    let name = path.file_name()?.to_string_lossy().to_ascii_lowercase();
    [("dtldkhjy.log", Mode::Kihon), ("dtldktkn.log", Mode::Katakana), ("dtldknj.log", Mode::Kanji), ("dtldktwz.log", Mode::Kotowaza)]
        .into_iter()
        .find(|(s, _)| name.ends_with(s))
        .map(|(_, m)| m)
}

struct Reader<'a> {
    b: &'a [u8],
    o: usize,
}

impl Reader<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        let s = self.b.get(self.o..self.o + n)?;
        self.o += n;
        Some(s)
    }
    fn u16(&mut self) -> Option<u16> {
        self.take(2).map(|s| u16::from_le_bytes([s[0], s[1]]))
    }
    fn i32(&mut self) -> Option<i32> {
        self.take(4).map(|s| i32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }
    fn f32(&mut self) -> Option<f32> {
        self.take(4).map(|s| f32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }
    fn string(&mut self) -> Option<String> {
        let n = self.u16()? as usize;
        Some(cp932(self.take(n)?))
    }
    fn strings(&mut self, n: usize) -> Option<Vec<String>> {
        (0..n).map(|_| self.string()).collect()
    }
}

/// CP932 (Shift_JIS) を UTF-8 にする
fn cp932(b: &[u8]) -> String {
    encoding_rs::SHIFT_JIS.decode_without_bom_handling(b).0.into_owned()
}

/// 1 件分の生データ
#[derive(Debug, Clone)]
pub struct Raw {
    pub ch: Vec<String>,
    pub key_ms: Vec<f32>,
    pub word_of: Vec<i32>,
    pub loss: Vec<f32>,
    pub pat: Vec<String>,
    pub time: f32,
    pub laps: [f32; 8],
    pub misses: i32,
    pub words: Vec<String>,
    pub rank: i16,
}

fn read_one(r: &mut Reader) -> Option<Raw> {
    let ch = r.strings(LEN)?;
    let key_ms = (0..LEN).map(|_| r.f32()).collect::<Option<Vec<_>>>()?;
    let word_of = (0..LEN).map(|_| r.i32()).collect::<Option<Vec<_>>>()?;
    let loss = (0..LEN).map(|_| r.f32()).collect::<Option<Vec<_>>>()?;
    let pat = r.strings(LEN)?;
    let time = r.f32()?;
    let mut laps = [0.0; 8];
    for l in &mut laps {
        *l = r.f32()?;
    }
    let misses = r.i32()?;
    let words = r.strings(201)?;
    let rank = r.u16()? as i16;
    r.take(2)?;
    Some(Raw { ch, key_ms, word_of, loss, pat, time, laps, misses, words, rank })
}

/// ファイルの中身を 4 件に分ける。足りなければ None。
/// 後ろの余りは見ない (VB の Binary モードは前より短く書いても切り詰めないので、前の中身が残っていることがある)
pub fn parse(b: &[u8]) -> Option<Vec<Raw>> {
    let mut r = Reader { b, o: 0 };
    (0..RECORDS).map(|_| read_one(&mut r)).collect()
}

impl Raw {
    /// 記録詳細で開ける形にする。タイムが入っていない (まだ記録のない) レコードは None
    pub fn to_record(&self, mode: Mode, date: chrono::NaiveDateTime) -> Option<TrialRecord> {
        // NaN も弾く
        if self.time.is_nan() || self.time <= 0.0 || self.ch.iter().any(|c| c.chars().count() != 1) {
            return None;
        }
        let ms3 = |v: f32| (v as f64 * 1000.0).round() / 1000.0;
        let text: String = self.ch.concat();
        let key_ms: Vec<u32> = self.key_ms.iter().map(|&v| v.max(0.0).round() as u32).collect();
        let loss_ms: Vec<i32> = self.loss.iter().map(|&v| if v > 0.0 { v.round() as i32 } else { -1 }).collect();
        // 語ごとの打鍵時間 (m3200 の語番号でまとめる。400 は区切り)
        let mut words = Vec::new();
        let chars: Vec<char> = text.chars().collect();
        let mut i = 0;
        while i < LEN {
            let w = self.word_of[i];
            if !(0..400).contains(&w) {
                i += 1;
                continue;
            }
            let start = i;
            while i < LEN && self.word_of[i] == w {
                i += 1;
            }
            let idx = start..i;
            words.push(WordHit {
                word: usize::MAX,
                start: start as u16,
                display: self.words.get(w as usize).cloned().unwrap_or_default(),
                romaji: chars[idx.clone()].iter().collect(),
                time: idx.clone().map(|p| key_ms[p] as f64 / 1000.0).sum(),
                keys: idx.len() as u16,
                missed: idx.clone().any(|p| loss_ms[p] > 0),
            });
        }
        Some(TrialRecord {
            mode,
            date,
            time: Some(ms3(self.time)),
            laps: self.laps.iter().map(|&l| ms3(l)).collect(),
            misses: self.misses.max(0) as u32,
            backspace: false,
            key_ms,
            words,
            miss_chars: (0..LEN).filter(|&p| loss_ms[p] > 0).map(|p| (p as u16, chars[p], '?')).collect(),
            replay: Vec::new(),
            text,
            kana: Vec::new(),
            memo: String::new(),
            pat: self.pat.iter().map(|s| s.chars().next().unwrap_or('0')).collect(),
            loss_ms,
            miss_limit: None,
            abort_secs: None,
            rank_at: Some(self.rank.clamp(0, 100) as u16),
            zy_skip: Some(Vec::new()),
        })
    }
}

/// 外部リプレイファイルを読み、最高記録のレコードを返す。読めなければ None
/// (原版はこのとき「ファイルを読み込めませんでした。」を出して終了する)
pub fn load(path: &Path) -> Option<TrialRecord> {
    let mode = mode_of(path)?;
    let b = std::fs::read(path).ok()?;
    let recs = parse(&b)?;
    // 記録した日時はファイルにないので、ファイルの更新日時を使う
    let date = std::fs::metadata(path)
        .and_then(|m| m.modified())
        .map(|t| chrono::DateTime::<chrono::Local>::from(t).naive_local())
        .unwrap_or_else(|_| chrono::Local::now().naive_local());
    recs[BEST].to_record(mode, date)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// テスト用に 1 件を書き出す (VB の Put と同じ並び)
    fn put(out: &mut Vec<u8>, text: &str, time: f32, words: &[&str], rank: i16) {
        let chars: Vec<char> = text.chars().collect();
        let s = |out: &mut Vec<u8>, v: &[u8]| {
            out.extend((v.len() as u16).to_le_bytes());
            out.extend(v);
        };
        for i in 0..LEN {
            s(out, chars.get(i).map(|c| c.to_string()).unwrap_or_default().as_bytes());
        }
        for _ in 0..LEN {
            out.extend((time * 1000.0 / LEN as f32).to_le_bytes());
        }
        let mut w = 0;
        for i in 0..LEN {
            let v = if chars.get(i) == Some(&'_') {
                if i > 0 {
                    w += 1;
                }
                400
            } else {
                w
            };
            out.extend((v as i32).to_le_bytes());
        }
        for i in 0..LEN {
            out.extend((if i == 3 { 120.0f32 } else { 0.0 }).to_le_bytes());
        }
        for _ in 0..LEN {
            s(out, b"0");
        }
        out.extend(time.to_le_bytes());
        for _ in 0..8 {
            out.extend((time / 8.0).to_le_bytes());
        }
        out.extend(2i32.to_le_bytes());
        for i in 0..201 {
            s(out, words.get(i).map_or(&b""[..], |w| w.as_bytes()));
        }
        out.extend(rank.to_le_bytes());
        out.extend([0u8, 0]);
    }

    #[test]
    fn parses_four_records() {
        let text: String = "abcde_fgh_".repeat(40);
        let mut b = Vec::new();
        put(&mut b, &text, 0.0, &[], 0);
        put(&mut b, &text, 52.4, &["abc", "fgh"], 4);
        put(&mut b, &text, 0.0, &[], 0);
        put(&mut b, &text, 0.0, &[], 0);
        let v = parse(&b).unwrap();
        assert_eq!(v.len(), 4);
        let date = chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap().and_hms_opt(0, 0, 0).unwrap();
        assert!(v[0].to_record(Mode::Kihon, date).is_none());
        let r = v[BEST].to_record(Mode::Kihon, date).unwrap();
        // Single の 52.4 は 52.400001… なので ms で丸める
        assert_eq!(r.time, Some(52.4));
        assert_eq!(r.text.len(), LEN);
        assert_eq!(r.misses, 2);
        assert_eq!(r.rank_at, Some(4));
        assert_eq!(r.loss_ms[3], 120);
        assert_eq!(r.loss_ms[0], -1);
        assert_eq!(r.words[0].display, "abc");
        assert_eq!(r.words[0].keys, 5);
        assert!(r.words[0].missed);
        assert_eq!(r.words[1].display, "fgh");
        // 1 バイト足りなければ読まない
        assert!(parse(&b[..b.len() - 1]).is_none());
    }

    #[test]
    fn mode_from_name() {
        assert_eq!(mode_of(Path::new("/x/DtldKNJ.log")), Some(Mode::Kanji));
        assert_eq!(mode_of(Path::new("C:/x/DTLDKTWZ.LOG")), Some(Mode::Kotowaza));
        assert_eq!(mode_of(Path::new("/x/copyDtldKHJY.log")), Some(Mode::Kihon));
        assert_eq!(mode_of(Path::new("/x/TimeKHJY.log")), None);
    }

    /// 原版を Wine で動かして作ったファイル (リポジトリの外。あれば読む)
    #[test]
    fn reads_original_file_if_present() {
        let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../analysis/wine-run/DtldKHJY.log");
        let Ok(b) = std::fs::read(&p) else { return };
        let v = parse(&b).expect("原版の Dtld を読めること");
        let date = chrono::Local::now().naive_local();
        let r = v[BEST].to_record(Mode::Kihon, date).unwrap();
        assert_eq!(r.time, Some(52.4));
        assert_eq!(r.misses, 19);
        assert!(r.text.starts_with("hadakeru_"));
        assert_eq!(r.words[0].display, "はだける");
        assert_eq!(r.words[1].display, "ポケット");
    }
}
