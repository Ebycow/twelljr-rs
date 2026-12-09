//! TWellJR — タイプウェル国語Ｒ (ver2.2.3) の Rust クロスプラットフォーム移植。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod classic;
mod compact;
mod detail;
mod dialog;
mod fonts;
mod heavy;
mod history;
mod kana;
mod nigate;
mod popup;
mod ranking;
mod reference;
mod sougou;
mod views;

// 画面を持たない部分は twelljr-core にある。今までどおり crate::engine などで参照できるようにする
use twelljr_core::{dtld, engine, records, settings, shell, stats, words};

use eframe::egui;

/// 「すでに起動しています。」だけを出して終わる (frmMain.Form_Load: MsgBox のあと End)
fn already_running(dir: std::path::PathBuf) -> eframe::Result {
    let viewport = egui::ViewportBuilder::default()
        .with_title("タイプウェル国語Ｒ")
        .with_inner_size([260.0, 90.0])
        .with_resizable(false)
        .with_minimize_button(false)
        .with_maximize_button(false);
    let options = eframe::NativeOptions { viewport, centered: true, ..Default::default() };
    let mut fonts = false;
    eframe::run_ui_native("TWellJR", options, move |ui, _frame| {
        let ctx = ui.ctx().clone();
        if !std::mem::replace(&mut fonts, true) {
            ctx.set_theme(egui::Theme::Light);
            fonts::install(&ctx, &dir, settings::Settings::load(&dir).font_set);
        }
        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_space(10.0);
            ui.vertical_centered(|ui| {
                ui.label("すでに起動しています。");
                ui.add_space(12.0);
                if ui.button("     OK     ").clicked() || ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Escape)) {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
        });
    })
}

fn main() -> eframe::Result {
    let dir = twelljr_core::paths::data_dir();
    let Some(_lock) = twelljr_core::paths::single_instance(&dir) else {
        return already_running(dir);
    };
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
