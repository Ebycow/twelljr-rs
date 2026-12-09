//! 練習 1 回分 (トライアル) のエンジン。
//!
//! TWellJR.exe の P-code を逆アセンブルして読んだ処理をそのまま移植している。
//!   * 出題生成          : frmMain.Start_Click
//!   * 打鍵判定          : frmMain.Form_KeyPress (FormEvent16)
//!   * 正打処理          : frmMain.proc_521F0C
//!   * ラップ処理        : frmMain.proc_5286BC
//!   * 経過時間チェック  : frmMain.Timer1_Timer
//! 配列名は元のグローバル変数に合わせている:
//!   exp = g_63000C (ローマ字 1 文字ずつ), pat = g_630028 (パターン文字),
//!   tag = lblMoji(i).Tag ("againn" など)
//!
//! 元ソフトとの意図的な相違: 語の区切り "_" の位置のパターン文字は、元ソフトでは
//! 前回の出題の値が残っている (配列を消去しない) が、ここでは '\0' にしている。

use crate::settings::RomajiPrefs;
use crate::words::{Mode, WordDb};
use rand::Rng;

pub const LEN: usize = 400;
const CAP: usize = 520;
pub const LAP_KEYS: usize = 50;
pub const MAX_KANA: usize = 264;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum Tag {
    #[default]
    None,
    AgainN,
    AgainH,
    AgainS,
    AgainW,
    AgainFa,
    AgainJa,
    AgainFi,
    JaKanji,
    JaKana,
    Who,
    Ulouxo,
}

