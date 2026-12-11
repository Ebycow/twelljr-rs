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
    /// 「ポロロン」(ファ・ソ・ドと上がる柔らかい和音)
    Chime,
    /// 「Anki」: 頭に金属の「チッ」が付いた、すぐ消える高い音
    Anki,
    /// 「Mine」: 低い打音の付いた、ごく短い「ポッ」
    Mine,
    /// 「Sushi」: 少しずつ高くなりながら消える「ポワン」
    Sushi,
    /// 「Z」: 低く短いブザー
    Z,
    /// 「ピピッ」(短い電子音を 2 回)
    Pipi,
    /// 「ピコッ」(8 ビットのゲーム風に音が上がる)
    Piko,
    /// 「ポン」(木琴のような丸い音)
    Pon,
    /// 「コツッ」(木魚のような乾いた音)
    Kotsu,
    /// 「ブッ」(短いブザー 1 回)。前の版の「ブブー」もこれにする
    #[serde(alias = "bubu")]
    Bu,
    /// 「チーン」(澄んだ鈴の音)
    Chiin,
    /// 「ドン」(低い太鼓)
    Don,
}

impl MissSound {
    pub const ALL: [MissSound; 14] = [
        MissSound::Os,
        MissSound::Pi,
        MissSound::Chime,
        MissSound::Anki,
        MissSound::Mine,
        MissSound::Sushi,
        MissSound::Z,
        MissSound::Pipi,
        MissSound::Piko,
        MissSound::Pon,
        MissSound::Kotsu,
        MissSound::Bu,
        MissSound::Chiin,
        MissSound::Don,
    ];

    /// メニューなどで使う id
    pub fn id(self) -> &'static str {
        match self {
            MissSound::Os => "os",
            MissSound::Pi => "pi",
            MissSound::Chime => "chime",
            MissSound::Anki => "anki",
            MissSound::Mine => "mine",
            MissSound::Sushi => "sushi",
            MissSound::Z => "z",
            MissSound::Pipi => "pipi",
            MissSound::Piko => "piko",
            MissSound::Pon => "pon",
            MissSound::Kotsu => "kotsu",
            MissSound::Bu => "bu",
            MissSound::Chiin => "chiin",
            MissSound::Don => "don",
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
            MissSound::Chime => "ポロロン(W)",
            MissSound::Anki => "Anki(A)",
            MissSound::Mine => "Mine(M)",
            MissSound::Sushi => "Sushi(H)",
            MissSound::Z => "Z(Z)",
            MissSound::Pipi => "ピピッ(I)",
            MissSound::Piko => "ピコッ(K)",
            MissSound::Pon => "ポン(O)",
            MissSound::Kotsu => "コツッ(T)",
            MissSound::Bu => "ブッ(U)",
            MissSound::Chiin => "チーン(C)",
            MissSound::Don => "ドン(D)",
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
            MissSound::Chime => chime(),
            MissSound::Anki => anki(),
            MissSound::Mine => mine(),
            MissSound::Sushi => sushi(),
            MissSound::Z => z(),
            MissSound::Pipi => pipi(),
            MissSound::Piko => piko(),
            MissSound::Pon => pon(),
            MissSound::Kotsu => kotsu(),
            MissSound::Bu => bu(),
            MissSound::Chiin => chiin(),
            MissSound::Don => don(),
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

/// 「ブッ」: 低いブザーを短く 1 回
fn bu() -> Vec<f32> {
    let mut s = samples(0.12);
    buzz(&mut s, 0.0, 0.12);
    normalize(&mut s, 0.2);
    s
}

/// ブザー: 100Hz の矩形波 (奇数倍音を 4kHz まで足す) を start 秒から len 秒
fn buzz(s: &mut [f32], start: f32, len: f32) {
    const F: f32 = 100.0;
    let a = (start * RATE as f32) as usize;
    let n = ((len * RATE as f32) as usize).min(s.len() - a);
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

/// 「ポロロン」: ファ (ゆっくり立ち上がる柔らかい音)・ソ (小さい)・ド (いちばん大きい) を 50ms ずつ
/// ずらして鳴らし、それぞれ指数で消す。2 倍音を少し足し、短い反響を 2 つ重ねる
fn chime() -> Vec<f32> {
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

/// 「ピピッ」: 1320Hz のサイン波を 55ms ずつ、35ms 空けて 2 回
fn pipi() -> Vec<f32> {
    let mut s = samples(0.145);
    for start in [0.0, 0.09] {
        let a = (start * RATE as f32) as usize;
        let n = (0.055 * RATE as f32) as usize;
        for i in 0..n {
            let t = i as f32 / RATE as f32;
            let env = (t / 0.002).min(1.0) * ((0.055 - t) / 0.01).clamp(0.0, 1.0);
            s[a + i] = (TAU * 1320.0 * t).sin() * env;
        }
    }
    normalize(&mut s, 0.13);
    s
}

/// 「ピコッ」: 8 ビット風の矩形波 (奇数倍音を 8kHz まで)。シ (988Hz) を 35ms、ミ (1319Hz) に上げて消す
fn piko() -> Vec<f32> {
    let mut s = samples(0.11);
    let mut phase = 0.0f32;
    for (i, v) in s.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let f = if t < 0.035 { 987.77 } else { 1318.51 };
        phase += f / RATE as f32;
        let mut x = 0.0;
        let mut k = 1.0;
        while f * k < 8000.0 {
            x += (TAU * k * phase).sin() / k;
            k += 2.0;
        }
        let env = (t / 0.002).min(1.0) * if t < 0.035 { 1.0 } else { (-(t - 0.035) / 0.03).exp() };
        *v = x * env;
    }
    normalize(&mut s, 0.1);
    s
}

/// 「ポン」: 木琴のような音。ミ (659Hz) と、すぐ消える 3.9 倍の倍音
fn pon() -> Vec<f32> {
    let mut s = samples(0.4);
    for (i, v) in s.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let attack = (t / 0.003).min(1.0);
        *v = attack * ((TAU * 659.25 * t).sin() * (-t / 0.09).exp() + 0.3 * (TAU * 659.25 * 3.9 * t).sin() * (-t / 0.02).exp());
    }
    normalize(&mut s, 0.28);
    s
}

/// 「コツッ」: 木魚のような音。高さの違うすぐ消える音 2 つと、頭の短い雑音
fn kotsu() -> Vec<f32> {
    let mut s = samples(0.12);
    let mut seed = 0x2545_f491u32;
    for (i, v) in s.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        // 擬似乱数 (xorshift) の雑音を 3ms だけ
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let noise = (seed as f32 / u32::MAX as f32 * 2.0 - 1.0) * (-t / 0.001).exp() * 0.5;
        let body = (TAU * 820.0 * t).sin() * (-t / 0.025).exp() + 0.5 * (TAU * 1960.0 * t).sin() * (-t / 0.012).exp();
        *v = (t / 0.0005).min(1.0) * body + noise;
    }
    normalize(&mut s, 0.3);
    s
}

/// 「チーン」: 鈴の音。ド (1047Hz) に倍音でない上の音 (2.76 倍・5.4 倍) を足し、
/// 1Hz ずらした音を重ねてゆらす
fn chiin() -> Vec<f32> {
    // (周波数の倍率, 大きさ, 消える速さ 秒)
    const PARTIALS: [(f32, f32, f32); 3] = [(1.0, 1.0, 0.5), (2.76, 0.35, 0.2), (5.4, 0.15, 0.08)];
    let mut s = samples(1.2);
    for (i, v) in s.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let mut x = 0.0;
        for (r, amp, tau) in PARTIALS {
            let f = 1046.5 * r;
            x += amp * (-t / tau).exp() * ((TAU * f * t).sin() + 0.6 * (TAU * (f + 1.0) * t).sin());
        }
        *v = (t / 0.002).min(1.0) * x;
    }
    fade_out(&mut s, 0.2);
    normalize(&mut s, 0.22);
    s
}

