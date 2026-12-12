//! OS との連携。Web 版は画面側に任せる ([`set_web_hooks`])。

use crate::sound::{LapPitch, LapSound, MissSound, TypeSound};
use std::path::Path;
#[cfg(not(target_arch = "wasm32"))]
use std::process::Command;

/// Web 版: 音を鳴らす・ファイルを開く (ダウンロードさせる) 処理。画面側 (twelljr-web) が起動時に渡す
#[cfg(target_arch = "wasm32")]
pub struct WebHooks {
    pub beep: fn(MissSound),
    /// タイプ音 (音, 作り分けの番号)
    pub click: fn(TypeSound, usize),
    /// ラップの音 (音, 高さ)
    pub lap: fn(LapSound, LapPitch),
    pub open: fn(&Path),
}

#[cfg(target_arch = "wasm32")]
static HOOKS: std::sync::OnceLock<WebHooks> = std::sync::OnceLock::new();

#[cfg(target_arch = "wasm32")]
pub fn set_web_hooks(h: WebHooks) {
    let _ = HOOKS.set(h);
}

/// ファイルを OS の既定アプリで開く (原版の ShellExecute "open")。失敗しても何もしない。
/// Web 版はブラウザにダウンロードさせる
pub fn open(p: &Path) {
    #[cfg(target_arch = "wasm32")]
    if let Some(h) = HOOKS.get() {
        (h.open)(p);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        #[cfg(target_os = "macos")]
        let r = Command::new("open").arg(p).spawn();
        #[cfg(target_os = "windows")]
        let r = Command::new("cmd").args(["/C", "start", ""]).arg(p).spawn();
        #[cfg(all(unix, not(target_os = "macos")))]
        let r = Command::new("xdg-open").arg(p).spawn();
        let _ = r;
    }
}

/// 作ったファイル (記録のバックアップ) を利用者に渡す。保存した場所を返す。
/// デスクトップ版は「ダウンロード」フォルダ (なければホーム) に書き、ファイルマネージャーでその場所を見せる。
/// Web 版はブラウザにダウンロードさせる (場所は分からないのでファイル名を返す)
pub fn save_file(name: &str, bytes: &[u8]) -> std::io::Result<String> {
    #[cfg(target_arch = "wasm32")]
    {
        let p = format!("/download/{name}");
        crate::vfs::put(&p, bytes.to_vec(), None);
        open(Path::new(&p));
        crate::vfs::forget(&p);
        Ok(name.to_string())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let dirs = directories::UserDirs::new();
        let dir = dirs
            .as_ref()
            .and_then(|d| d.download_dir().map(Path::to_path_buf))
            .or_else(|| dirs.as_ref().map(|d| d.home_dir().to_path_buf()))
            .ok_or_else(|| std::io::Error::other("保存するフォルダが見つかりません"))?;
        let p = dir.join(name);
        std::fs::write(&p, bytes)?;
        reveal(&p);
        Ok(p.display().to_string())
    }
}

/// ファイルのある場所をファイルマネージャーで開き、そのファイルを選んでおく (できない OS はフォルダを開くだけ)
#[cfg(not(target_arch = "wasm32"))]
fn reveal(p: &Path) {
    #[cfg(target_os = "macos")]
    let r = Command::new("open").arg("-R").arg(p).spawn();
    #[cfg(target_os = "windows")]
    let r = Command::new("explorer").arg(format!("/select,{}", p.display())).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let r = Command::new("xdg-open").arg(p.parent().unwrap_or(p)).spawn();
    let _ = r;
}

/// ミスの音を鳴らす。待たずに戻る。前の音が鳴りきっていなければ止めて鳴らし直す。
/// [`MissSound::Os`] は OS 標準の警告音 (原版の VB `Beep` = rtcBeep)、ほかは [`MissSound::wav`] の音
pub fn beep(kind: MissSound) {
    #[cfg(target_arch = "wasm32")]
    if let Some(h) = HOOKS.get() {
        (h.beep)(kind.effective());
    }
    #[cfg(not(target_arch = "wasm32"))]
    match kind {
        MissSound::Os => os_beep(),
        k => native::play(k),
    }
}

