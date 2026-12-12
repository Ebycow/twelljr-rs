//! ミスの音。原版は OS の警告音 (VB の `Beep`) だけだが、移植版では音を選べる。
//! OS の警告音以外はここで WAV を作り、鳴らすのは [`crate::shell::beep`] (Web 版は画面側) に任せる。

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

    /// WAV (モノラル 16 ビット)。OS の警告音は None
    pub fn wav(self) -> Option<Vec<u8>> {
        let s = match self {
            MissSound::Os => return None,
            MissSound::Pi => pi(),
            MissSound::Dose => dose(),
            MissSound::Anki => anki(),
            MissSound::Mine => mine(),
            MissSound::Sushi => sushi(),
            MissSound::Z => z(),
            MissSound::Etai => etai(),
        };
        Some(wav(&s))
    }
}

const RATE: u32 = 44100;

fn samples(sec: f32) -> Vec<f32> {
    vec![0.0; (sec * RATE as f32).round() as usize]
}

/// 880Hz のサイン波を 0.12 秒、音量 0.15 から 0.001 へ指数で下げる (Web 版の元の音)
fn pi() -> Vec<f32> {
    let mut s = samples(0.12);
    for (i, v) in s.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        *v = (TAU * 880.0 * t).sin() * 0.15 * (0.001f32 / 0.15).powf(t / 0.12);
    }
    s
}

/// 「Dose」: ファ (ゆっくり立ち上がる柔らかい音)・ソ (小さい)・ド (いちばん大きい) を 50ms ずつ
/// ずらして鳴らし、それぞれ指数で消す。2 倍音を少し足し、短い反響を 2 つ重ねる
fn dose() -> Vec<f32> {
    // (周波数, 鳴り始め 秒, 大きさ, 立ち上がり 秒, 消える速さ 秒)
    const NOTES: [(f32, f32, f32, f32, f32); 3] = [(349.23, 0.0, 0.45, 0.05, 0.5), (392.0, 0.05, 0.18, 0.02, 0.4), (523.25, 0.1, 1.0, 0.015, 0.38)];
    let mut s = samples(1.6);
    for (f, start, amp, attack, tau) in NOTES {
        let a = (start * RATE as f32) as usize;
        for i in 0..s.len() - a {
            let t = i as f32 / RATE as f32;
            let env = amp * (t / attack).min(1.0) * (-t / tau).exp();
            s[a + i] += env * ((TAU * f * t).sin() + 0.04 * (TAU * 2.0 * f * t).sin());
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
fn anki() -> Vec<f32> {
    const TICK: [(f32, f32); 4] = [(1206.0, 0.09), (1610.0, 0.07), (1897.0, 0.06), (2592.0, 0.05)];
    let mut s = samples(0.16);
    for (i, v) in s.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let head = (-t / 0.033).exp() * if t < 0.035 { 1.0 } else { (-(t - 0.035) / 0.006).exp() };
        let body = (TAU * 900.0 * t).sin() * (head + 0.06 * (-t / 0.12).exp());
        let tick: f32 = TICK.iter().map(|&(f, a)| a * (TAU * f * t).sin()).sum::<f32>() * (-t / 0.004).exp();
        *v = (t / 0.001).min(1.0) * (body + tick);
    }
    fade_out(&mut s, 0.03);
    normalize(&mut s, 0.25);
    s
}

/// 「Mine」: 512Hz のサイン波を 30ms ほど保ってから 10ms ほどで消す。頭に 155Hz の低い打音と 3 倍音を足す
fn mine() -> Vec<f32> {
    let mut s = samples(0.08);
    for (i, v) in s.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let body = (TAU * 512.0 * t).sin() * (-t / 0.054).exp() * if t < 0.03 { 1.0 } else { (-(t - 0.03) / 0.01).exp() };
        let thump = 0.3 * (TAU * 155.0 * t).sin() * (-t / 0.01).exp();
        let click = 0.16 * (TAU * 1536.0 * t).sin() * (-t / 0.008).exp();
        *v = (t / 0.001).min(1.0) * (body + thump + click);
    }
    fade_out(&mut s, 0.01);
    normalize(&mut s, 0.3);
    s
}

/// 「Sushi」: サイン波を 665Hz から 780Hz へ上げながら、0.3 秒で消す
fn sushi() -> Vec<f32> {
    let mut s = samples(0.32);
    let mut phase = 0.0f32;
    for (i, v) in s.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        phase += (665.0 + 115.0 * (t / 0.3).min(1.0)) / RATE as f32;
        *v = (t / 0.002).min(1.0) * (TAU * phase).sin() * (-t / 0.13).exp();
    }
    fade_out(&mut s, 0.07);
    normalize(&mut s, 0.2);
    s
}

/// 「Z」: 90Hz ののこぎり波 (倍音を 6kHz まで 1/n で足す) を 0.12 秒保ち、40ms で消す。頭に短い雑音
fn z() -> Vec<f32> {
    const F: f32 = 90.5;
    let mut s = samples(0.17);
    let mut seed = 0x9e37_79b9u32;
    for (i, v) in s.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let mut x = 0.0;
        let mut k = 1.0;
        while F * k < 6000.0 {
            x += (TAU * F * k * t).sin() / k;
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
fn etai() -> Vec<f32> {
    const PARTS: [(f32, f32); 3] = [(56.2, 1.0), (517.5, 1.0), (2048.0, 0.35)];
    let mut s = samples(0.082);
    for (i, v) in s.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        *v = (t / 0.002).min(1.0) * PARTS.iter().map(|&(f, a)| a * (TAU * f * t).sin()).sum::<f32>();
    }
    fade_out(&mut s, 0.002);
    normalize(&mut s, 0.22);
    s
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

/// モノラル 16 ビット PCM の WAV にする
fn wav(s: &[f32]) -> Vec<u8> {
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
        b.extend_from_slice(&((v.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes());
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
        for k in MissSound::ALL {
            if let Some(w) = k.wav() {
                std::fs::write(format!("{dir}/{}.wav", k.id()), w).unwrap();
            }
        }
    }

    #[test]
    fn wav_has_header_and_quiet_peaks() {
        assert!(MissSound::Os.wav().is_none());
        for (k, sec, peak) in [
            (MissSound::Pi, 0.12, 0.15),
            (MissSound::Dose, 1.6, 0.25),
            (MissSound::Anki, 0.16, 0.25),
            (MissSound::Mine, 0.08, 0.3),
            (MissSound::Sushi, 0.32, 0.2),
            (MissSound::Z, 0.17, 0.18),
            (MissSound::Etai, 0.082, 0.22),
        ] {
            let w = k.wav().unwrap();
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
