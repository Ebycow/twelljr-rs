# TWellJR for Rust (Rust 版タイプウェル国語Ｒ)

タイプウェル国語Ｒ ver2.2.3 (TWellJR.exe, VB6 / P-code) を Rust で作り直したクロスプラットフォーム版です (macOS / Windows / Linux)。
画面は 3 通りあり、判定・記録・集計は共通です。

* **egui 版** (`crates/twelljr-egui`): Rust だけで動くデスクトップ版
* **Tauri 版** (`src-tauri` + `ui`): 画面を Web の技術 (Preact) で描くデスクトップ版。別の画面は OS の窓で開く
* **Web 版** (`crates/twelljr-web` + `ui`): ブラウザで動く版。判定は WebAssembly。<https://ebycow.github.io/twelljr-rs/> で公開
本家の全国ランキング機能は配信終了に伴い省いています。（場合によって作成予定）

> [!IMPORTANT]
> **これは非公式の移植です。** 原版「タイプウェル国語Ｒ」の作者 坂口 友樹 (GANGAS) 氏とは関係がなく、
> 氏の確認や承認を受けたものではありません。このソフトについて原作者へ問い合わせないでください。

## ビルドと起動

### egui 版

```sh
cargo run --release            # そのまま起動
./scripts/bundle-macos.sh      # macOS: dist/TWellJR.app を作る
cargo test                     # 判定ロジックのテスト
cargo test -- --ignored        # 全語 × ローマ字設定 288 通りの受理テスト (約1分)
```

日本語フォントは同梱せず、OS のフォント (ヒラギノ / メイリオ・游ゴシック / Noto Sans CJK など) を使います。
見つからない場合は環境変数 `TWELLJR_FONT` か、データフォルダの `font.ttf` で指定できます。

記録はユーザーのデータフォルダ (macOS: `~/Library/Application Support/TWellJR`) に JSON で保存します。
実行ファイルの隣に `TWellJR-data` フォルダを作ると、そちらを使います (ポータブル運用)。

### Tauri 版・Web 版

Node.js (LTS) が要ります。Linux の Tauri 版は WebKitGTK (`libwebkit2gtk-4.1-dev` など) も要ります。

```sh
npm ci                   # 画面の依存 (初回だけ)
npm run tauri dev        # Tauri 版を開発用に起動 (画面は http://localhost:1420)
npm run tauri build      # Tauri 版の配布物を作る
```

Web 版は WebAssembly のターゲットと、Cargo.lock の wasm-bindgen と同じ版の CLI が要ります。

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130
npm run dev:web          # Web 版を http://localhost:1421 で起動
npm run build:web        # 静的なページを ui/dist-web に作る (どこに置いても動く)
```

アプリのアイコンとファビコンは `src-tauri/icons/source/*.svg` から `./scripts/make-icons.sh` で作ります
(原版 TWellJR.exe のアイコンをもとにした絵。ImageMagick と macOS の iconutil が要ります)。

GitHub Actions (`.github/workflows/ci.yml`) は PR と main でテストとビルドを回し (Linux)、
main に入ってすべて通ったときだけ Web 版を GitHub Pages に置きます。

Tauri 版・Web 版は「オプション → スキン → スキンの設定」で、部品の形 (3 種) と画面の配色 (80 種あまりと自分で選ぶ色) を、
Web 版はさらに画面の外の背景 (単色・グラデーション・模様と自分で選ぶ色) を選べます。一覧は `ui/src/skins/` にあります。

Tauri 版の記録は egui 版と同じデータフォルダに、Web 版の記録はブラウザの中 (IndexedDB) に保存します。
移植の進み具合は [docs/tauri-roadmap.md](docs/tauri-roadmap.md) にあります。

## 使うときの注意 (原版の ReadMe より)

* 入力は「直接入力」(IME オフ) で、Caps Lock はオフの状態で使ってください。
* ご自分の責任において使ってください。このソフトの使用で障害が起きても、作者は何の責任も負えません。

## ライセンス

* プログラムのソースコード: [MIT License](LICENSE)
* 語句データ [`assets/words.json`](assets/words.json): 原版 TWellJR.exe から取り出した語句 (10,742 語) です。
  語句の選定・表記は原作者によるもので、権利は原作者に帰属します。上記のライセンスの対象外です。
  原作者または権利者から申し出があれば、速やかに削除します。
* Tauri 版・Web 版に同梱する書体 [`ui/src/fonts`](ui/src/fonts): 次の書体を、画面で使う字だけに絞ったものです
  ([`scripts/subset-fonts.py`](scripts/subset-fonts.py))。どれも SIL Open Font License 1.1 です。
  明朝・丸ゴシックはフォント設定で選んだときだけ読み込みます。
  * BIZ UDゴシック / BIZ UDPゴシック (© The BIZ UDGothic Project Authors、[ライセンス](ui/src/fonts/OFL.txt))
  * BIZ UD明朝 / BIZ UDP明朝 (© The BIZ UDMincho Project Authors、[ライセンス](ui/src/fonts/OFL-BIZUDMincho.txt))
  * Zen Maru Gothic (© The Zen Maru Gothic Project Authors、[ライセンス](ui/src/fonts/OFL-ZenMaruGothic.txt))

原版: タイプウェル国語Ｒ ver2.2.3 (2014.1.13) © 坂口 友樹 (GANGAS)
