//! TWellJR — タイプウェル国語Ｒ (ver2.2.3) の Rust クロスプラットフォーム移植。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod classic;
mod detail;
mod dialog;
mod dtld;
mod engine;
mod fonts;
mod heavy;
mod history;
mod kana;
mod nigate;
mod ranking;
mod records;
mod reference;
mod settings;
mod shell;
mod sougou;
mod stats;
mod top99;
mod views;
mod words;

use eframe::egui;

fn data_dir() -> std::path::PathBuf {
    // 実行ファイルの隣に "TWellJR-data" フォルダがあればそれを使う (ポータブル運用)
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let p = dir.join("TWellJR-data");
        if p.is_dir() {
            return p;
        }
    }
    directories::ProjectDirs::from("", "", "TWellJR")
        .map(|d| d.data_dir().to_path_buf())
        .unwrap_or_else(|| std::path::PathBuf::from("TWellJR-data"))
}

fn main() -> eframe::Result {
    let dir = data_dir();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("タイプウェル国語Ｒ")
        .with_inner_size([classic::CLIENT_W, classic::CLIENT_H + 24.0])
        .with_resizable(false);
    // 前回の位置に出す (起動直後の拡大率は 1 なので、保存した拡大率 1 の座標をそのまま渡す)
    if let Some([x, y]) = settings::Settings::load(&dir).window_pos
        && x.is_finite()
        && y.is_finite()
    {
        viewport = viewport.with_position([x, y]);
    }
    let mut options = eframe::NativeOptions { viewport, ..Default::default() };
    // 打鍵時刻が描画フレームに丸められないよう垂直同期を切る
    options.wgpu_options.surface.present_mode = eframe::wgpu::PresentMode::AutoNoVsync;
    options.wgpu_options.surface.desired_maximum_frame_latency = Some(1);
    // コマンドラインのファイル (外部リプレイ。原版は実行ファイルへのドロップでも同じ)
    let files: Vec<std::path::PathBuf> = std::env::args_os().skip(1).map(std::path::PathBuf::from).collect();
    eframe::run_native(
        "TWellJR",
        options,
        Box::new(move |cc| {
            let mut app = app::App::new(cc, dir);
            app.open_files(&files, true);
            Ok(Box::new(app))
        }),
    )
}
