//! ミスの音・タイプ音・ラップの音。原版は OS の警告音 (VB の `Beep`) だけだが、移植版ではミスの音を選べ、
//! 打つたびのタイプ音とラップを通過したときの音も足した。
//! どの音も高さと大きさを 5 段階 ([`Level`]。二つ合わせて [`Tone`]) から選べる。
//! OS の警告音以外はここで WAV を作り、鳴らすのは [`crate::shell::beep`] / [`crate::shell::click`] / [`crate::shell::lap`] (Web 版は画面側) に任せる。

use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

/// ミスの音の種類。設定には [`MissSound::id`] で書き、知らない id (なくした音など) は既定の [`MissSound::Pi`] で読む
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum MissSound {
    /// 「Default」: 短い「ピッ」。既定の音
    #[default]
    Pi,
    /// OS の警告音 (原版の音)。Web 版にはないので [`MissSound::Pi`] で鳴らす
    Os,
    /// 「Dose」: ファ・ソ・ドと上がる柔らかい和音
    Dose,
    /// 「Anki」: 頭に金属の「チッ」が付いた、すぐ消える高い音
    Anki,
    /// 「Mine」: 低い打音の付いた、ごく短い「ポッ」
    Mine,
    /// 「Sushi」: 少しずつ高くなりながら消える「ポワン」
    Sushi,
    /// 「Z」: 低く短いブザー
    Z,
    /// 「Etai」: 低い唸りと中高音が一度に鳴って、ぷつりと切れる「ブッ」
    Etai,
}

impl From<String> for MissSound {
    fn from(s: String) -> MissSound {
        match s.as_str() {
            // 前の版での Dose の id
            "chime" => MissSound::Dose,
            s => MissSound::from_id(s).unwrap_or_default(),
        }
    }
}

impl From<MissSound> for String {
    fn from(k: MissSound) -> String {
        k.id().to_string()
    }
}

impl MissSound {
    pub const ALL: [MissSound; 8] = [MissSound::Os, MissSound::Pi, MissSound::Dose, MissSound::Anki, MissSound::Mine, MissSound::Sushi, MissSound::Z, MissSound::Etai];

    /// メニューなどで使う id
    pub fn id(self) -> &'static str {
        match self {
            MissSound::Os => "os",
            MissSound::Pi => "pi",
            MissSound::Dose => "dose",
            MissSound::Anki => "anki",
            MissSound::Mine => "mine",
            MissSound::Sushi => "sushi",
            MissSound::Z => "z",
            MissSound::Etai => "etai",
        }
    }

    pub fn from_id(s: &str) -> Option<MissSound> {
        MissSound::ALL.into_iter().find(|k| k.id() == s)
    }

    /// メニューの表示
    pub fn label(self) -> &'static str {
        match self {
            MissSound::Os => "OSの警告音(S)",
            MissSound::Pi => "Default(D)",
            MissSound::Dose => "Dose(O)",
            MissSound::Anki => "Anki(A)",
            MissSound::Mine => "Mine(M)",
            MissSound::Sushi => "Sushi(H)",
            MissSound::Z => "Z(Z)",
            MissSound::Etai => "Etai(E)",
        }
    }

    /// この版で選べるか (Web 版には OS の警告音がない)
    pub fn available(self) -> bool {
        !(cfg!(target_arch = "wasm32") && self == MissSound::Os)
    }

    /// この版で実際に鳴らす音 (Web 版の OS の警告音は「ピッ」)
    pub fn effective(self) -> MissSound {
        if self.available() { self } else { MissSound::Pi }
    }

    /// 高さと大きさ tone の WAV (モノラル 16 ビット)。OS の警告音は None (高さも大きさも変えられない)
    pub fn wav(self, tone: Tone) -> Option<Vec<u8>> {
        let p = tone.pitch.ratio(Level::MISS_STEP);
        let s = match self {
            MissSound::Os => return None,
            MissSound::Pi => pi(p),
            MissSound::Dose => dose(p),
            MissSound::Anki => anki(p),
            MissSound::Mine => mine(p),
            MissSound::Sushi => sushi(p),
            MissSound::Z => z(p),
            MissSound::Etai => etai(p),
        };
        Some(wav(&s, tone.volume.gain()))
    }
}

const RATE: u32 = 44100;

fn samples(sec: f32) -> Vec<f32> {
    vec![0.0; (sec * RATE as f32).round() as usize]
}

/// 880Hz のサイン波を 0.12 秒、音量 0.15 から 0.001 へ指数で下げる (Web 版の元の音)。
/// ミスの音の作り方はどれも、p を周波数の倍率 (高さ。1 がふつう) にとる
fn pi(p: f32) -> Vec<f32> {
    let mut s = samples(0.12);
    for (i, v) in s.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        *v = (TAU * 880.0 * p * t).sin() * 0.15 * (0.001f32 / 0.15).powf(t / 0.12);
    }
    s
}

/// 「Dose」: ファ (ゆっくり立ち上がる柔らかい音)・ソ (小さい)・ド (いちばん大きい) を 50ms ずつ
/// ずらして鳴らし、それぞれ指数で消す。2 倍音を少し足し、短い反響を 2 つ重ねる
fn dose(p: f32) -> Vec<f32> {
    // (周波数, 鳴り始め 秒, 大きさ, 立ち上がり 秒, 消える速さ 秒)
    const NOTES: [(f32, f32, f32, f32, f32); 3] = [(349.23, 0.0, 0.45, 0.05, 0.5), (392.0, 0.05, 0.18, 0.02, 0.4), (523.25, 0.1, 1.0, 0.015, 0.38)];
    let mut s = samples(1.6);
    for (f, start, amp, attack, tau) in NOTES {
        let a = (start * RATE as f32) as usize;
        for i in 0..s.len() - a {
            let t = i as f32 / RATE as f32;
            let env = amp * (t / attack).min(1.0) * (-t / tau).exp();
            s[a + i] += env * ((TAU * f * p * t).sin() + 0.04 * (TAU * 2.0 * f * p * t).sin());
        }
    }
    for (delay, gain) in [(0.061, 0.22), (0.133, 0.12)] {
        let d = (delay * RATE as f32) as usize;
        for i in (d..s.len()).rev() {
            s[i] += s[i - d] * gain;
        }
    }
    fade_out(&mut s, 0.4);
    normalize(&mut s, 0.25);
    s
}

/// 「Anki」: 900Hz のサイン波。35ms でぷつりと落ち、あとは小さく残って 0.15 秒で消える。
/// 頭の数 ms に倍音でない高い音 (1.2kHz〜2.6kHz) を重ねて、金属を叩いたような「チッ」にする
fn anki(p: f32) -> Vec<f32> {
    const TICK: [(f32, f32); 4] = [(1206.0, 0.09), (1610.0, 0.07), (1897.0, 0.06), (2592.0, 0.05)];
    let mut s = samples(0.16);
    for (i, v) in s.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let head = (-t / 0.033).exp() * if t < 0.035 { 1.0 } else { (-(t - 0.035) / 0.006).exp() };
        let body = (TAU * 900.0 * p * t).sin() * (head + 0.06 * (-t / 0.12).exp());
        let tick: f32 = TICK.iter().map(|&(f, a)| a * (TAU * f * p * t).sin()).sum::<f32>() * (-t / 0.004).exp();
        *v = (t / 0.001).min(1.0) * (body + tick);
    }
    fade_out(&mut s, 0.03);
    normalize(&mut s, 0.25);
    s
}

