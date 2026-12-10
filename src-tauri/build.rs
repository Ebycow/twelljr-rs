fn main() {
    // generate_context! はアイコンをバイナリに埋め込むが、macOS ではアイコンの変更で作り直されない。
    // ここで見張って、アイコンを差し替えたら作り直す (tauri dev の Dock のアイコンが古いままになるのを防ぐ)
    println!("cargo:rerun-if-changed=icons");
    tauri_build::build()
}
