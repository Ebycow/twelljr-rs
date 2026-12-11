// 画面に出す版を、Cargo.toml の版と HEAD のコミットから作るビルドスクリプト。
// twelljr-app と twelljr (egui 版) が `build = "../build-version.rs"` で共用する。
//
// TWELLJR_VERSION: 「0.1.0 Dec.12.2026」(原版の「ver2.2.3 Jan.13.2014」に合わせ、日付はコミット日)
// TWELLJR_COMMIT:  「ad07d10」(短いハッシュ)
// git が無い・リポジトリの外でビルドしたときは「0.1.0」と空文字にする。
// 未コミットの変更は見ない (作業中のファイルが変わるたびにビルドし直さないため)

use std::path::Path;
use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8(out.stdout).ok()?.trim().to_string();
    (!s.is_empty()).then_some(s)
}

/// 「2026-12-12」→「Dec.12.2026」
fn date_like_original(iso: &str) -> Option<String> {
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let mut it = iso.split('-');
    let (y, m, d) = (it.next()?, it.next()?, it.next()?);
    let month = MONTHS.get(m.parse::<usize>().ok()?.checked_sub(1)?)?;
    Some(format!("{month}.{d}.{y}"))
}

fn main() {
    println!("cargo:rerun-if-changed=../build-version.rs");

    // コミットが変わったら (HEAD・今のブランチの ref・packed-refs のどれかが変わったら) 作り直す。
    // 無いファイルを渡すと毎回作り直しになるので、あるものだけ渡す
    let mut watch = vec!["HEAD".to_string(), "packed-refs".to_string()];
    if let Some(r) = git(&["symbolic-ref", "-q", "HEAD"]) {
        watch.push(r);
    }
    for p in &watch {
        if let Some(path) = git(&["rev-parse", "--path-format=absolute", "--git-path", p]) {
            if Path::new(&path).exists() {
                println!("cargo:rerun-if-changed={path}");
            }
        }
    }

    let pkg = env!("CARGO_PKG_VERSION");
    let head = git(&["log", "-1", "--format=%h %cs"]);
    let (version, commit) = match head.as_deref().and_then(|s| s.split_once(' ')) {
        Some((hash, iso)) => match date_like_original(iso) {
            Some(date) => (format!("{pkg} {date}"), hash.to_string()),
            None => (pkg.to_string(), hash.to_string()),
        },
        None => (pkg.to_string(), String::new()),
    };
    println!("cargo:rustc-env=TWELLJR_VERSION={version}");
    println!("cargo:rustc-env=TWELLJR_COMMIT={commit}");
}