/// 「Mine」: 512Hz のサイン波を 30ms ほど保ってから 10ms ほどで消す。頭に 155Hz の低い打音と 3 倍音を足す
fn mine(p: f32) -> Vec<f32> {
    let mut s = samples(0.08);
    for (i, v) in s.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let body = (TAU * 512.0 * p * t).sin() * (-t / 0.054).exp() * if t < 0.03 { 1.0 } else { (-(t - 0.03) / 0.01).exp() };
        let thump = 0.3 * (TAU * 155.0 * p * t).sin() * (-t / 0.01).exp();
        let click = 0.16 * (TAU * 1536.0 * p * t).sin() * (-t / 0.008).exp();
        *v = (t / 0.001).min(1.0) * (body + thump + click);
    }
    fade_out(&mut s, 0.01);
    normalize(&mut s, 0.3);
    s
}

/// 「Sushi」: サイン波を 665Hz から 780Hz へ上げながら、0.3 秒で消す
fn sushi(p: f32) -> Vec<f32> {
    let mut s = samples(0.32);
    let mut phase = 0.0f32;
    for (i, v) in s.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        phase += (665.0 + 115.0 * (t / 0.3).min(1.0)) * p / RATE as f32;
        *v = (t / 0.002).min(1.0) * (TAU * phase).sin() * (-t / 0.13).exp();
    }
    fade_out(&mut s, 0.07);
    normalize(&mut s, 0.2);
    s
}

/// 「Z」: 90Hz ののこぎり波 (倍音を 6kHz まで 1/n で足す) を 0.12 秒保ち、40ms で消す。頭に短い雑音
fn z(p: f32) -> Vec<f32> {
    let f = 90.5 * p;
    let mut s = samples(0.17);
    let mut seed = 0x9e37_79b9u32;
    for (i, v) in s.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let mut x = 0.0;
        let mut k = 1.0;
        while f * k < 6000.0 {
            x += (TAU * f * k * t).sin() / k;
            k += 1.0;
        }
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let noise = (seed as f32 / u32::MAX as f32 * 2.0 - 1.0) * 0.4 * (-t / 0.003).exp();
        let env = (t / 0.001).min(1.0) * ((0.165 - t) / 0.045).clamp(0.0, 1.0);
        *v = env * (x + noise);
    }
    normalize(&mut s, 0.18);
    s
}

/// 「Etai」: 56Hz・517Hz・2048Hz のサイン波を 1 : 1 : 0.35 で重ね、80ms 同じ大きさで鳴らす。
/// 立ち上がりと切れ際はぷつっといわない程度に 2ms だけ丸める
fn etai(p: f32) -> Vec<f32> {
    const PARTS: [(f32, f32); 3] = [(56.2, 1.0), (517.5, 1.0), (2048.0, 0.35)];
    let mut s = samples(0.082);
    for (i, v) in s.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        *v = (t / 0.002).min(1.0) * PARTS.iter().map(|&(f, a)| a * (TAU * f * p * t).sin()).sum::<f32>();
    }
    fade_out(&mut s, 0.002);
    normalize(&mut s, 0.22);
    s
}

/// タイプ音 (正しく打ったキーごとに鳴らす短い音)。原版にはない移植版だけの機能で、既定は鳴らさない。
/// 設定には [`TypeSound::id`] で書き、知らない id は [`TypeSound::Off`] で読む
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum TypeSound {
    /// 鳴らさない (原版どおり)
    #[default]
    Off,
    /// 「メカニカル」: キーが底に当たる硬い「カチャッ」と、机に響く低い「ドッ」
    Mechanical,
    /// 「パンタグラフ」: 浅いキーで机ごと鳴らす、低く丸い「トッ」
    Pantograph,
    /// 「静音」: こもった小さな「コトッ」
    Silent,
    /// 「タイプライター」: 電動タイプライターの、活字が紙を打つ「ジャカッ」
    Typewriter,
    /// 「ポップ」: 高さが下がりながら弾ける「ポッ」
    Pop,
    /// 「ウッド」: 木を叩いたような乾いた「コッ」
    Wood,
    /// 「ティック」: ごく小さく短い「チッ」
    Tick,
}

impl From<String> for TypeSound {
    fn from(s: String) -> TypeSound {
        TypeSound::from_id(&s).unwrap_or_default()
    }
}

impl From<TypeSound> for String {
    fn from(k: TypeSound) -> String {
        k.id().into()
    }
}

impl TypeSound {
    pub const ALL: [TypeSound; 8] = [TypeSound::Off, TypeSound::Mechanical, TypeSound::Pantograph, TypeSound::Silent, TypeSound::Typewriter, TypeSound::Pop, TypeSound::Wood, TypeSound::Tick];
    /// 一つの音の作り分け (高さを少しずつ変える) の数。同じ音が続いても機械的に聞こえないよう、打つたびに替える
    pub const VARIANTS: usize = 4;

    /// 設定・メニューで使う id
    pub fn id(self) -> &'static str {
        match self {
            TypeSound::Off => "off",
            TypeSound::Mechanical => "mechanical",
            TypeSound::Pantograph => "pantograph",
            TypeSound::Silent => "silent",
            TypeSound::Typewriter => "typewriter",
            TypeSound::Pop => "pop",
            TypeSound::Wood => "wood",
            TypeSound::Tick => "tick",
        }
    }

    pub fn from_id(s: &str) -> Option<TypeSound> {
        TypeSound::ALL.into_iter().find(|k| k.id() == s)
    }

    /// メニューの表示
    pub fn label(self) -> &'static str {
        match self {
            TypeSound::Off => "鳴らさない(N)",
            TypeSound::Mechanical => "メカニカル(M)",
            TypeSound::Pantograph => "パンタグラフ(A)",
            TypeSound::Silent => "静音(S)",
            TypeSound::Typewriter => "タイプライター(T)",
            TypeSound::Pop => "ポップ(P)",
            TypeSound::Wood => "ウッド(W)",
            TypeSound::Tick => "ティック(K)",
        }
    }

    /// 高さと大きさ tone の、variant 番目 (0..[`TypeSound::VARIANTS`]) の WAV (モノラル 16 ビット)。鳴らさないときは None
    pub fn wav(self, tone: Tone, variant: usize) -> Option<Vec<u8>> {
        // 作り分けごとの高さと雑音の種
        const PITCH: [f32; TypeSound::VARIANTS] = [1.0, 0.965, 1.035, 0.985];
        let v = variant % TypeSound::VARIANTS;
        let (pv, mut n) = (PITCH[v], Noise(0x2545_f491 ^ (v as u32 + 1).wrapping_mul(0x9e37_79b9)));
        let p = pv * tone.pitch.ratio(Level::TYPE_STEP);
        let s = match self {
            TypeSound::Off => return None,
            TypeSound::Mechanical => mechanical(p, pv, &mut n),
            TypeSound::Pantograph => pantograph(p, pv, &mut n),
            TypeSound::Silent => silent(p, &mut n),
            TypeSound::Typewriter => typewriter(p, &mut n),
            TypeSound::Pop => pop(p),
            TypeSound::Wood => wood(p, &mut n),
            TypeSound::Tick => tick(p, &mut n),
        };
        Some(wav(&s, tone.volume.gain()))
    }
}

