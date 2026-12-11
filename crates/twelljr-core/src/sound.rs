//! ミスの音。原版は OS の警告音 (VB の `Beep`) だけだが、移植版では音を選べる。
//! OS の警告音以外はここで WAV を作り、鳴らすのは [`crate::shell::beep`] (Web 版は画面側) に任せる。

use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

/// ミスの音の種類
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MissSound {
    /// OS の警告音 (原版どおり)。Web 版にはないので [`MissSound::Pi`] で鳴らす
    #[default]
    Os,
    /// 短い「ピッ」
    Pi,
    /// 「ブブー」(はずれのブザー)
    Bubu,
    /// 「ポロロン」(ファ・ソ・ドと上がる柔らかい和音)
    Chime,
}

impl MissSound {
    pub const ALL: [MissSound; 4] = [MissSound::Os, MissSound::Pi, MissSound::Bubu, MissSound::Chime];

    /// メニューなどで使う id
    pub fn id(self) -> &'static str {
        match self {
            MissSound::Os => "os",
            MissSound::Pi => "pi",
            MissSound::Bubu => "bubu",
            MissSound::Chime => "chime",
        }
    }

    pub fn from_id(s: &str) -> Option<MissSound> {
        MissSound::ALL.into_iter().find(|k| k.id() == s)
    }

    /// メニューの表示
    pub fn label(self) -> &'static str {
        match self {
            MissSound::Os => "OSの警告音(S)",
            MissSound::Pi => "ピッ(P)",
            MissSound::Bubu => "ブブー(B)",
            MissSound::Chime => "ポロロン(W)",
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
            MissSound::Bubu => bubu(),
            MissSound::Chime => chime(),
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

/// 「ブッ・ブー」: 低い矩形波 (奇数倍音を 4kHz まで足す) を短く 1 回、少し空けて長く 1 回
fn bubu() -> Vec<f32> {
    const F: f32 = 100.0;
    let mut s = samples(0.34);
    for (start, len) in [(0.0, 0.07), (0.11, 0.22)] {
        let a = (start * RATE as f32) as usize;
        let n = (len * RATE as f32) as usize;
        for i in 0..n {
            let t = i as f32 / RATE as f32;
            // 立ち上がり 5ms・切れ際 20ms で、ぷつっという音を消す
            let env = (t / 0.005).min(1.0) * ((len - t) / 0.02).clamp(0.0, 1.0);
            let mut v = 0.0;
            let mut k = 1.0;
            while F * k < 4000.0 {
                // わずかにずらした 2 本を重ねて、ブザーらしいざらつきを出す
                v += ((TAU * F * k * t).sin() + (TAU * F * 1.012 * k * t).sin()) / k;
                k += 2.0;
            }
            s[a + i] += v * env;
        }
    }
    normalize(&mut s, 0.2);
    s
}

/// 「ポロロン」: ファ (左寄りの柔らかい音)・ソ・ド (いちばん大きい) を 70ms ほどずつずらして鳴らし、
/// それぞれ指数で消す。2 倍音を少し足し、短い反響を 2 つ重ねる
fn chime() -> Vec<f32> {
    // (周波数, 鳴り始め 秒, 大きさ, 消える速さ 秒)
    const NOTES: [(f32, f32, f32, f32); 3] = [(349.23, 0.0, 0.32, 0.45), (392.0, 0.07, 0.25, 0.4), (523.25, 0.13, 1.0, 0.3)];
    let mut s = samples(1.4);
    for (f, start, amp, tau) in NOTES {
        let a = (start * RATE as f32) as usize;
        for i in 0..s.len() - a {
            let t = i as f32 / RATE as f32;
            let env = amp * (t / 0.015).min(1.0) * (-t / tau).exp();
            s[a + i] += env * ((TAU * f * t).sin() + 0.04 * (TAU * 2.0 * f * t).sin());
        }
    }
    for (delay, gain) in [(0.061, 0.22), (0.133, 0.12)] {
        let d = (delay * RATE as f32) as usize;
        for i in (d..s.len()).rev() {
            s[i] += s[i - d] * gain;
        }
    }
    // 最後の 0.3 秒で消しきる
    let n = s.len();
    let fade = (0.3 * RATE as f32) as usize;
    for (j, v) in s[n - fade..].iter_mut().enumerate() {
        *v *= 1.0 - j as f32 / fade as f32;
    }
    normalize(&mut s, 0.25);
    s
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
        assert_eq!(serde_json::to_string(&MissSound::Chime).unwrap(), "\"chime\"");
    }

    #[test]
    fn wav_has_header_and_quiet_peaks() {
        assert!(MissSound::Os.wav().is_none());
        for (k, sec, peak) in [(MissSound::Pi, 0.12, 0.15), (MissSound::Bubu, 0.34, 0.2), (MissSound::Chime, 1.4, 0.25)] {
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
