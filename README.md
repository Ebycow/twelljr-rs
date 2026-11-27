# TWellJR for Rust (Rust 版タイプウェル国語Ｒ)

タイプウェル国語Ｒ ver2.2.3 (TWellJR.exe, VB6 / P-code) を Rust + eframe/egui で作り直したクロスプラットフォーム版です (macOS / Windows / Linux)。
本家の全国ランキング機能は配信終了に伴い省いています。（場合によって作成予定）

> [!IMPORTANT]
> **これは非公式の移植です。** 原版「タイプウェル国語Ｒ」の作者 坂口 友樹 (GANGAS) 氏とは関係がなく、
> 氏の確認や承認を受けたものではありません。このソフトについて原作者へ問い合わせないでください。

## ビルドと起動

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

## 使うときの注意 (原版の ReadMe より)

* 入力は「直接入力」(IME オフ) で、Caps Lock はオフの状態で使ってください。
* ご自分の責任において使ってください。このソフトの使用で障害が起きても、作者は何の責任も負えません。

## ライセンス

* プログラムのソースコード: [MIT License](LICENSE)
* 語句データ [`assets/words.json`](assets/words.json): 原版 TWellJR.exe から取り出した語句 (10,742 語) です。
  語句の選定・表記は原作者によるもので、権利は原作者に帰属します。上記のライセンスの対象外です。
  原作者または権利者から申し出があれば、速やかに削除します。

原版: タイプウェル国語Ｒ ver2.2.3 (2014.1.13) © 坂口 友樹 (GANGAS)