/// ラップの音 (50 打ごとの区間を通過したときに鳴らす)。原版にはない移植版だけの機能で、既定は鳴らさない。
/// どのラップでも同じ音で、高さと大きさは [`Tone`] で選ぶ。
/// 設定には [`LapSound::id`] で書き、知らない id は [`LapSound::Off`] で読む
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum LapSound {
    /// 鳴らさない (原版どおり)
    #[default]
    Off,
    /// 「チャイム」: 柔らかく澄んだ「ポーン」
    Chime,
    /// 「ベル」: 余韻の長い「チーン」
    Bell,
    /// 「マリンバ」: 木の鍵盤の温かい「ポン」
    Marimba,
    /// 「コイン」: 5 度上がる 2 つの短い音「ピロッ」
    Coin,
    /// 「ピコン」: すっと上がって止まる「ピコン」
    Pikon,
    /// 「キラキラ」: ド・ミ・ソ・ドを素早く鳴らす分散和音
    Sparkle,
    /// 「タイプライター」: タイプライターの行の終わりのベル「チーン」
    Typewriter,
}

impl From<String> for LapSound {
    fn from(s: String) -> LapSound {
        LapSound::from_id(&s).unwrap_or_default()
    }
}

impl From<LapSound> for String {
    fn from(k: LapSound) -> String {
        k.id().into()
    }
}

impl LapSound {
    pub const ALL: [LapSound; 8] = [LapSound::Off, LapSound::Chime, LapSound::Bell, LapSound::Marimba, LapSound::Coin, LapSound::Pikon, LapSound::Sparkle, LapSound::Typewriter];
    pub fn id(self) -> &'static str {
        match self {
            LapSound::Off => "off",
            LapSound::Chime => "chime",
            LapSound::Bell => "bell",
            LapSound::Marimba => "marimba",
            LapSound::Coin => "coin",
            LapSound::Pikon => "pikon",
            LapSound::Sparkle => "sparkle",
            LapSound::Typewriter => "typewriter",
        }
    }

    pub fn from_id(s: &str) -> Option<LapSound> {
        LapSound::ALL.into_iter().find(|k| k.id() == s)
    }

    /// メニューの表示
    pub fn label(self) -> &'static str {
        match self {
            LapSound::Off => "鳴らさない(N)",
            LapSound::Chime => "チャイム(C)",
            LapSound::Bell => "ベル(B)",
            LapSound::Marimba => "マリンバ(M)",
            LapSound::Coin => "コイン(I)",
            LapSound::Pikon => "ピコン(P)",
            LapSound::Sparkle => "キラキラ(K)",
            LapSound::Typewriter => "タイプライター(T)",
        }
    }

    /// 高さと大きさ tone の WAV (モノラル 16 ビット)。鳴らさないときは None
    pub fn wav(self, tone: Tone) -> Option<Vec<u8>> {
        let step = tone.pitch.ratio(Level::LAP_STEP);
        let s = match self {
            LapSound::Off => return None,
            LapSound::Chime => chime(1046.5 * step),
            LapSound::Bell => bell(784.0 * step),
            LapSound::Marimba => marimba(523.25 * step),
            LapSound::Coin => coin(1046.5 * step),
            LapSound::Pikon => pikon(1046.5 * step),
            LapSound::Sparkle => sparkle(1046.5 * step),
            LapSound::Typewriter => margin_bell(2451.0 * step),
        };
        Some(wav(&s, tone.volume.gain()))
    }
}

/// 音の高さ・大きさの段階 (1〜5。3 が「ふつう」で、作った音のまま)。設定には [`Level::id`] で書き、知らない id は [`Level::Normal`] で読む。
/// 前の版のラップの音の高さ (`lap_pitch`) もこの id で書いていた
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum Level {
    VeryLow,
    Low,
    #[default]
    Normal,
    High,
    VeryHigh,
}

impl From<String> for Level {
    fn from(s: String) -> Level {
        Level::from_id(&s).unwrap_or_default()
    }
}

impl From<Level> for String {
    fn from(k: Level) -> String {
        k.id().into()
    }
}

impl Level {
    pub const ALL: [Level; 5] = [Level::VeryLow, Level::Low, Level::Normal, Level::High, Level::VeryHigh];
    /// 高さの 1 段の半音の数。ミスの音・タイプ音は 3 つ (いちばん低いものから高いものまで 1 オクターブ)。
    /// ラップの音は前の版 (ラップの音だけ高さを選べた) と同じ 4 つ
    pub const MISS_STEP: f32 = 3.0;
    pub const TYPE_STEP: f32 = 3.0;
    pub const LAP_STEP: f32 = 4.0;
    /// 大きさの段階ごとの倍率。1 段で 6dB ほど (いちばん大きくしても割れないよう、上の 2 段は少し控えめ)
    const GAIN: [f32; 5] = [0.25, 0.5, 1.0, 1.6, 2.5];

    pub fn id(self) -> &'static str {
        match self {
            Level::VeryLow => "very_low",
            Level::Low => "low",
            Level::Normal => "normal",
            Level::High => "high",
            Level::VeryHigh => "very_high",
        }
    }

    pub fn from_id(s: &str) -> Option<Level> {
        Level::ALL.into_iter().find(|k| k.id() == s)
    }

    /// 0..5 の番号 (低い順)
    pub fn index(self) -> usize {
        Level::ALL.iter().position(|&k| k == self).unwrap_or(2)
    }

    /// 1 段 step 半音で数えた、「ふつう」からの周波数の倍率
    pub fn ratio(self, step: f32) -> f32 {
        2f32.powf((self.index() as f32 - 2.0) * step / 12.0)
    }

    /// 大きさの倍率
    pub fn gain(self) -> f32 {
        Level::GAIN[self.index()]
    }
}

/// 音の高さと大きさ
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tone {
    pub pitch: Level,
    pub volume: Level,
}

impl Tone {
    pub const NORMAL: Tone = Tone { pitch: Level::Normal, volume: Level::Normal };

    /// 25 通りの番号 (作った WAV を持っておく枠)
    pub fn index(self) -> usize {
        self.pitch.index() * Level::ALL.len() + self.volume.index()
    }
}

/// 減衰するサイン波の和。parts は (周波数の倍率, 大きさ, 消える速さ 秒)。start 秒から鳴らす
fn add_partials(s: &mut [f32], f: f32, start: f32, attack: f32, parts: &[(f32, f32, f32)]) {
    let a = (start * RATE as f32) as usize;
    for i in 0..s.len().saturating_sub(a) {
        let t = i as f32 / RATE as f32;
        let env = (t / attack).min(1.0);
        s[a + i] += env * parts.iter().map(|&(k, amp, tau)| amp * (TAU * f * k * t).sin() * (-t / tau).exp()).sum::<f32>();
    }
}

/// ラップの音の仕上げ: 最後の 30ms で消しきり、大きさをそろえる
fn finish_lap(mut s: Vec<f32>, peak: f32) -> Vec<f32> {
    fade_out(&mut s, 0.03);
    normalize(&mut s, peak);
    s
}

/// 「チャイム」: 基音に 2 倍・3 倍の音を少し足し、0.25 秒ほどで柔らかく消す
fn chime(f: f32) -> Vec<f32> {
    let mut s = samples(0.7);
    add_partials(&mut s, f, 0.0, 0.003, &[(1.0, 1.0, 0.25), (2.0, 0.3, 0.12), (3.0, 0.08, 0.06)]);
    finish_lap(s, 0.18)
}