/// タイプ音を鳴らす。待たずに戻る。打つたびに作り分け ([`TypeSound::VARIANTS`]) を替える。
/// ミスの音とは別に鳴らす (Windows だけは同時に一つしか鳴らせないので、ミスの音が鳴っている間は鳴らさない)
pub fn click(kind: TypeSound) {
    if kind == TypeSound::Off {
        return;
    }
    let v = next_variant();
    #[cfg(target_arch = "wasm32")]
    if let Some(h) = HOOKS.get() {
        (h.click)(kind, v);
    }
    #[cfg(not(target_arch = "wasm32"))]
    native::click(kind, v);
}

/// ラップの音を高さ pitch で鳴らす。待たずに戻る
pub fn lap(kind: LapSound, pitch: LapPitch) {
    if kind == LapSound::Off {
        return;
    }
    #[cfg(target_arch = "wasm32")]
    if let Some(h) = HOOKS.get() {
        (h.lap)(kind, pitch);
    }
    #[cfg(not(target_arch = "wasm32"))]
    native::lap(kind, pitch);
}

/// 次の作り分けの番号。前と同じにならないよう、1〜3 つ先へ不規則に進める
fn next_variant() -> usize {
    use std::sync::atomic::{AtomicU32, Ordering};
    static STATE: AtomicU32 = AtomicU32::new(0x1234_5678);
    static LAST: AtomicU32 = AtomicU32::new(0);
    let mut x = STATE.load(Ordering::Relaxed);
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    STATE.store(x, Ordering::Relaxed);
    let n = TypeSound::VARIANTS as u32;
    let v = (LAST.load(Ordering::Relaxed) + 1 + x % (n - 1)) % n;
    LAST.store(v, Ordering::Relaxed);
    v as usize
}

/// OS 標準の警告音
#[cfg(not(target_arch = "wasm32"))]
fn os_beep() {
    #[cfg(target_os = "macos")]
    {
        // AppKit は Tauri がすでにリンクしている
        #[link(name = "AppKit", kind = "framework")]
        unsafe extern "C" {
            fn NSBeep();
        }
        unsafe { NSBeep() };
    }
    #[cfg(target_os = "windows")]
    {
        #[link(name = "user32")]
        unsafe extern "system" {
            fn MessageBeep(u_type: u32) -> i32;
        }
        // MB_OK: 「一般の警告音」
        unsafe { MessageBeep(0) };
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        // Linux には共通の API がないので、デスクトップのサウンドテーマの bell を鳴らす
        std::thread::spawn(|| {
            if Command::new("canberra-gtk-play").args(["-i", "bell"]).status().is_err() {
                use std::io::Write;
                let _ = std::io::stderr().write_all(b"\x07");
            }
        });
    }
}