#[derive(Clone, Debug)]
pub struct Slot {
    /// 語番号 (モード内)
    pub word: usize,
    pub display: String,
    /// この語の先頭のローマ字位置
    pub start: usize,
    /// ローマ字の打鍵数 (区切りを除く。400 で打ち切られた場合は途中まで)
    pub len: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbortReason {
    /// ミス制限 0 で 1 回ミス
    Miss,
    /// ミス制限を超えた (値は制限回数)
    MissLimit(u32),
    /// ミスが多過ぎる (制限 99)
    TooManyMisses,
    /// 全体が 400 秒を超えた (Timer1。Esc 記録として保存される)
    TooSlow,
    /// 1 ラップが 99.9 秒を超えた (proc_5286BC。原版は Esc 記録の保存 proc_52C9B0 を呼ばない)
    LapTooSlow,
    /// ユーザーが中断
    User,
}

impl AbortReason {
    pub fn message(self) -> String {
        match self {
            AbortReason::Miss => "無念！ミスです。全神経を集中してください。".into(),
            AbortReason::MissLimit(n) => format!("ミスが {n} 回を超えました。"),
            AbortReason::TooManyMisses => "ミスが多過ぎます。始めからやり直してください。".into(),
            AbortReason::TooSlow | AbortReason::LapTooSlow => "遅過ぎます。始めからやり直してください。".into(),
            AbortReason::User => "中断しました。".into(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    /// 計測中でない
    Inactive,
    /// 受け付けたが位置は進まない (nn の 2 つ目の n など)
    Ignored,
    Correct,
    Miss,
    /// ラップ i (0..8) を通過
    Lap(usize),
    Finished,
    Aborted(AbortReason),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyIn {
    Char(char),
    Backspace,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyKind {
    Correct,
    Ignored,
    Miss,
}

#[derive(Clone, Copy, Debug)]
pub struct KeyEvent {
    pub t: f64,
    pub ch: char,
    pub kind: KeyKind,
}

#[derive(Clone, Copy, Debug)]
pub struct MissEvent {
    pub pos: usize,
    pub expected: char,
    pub typed: char,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Running,
    Finished,
    Aborted(AbortReason),
}

#[derive(Clone, Debug)]
pub struct EngineOpts {
    pub miss_limit: u32,
    pub backspace_mode: bool,
}

#[derive(Clone, Debug)]
pub struct Trial {
    pub mode: Mode,
    pub opts: EngineOpts,
    pub exp: Vec<char>,
    pub pat: Vec<char>,
    tag: Vec<Tag>,
    /// m268: ローマ字位置 → 語スロット (区切りは None)
    pub word_slot: Vec<Option<usize>>,
    pub slots: Vec<Slot>,
    /// m476: かな表示 1 文字ずつ ("_" は区切り)
    pub kana: Vec<String>,
    /// m504: 青色表示
    pub kana_blue: Vec<bool>,
    /// m440: ミスした文字
    pub kana_missed: Vec<bool>,
    /// Timer2 の var_8C: 400 打で到達できるかなの数 (それ以降は灰色)
    pub reachable_kana: usize,
    /// m60
    pub pos: usize,
    /// m64
    pub kpos: usize,
    /// m68
    pub misses: u32,
    x_swallow: bool,
    bs_wait: bool,
    /// 現在位置がミス表示 (赤) になっているか。BackSpace や正打で解除される
    pub cur_missed: bool,
    saved_pat: char,
    saved_char: char,
    /// m212: 正打時刻 (GO からの ms)。t_ok[0] = 0
    pub t_ok: Vec<f64>,
    /// m240: その位置で最後にミスした時刻
    pub t_miss: Vec<Option<f64>>,
    /// m548: 「ジャ」を zya と打って y を読み飛ばした位置 (exp は za に戻る。カナ別成績で「ジャ」と数える)
    pub zy_skip: Vec<bool>,
    pub miss_log: Vec<MissEvent>,
    pub key_log: Vec<KeyEvent>,
    /// 秒
    pub laps: [Option<f64>; 8],
    lap_mark: [f64; 8],
    /// ラップを取らない (苦手語句練習。frmNigate のキー処理にはラップがない)
    lap_off: bool,
    pub state: State,
}

/// パターンに従ってローマ字を出題用の (文字, パターン) 列に展開する (Start_Click の前処理)。
pub fn expand(romaji: &str, pattern: &str, p: &RomajiPrefs) -> Vec<(char, char)> {
    let r: Vec<char> = romaji.chars().collect();
    let q: Vec<char> = pattern.chars().collect();
    let mut out = Vec::with_capacity(r.len());
    let mut j = 0;
    while j < r.len() {
        let mut e = r[j];
        let mut c = q.get(j).copied().unwrap_or('\0');
        let mut skip = false;
        match c {
            'n' | 'u' => {
                skip = true;
                c = '1';
            }
            'f' => {
                if p.fu {
                    e = 'f'
                }
            }
            'j' => {
                if p.ji {
                    e = 'j'
                }
            }
            's' | 't' => skip = true,
            'N' => {
                if p.xn {
                    e = 'x'
                }
            }
            'x' | 'z' | 'V' | 'Q' | 'q' => {
                if p.ca {
                    e = 'c'
                }
            }
            'k' => e = 't',
            'l' => {
                if p.fu {
                    e = 'f'
                }
                c = '8';
            }
            'm' => {
                if p.ji {
                    e = 'j'
                }
                c = '7';
            }
            'c' => {
                skip = true;
                e = 't';
            }
            'a' => {
                if !p.sha {
                    e = 'y'
                }
                c = '9';
            }
            'd' => {
                if !p.sha {
                    e = 'y'
                }
            }
            'b' | 'e' => {
                skip = true;
                e = 'j';
            }
            'g' => {
                if p.cha == 0 {
                    e = 't'
                }
            }
            'h' => {
                if p.cha != 1 {
                    e = 'y'
                }
            }
            'i' => {
                if p.cha != 1 {
                    e = 'y'
                }
                c = '9';
            }
            'o' | 'p' | 'w' => skip = true,
            'W' => {
                if p.who != 0 {
                    e = 'u'
                }
            }
            'Y' => {
                if p.who == 1 {
                    e = 'l'
                }
                if p.who == 2 {
                    e = 'x'
                }
            }
            _ => {}
        }
        out.push((e, c));
        j += if skip { 2 } else { 1 };
    }
    out
}

fn is_boundary(c: char) -> bool {
    matches!(c, '1' | '6' | '7' | '8' | '9' | 'z')
}

impl Trial {
    /// 出題を作る。`pick` は語を選ぶ関数 (通常はランダム、苦手語句練習では候補から)。
    pub fn generate<R: Rng>(
        db: &WordDb,
        mode: Mode,
        prefs: &RomajiPrefs,
        opts: EngineOpts,
        rng: &mut R,
        pool: Option<&[usize]>,
    ) -> Trial {
        let words = db.words(mode);
        let count = pool.map(|p| p.len()).unwrap_or(words.len());
        let draw = |rng: &mut R| -> usize {
            let i = rng.random_range(0..count);
            pool.map(|p| p[i]).unwrap_or(i)
        };
        let mut prev = usize::MAX;
        let mut last = None;
        for _attempt in 0..=1000 {
            let mut exp = vec!['\0'; CAP];
            let mut pat = vec!['\0'; CAP];
            let mut word_slot = vec![None; CAP];
            let mut slots = Vec::new();
            let mut kana = Vec::new();
            let mut kana_blue = Vec::new();
            let mut rpos = 0usize;
            for slot in 0..=200usize {
                // 直前と同じ語は 1 回だけ引き直す (prev は引き直さなかったときだけ更新)
                let mut idx = draw(rng);
                if idx == prev && count > 1 {
                    idx = draw(rng);
                } else {
                    prev = idx;
                }
                let w = &words[idx];
                for ch in w.display.chars() {
                    kana.push(ch.to_string());
                    kana_blue.push(mode.is_blue(idx));
                }
                kana.push("_".into());
                kana_blue.push(false);
                let units = expand(w.romaji_for(prefs.cha), &w.pattern, prefs);
                let start = rpos;
                for (e, c) in units {
                    if rpos >= CAP - 1 {
                        break;
                    }
                    exp[rpos] = e;
                    pat[rpos] = c;
                    word_slot[rpos] = Some(slot);
                    rpos += 1;
                }
                slots.push(Slot {
                    word: idx,
                    display: w.display.clone(),
                    start,
                    len: rpos.min(LEN).saturating_sub(start.min(LEN)),
                });
                exp[rpos] = '_';
                pat[rpos] = '\0';
                word_slot[rpos] = None;
                rpos += 1;
                if rpos >= LEN {
                    break;
                }
            }
            let ok = kana.len() <= MAX_KANA && exp[LEN - 1] != '_';
            let t = Trial::from_parts(mode, opts.clone(), exp, pat, word_slot, slots, kana, kana_blue);
            if ok {
                return t;
            }
            last = Some(t);
        }
        last.expect("generate")
    }

    /// 苦手語句練習の出題 (frmNigate.List2_Click): 1 語を `times` 回、区切り "_" を挟んで並べる。
    /// かなは表示文字列 + "_" の繰り返し。最後の "_" まで打つと exp[pos] が '\0' になる
    pub fn repeat_word(mode: Mode, opts: EngineOpts, word: &crate::words::Word, idx: usize, prefs: &RomajiPrefs, times: usize) -> Trial {
        let mut exp = vec!['\0'; CAP];
        let mut pat = vec!['\0'; CAP];
        let mut word_slot = vec![None; CAP];
        let mut slots = Vec::new();
        let mut kana = Vec::new();
        let mut kana_blue = Vec::new();
        let units = expand(word.romaji_for(prefs.cha), &word.pattern, prefs);
        let mut rpos = 0usize;
        for slot in 0..times {
            for ch in word.display.chars() {
                kana.push(ch.to_string());
                kana_blue.push(false);
            }
            kana.push("_".into());
            kana_blue.push(false);
            let start = rpos;
            for &(e, c) in &units {
                if rpos >= LEN - 1 {
                    break;
                }
                exp[rpos] = e;
                pat[rpos] = c;
                word_slot[rpos] = Some(slot);
                rpos += 1;
            }
            slots.push(Slot { word: idx, display: word.display.clone(), start, len: rpos - start });
            exp[rpos] = '_';
            word_slot[rpos] = None;
            rpos += 1;
        }
        let mut t = Trial::from_parts(mode, opts, exp, pat, word_slot, slots, kana, kana_blue);
        t.lap_off = true;
        t
    }

    #[allow(clippy::too_many_arguments)]
    fn from_parts(
        mode: Mode,
        opts: EngineOpts,
        exp: Vec<char>,
        pat: Vec<char>,
        word_slot: Vec<Option<usize>>,
        slots: Vec<Slot>,
        kana: Vec<String>,
        kana_blue: Vec<bool>,
    ) -> Trial {
        // Timer2: 400 打以内で打ち終わるかなの数
        let mut reach = 0;
        for i in 0..LEN {
            let c = pat[i];
            if is_boundary(c) || exp[i] == '_' || matches!(c, 'k' | 'w' | 'o' | 'e' | 'p' | 'W') {
                reach += 1;
            }
        }
        let c = pat[LEN - 1];
        if !(is_boundary(c) || matches!(c, 'k' | 'w' | 'o' | 'e' | 'p')) && exp[LEN - 1] != '_' {
            reach += 1;
        }
        let n = kana.len();
        Trial {
            mode,
            opts,
            exp,
            pat,
            tag: vec![Tag::None; CAP],
            word_slot,
            slots,
            kana_missed: vec![false; n + 1],
            kana,
            kana_blue,
            reachable_kana: reach,
            pos: 0,
            kpos: 0,
            misses: 0,
            x_swallow: false,
            bs_wait: false,
            cur_missed: false,
            saved_pat: '\0',
            saved_char: '\0',
            t_ok: vec![0.0; LEN + 1],
            t_miss: vec![None; CAP],
            zy_skip: vec![false; CAP],
            miss_log: Vec::new(),
            key_log: Vec::new(),
            laps: [None; 8],
            lap_mark: [0.0; 8],
            lap_off: false,
            state: State::Running,
        }
    }

    pub fn is_running(&self) -> bool {
        self.state == State::Running
    }

    pub fn waiting_backspace(&self) -> bool {
        self.bs_wait
    }

    /// 合計タイム (秒)。元ソフト (timeGetTime) に合わせて 1ms 単位で合算する
    pub fn total(&self) -> Option<f64> {
        if self.laps.iter().all(|l| l.is_some()) {
            let ms: i64 = self.laps.iter().map(|l| crate::stats::ms(l.unwrap())).sum();
            Some(ms as f64 / 1000.0)
        } else {
            None
        }
    }

    /// 次に打つべき文字 (キーガイド用)
    pub fn next_char(&self) -> Option<char> {
        if self.pos < LEN { Some(self.exp[self.pos]) } else { None }
    }

    fn log(&mut self, t: f64, ch: char, kind: KeyKind) {
        self.key_log.push(KeyEvent { t, ch, kind });
    }

    /// Timer1: 400 秒を超えたら中断
    pub fn tick(&mut self, now: f64) -> Outcome {
        if self.is_running() && now / 1000.0 > 400.0 {
            self.state = State::Aborted(AbortReason::TooSlow);
            return Outcome::Aborted(AbortReason::TooSlow);
        }
        Outcome::Inactive
    }

    pub fn abort(&mut self) {
        if self.is_running() {
            self.state = State::Aborted(AbortReason::User);
        }
    }

    fn miss_abort(&mut self) -> Option<Outcome> {
        let lim = self.opts.miss_limit;
        if self.misses == lim + 1 {
            let r = if lim == 99 {
                AbortReason::TooManyMisses
            } else if lim > 0 {
                AbortReason::MissLimit(lim)
            } else {
                AbortReason::Miss
            };
            self.state = State::Aborted(r);
            return Some(Outcome::Aborted(r));
        }
        None
    }

    /// 1 打鍵を処理する。`now` は GO からの経過 ms。
    pub fn key(&mut self, key: KeyIn, now: f64) -> Outcome {
        if !self.is_running() || self.pos >= LEN {
            return Outcome::Inactive;
        }
        // BackSpace 待ち
        if self.opts.backspace_mode && self.bs_wait {
            if key == KeyIn::Backspace {
                self.bs_wait = false;
                self.cur_missed = false;
                self.t_miss[self.pos] = Some(now);
                return Outcome::Ignored;
            }
            self.misses += 1;
            let ch = if let KeyIn::Char(c) = key { c } else { '\u{8}' };
            self.log(now, ch, KeyKind::Miss);
            if let Some(o) = self.miss_abort() {
                return o;
            }
            return Outcome::Miss;
        }
        let ch = match key {
            KeyIn::Backspace => return Outcome::Ignored,
            KeyIn::Char(c) => c,
        };
        if ch == '_' {
            return Outcome::Ignored;
        }
        let p = self.pos;
        if p > 0 {
            if ch == 'x'
                && self.pat[p] == '1'
                && self.exp[p - 1] != 'n'
                && self.exp[p - 1] != 'x'
                && !self.x_swallow
            {
                self.x_swallow = true;
                self.log(now, ch, KeyKind::Ignored);
                return Outcome::Ignored;
            }
            if ch == 'x' && self.pat[p] == '3' && !self.x_swallow {
                self.x_swallow = true;
                self.log(now, ch, KeyKind::Ignored);
                return Outcome::Ignored;
            }
        }
        // 打鍵前のタグ付け
        if self.exp[p] == 'n' && (self.pat[p] == '1' || self.pat[p] == '3') && !self.x_swallow {
            self.tag[p + 1] = Tag::AgainN;
        }
        if ch == 'n' && self.tag[p] == Tag::AgainN && self.pat[p] != 'v' && self.pat[p] != '9' {
            self.tag[p] = Tag::None;
            self.log(now, ch, KeyKind::Ignored);
            return Outcome::Ignored;
        }
        if self.exp[p] == 's' && self.pat[p] == 's' {
            self.tag[p + 1] = Tag::AgainH;
        }
        if self.exp[p] == 't' && self.pat[p] == 't' {
            self.tag[p + 1] = Tag::AgainS;
        }
        if self.exp[p] == 'w' && self.pat[p] == 'w' {
            self.pat[p] = '1';
            self.tag[p + 1] = Tag::AgainW;
        }
        if self.exp[p] == 'f' && self.pat[p] == 'o' {
            self.pat[p] = '1';
            self.tag[p + 1] = Tag::AgainFa;
        }
        if self.exp[p] == 'j' && self.pat[p] == 'b' {
            self.tag[p] = Tag::JaKanji;
            self.tag[p + 1] = Tag::AgainJa;
        }
        if self.exp[p] == 'j' && self.pat[p] == 'e' {
            self.tag[p] = Tag::JaKana;
            self.pat[p] = '1';
            self.tag[p + 1] = Tag::AgainJa;
        }
        if self.exp[p] == 'f' && self.pat[p] == 'p' {
            self.pat[p] = '1';
            self.tag[p + 1] = Tag::AgainFi;
        }
        // 余分な文字の読み飛ばし (shi の h, tsu の s, ...)
        let swallow = matches!(
            (ch, self.tag[p]),
            ('h', Tag::AgainH)
                | ('s', Tag::AgainS)
                | ('h', Tag::AgainW)
                | ('w', Tag::AgainFa)
                | ('y', Tag::AgainJa)
                | ('w', Tag::AgainFi)
                | ('y', Tag::AgainFi)
        );
        if swallow {
            self.tag[p] = Tag::None;
            self.log(now, ch, KeyKind::Ignored);
            return Outcome::Ignored;
        }
        if ch == 'h' && self.pat[p] == 'H' {
            self.exp[p] = 'i';
            self.pat[p] = self.saved_pat;
            self.log(now, ch, KeyKind::Ignored);
            return Outcome::Ignored;
        }
        if ch == 'y' && self.pat[p] == 'Z' {
            self.exp[p] = self.saved_char;
            self.pat[p] = self.saved_pat;
            self.zy_skip[p] = true;
            self.log(now, ch, KeyKind::Ignored);
            return Outcome::Ignored;
        }
        // 表記の置き換えを伴う正打
        let q = self.pat[p];
        let handled = match (q, ch) {
            ('g', 't') => {
                self.exp[p] = 't';
                self.exp[p + 1] = 'y';
                if self.pat[p + 1] == '9' {
                    self.pat[p + 1] = '1';
                }
                if self.pat[p + 1] == 'h' {
                    self.pat[p + 1] = 'X';
                }
                true
            }
            ('8', 'h') | ('8', 'f') | ('7', 'z') | ('7', 'j') => {
                self.exp[p] = ch;
                self.exp[p + 1] = ch;
                self.pat[p + 1] = '0';
                true
            }
            ('6', 't') => {
                self.exp[p] = 't';
                self.exp[p + 1] = 't';
                self.exp[p + 2] = 'y';
                if self.pat[p + 2] == 'd' {
                    self.pat[p + 2] = '0';
                }
                if self.pat[p + 2] == '9' {
                    self.pat[p + 2] = '1';
                }
                true
            }
            ('6', 'c') => {
                self.exp[p] = 'c';
                self.exp[p + 1] = 'c';
                true
            }
            ('k', 't') => {
                self.pat[p] = '1';
                self.pat[p + 1] = '0';
                true
            }
            ('W', 'w') => {
                self.exp[p] = 'w';
                self.exp[p + 1] = 'h';
                self.tag[p + 1] = Tag::Who;
                self.pat[p] = '1';
                true
            }
            ('W', 'u') => {
                self.exp[p] = 'u';
                if self.exp[p + 1] != 'l' {
                    self.exp[p + 1] = 'x';
                }
                self.tag[p + 1] = Tag::Ulouxo;
                self.pat[p] = '1';
                true
            }
            _ => false,
        };
        if handled {
            return self.correct(now, ch);
        }
        if self.exp[p] == ch {
            return self.correct(now, ch);
        }
        if self.exp[p] == '_' && ch == ' ' {
            // 語の区切り
            self.cur_missed = false;
            self.kpos += 1;
            self.pos += 1;
            self.log(now, ch, KeyKind::Correct);
            return self.after_advance(now);
        }
        let handled = match (q, ch) {
            ('x', 'c') | ('x', 'k') | ('f', 'h') | ('f', 'f') | ('j', 'z') | ('j', 'j') | ('9', 'y')
            | ('9', 'h') | ('d', 'y') | ('d', 'h') | ('g', 'c') | ('h', 'h') | ('h', 'y') => {
                self.exp[p] = ch;
                true
            }
            ('z', 'c') | ('z', 'k') | ('Q', 'c') | ('Q', 'k') => {
                self.exp[p] = ch;
                self.exp[p + 1] = ch;
                true
            }
            ('c', 'c') => {
                self.exp[p] = 'c';
                self.exp[p + 1] = 'h';
                self.saved_pat = self.pat[p + 1];
                self.pat[p + 1] = 'H';
                true
            }
            ('k', 'c') => {
                self.exp[p] = 'c';
                self.pat[p] = '1';
                self.exp[p + 1] = 'c';
                self.exp[p + 2] = 'h';
                self.saved_pat = self.pat[p + 2];
                self.pat[p + 2] = 'H';
                true
            }
            _ => false,
        };
        if handled {
            return self.correct(now, ch);
        }
        if self.tag[p] == Tag::JaKanji && ch == 'z' {
            self.saved_char = self.exp[p + 1];
            self.saved_pat = self.pat[p + 1];
            self.tag[p + 1] = Tag::None;
            self.exp[p] = 'z';
            self.exp[p + 1] = 'y';
            self.pat[p + 1] = 'Z';
            return self.correct(now, ch);
        }
        if self.tag[p] == Tag::JaKana && ch == 'z' {
            self.saved_char = self.exp[p + 1];
            self.saved_pat = '1';
            self.tag[p + 1] = Tag::None;
            self.exp[p] = 'z';
            self.exp[p + 1] = 'y';
            self.pat[p + 1] = 'Z';
            return self.correct(now, ch);
        }
        if q == 'Y' && ch == 'h' && self.tag[p] == Tag::Who {
            self.exp[p] = 'h';
            self.tag[p] = Tag::None;
            return self.correct(now, ch);
        }
        if q == 'Y' && (ch == 'l' || ch == 'x') && self.tag[p] == Tag::Ulouxo {
            self.exp[p] = ch;
            self.tag[p] = Tag::None;
            return self.correct(now, ch);
        }
        if q == 'N' && (ch == 'x' || ch == 'n') {
            self.exp[p] = ch;
            return self.correct(now, ch);
        }
        // ミス
        if self.opts.backspace_mode {
            self.bs_wait = true;
        }
        if self.tag[p] == Tag::AgainN {
            self.tag[p] = Tag::None;
        }
        if self.kpos < self.kana_missed.len() {
            self.kana_missed[self.kpos] = true;
        }
        self.misses += 1;
        self.cur_missed = true;
        self.t_miss[p] = Some(now);
        self.miss_log.push(MissEvent { pos: p, expected: self.exp[p], typed: ch });
        self.log(now, ch, KeyKind::Miss);
        if let Some(o) = self.miss_abort() {
            return o;
        }
        Outcome::Miss
    }

    /// proc_521F0C
    fn correct(&mut self, now: f64, ch: char) -> Outcome {
        self.x_swallow = false;
        self.cur_missed = false;
        if is_boundary(self.pat[self.pos]) {
            self.kpos += 1;
        }
        self.pos += 1;
        self.log(now, ch, KeyKind::Correct);
        self.after_advance(now)
    }

    /// KeyPress の loc_359D 以降: 時刻記録とラップ判定
    fn after_advance(&mut self, now: f64) -> Outcome {
        self.t_ok[self.pos] = now;
        if self.lap_off {
            return Outcome::Correct;
        }
        for i in 0..8 {
            if self.pos == LAP_KEYS * (i + 1) && self.laps[i].is_none() {
                return self.lap(i, now);
            }
        }
        Outcome::Correct
    }

    /// proc_5286BC
    fn lap(&mut self, i: usize, now: f64) -> Outcome {
        let now_i = now.round();
        let base = if i == 0 { 0.0 } else { self.lap_mark[i - 1] };
        self.lap_mark[i] = now_i;
        let secs = (now_i - base) / 1000.0;
        if secs > 99.9 {
            self.state = State::Aborted(AbortReason::LapTooSlow);
            return Outcome::Aborted(AbortReason::LapTooSlow);
        }
        self.laps[i] = Some(secs);
        if i == 7 {
            self.state = State::Finished;
            return Outcome::Finished;
        }
        Outcome::Lap(i)
    }

    /// 1 打ごとの所要時間 (秒)。d[k] = k+1 打目
    pub fn key_durations(&self) -> Vec<f64> {
        (1..=self.pos.min(LEN)).map(|k| (self.t_ok[k] - self.t_ok[k - 1]) / 1000.0).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    fn opts() -> EngineOpts {
        EngineOpts { miss_limit: 99, backspace_mode: false }
    }

    /// 1 語だけの出題を作って打ってみる
    fn single(display: &str, romaji: &str, pattern: &str, prefs: &RomajiPrefs) -> Trial {
        let units = expand(romaji, pattern, prefs);
        let mut exp = vec!['\0'; CAP];
        let mut pat = vec!['\0'; CAP];
        for (i, (e, c)) in units.iter().enumerate() {
            exp[i] = *e;
            pat[i] = *c;
        }
        exp[units.len()] = '_';
        let kana: Vec<String> = display.chars().map(|c| c.to_string()).collect();
        let n = kana.len();
        Trial::from_parts(
            Mode::Kihon,
            opts(),
            exp,
            pat,
            vec![Some(0); CAP],
            vec![],
            kana,
            vec![false; n],
        )
    }

    fn typed(t: &mut Trial, s: &str) -> (usize, u32) {
        for (i, c) in s.chars().enumerate() {
            t.key(KeyIn::Char(c), i as f64 * 100.0);
        }
        (t.pos, t.misses)
    }

    fn word_len(t: &Trial) -> usize {
        t.exp.iter().position(|&c| c == '_').unwrap()
    }

    fn accepts(display: &str, romaji: &str, pattern: &str, input: &str) -> bool {
        let p = RomajiPrefs::default();
        let mut t = single(display, romaji, pattern, &p);
        let n = word_len(&t);
        let (pos, miss) = typed(&mut t, input);
        pos == n && miss == 0
    }

    #[test]
    fn canonical_is_shortest() {
        let p = RomajiPrefs::default();
        let t = single("あいさつ", "aisatsu", "1101t01", &p);
        let s: String = t.exp[..word_len(&t)].iter().collect();
        assert_eq!(s, "aisatu");
        let t = single("じゃがいも", "zyagaimo", "e1101101", &p);
        let s: String = t.exp[..word_len(&t)].iter().collect();
        assert_eq!(s, "jagaimo");
        let t = single("ムンムン", "munnmunn", "01n101u1", &p);
        let s: String = t.exp[..word_len(&t)].iter().collect();
        assert_eq!(s, "munmun");
    }

    #[test]
    fn zya_marks_skipped_y() {
        // ジャを zya と打つと y は読み飛ばされ、出題は za になる (m548 = 255)
        let p = RomajiPrefs::default();
        let mut t = single("じゃがいも", "zyagaimo", "e1101101", &p);
        typed(&mut t, "zyagaimo");
        let s: String = t.exp[..word_len(&t)].iter().collect();
        assert_eq!(s, "zagaimo");
        assert!(t.zy_skip[1]);
        assert_eq!(t.zy_skip.iter().filter(|&&b| b).count(), 1);
        let mut t = single("じゃがいも", "zyagaimo", "e1101101", &p);
        typed(&mut t, "jagaimo");
        assert!(!t.zy_skip.iter().any(|&b| b));
    }

    #[test]
    fn alternatives() {
        assert!(accepts("あいさつ", "aisatsu", "1101t01", "aisatu"));
        assert!(accepts("あいさつ", "aisatsu", "1101t01", "aisatsu"));
        assert!(accepts("ムンムン", "munnmunn", "01n101u1", "munnmunn"));
        assert!(accepts("ムンムン", "munnmunn", "01n101u1", "munmun"));
        assert!(accepts("あいにく", "ainiku", "1101x1", "ainicu"));
        assert!(accepts("じゃがいも", "zyagaimo", "e1101101", "zyagaimo"));
        assert!(accepts("じゃがいも", "zyagaimo", "e1101101", "jyagaimo"));
        assert!(accepts("じゃがいも", "zyagaimo", "e1101101", "jagaimo"));
        assert!(accepts("ちょっと", "chotto", "gi1101", "chotto"));
        assert!(accepts("ちょっと", "chotto", "gi1101", "tyotto"));
        assert!(accepts("ちょっと", "chotto", "gi1101", "cyotto"));
        assert!(accepts("あちら", "achira", "1c0101", "atira"));
        assert!(accepts("あちら", "achira", "1c0101", "achira"));
        assert!(accepts("こっち", "kocchi", "x1kc01", "kotti"));
        assert!(accepts("こっち", "kocchi", "x1kc01", "kocchi"));
        assert!(accepts("がっかり", "gakkari", "01zV101", "gakkari"));
        assert!(accepts("がっかり", "gakkari", "01zV101", "gaccari"));
        assert!(accepts("あんな", "annna", "1N1v1", "annna"));
        assert!(accepts("あんな", "annna", "1N1v1", "axnna"));
        assert!(accepts("ウィスキー", "whisuki-", "w1101011", "wisuki-"));
        assert!(accepts("ウィスキー", "whisuki-", "w1101011", "whisuki-"));
        assert!(accepts("ファイト", "fwaito", "o11101", "faito"));
        assert!(accepts("ファイト", "fwaito", "o11101", "fwaito"));
        assert!(accepts("スタッフ", "sutahhu", "0101lf1", "sutahhu"));
        assert!(accepts("スタッフ", "sutahhu", "0101lf1", "sutaffu"));
        assert!(accepts("おしゃれ", "oshare", "10a101", "osyare"));
        assert!(accepts("おしゃれ", "oshare", "10a101", "oshare"));
        assert!(!accepts("あちら", "achira", "1c0101", "acira"));
    }

    #[test]
    fn generated_trials_are_valid() {
        let db = WordDb::load();
        let mut rng = rand::rngs::StdRng::seed_from_u64(1);
        for mode in Mode::ALL {
            for _ in 0..20 {
                let t = Trial::generate(&db, mode, &RomajiPrefs::default(), opts(), &mut rng, None);
                assert!(t.kana.len() <= MAX_KANA);
                assert_ne!(t.exp[LEN - 1], '_');
                assert!(t.exp[..LEN].iter().all(|&c| c != '\0'));
            }
        }
    }

    #[test]
    fn full_run_canonical() {
        let db = WordDb::load();
        let mut rng = rand::rngs::StdRng::seed_from_u64(7);
        for mode in Mode::ALL {
            let mut t = Trial::generate(&db, mode, &RomajiPrefs::default(), opts(), &mut rng, None);
            let mut now = 0.0;
            let mut out = Outcome::Inactive;
            while t.is_running() {
                now += 120.0;
                let c = t.exp[t.pos];
                let c = if c == '_' { ' ' } else { c };
                out = t.key(KeyIn::Char(c), now);
            }
            assert_eq!(out, Outcome::Finished, "{mode:?}");
            assert_eq!(t.misses, 0);
            let total = t.total().unwrap();
            assert!((total - 48.0).abs() < 1e-6, "{total}");
        }
    }

    #[test]
    fn miss_limit_zero_aborts() {
        let p = RomajiPrefs::default();
        let mut t = single("あいさつ", "aisatsu", "1101t01", &p);
        t.opts.miss_limit = 0;
        assert_eq!(t.key(KeyIn::Char('q'), 0.0), Outcome::Aborted(AbortReason::Miss));
    }

    /// ミスで中断した記録: 1 打も打てずにミスした語も残り、ミスの中身と制限回数が入る
    #[test]
    fn miss_abort_record_keeps_word_and_miss() {
        let p = RomajiPrefs::default();
        let mut t = single("あいさつ", "aisatsu", "1101t01", &p);
        t.opts.miss_limit = 0;
        t.slots = vec![Slot { word: 0, display: "あいさつ".into(), start: 0, len: 7 }];
        t.key(KeyIn::Char('q'), 120.0);
        let r = crate::records::TrialRecord::from_trial(&t, false);
        assert_eq!(r.time, None);
        assert_eq!(r.miss_limit, Some(0));
        assert_eq!(r.miss_chars, vec![(0, 'a', 'q')]);
        assert_eq!(r.words.len(), 1);
        assert_eq!((r.words[0].display.as_str(), r.words[0].keys, r.words[0].missed), ("あいさつ", 0, true));
        assert_eq!(r.replay, vec![(120, 'q', 2)]);
    }

    #[test]
    fn backspace_mode() {
        let p = RomajiPrefs::default();
        let mut t = single("あいさつ", "aisatsu", "1101t01", &p);
        t.opts.backspace_mode = true;
        assert_eq!(t.key(KeyIn::Char('q'), 0.0), Outcome::Miss);
        assert_eq!(t.key(KeyIn::Char('a'), 1.0), Outcome::Miss);
        assert_eq!(t.key(KeyIn::Backspace, 2.0), Outcome::Ignored);
        assert_eq!(t.key(KeyIn::Char('a'), 3.0), Outcome::Correct);
        assert_eq!(t.misses, 2);
    }

    /// 全 10742 語 × ローマ字設定 288 通りで、語句データのローマ字 (tsu/shi/nn/chi など) が
    /// ミスなしで受理されることを確かめる。時間がかかるので `cargo test -- --ignored` で実行。
    #[test]
    #[ignore = "slow"]
    fn source_romaji_accepted_for_every_word() {
        let db = WordDb::load();
        let mut failures = Vec::new();
        for ji in [false, true] {
            for fu in [false, true] {
                for sha in [false, true] {
                    for ca in [false, true] {
                        for cha in 0..3u8 {
                            for who in 0..3u8 {
                                for xn in [false, true] {
                                    let p = RomajiPrefs { ji, fu, sha, ca, cha, who, xn };
                                    for mode in Mode::ALL {
                                        for w in db.words(mode) {
                                            let src = w.romaji_for(cha);
                                            let mut t = single(&w.display, src, &w.pattern, &p);
                                            let n = word_len(&t);
                                            let (pos, miss) = typed(&mut t, src);
                                            if pos != n || miss != 0 {
                                                failures.push(format!("{:?} {} {} {} pos={pos}/{n} miss={miss}", p, w.display, src, w.pattern));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        failures.sort();
        failures.dedup();
        assert!(failures.is_empty(), "{} failures, e.g.\n{}", failures.len(), failures.iter().take(30).cloned().collect::<Vec<_>>().join("\n"));
    }
}