/// 「タイプライター」: タイプライターのマージンベル (行の終わりが近いことを知らせる「チーン」)。録音から測った特徴に合わせた:
/// レバーが外れる「カチッ」の 40ms 後に、ハンマーが小さなベルを打つ。f (2.45kHz あたり) と 2.54 倍 (6.2kHz あたり。いちばん強い) が
/// 主で、4.5 倍・6.8 倍が少し乗る。f と 2.54 倍はそれぞれ少しずれた音と組になっていて、うなる。高い音は耳につくので小さめにする
fn margin_bell(f: f32) -> Vec<f32> {
    const STRIKE: f32 = 0.04;
    // (倍率, 大きさ, 消える速さ 秒)
    const PARTS: [(f32, f32, f32); 6] = [(1.0, 0.25, 0.45), (1.0065, 0.1, 0.45), (2.544, 1.0, 0.35), (2.5403, 0.45, 0.35), (4.5, 0.16, 0.08), (6.83, 0.06, 0.04)];
    // 高くしたときに聞こえる範囲を超える音は入れない
    let parts: Vec<(f32, f32, f32)> = PARTS.into_iter().filter(|&(k, _, _)| f * k < 19000.0).collect();
    let mut s = samples(0.95);
    add_partials(&mut s, f, STRIKE, 0.0005, &parts);
    let mut n = Noise(0x0be1_1123);
    let (mut hammer, mut lever) = (Bandpass::new(7000.0, 1.0), Bandpass::new(3500.0, 1.2));
    let a0 = (STRIKE * RATE as f32) as usize;
    for (i, v) in s.iter_mut().enumerate().take((0.06 * RATE as f32) as usize) {
        let t = i as f32 / RATE as f32;
        let x = n.next();
        // ハンマーが当たる金属の音
        let h = hammer.next(x);
        if i >= a0 {
            *v += 0.5 * h * (-(t - STRIKE) / 0.0015).exp();
        }
        // レバーが外れる「カチッ」
        *v += 0.35 * lever.next(x) * (-t / 0.003).exp();
    }
    finish_lap(s, 0.11)
}

/// 「ベル」: 鐘のように倍音でない音 (2.0・2.76・5.4 倍) を重ね、基音を長めに残す
fn bell(f: f32) -> Vec<f32> {
    let mut s = samples(0.9);
    add_partials(&mut s, f, 0.0, 0.001, &[(1.0, 1.0, 0.45), (2.0, 0.5, 0.25), (2.76, 0.35, 0.15), (5.4, 0.15, 0.05)]);
    finish_lap(s, 0.17)
}

/// 「マリンバ」: 基音と、木の鍵盤らしい 4 倍・10 倍の音をすぐ消す。頭にばちの低い雑音
fn marimba(f: f32) -> Vec<f32> {
    let mut s = samples(0.45);
    add_partials(&mut s, f, 0.0, 0.002, &[(1.0, 1.0, 0.13), (4.0, 0.25, 0.025), (10.0, 0.05, 0.006)]);
    let mut n = Noise(0x5eed_1234);
    let a = lp_coef(900.0);
    let mut lo = 0.0f32;
    for (i, v) in s.iter_mut().enumerate().take((0.01 * RATE as f32) as usize) {
        let t = i as f32 / RATE as f32;
        lo += a * (n.next() - lo);
        *v += 0.6 * lo * (-t / 0.002).exp();
    }
    finish_lap(s, 0.2)
}

/// 「コイン」: 矩形波に近い音 (奇数倍音を 1/n で 7 倍まで) を 2 つ。2 つ目は 5 度上で、70ms 遅れて鳴らし長めに残す
fn coin(f: f32) -> Vec<f32> {
    let square = [(1.0, 1.0, 0.0), (3.0, 1.0 / 3.0, 0.0), (5.0, 0.2, 0.0), (7.0, 1.0 / 7.0, 0.0)];
    let mut s = samples(0.4);
    let with = |tau: f32| square.map(|(k, a, _)| (k, a, tau));
    add_partials(&mut s, f, 0.0, 0.001, &with(0.04));
    add_partials(&mut s, f * 1.5, 0.07, 0.001, &with(0.12));
    finish_lap(s, 0.13)
}

/// 「ピコン」: サイン波を 3/4 の高さから 25ms で上げ、そのまま 80ms ほどで消す。2 倍の音を少し足す
fn pikon(f: f32) -> Vec<f32> {
    let mut s = samples(0.35);
    let mut phase = 0.0f32;
    for (i, v) in s.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        phase += f * (1.0 - 0.25 * (-t / 0.008).exp()) / RATE as f32;
        *v = (t / 0.002).min(1.0) * ((TAU * phase).sin() + 0.2 * (TAU * 2.0 * phase).sin()) * (-t / 0.08).exp();
    }
    finish_lap(s, 0.17)
}

/// 「キラキラ」: ド・ミ・ソ・ド (基音から) を 35ms ずつずらして鳴らし、最後の音を長めに残す
fn sparkle(f: f32) -> Vec<f32> {
    let mut s = samples(0.6);
    for (j, k) in [1.0, 1.26, 1.498, 2.0].into_iter().enumerate() {
        let tau = if j == 3 { 0.2 } else { 0.08 };
        add_partials(&mut s, f * k, 0.035 * j as f32, 0.002, &[(1.0, 0.7, tau), (3.0, 0.08, tau / 3.0)]);
    }
    finish_lap(s, 0.17)
}

/// 白色雑音 (xorshift。作り分けごとに種を変える)
struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}

/// 1 次のローパスの係数 (遮断周波数 hz)
fn lp_coef(hz: f32) -> f32 {
    1.0 - (-TAU * hz / RATE as f32).exp()
}

