//! 語句データ。TWellJR.exe の Jou/Kata/Kan/Koto モジュールから抽出したもの
//! (tools/extract_words.py)。各語は (表示, ローマ字, パターン[, ローマ字候補]) 。

use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Mode {
    Kihon,
    Katakana,
    Kanji,
    Kotowaza,
}

impl Mode {
    pub const ALL: [Mode; 4] = [Mode::Kihon, Mode::Katakana, Mode::Kanji, Mode::Kotowaza];

    /// 元ソフトの g_630083 の値
    pub fn index(self) -> usize {
        match self {
            Mode::Kihon => 0,
            Mode::Katakana => 1,
            Mode::Kanji => 2,
            Mode::Kotowaza => 3,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Mode::Kihon => "基本常用語",
            Mode::Katakana => "カタカナ語",
            Mode::Kanji => "漢字",
            Mode::Kotowaza => "慣用句・ことわざ",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            Mode::Kihon => "基本常用",
            Mode::Katakana => "カタカナ",
            Mode::Kanji => "漢字",
            Mode::Kotowaza => "慣用こと",
        }
    }

    pub fn file_key(self) -> &'static str {
        match self {
            Mode::Kihon => "KHJY",
            Mode::Katakana => "KTKN",
            Mode::Kanji => "KNJ",
            Mode::Kotowaza => "KTWZ",
        }
    }

    /// 青色表示（国名・首都名 / 都道府県・市名）になる語番号の下限。
    /// Start_Click: `(idx > 2805 And mode = 1)`, `(idx > 2520 And mode = 2)`
    pub fn is_blue(self, idx: usize) -> bool {
        match self {
            Mode::Katakana => idx > 2805,
            Mode::Kanji => idx > 2520,
            _ => false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Word {
    pub display: String,
    pub romaji: String,
    pub pattern: String,
    /// 「っちょ」系の語は設定 (ちゃ行の表記) でローマ字が変わる: [tty, cch, ccy]
    pub variants: Option<[String; 3]>,
}

impl Word {
    /// cha_style: 元ソフトの g_6300BB (0..=2)
    pub fn romaji_for(&self, cha_style: u8) -> &str {
        match &self.variants {
            Some(v) => &v[(cha_style as usize).min(2)],
            None => &self.romaji,
        }
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RawWord {
    Plain(String, String, String),
    Variant(String, String, String, Vec<String>),
}

pub struct WordDb {
    lists: [Vec<Word>; 4],
}

impl WordDb {
    pub fn load() -> Self {
        let raw: std::collections::HashMap<String, Vec<RawWord>> =
            serde_json::from_str(include_str!("../assets/words.json")).expect("words.json");
        let conv = |key: &str| -> Vec<Word> {
            raw[key]
                .iter()
                .map(|w| match w {
                    RawWord::Plain(d, r, p) => Word {
                        display: d.clone(),
                        romaji: r.clone(),
                        pattern: p.clone(),
                        variants: None,
                    },
                    RawWord::Variant(d, r, p, v) => Word {
                        display: d.clone(),
                        romaji: r.clone(),
                        pattern: p.clone(),
                        variants: Some([v[0].clone(), v[1].clone(), v[2].clone()]),
                    },
                })
                .collect()
        };
        WordDb {
            lists: [conv("kihon"), conv("katakana"), conv("kanji"), conv("kotowaza")],
        }
    }

    pub fn words(&self, mode: Mode) -> &[Word] {
        &self.lists[mode.index()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_match_readme() {
        let db = WordDb::load();
        assert_eq!(db.words(Mode::Kihon).len(), 2155);
        assert_eq!(db.words(Mode::Katakana).len(), 3181);
        assert_eq!(db.words(Mode::Kanji).len(), 3331);
        assert_eq!(db.words(Mode::Kotowaza).len(), 2075);
    }
}