/// 作った WAV を鳴らす (追加のクレートなしで、OS の API を直接呼ぶ)
#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::{LapPitch, LapSound, MissSound, TypeSound};
    use std::sync::OnceLock;

    /// 音ごとの WAV。一度だけ作る (Windows の PlaySound は鳴っている間このメモリを読む)
    fn wav(k: MissSound) -> &'static [u8] {
        static CACHE: [OnceLock<Vec<u8>>; MissSound::ALL.len()] = [const { OnceLock::new() }; MissSound::ALL.len()];
        CACHE[index(k)].get_or_init(|| k.wav().unwrap_or_default())
    }

    fn index(k: MissSound) -> usize {
        MissSound::ALL.iter().position(|&x| x == k).unwrap_or(0)
    }

    /// タイプ音の作り分けごとの WAV
    fn click_wav(k: TypeSound, v: usize) -> &'static [u8] {
        static CACHE: [[OnceLock<Vec<u8>>; TypeSound::VARIANTS]; TypeSound::ALL.len()] = [const { [const { OnceLock::new() }; TypeSound::VARIANTS] }; TypeSound::ALL.len()];
        let i = TypeSound::ALL.iter().position(|&x| x == k).unwrap_or(0);
        CACHE[i][v % TypeSound::VARIANTS].get_or_init(|| k.wav(v).unwrap_or_default())
    }

    /// ラップの音の高さごとの WAV
    fn lap_wav(k: LapSound, p: LapPitch) -> &'static [u8] {
        static CACHE: [[OnceLock<Vec<u8>>; LapPitch::ALL.len()]; LapSound::ALL.len()] = [const { [const { OnceLock::new() }; LapPitch::ALL.len()] }; LapSound::ALL.len()];
        let i = LapSound::ALL.iter().position(|&x| x == k).unwrap_or(0);
        CACHE[i][p.index()].get_or_init(|| k.wav(p).unwrap_or_default())
    }

    /// macOS: NSSound で鳴らす。ミスの音・タイプ音・ラップの音は別に持つので、互いに止め合うことはない
    #[cfg(target_os = "macos")]
    pub fn play(k: MissSound) {
        static LAST: std::sync::Mutex<usize> = std::sync::Mutex::new(0);
        play_ns(wav(k), &LAST);
    }

    /// タイプ音は枠を 4 つ順に使い、重ねて鳴らす (速く打っても前の音の尾やキーが戻る音が切れない)
    #[cfg(target_os = "macos")]
    pub fn click(k: TypeSound, v: usize) {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static SLOTS: [std::sync::Mutex<usize>; 4] = [const { std::sync::Mutex::new(0) }; 4];
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let i = NEXT.fetch_add(1, Ordering::Relaxed) % SLOTS.len();
        play_ns(click_wav(k, v), &SLOTS[i]);
    }

    #[cfg(target_os = "macos")]
    pub fn lap(k: LapSound, p: LapPitch) {
        static LAST: std::sync::Mutex<usize> = std::sync::Mutex::new(0);
        play_ns(lap_wav(k, p), &LAST);
    }

    /// WAV を NSSound で鳴らす。last はその枠で鳴らしている NSSound (retain 済み。0 はなし)。次に鳴らすまで持っておき、鳴らすときに止めて手放す
    #[cfg(target_os = "macos")]
    fn play_ns(bytes: &[u8], last: &std::sync::Mutex<usize>) {
        use std::ffi::{c_char, c_void};
        type Id = *mut c_void;
        #[link(name = "objc")]
        unsafe extern "C" {
            fn objc_getClass(name: *const c_char) -> Id;
            fn sel_registerName(name: *const c_char) -> Id;
            fn objc_msgSend();
        }
        #[link(name = "AppKit", kind = "framework")]
        unsafe extern "C" {}
        if bytes.is_empty() {
            return;
        }
        unsafe {
            let sel = |n: &[u8]| sel_registerName(n.as_ptr().cast());
            let send0: unsafe extern "C" fn(Id, Id) -> Id = std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            let send1: unsafe extern "C" fn(Id, Id, Id) -> Id = std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            let send_bytes: unsafe extern "C" fn(Id, Id, *const u8, usize) -> Id = std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            let send_bool: unsafe extern "C" fn(Id, Id) -> bool = std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            let mut last = last.lock().unwrap_or_else(|e| e.into_inner());
            if *last != 0 {
                let prev = *last as Id;
                send_bool(prev, sel(b"stop\0"));
                send0(prev, sel(b"release\0"));
                *last = 0;
            }
            // NSData は中身を写すので、alloc/init したものは NSSound に渡したあと手放してよい
            let data = send_bytes(send0(objc_getClass(c"NSData".as_ptr()), sel(b"alloc\0")), sel(b"initWithBytes:length:\0"), bytes.as_ptr(), bytes.len());
            if data.is_null() {
                return;
            }
            let sound = send1(send0(objc_getClass(c"NSSound".as_ptr()), sel(b"alloc\0")), sel(b"initWithData:\0"), data);
            send0(data, sel(b"release\0"));
            if sound.is_null() {
                return;
            }
            send_bool(sound, sel(b"play\0"));
            *last = sound as usize;
        }
    }

    /// Windows: ミスの音・ラップの音が鳴り終わる時刻。PlaySound は同時に一つしか鳴らせないので、それまではタイプ音を鳴らさない
    #[cfg(target_os = "windows")]
    static BUSY_UNTIL: std::sync::Mutex<Option<std::time::Instant>> = std::sync::Mutex::new(None);

    /// Windows: タイプ音に止められたくない音 (ミスの音・ラップの音) を鳴らし、鳴り終わる時刻を覚えておく
    #[cfg(target_os = "windows")]
    fn play_win_hold(bytes: &'static [u8]) {
        // 44 バイトの頭のあとが 44.1kHz・16 ビットの PCM
        let secs = bytes.len().saturating_sub(44) as f64 / (44100.0 * 2.0);
        *BUSY_UNTIL.lock().unwrap_or_else(|e| e.into_inner()) = Some(std::time::Instant::now() + std::time::Duration::from_secs_f64(secs));
        play_win(bytes);
    }

    #[cfg(target_os = "windows")]
    pub fn play(k: MissSound) {
        play_win_hold(wav(k));
    }

    #[cfg(target_os = "windows")]
    pub fn lap(k: LapSound, p: LapPitch) {
        play_win_hold(lap_wav(k, p));
    }

    #[cfg(target_os = "windows")]
    pub fn click(k: TypeSound, v: usize) {
        if BUSY_UNTIL.lock().unwrap_or_else(|e| e.into_inner()).is_some_and(|t| std::time::Instant::now() < t) {
            return;
        }
        play_win(click_wav(k, v));
    }

    /// Windows: PlaySound で鳴らす (SND_ASYNC は前の音を止めて鳴らす)
    #[cfg(target_os = "windows")]
    fn play_win(bytes: &'static [u8]) {
        #[link(name = "winmm")]
        unsafe extern "system" {
            fn PlaySoundW(sound: *const u16, module: *mut std::ffi::c_void, flags: u32) -> i32;
        }
        const SND_ASYNC: u32 = 0x1;
        const SND_NODEFAULT: u32 = 0x2;
        const SND_MEMORY: u32 = 0x4;
        if !bytes.is_empty() {
            unsafe { PlaySoundW(bytes.as_ptr().cast(), std::ptr::null_mut(), SND_MEMORY | SND_ASYNC | SND_NODEFAULT) };
        }
    }

    /// Linux: 一時フォルダに WAV を書き、paplay (PulseAudio / PipeWire) か aplay (ALSA) で鳴らす
    #[cfg(all(unix, not(target_os = "macos")))]
    pub fn play(k: MissSound) {
        use std::process::{Command, Stdio};
        /// 起動してから書いたか (前の版が書いた古い音が残っていることがあるので、起動ごとに一度書き直す)
        static WRITTEN: [OnceLock<bool>; MissSound::ALL.len()] = [const { OnceLock::new() }; MissSound::ALL.len()];
        let path = std::env::temp_dir().join(format!("twelljr-miss-{}.wav", k.id()));
        if !*WRITTEN[index(k)].get_or_init(|| std::fs::write(&path, wav(k)).is_ok()) {
            return super::os_beep();
        }
        std::thread::spawn(move || {
            let run = |cmd: &str, args: &[&str]| Command::new(cmd).args(args).arg(&path).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success());
            if !run("paplay", &[]) && !run("aplay", &["-q"]) {
                super::os_beep();
            }
        });
    }

    /// Linux: タイプ音・ラップの音も一時フォルダに書いて paplay / aplay で鳴らす (鳴らせなければ何もしない)
    #[cfg(all(unix, not(target_os = "macos")))]
    pub fn click(k: TypeSound, v: usize) {
        static WRITTEN: [[OnceLock<bool>; TypeSound::VARIANTS]; TypeSound::ALL.len()] = [const { [const { OnceLock::new() }; TypeSound::VARIANTS] }; TypeSound::ALL.len()];
        let i = TypeSound::ALL.iter().position(|&x| x == k).unwrap_or(0);
        let v = v % TypeSound::VARIANTS;
        play_file(&WRITTEN[i][v], format!("twelljr-type-{}-{v}.wav", k.id()), click_wav(k, v));
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    pub fn lap(k: LapSound, p: LapPitch) {
        static WRITTEN: [[OnceLock<bool>; LapPitch::ALL.len()]; LapSound::ALL.len()] = [const { [const { OnceLock::new() }; LapPitch::ALL.len()] }; LapSound::ALL.len()];
        let i = LapSound::ALL.iter().position(|&x| x == k).unwrap_or(0);
        play_file(&WRITTEN[i][p.index()], format!("twelljr-lap-{}-{}.wav", k.id(), p.id()), lap_wav(k, p));
    }

    /// 一時フォルダの name に bytes を (起動してから一度だけ) 書き、paplay / aplay で鳴らす
    #[cfg(all(unix, not(target_os = "macos")))]
    fn play_file(written: &OnceLock<bool>, name: String, bytes: &[u8]) {
        use std::process::{Command, Stdio};
        let path = std::env::temp_dir().join(name);
        if !*written.get_or_init(|| std::fs::write(&path, bytes).is_ok()) {
            return;
        }
        std::thread::spawn(move || {
            let run = |cmd: &str, args: &[&str]| Command::new(cmd).args(args).arg(&path).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success());
            let _ = run("paplay", &[]) || run("aplay", &["-q"]);
        });
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows", unix)))]
    pub fn play(_: MissSound) {
        super::os_beep();
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows", unix)))]
    pub fn click(_: TypeSound, _: usize) {}

    #[cfg(not(any(target_os = "macos", target_os = "windows", unix)))]
    pub fn lap(_: LapSound, _: LapPitch) {}

    #[cfg(test)]
    mod tests {
        use super::*;

        /// 実際に鳴らして耳で確かめる: TWELLJR_PLAY=1 cargo test -p twelljr-core play_each -- --ignored --nocapture
        /// (CI は ignore のテストも流すので、TWELLJR_PLAY がなければ何もしない)
        #[test]
        #[ignore]
        fn play_each() {
            if std::env::var_os("TWELLJR_PLAY").is_none() {
                return;
            }
            for k in MissSound::ALL.into_iter().filter(|&k| k != MissSound::Os) {
                println!("{k:?}");
                play(k);
                std::thread::sleep(std::time::Duration::from_millis(1600));
            }
            // タイプ音は 1 秒に 8 打ほどの速さで続けて鳴らす
            for k in TypeSound::ALL.into_iter().filter(|&k| k != TypeSound::Off) {
                println!("{k:?}");
                for i in 0..12 {
                    click(k, i);
                    std::thread::sleep(std::time::Duration::from_millis(125));
                }
                std::thread::sleep(std::time::Duration::from_millis(600));
            }
            // ラップの音は 5 段階の高さを低い順に
            for k in LapSound::ALL.into_iter().filter(|&k| k != LapSound::Off) {
                println!("{k:?}");
                for p in LapPitch::ALL {
                    lap(k, p);
                    std::thread::sleep(std::time::Duration::from_millis(700));
                }
                std::thread::sleep(std::time::Duration::from_millis(600));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// タイプ音の作り分けは、前と同じにならず、どれも使われる
    #[test]
    fn variants_change_every_key() {
        let vs: Vec<usize> = (0..400).map(|_| next_variant()).collect();
        assert!(vs.windows(2).all(|w| w[0] != w[1]));
        for v in 0..TypeSound::VARIANTS {
            assert!(vs.iter().filter(|&&x| x == v).count() > 40, "{v}");
        }
    }
}