/// 2 次のバンドパス (RBJ の式。中心での大きさは 1)。雑音を通して、帯域を絞った打音を作る
struct Bandpass {
    b0: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl Bandpass {
    fn new(hz: f32, q: f32) -> Bandpass {
        let w = TAU * hz / RATE as f32;
        let alpha = w.sin() / (2.0 * q);
        let a0 = 1.0 + alpha;
        Bandpass { b0: alpha / a0, a1: -2.0 * w.cos() / a0, a2: (1.0 - alpha) / a0, x1: 0.0, x2: 0.0, y1: 0.0, y2: 0.0 }
    }

    fn next(&mut self, x: f32) -> f32 {
        let y = self.b0 * (x - self.x2) - self.a1 * self.y1 - self.a2 * self.y2;
        (self.x2, self.x1, self.y2, self.y1) = (self.x1, x, self.y1, y);
        y
    }
}

/// タイプ音の仕上げ: 頭の 0.5ms を丸め、最後の 3ms で消しきり、大きさをそろえる
fn finish_click(mut s: Vec<f32>, peak: f32) -> Vec<f32> {
    let attack = (0.0005 * RATE as f32) as usize;
    for (i, v) in s.iter_mut().take(attack).enumerate() {
        *v *= i as f32 / attack as f32;
    }
    fade_out(&mut s, 0.003);
    normalize(&mut s, peak);
    s
}

/// 「メカニカル」: メカニカルキーボードを底まで打ち込んだ音。三つの音を混ぜる:
/// * 硬い「カチャッ」: 2.33kHz を中心に 1.97k・2.72k・3.33kHz が並ぶ共鳴。すぐ消え、1kHz あたりの「コ」は少し長く残る。
///   2.35k・4k・5.5kHz のチリッとした響きが少しだけあとに残る (強すぎると耳につくので控えめにした)
/// * 雑音の「シャッ」: 2.5kHz を中心にした雑音を短く鳴らし、共鳴だけのカリカリした硬さを和らげる
/// * 机に響く低い「ドッ」: 叩いた瞬間に音程が 145Hz から 55Hz へ落ちる打撃 ([`Thump`])
///
/// 85ms ほどあとに、キーが戻る音を小さく鳴らす。打つたびに雑音が変わっても混ざり具合がそろうよう、雑音と「ドッ」は
/// カチャッの大きさ (RMS) に対する比で混ぜる。共鳴を一斉に鳴らした最初の 1ms ほどは鋭く飛び出て、速く打つとうるさいので、
/// カチャッと雑音の出だしを 1.2ms ほどかけて丸める (「ドッ」は丸めない)。
/// p は高さの倍率、pv は作り分けだけの高さの倍率 (キーが戻るまでの間は、高さの段階では変えない)
fn mechanical(p: f32, pv: f32, n: &mut Noise) -> Vec<f32> {
    // 底打ちまでの間 (頭の丸めにかからないよう少しあける)
    const DOWN: f32 = 0.001;
    // カチャッ・コの共鳴 (中心周波数, Q, 大きさ)。Q は消える速さ (τ = Q / πf) から決めた
    const CLACK: [(f32, f32, f32); 6] = [(2330.0, 16.0, 1.0), (1970.0, 13.0, 0.5), (2720.0, 17.0, 0.6), (3330.0, 20.0, 0.5), (1010.0, 20.0, 0.35), (4700.0, 16.0, 0.4)];
    // あとに残る響き
    const RING: [(f32, f32, f32); 3] = [(2350.0, 70.0, 0.8), (4030.0, 60.0, 0.9), (5550.0, 50.0, 0.7)];
    const G: f32 = 180.0; // 共鳴の大きさ
    const NZ: f32 = 0.5; // 共鳴を鳴らす打撃の雑音
    const H: f32 = 0.6; // 打った瞬間の高い雑音
    const UPA: f32 = 0.35; // 戻りの大きさ
    const ATTACK: f32 = 0.0012; // 出だしを丸める長さ
    const PEAK: f32 = 0.11;
    // 混ぜる比 (カチャッは残る響きまで入れた大きさを 1 とする)
    const MIX_CLACK: f32 = 0.75;
    const MIX_RING: f32 = 0.5; // 残る響きはカチャッの中でさらに半分
    const MIX_NOISE: f32 = 0.4;
    const MIX_THUMP: f32 = 1.1;
    let up = DOWN + 0.085 / pv;
    let len = samples(0.15).len();
    let (mut clack, mut ring, mut noise, mut thump) = (vec![0.0f32; len], vec![0.0f32; len], vec![0.0f32; len], vec![0.0f32; len]);
    // 戻りの共鳴は少し高めに鳴る
    let res = |list: &[(f32, f32, f32)], k: f32| -> Vec<(Bandpass, Bandpass, f32)> { list.iter().map(|&(f, q, a)| (Bandpass::new(f * p, q), Bandpass::new(f * p * k, q), a)).collect() };
    let (mut clack_res, mut ring_res) = (res(&CLACK, 1.03), res(&RING, 1.03));
    let mut noise_bands = [Bandpass::new(2500.0 * p, 0.8), Bandpass::new(4500.0 * p, 1.0)];
    let (mut thump_down, mut thump_up) = (Thump::new(p, 0.0, 0.0007, 0.035), Thump::new(p, 0.0, 0.0007, 0.035));
    let (a_hi, a_lo) = (lp_coef(4000.0), lp_coef(250.0));
    let (mut hi_lo, mut lo) = (0.0f32, 0.0f32);
    let (d0, u0) = ((DOWN * RATE as f32) as usize, (up * RATE as f32) as usize);
    for i in 0..len {
        let t = i as f32 / RATE as f32;
        let x = n.next();
        hi_lo += a_hi * (x - hi_lo);
        lo += a_lo * (x - lo);
        let (td, tu) = (t - DOWN, t - up);
        let hit = |t: f32, at: usize| (if i == at { 1.0 } else { 0.0 }) + if t >= 0.0 { NZ * x * (-t / 0.0004).exp() } else { 0.0 };
        let (imp, imp_up) = (hit(td, d0), UPA * hit(tu, u0));
        let sum = |list: &mut [(Bandpass, Bandpass, f32)]| list.iter_mut().map(|(d, u, a)| *a * (d.next(imp) + u.next(imp_up))).sum::<f32>();
        let air = |t: f32| if t >= 0.0 { H * (x - hi_lo) * (-t / 0.0015).exp() } else { 0.0 };
        clack[i] = G * sum(&mut clack_res) + air(td) + UPA * air(tu);
        ring[i] = G * sum(&mut ring_res);
        let env = |t: f32| if t >= 0.0 { (-t / 0.002).exp() + 0.2 * (-t / 0.006).exp() } else { 0.0 };
        noise[i] = (noise_bands[0].next(x) + 0.6 * noise_bands[1].next(x)) * (env(td) + UPA * env(tu));
        thump[i] = thump_down.next(td, lo) + 0.2 * thump_up.next(tu, lo);
    }
    let r = rms(&clack.iter().zip(&ring).map(|(c, g)| c + g).collect::<Vec<f32>>());
    let (kn, kt) = (MIX_NOISE * r / rms(&noise), MIX_THUMP * r / rms(&thump));
    let s = (0..len)
        .map(|i| {
            let td = i as f32 / RATE as f32 - DOWN;
            let attack = if td < 0.0 { 0.0 } else { 1.0 - (-td / ATTACK).exp() };
            attack * (MIX_CLACK * (clack[i] + MIX_RING * ring[i]) + kn * noise[i]) + kt * thump[i]
        })
        .collect();
    // 出だしを丸めたぶん、いちばん大きいところが下がるので、ほかのタイプ音より小さい値でそろえる (平均の大きさは同じくらい)
    finish_click(s, PEAK)
}

/// 「パンタグラフ」: ノート PC のような浅いキーを、机ごと鳴らすように打った音。音程が落ちる低い「ドッ」([`Thump`]) と
/// 木の机の板の響き ([`Desk`]) だけで作り、カチャッは入れない。低い音だけだと鳴り始めが遅れて聞こえるので、待ちを入れず、
/// 「ドッ」を波の山から鳴らし始める。85ms ほどあとに、キーが戻る音をごく小さく鳴らす。p・pv は [`mechanical`] と同じ
fn pantograph(p: f32, pv: f32, n: &mut Noise) -> Vec<f32> {
    // 机の音を低め・長めにする
    const HEAVY: f32 = 0.8;
    let up = 0.085 / pv;
    let mut s = samples(0.15);
    let (mut thump_down, mut thump_up) = (Thump::new(p * HEAVY, TAU / 4.0, 0.0002, 0.06), Thump::new(p * HEAVY, 0.0, 0.0002, 0.06));
    let (mut desk_down, mut desk_up) = (Desk::new(p * HEAVY), Desk::new(p * HEAVY));
    let a_lo = lp_coef(250.0);
    let mut lo = 0.0f32;
    let u0 = (up * RATE as f32) as usize;
    for (i, v) in s.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let x = n.next();
        lo += a_lo * (x - lo);
        let tu = t - up;
        // 机を打つ力: 1 サンプルのインパルスと短い雑音
        let hit = |t: f32, at: usize| if t >= 0.0 { (if i == at { 1.0 } else { 0.0 }) + 0.6 * x * (-t / 0.0015).exp() } else { 0.0 };
        let down = thump_down.next(t, lo) + 120.0 * desk_down.next(hit(t, 0));
        let back = thump_up.next(tu, lo) + 120.0 * desk_up.next(hit(tu, u0));
        *v = down + 0.15 * back;
    }
    // 低い音が長く続くので、ほかより少し小さく
    finish_click(s, 0.21)
}