/// 「ドン」: 低い太鼓。180Hz から 60Hz へ下がるサイン波
fn don() -> Vec<f32> {
    let mut s = samples(0.3);
    let mut phase = 0.0f32;
    for (i, v) in s.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let f = 60.0 + 120.0 * (-t / 0.03).exp();
        phase += f / RATE as f32;
        *v = (t / 0.002).min(1.0) * (TAU * phase).sin() * (-t / 0.07).exp();
    }
    fade_out(&mut s, 0.05);
    normalize(&mut s, 0.45);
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
        assert_eq!(serde_json::to_string(&MissSound::Chime).unwrap(), "\"chime\"");
        // 没にした「ブブー」を選んでいた設定は「ブッ」で読む
        assert_eq!(serde_json::from_str::<MissSound>("\"bubu\"").unwrap(), MissSound::Bu);
    }

    /// 音を WAV に書き出して耳で確かめる: TWELLJR_WAV_DIR=出力先 cargo test -p twelljr-core write_wavs -- --ignored
    #[test]
    #[ignore]
    fn write_wavs() {
        let dir = std::env::var("TWELLJR_WAV_DIR").expect("TWELLJR_WAV_DIR を指定する");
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
            (MissSound::Chime, 1.6, 0.25),
            (MissSound::Anki, 0.16, 0.25),
            (MissSound::Mine, 0.08, 0.3),
            (MissSound::Sushi, 0.32, 0.2),
            (MissSound::Z, 0.17, 0.18),
            (MissSound::Pipi, 0.145, 0.13),
            (MissSound::Piko, 0.11, 0.1),
            (MissSound::Pon, 0.4, 0.28),
            (MissSound::Kotsu, 0.12, 0.3),
            (MissSound::Bu, 0.12, 0.2),
            (MissSound::Chiin, 1.2, 0.22),
            (MissSound::Don, 0.3, 0.45),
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