/// 机に響く低い「ドッ」: 叩いた瞬間に音程が 145Hz から 55Hz へすばやく落ちる打撃に、250Hz より下の雑音を短く添える
struct Thump {
    /// 高さの倍率
    k: f32,
    phase: f32,
    /// 立ち上がりと消える速さ (秒)
    attack: f32,
    tau: f32,
}

impl Thump {
    fn new(k: f32, phase: f32, attack: f32, tau: f32) -> Thump {
        Thump { k, phase, attack, tau }
    }

    /// t は打ってからの秒 (負ならまだ鳴らさない)、lo は 250Hz より下の雑音
    fn next(&mut self, t: f32, lo: f32) -> f32 {
        if t < 0.0 {
            return 0.0;
        }
        let f = (55.0 + 90.0 * (-t / 0.010).exp()) * self.k;
        self.phase += TAU * f / RATE as f32;
        (1.0 - (-t / self.attack).exp()) * (-t / self.tau).exp() * self.phase.sin() + 3.0 * lo * (-t / 0.006).exp()
    }
}

/// 木の机の板の響き: 90〜560Hz のそろわない鳴り (中心周波数, Q, 大きさ)
struct Desk(Vec<(Bandpass, f32)>);

impl Desk {
    fn new(k: f32) -> Desk {
        const MODES: [(f32, f32, f32); 5] = [(90.0, 4.0, 1.0), (150.0, 5.0, 0.8), (235.0, 6.0, 0.6), (370.0, 6.0, 0.4), (560.0, 7.0, 0.25)];
        Desk(MODES.iter().map(|&(f, q, a)| (Bandpass::new(f * k, q), a)).collect())
    }

    fn next(&mut self, x: f32) -> f32 {
        self.0.iter_mut().map(|(b, a)| *a * b.next(x)).sum()
    }
}

/// 二乗平均の平方根 (音の大きさ)
fn rms(s: &[f32]) -> f32 {
    (s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32).sqrt()
}

/// 「静音」: 700Hz より下だけ残した雑音の「コッ」と 260Hz の短い響き
fn silent(p: f32, n: &mut Noise) -> Vec<f32> {
    let mut s = samples(0.05);
    let a = lp_coef(700.0 * p);
    let mut lo = 0.0f32;
    for (i, v) in s.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        lo += a * (n.next() - lo);
        *v = 2.0 * lo * (-t / 0.004).exp() + 0.5 * (TAU * 260.0 * p * t).sin() * (-t / 0.01).exp();
    }
    finish_click(s, 0.16)
}

/// 「タイプライター」: 電動タイプライター (IBM の Selectric のような、活字が球についたもの) の「ジャカッ」。録音から測った、
/// 帯域 (2/3 オクターブごと) ごとの大きさの移り変わりに合わせて雑音を動かす。1 打は次のように進む:
/// * 打鍵のごく小さな「チッ」
/// * 活字の球が回る「ジャー」(12ms。本物は 40ms ほどあるが、そのままだと打鍵から遅れて聞こえるので縮めた)
/// * 打撃: 2〜8kHz が平らに鳴る密な雑音が 45ms ほど続き、途中で一度小さく途切れる。頭に中音域 (900Hz あたり) の短い「カッ」を
///   足して芯を出す (帯域の平均だけだとスカスカに聞こえるので)。318Hz・425Hz・3kHz あたりがかすかに響く
/// * 余韻: 20ms ほどで消えていく
fn typewriter(p: f32, n: &mut Noise) -> Vec<f32> {
    // 帯域の中心周波数と、段階ごとの大きさ (dB)
    const BANDS: [f32; 12] = [125.0, 198.0, 314.0, 500.0, 793.0, 1259.0, 2000.0, 3174.0, 5039.0, 8000.0, 12699.0, 20158.0];
    const TICK_DB: [f32; 12] = [-60.0, -60.0, -60.0, -60.0, -50.0, -45.0, -40.0, -30.0, -22.0, -20.0, -25.0, -40.0];
    const WHIRR_DB: [f32; 12] = [-40.0, -35.0, -29.0, -26.0, -19.0, -14.0, -14.0, -11.0, -13.0, -14.0, -20.0, -31.0];
    const HIT_DB: [f32; 12] = [-27.0, -21.0, -14.0, -14.0, -11.0, -6.0, -5.0, -3.0, -6.0, -5.0, -10.0, -21.0];
    const WHIRR: f32 = 0.012; // 「ジャー」の長さ
    const HIT: f32 = 0.045; // 打撃の長さ
    const TAIL: f32 = 0.018; // 余韻の消える速さ
    let len = samples(WHIRR + HIT + 3.0 * TAIL).len();
    let mut bands: Vec<Bandpass> = BANDS.iter().map(|&f| Bandpass::new((f * p).min(20000.0), 2.1)).collect();
    let mut tones = [Bandpass::new(318.0 * p, 30.0), Bandpass::new(425.0 * p, 30.0), Bandpass::new(3023.0 * p, 40.0)];
    let mut knock = [Bandpass::new(900.0 * p, 2.0), Bandpass::new(1440.0 * p, 2.0)];
    let db = |d: f32| 10f32.powf(d / 20.0);
    let mut s = vec![0.0f32; len];
    for (i, v) in s.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let x = n.next();
        let th = t - WHIRR;
        let tick = if t < 0.003 { (-t / 0.001).exp() } else { 0.0 };
        let (whirr, hit) = if th < 0.0 {
            // 始まりは急で、打撃まで 10dB ほど大きくなる
            (db(-10.0 * (1.0 - t / WHIRR)) * (t / 0.002).min(1.0), 0.0)
        } else {
            let shape = if th < HIT { 1.0 - 0.35 * (-((th - HIT * 0.28) / (HIT * 0.06)).powi(2)).exp() } else { (-(th - HIT) / TAIL).exp() };
            (0.0, shape * (th / 0.0015).min(1.0))
        };
        let mut y = 0.0;
        for (k, b) in bands.iter_mut().enumerate() {
            y += (tick * db(TICK_DB[k]) + whirr * db(WHIRR_DB[k]) + hit * db(HIT_DB[k])) * b.next(x);
        }
        let ring: f32 = tones.iter_mut().map(|b| b.next(x)).sum();
        // 「カッ」は短く山にした雑音で鳴らす (1 サンプルのインパルスだと鋭く飛び出てうるさい)
        let ex = if th >= 0.0 { x * (1.0 - (-th / 0.0004).exp()) * (-th / 0.0012).exp() } else { 0.0 };
        let k = knock[0].next(ex) + 0.5 * knock[1].next(ex);
        let k_env = if th >= 0.0 { (-th / 0.006).exp() } else { 0.0 };
        *v = y + 0.9 * hit * ring + 20.0 * k * k_env;
    }
    fade_out(&mut s, 0.01);
    finish_click(s, 0.18)
}

/// 「ポップ」: サイン波を 1200Hz から 700Hz へすばやく下げながら、12ms ほどで消す
fn pop(p: f32) -> Vec<f32> {
    let mut s = samples(0.045);
    let mut phase = 0.0f32;
    for (i, v) in s.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        phase += (700.0 + 500.0 * (-t / 0.006).exp()) * p / RATE as f32;
        *v = (TAU * phase).sin() * (-t / 0.012).exp();
    }
    finish_click(s, 0.11)
}

/// 「ウッド」: 木を叩いた乾いた「コッ」。480Hz の基音は叩いた瞬間だけ少し高く、15ms ほどで消す。
/// 2.76 倍の上の音は 4ms で消し、こもった胴の鳴り (900Hz あたりの雑音) と低い雑音の打音を足して、全体の高音を削る
fn wood(p: f32, n: &mut Noise) -> Vec<f32> {
    let mut s = samples(0.06);
    let mut body = Bandpass::new(900.0 * p, 3.0);
    let (a, a_out) = (lp_coef(1200.0), lp_coef(2500.0));
    let (mut lo, mut out) = (0.0f32, 0.0f32);
    let mut phase = 0.0f32;
    for (i, v) in s.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let x = n.next();
        lo += a * (x - lo);
        phase += 480.0 * p * (1.0 + 0.06 * (-t / 0.004).exp()) / RATE as f32;
        let tone = (TAU * phase).sin() * (-t / 0.015).exp() + 0.25 * (TAU * 2.76 * phase).sin() * (-t / 0.004).exp();
        let knock = 1.2 * lo * (-t / 0.003).exp() + 0.6 * body.next(x) * (-t / 0.006).exp();
        out += a_out * (tone + knock - out);
        *v = out;
    }
    finish_click(s, 0.12)
}

/// 「ティック」: 5.2kHz のサイン波を 2.5ms ほどで消し、頭にごく短い高い雑音
fn tick(p: f32, n: &mut Noise) -> Vec<f32> {
    let mut s = samples(0.02);
    let a = lp_coef(4000.0);
    let mut lo = 0.0f32;
    for (i, v) in s.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let x = n.next();
        lo += a * (x - lo);
        *v = (TAU * 5200.0 * p * t).sin() * (-t / 0.0025).exp() + 0.5 * (x - lo) * (-t / 0.0008).exp();
    }
    finish_click(s, 0.12)
}

/// 最後の sec 秒で消しきる
fn fade_out(s: &mut [f32], sec: f32) {
    let n = s.len();
    let fade = ((sec * RATE as f32) as usize).min(n);
    for (j, v) in s[n - fade..].iter_mut().enumerate() {
        *v *= 1.0 - j as f32 / fade as f32;
    }
}

fn normalize(s: &mut [f32], peak: f32) {
    let m = s.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    if m > 0.0 {
        s.iter_mut().for_each(|v| *v *= peak / m);
    }
}

/// モノラル 16 ビット PCM の WAV にする。gain は大きさの倍率
fn wav(s: &[f32], gain: f32) -> Vec<u8> {
    let data = (s.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + data as usize);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes()); // PCM
    b.extend_from_slice(&1u16.to_le_bytes()); // モノラル
    b.extend_from_slice(&RATE.to_le_bytes());
    b.extend_from_slice(&(RATE * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data.to_le_bytes());
    for v in s {
        b.extend_from_slice(&(((v * gain).clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes());
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pcm(w: &[u8]) -> Vec<i16> {
        w[44..].chunks(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect()
    }

    #[test]
    fn ids_round_trip() {
        for k in MissSound::ALL {
            assert_eq!(MissSound::from_id(k.id()), Some(k));
        }
        assert_eq!(serde_json::to_string(&MissSound::Dose).unwrap(), "\"dose\"");
        assert_eq!(serde_json::from_str::<MissSound>("\"dose\"").unwrap(), MissSound::Dose);
        // 前の版の id: ポロロンは Dose、なくした音 (ブブーなど) は Default (ピッ) で読む
        assert_eq!(serde_json::from_str::<MissSound>("\"chime\"").unwrap(), MissSound::Dose);
        assert_eq!(serde_json::from_str::<MissSound>("\"bubu\"").unwrap(), MissSound::Pi);
        assert_eq!(MissSound::default(), MissSound::Pi);
    }

    /// 音を WAV に書き出して耳で確かめる: TWELLJR_WAV_DIR=出力先 cargo test -p twelljr-core write_wavs -- --ignored
    /// (CI は ignore のテストも流すので、TWELLJR_WAV_DIR がなければ何もしない)
    #[test]
    #[ignore]
    fn write_wavs() {
        let Ok(dir) = std::env::var("TWELLJR_WAV_DIR") else { return };
        // 高さは 5 段階すべて、大きさはふつう
        let tones = Level::ALL.map(|pitch| Tone { pitch, ..Tone::NORMAL });
        for k in MissSound::ALL {
            for t in tones {
                if let Some(w) = k.wav(t) {
                    std::fs::write(format!("{dir}/miss-{}-{}.wav", k.id(), t.pitch.index() + 1), w).unwrap();
                }
            }
        }
        for k in LapSound::ALL {
            for t in tones {
                if let Some(w) = k.wav(t) {
                    std::fs::write(format!("{dir}/lap-{}-{}.wav", k.id(), t.pitch.index() + 1), w).unwrap();
                }
            }
        }
        for k in TypeSound::ALL {
            for t in tones {
                for v in 0..TypeSound::VARIANTS {
                    if let Some(w) = k.wav(t, v) {
                        std::fs::write(format!("{dir}/type-{}-{}-{v}.wav", k.id(), t.pitch.index() + 1), w).unwrap();
                    }
                }
            }
        }
    }

    #[test]
    fn type_sound_ids_round_trip() {
        for k in TypeSound::ALL {
            assert_eq!(TypeSound::from_id(k.id()), Some(k));
        }
        assert_eq!(serde_json::to_string(&TypeSound::Wood).unwrap(), "\"wood\"");
        assert_eq!(serde_json::from_str::<TypeSound>("\"wood\"").unwrap(), TypeSound::Wood);
        // 知らない id は鳴らさない
        assert_eq!(serde_json::from_str::<TypeSound>("\"nothing\"").unwrap(), TypeSound::Off);
        assert_eq!(TypeSound::default(), TypeSound::Off);
    }

    /// タイプ音: 速く打っても重なりすぎないよう短く、ミスの音 (ピッ) より小さく、最後は消えきっている。作り分けはそれぞれ違う
    #[test]
    fn type_sounds_are_short_and_quiet() {
        assert!(TypeSound::Off.wav(Tone::NORMAL, 0).is_none());
        for k in TypeSound::ALL.into_iter().filter(|&k| k != TypeSound::Off) {
            let ws: Vec<Vec<u8>> = (0..TypeSound::VARIANTS).map(|v| k.wav(Tone::NORMAL, v).unwrap()).collect();
            for w in &ws {
                assert_eq!(&w[..4], b"RIFF");
                let p = pcm(w);
                // メカニカル・パンタグラフはキーが戻る音まで含めるので少し長い
                assert!(p.len() as f32 / RATE as f32 <= 0.15, "{k:?}");
                let m = p.iter().map(|v| v.unsigned_abs()).max().unwrap() as f32 / 32767.0;
                assert!(m <= 0.221 && m > 0.1, "{k:?}: {m}");
                // 平均の大きさはミスの音の「ピッ」(およそ 0.034) より小さい
                let rms = (p.iter().map(|&x| (x as f32 / 32767.0).powi(2)).sum::<f32>() / p.len() as f32).sqrt();
                assert!(rms < 0.031, "{k:?}: {rms}");
                assert!(p.last().unwrap().unsigned_abs() < 200, "{k:?}");
                assert!(p.first().unwrap().unsigned_abs() < 200, "{k:?}");
            }
            assert_ne!(ws[0], ws[1], "{k:?}");
            // 同じ作り分けは何度作っても同じ
            assert_eq!(ws[2], k.wav(Tone::NORMAL, 2).unwrap(), "{k:?}");
        }
    }

    #[test]
    fn lap_sound_ids_round_trip() {
        for k in LapSound::ALL {
            assert_eq!(LapSound::from_id(k.id()), Some(k));
        }
        assert_eq!(serde_json::from_str::<LapSound>("\"bell\"").unwrap(), LapSound::Bell);
        assert_eq!(serde_json::from_str::<LapSound>("\"nothing\"").unwrap(), LapSound::Off);
        assert_eq!(LapSound::default(), LapSound::Off);
    }

    #[test]
    fn level_ids_round_trip() {
        for k in Level::ALL {
            assert_eq!(Level::from_id(k.id()), Some(k));
        }
        assert_eq!(serde_json::from_str::<Level>("\"very_high\"").unwrap(), Level::VeryHigh);
        assert_eq!(serde_json::from_str::<Level>("\"nothing\"").unwrap(), Level::Normal);
        assert_eq!(Level::Normal.ratio(Level::LAP_STEP), 1.0);
        assert_eq!(Level::Normal.gain(), 1.0);
        // ラップの音の高さは前の版と同じ (半音 4 つずつ)
        assert!((Level::VeryHigh.ratio(Level::LAP_STEP) - 2f32.powf(8.0 / 12.0)).abs() < 1e-6);
        assert_eq!(serde_json::to_value(Tone::NORMAL).unwrap(), serde_json::json!({ "pitch": "normal", "volume": "normal" }));
        let all: std::collections::HashSet<usize> = Level::ALL.iter().flat_map(|&pitch| Level::ALL.map(|volume| Tone { pitch, volume }.index())).collect();
        assert_eq!(all, (0..25).collect());
    }

    /// 0 をまたぐ回数 (高さの目安)
    fn crossings(p: &[i16]) -> usize {
        p.windows(2).filter(|w| (w[0] < 0) != (w[1] < 0)).count()
    }

    fn peak(p: &[i16]) -> f32 {
        p.iter().map(|v| v.unsigned_abs()).max().unwrap() as f32 / 32767.0
    }

    /// ミスの音・タイプ音も、高さの段階が上がると高くなり、長さは変わらない
    #[test]
    fn miss_and_type_sounds_by_pitch() {
        for k in MissSound::ALL.into_iter().filter(|&k| k != MissSound::Os) {
            let ps: Vec<Vec<i16>> = Level::ALL.iter().map(|&pitch| pcm(&k.wav(Tone { pitch, ..Tone::NORMAL }).unwrap())).collect();
            assert!(ps.windows(2).all(|w| w[0].len() == w[1].len()), "{k:?}");
            let c: Vec<usize> = ps.iter().map(|p| crossings(p)).collect();
            assert!(c.windows(2).all(|c| c[0] < c[1]), "{k:?}: {c:?}");
            assert!(ps.iter().all(|p| p.last().unwrap().unsigned_abs() < 200), "{k:?}");
        }
        for k in TypeSound::ALL.into_iter().filter(|&k| k != TypeSound::Off) {
            let ps: Vec<Vec<i16>> = Level::ALL.iter().map(|&pitch| pcm(&k.wav(Tone { pitch, ..Tone::NORMAL }, 0).unwrap())).collect();
            assert!(ps.windows(2).all(|w| w[0].len() == w[1].len()), "{k:?}");
            assert_ne!(ps[0], ps[4], "{k:?}");
            assert!(ps.iter().all(|p| p.last().unwrap().unsigned_abs() < 200 && p.first().unwrap().unsigned_abs() < 200), "{k:?}");
        }
    }

    /// 大きさの段階が上がると大きくなり、いちばん大きくしても割れない (形は同じ)
    #[test]
    fn sounds_by_volume() {
        let check = |name: String, make: &dyn Fn(Level) -> Vec<u8>| {
            let peaks: Vec<f32> = Level::ALL.iter().map(|&v| peak(&pcm(&make(v)))).collect();
            assert!(peaks.windows(2).all(|w| w[0] < w[1]), "{name}: {peaks:?}");
            assert!(peaks[4] < 0.99, "{name}: {peaks:?}");
            assert!((peaks[0] / peaks[2] - 0.25).abs() < 0.01, "{name}: {peaks:?}");
        };
        for k in MissSound::ALL.into_iter().filter(|&k| k != MissSound::Os) {
            check(format!("{k:?}"), &|volume| k.wav(Tone { volume, ..Tone::NORMAL }).unwrap());
        }
        for k in TypeSound::ALL.into_iter().filter(|&k| k != TypeSound::Off) {
            check(format!("{k:?}"), &|volume| k.wav(Tone { volume, ..Tone::NORMAL }, 1).unwrap());
        }
        for k in LapSound::ALL.into_iter().filter(|&k| k != LapSound::Off) {
            check(format!("{k:?}"), &|volume| k.wav(Tone { volume, ..Tone::NORMAL }).unwrap());
        }
    }

    /// ラップの音: 1 秒未満で、ミスの音と同じくらいの大きさで、最後は消えきっている。高さの段階が上がると高くなる
    #[test]
    fn lap_sounds_by_pitch() {
        for pitch in Level::ALL {
            assert!(LapSound::Off.wav(Tone { pitch, ..Tone::NORMAL }).is_none());
        }
        for k in LapSound::ALL.into_iter().filter(|&k| k != LapSound::Off) {
            let mut crossings = Vec::new();
            for pitch in Level::ALL {
                let w = k.wav(Tone { pitch, ..Tone::NORMAL }).unwrap();
                assert_eq!(&w[..4], b"RIFF");
                let p = pcm(&w);
                assert!((p.len() as f32) < RATE as f32, "{k:?}");
                let m = p.iter().map(|v| v.unsigned_abs()).max().unwrap() as f32 / 32767.0;
                assert!(m <= 0.201 && m > 0.1, "{k:?}: {m}");
                assert!(p.last().unwrap().unsigned_abs() < 200, "{k:?}");
                // 最初の 50ms で 0 をまたぐ回数 (高さの目安)
                crossings.push(p[..(0.05 * RATE as f32) as usize].windows(2).filter(|w| (w[0] < 0) != (w[1] < 0)).count());
            }
            assert!(crossings.windows(2).all(|c| c[0] < c[1]), "{k:?}: {crossings:?}");
        }
    }

    #[test]
    fn wav_has_header_and_quiet_peaks() {
        assert!(MissSound::Os.wav(Tone::NORMAL).is_none());
        for (k, sec, peak) in [
            (MissSound::Pi, 0.12, 0.15),
            (MissSound::Dose, 1.6, 0.25),
            (MissSound::Anki, 0.16, 0.25),
            (MissSound::Mine, 0.08, 0.3),
            (MissSound::Sushi, 0.32, 0.2),
            (MissSound::Z, 0.17, 0.18),
            (MissSound::Etai, 0.082, 0.22),
        ] {
            let w = k.wav(Tone::NORMAL).unwrap();
            assert_eq!(&w[..4], b"RIFF");
            assert_eq!(&w[8..16], b"WAVEfmt ");
            assert_eq!(u32::from_le_bytes(w[4..8].try_into().unwrap()) as usize, w.len() - 8);
            let p = pcm(&w);
            assert_eq!(p.len(), (sec * RATE as f32).round() as usize, "{k:?}");
            let m = p.iter().map(|v| v.unsigned_abs()).max().unwrap() as f32 / 32767.0;
            assert!(m <= peak + 0.001 && m > peak * 0.9, "{k:?}: {m}");
            // 最後は消えきっている (鳴らし直したときにぷつっといわない)
            assert!(p.last().unwrap().unsigned_abs() < 200, "{k:?}");
        }
    }
}
