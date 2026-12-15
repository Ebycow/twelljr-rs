# TWellJR.exe (ver2.2.3) 移植タスク管理

原版 `TWellJR.exe`（VB6 / P-code, ver2.2.3）と `twelljr-rs` の突き合わせに基づく、未移植・近似実装・細部差分の作業一覧です。  
各項目はそのまま1作業（チケット／コミット単位）として進められる粒度でまとめています。

> **パスの読み替え**: A〜E 節の `src/…` はクレートを分ける前のパスです。今は、画面に依らない処理（`engine` `stats` `records` `settings` `detail` `ranking` `history` `kana` `nigate` `heavy` `reference` `top99` など）が `crates/twelljr-core/src/`、egui 版の画面が `crates/twelljr-egui/src/`（削除済み。git の履歴にある）、Tauri 版が `src-tauri/src/`（Rust 側）と `ui/src/`（画面）にあります。  
> **Tauri 版の進み具合**は F 節、移植版だけの機能は G 節、原版の手続きとの突き合わせの記録は H 節にあります。

## ステータスの書き方

- `- [ ]` 未着手
- `- [x]` 完了
- `- [-]` 意図的省略／対象外（将来対応するなら `- [ ]` に戻す）

---

## フォーム対応サマリー（全24フォーム）

| 元フォーム | 役割 | 状態 (egui 版) | Rust 実装先 (egui 版) | Tauri 版 |
|---|---|---|---|---|
| `frmMain` | メイン画面・メニュー・計測制御（コンパクトモード含む） | 完了（全国ランキング関連は省略） | `src/app.rs`, `src/classic.rs`, `src/compact.rs`, `src/popup.rs`, `src/engine.rs`, `src/views.rs` | 移植済み（F-01。残りは F-01 の未チェック項目） |
| `FormD` | 記録詳細・グラフ・リプレイ | 完了 | `src/detail.rs` | 移植済み（F-02） |
| `FormT` | TOP 15・TOP Lap/Speed 10 | 完了 | `src/ranking.rs` | 移植済み（F-03） |
| `frmSougou` | 総合成績 | 完了 | `src/sougou.rs` | 移植済み（F-04） |
| `frmRireki` | 練習実績（360日） | 完了 | `src/history.rs` | 移植済み（F-05） |
| `frmAllRireki` | 日別練習履歴 | 完了 | `src/history.rs` | 移植済み（F-06） |
| `frmKidou` | 月別起動履歴 | 完了 | `src/history.rs` | 移植済み（F-07） |
| `frmDialog` | 完了時順位・メモ入力ダイアログ | 完了（ズームは egui が掛けるので不要） | `src/dialog.rs` | 移植済み（メイン画面の中に重ねる） |
| `frmKeikoku` | 警告ダイアログ | 完了（枠は egui::Window） | `src/app.rs` | 移植済み（メイン画面の中に重ねる） |
| `KeyGuid` | キーのガイド | 完了 | `src/views.rs` | 移植済み（F-08） |
| `frmNigate` | 苦手語句練習（10回連続・制限時間落下） | 完了 | `src/nigate.rs` | 移植済み（F-09） |
| `frmNigaSettei` | 苦手語句設定 | 完了 | `src/nigate.rs`, `src/settings.rs` | 移植済み（F-10） |
| `frmRomeBetu` | カナ別成績（通常／ミスロス・80カナ2頁） | 完了 | `src/kana.rs` | 移植済み（F-11） |
| `frmSetting` | ローマ字表示設定 | 完了 | `src/views.rs` | 移植済み（F-12） |
| `frmIndicator` | 目標インジケーター設定 | 統合設定窓で代替 | `src/views.rs` | 移植済み（F-13） |
| `frmMiss` | ミス制限設定 | 統合設定窓で代替 | `src/views.rs` | 移植済み（F-14） |
| `frmKeikaTime` | 経過タイム等表示設定 | 統合設定窓で代替 | `src/views.rs` | 移植済み（F-15） |
| `frmDialog2` | コンパクトモード完了ダイアログ | 完了 | `src/compact.rs` | 移植済み（メイン画面の中に重ねる） |
| `frmHeavy` | 補足データ（For Heavy User / FormD `F6`） | 完了（キャッシュなし） | `src/heavy.rs` | 移植済み（F-16） |
| `frmReference` | 参考指標一覧（frmMain `F12`） | 完了 | `src/reference.rs` | 移植済み（F-17） |
| `frmWebrkg` | 全国ランキング閲覧（`Ctrl+Z`） | 省略（未実装） | — | 省略 |
| `frmLoad` | 全国ランキング読込プログレス | 省略（未実装） | — | 省略 |
| `FormSoufu` | ネットランキング記録送付（`F9`） | 省略（未実装） | — | 省略 |
| `frmCopyOK` | 応募テキストコピー完了通知 | 省略（未実装） | — | 省略 |

---

## A. 大幅に近似・簡略化されている主要機能の本移植

### [A-01] 苦手語句練習・苦手語句設定の本移植 (`frmNigate` / `frmNigaSettei`)
- 元解析: `../analysis/forms/forms.txt` (`frmNigate`, `frmNigaSettei`), `../analysis/pseudo.txt` (`frmNigate.proc_5256D4`, `proc_511590`, `proc_50EAF4`, `frmNigaSettei.proc_512450`), `../analysis/proc_51D7FC.txt`
- Rust対象: `src/records.rs`, `src/settings.rs`, `src/views.rs`, `src/app.rs`（新規モジュール `src/nigate.rs` 等を推奨）
- 実装: `src/nigate.rs`（データ更新・リスト・練習ウィンドウ・設定ダイアログ）、`src/engine.rs`（`Trial::repeat_word`：1語×10回の出題、ラップなし）、`ModeData::poor`（Poor*.log 相当。保存していない古いデータは開くときに完走記録から作り直す）、`Settings::weak_threshold`。
- 原版どおりにしている癖: 更新時に 0 番の旧値を消さずに足し込む／同じ語が 1 回の練習に 2 回出ると履歴が 2 つずれる／「注意すべきローマ字」の 58・59 番が ze・zo、79 番がモード 0・2 で tyo／練習画面のローマ字は大文字設定に関係なく小文字。
- 原版と違う点: 設定ダイアログの窓幅は 352px（元は 305px。macOS では幅 350px 未満の別窓が描画されないため、中身は元の大きさで中央に置く）。ミス音は B-06 でメイン画面と合わせて実装済み。
- 作業内容:
  - [x] 語ごとの最近10回データに「秒/打」に加えて「ミスによるタイムロス/打 (`loss_ms > 0` 合計 / 語打数 / 1000)」を保持し、400打目で途中切れした末尾語を除外する (`proc_51D7FC`)
  - [x] 判定式を元仕様「最近10回平均(秒/打) > `(1位記録タイム / 400) + 閾値`」に変更し、最大100語抽出（総数も別途保持）にする
  - [x] 苦手語句設定 (`frmNigaSettei`) を 0.01〜0.50秒（小数第2位、既定 0.15秒）＋入力バリデーション付きで実装する
  - [x] 専用ウィンドウ `frmNigate` (`9840x5715` twips) を実装する（リスト選択・1語をスペース区切りで10回連続入力・通常記録/履歴に残さない）
  - [x] 制限時間算出 (`Val(Format(1位/400, "#0.000")) * (ローマ字長 + 1) * 10`) と、かな枠の落下アニメーション (`Timer1` / Time Limit Line) を実装する
  - [x] 制限時間内クリア時の克服処理（赤字メッセージ表示＋該当語の10回履歴をゼロクリアしてリストから即削除）を実装する
  - [x] 時間切れ時の進捗率4段階メッセージ（`<70%` / `<80%` / `<90%` / `>=90%`）と「リトライ」「キャンセル」ボタンを実装する
  - [x] 右側ステータス（目標スピード・今のスピード・タイムロス・サンプル数・苦手語句総数）と `Frame3`「注意すべきローマ字」Top10（ローマ字表示設定の ji / fu / sha / cha を反映）を実装する
  - [x] キー操作（`Esc` やり直し、`F1` 上を選択、`F2` 下を選択、`Space` スタート）および `Frame2` ツールチップを実装する

### [A-02] カナ別成績の本移植 (`frmRomeBetu` / `frmMain.proc_5733D0`)
- 元解析: `../analysis/forms/forms.txt` (`frmRomeBetu`), `../analysis/proc_5733D0.txt`, `../analysis/pseudo.txt` (`frmRomeBetu`)
- Rust対象: `src/engine.rs`, `src/records.rs`, `src/views.rs`（新規モジュール `src/kana.rs` 等を推奨）
- 実装: `src/kana.rs`（分類・集計・別ウィンドウ）、`src/engine.rs`（`zy_skip`）、`TrialRecord::zy_skip`（古い記録はリプレイから復元）。集計は Bptn*.log を持たず、完走記録から新しい順に毎回作る。
- 作業内容:
  - [x] `engine.rs` で `zya` 入力読み飛ばしフラグ（元の `m548`、`ch == 'y' && pat[p] == 'Z'`）を記録できるようにする
  - [x] `proc_5733D0` に準拠した固定 **80カナ（モード別頻出拗音10枠含む）・5母音・15行（ア〜パ行）** の分類・集計ロジックを実装する（先頭0番目・`_`・`-`・促音を除外、異表記を同一カナ/行へ統合）
  - [x] 通常（秒/打）に加えて **ミス（タイムロス/打）** も母音200・行100・カナ50回分集計する
  - [x] 元フォーム `frmRomeBetu` (`9840x5715` twips) の別ウィンドウ UI を実装する（母音別 / 行別3×5 / カナ別4×10×2ページ、「前へ」「次へ」ページ切替と赤字 `1`/`2` 表示）
  - [x] 「通常」／「ミス」ボタン切替（ミス時は赤棒グラフ）を実装する
  - [x] 通常表示時の最速（水色 `#D6EAFE`：母音1・行2・カナ5）／最遅（ピンク `#FED8F0`：母音1・行2・カナ5）／データなし（灰 `#808080`）の色分けと、各文字ラベル上のツールチップ `"サンプル数　{n}"` を実装する

### [A-03] TOP99 出力の本移植 (`frmMain.proc_5B2CB4`)
- 元解析: `../analysis/pseudo.txt` (`frmMain.proc_5B2CB4` L8495-9175), `../ReadMe.txt` (TOP 99 出力)
- Rust対象: `src/records.rs` (`export_top99`), `src/app.rs`, `src/views.rs`
- 実装: `src/top99.rs`（3表＋フッター）、`src/shell.rs`（既定アプリで開く）。
- 作業内容:
  - [x] 第1表（タイムランキング）の各ラップに **ラップ別レベル** と 1位平均速度超えの **`^` 印** を付与する
  - [x] 第2表（打鍵速度ランキング：全体 `24000/time` と各ラップ `3000/lap`＋レベル＋`^` 印）を出力する
  - [x] 第3表（参考記録：8文字ラップ傾向 `○○☆○○●○○`、上位7Lap／中位6Lap／下位7Lap換算タイム＋レベル、安定度 `%`）を出力する
  - [x] 全体フッター行（99記録平均のラップ順位傾向 `☆ ② ③ ④ ⑤ ⑥ ⑦ ●`、平均安定度 `%`、ミス平均）を出力する
  - [x] 達成日フォーマットを元仕様（`yy.mm.dd`、BS方式記録は `" *"` 付与）に合わせ、異常値（10秒未満 / 999秒超）フィルタを追加する
  - [x] 出力フォルダ・ファイル名規約（`JRTOP99` or `JR TOP99`、`{MODE}TP99.txt` / `{MODE}yymmdd.txt`）と文字コード（CP932 / UTF-8）の方針を決め統一する → 原版コードどおり `JRTOP99/{MODE}TP99.txt`・`{MODE}yymmdd.txt`、文字コードは UTF-8（改行 CRLF）
  - [x] 出力後に OS の既定アプリでファイルを自動展開する（macOS `open` / Windows `cmd /c start` / Linux `xdg-open`）

---

## B. 未実装のローカル画面・モード・機能

### [B-01] コンパクトモード (`F2` / `frmDialog2` / `lblBack`)
- 元解析: `../analysis/forms/forms.txt` (`frmMain`, `frmDialog2`), `../analysis/pseudo.txt` (`frmMain.proc_51C018`, `proc_5586D0`, `frmDialog2`), `../ReadMe.txt`
- Rust対象: `src/app.rs`, `src/classic.rs`, `src/dialog.rs`, `src/settings.rs`
- 実装: `src/compact.rs`（画面・`frmDialog2`・子画面の位置）、`src/popup.rs`（右クリックメニューの別窓）、`src/app.rs`（`toggle_compact`、`settings.compact` に保存）。寸法は原版を Wine で動かし、`ComJR.twl` の 243 行目を 1 にした画面から測った。確認用の起動オプション `TWELLJR_OPEN=dialog2`（架空の成績で frmDialog2 を出す）。
- 原版どおりにしている癖: コンパクトモードではメモを入れず、15 位以内なら前回のメモをそのまま付ける。TOP15 も記録詳細も自動では出さない。Ctrl+F7 / Shift+F7 は効かない。
- 作業内容:
  - [x] 通常モード ⇔ コンパクトモードの切替状態管理と `[F2]` ショートカットを実装する（待機中だけ。切り替えると画面を戻して設定に保存）。キーの割り当ては `[C-05]`
  - [x] コンパクトモード用メインレイアウト（メニューバー非表示、クライアント 5400×1065 twips、流れる文字 `Picture1`・経過タイム・`ready` ボタン・20マスインジケーター・8マス進捗 `speSuii`）を実装する
  - [x] ミス時に前後のローマ字を経過タイムの枠に一時表示する `lblBack` 挙動を実装する（今の文字が常に 2 マス目。打った文字は灰、今の文字は赤）
  - [x] コンパクトモード専用完了ダイアログ `frmDialog2`（1行横長表示: 順位・Time・レベル・Ms、OK / Enter で閉じる）を実装する
  - [x] 結果画面等をコンパクトモードから開いた際のウィンドウ初期位置分岐を実装する。TOP15・記録詳細・練習実績はメイン画面の左上、総合成績はメイン画面の中央に重ね、画面の右端・下端（タスクバーの分 495 twips）からはみ出す分だけ戻す（`compact::child_pos` / `clamp_pos`）

### [B-02] 右クリックメニュー・`[F11]` 起動後経過時間・「あと１回で終了」 (`mnuTimea` / `mnuEscape`)
- 元解析: `../analysis/forms/forms.txt` (`mnuTimea`, `mnuEscape`), `../analysis/pseudo.txt` (L536-540, L1332-1400, L2482-2486, L3710-3744)
- Rust対象: `src/app.rs`, `src/classic.rs`, `src/views.rs`
- 実装: `src/app.rs`（`App::context_menu`、`once` / `quit_pending`）。確認用の起動オプション `TWELLJR_OPEN=menu`（起動 1 秒後に F11 と同じく開く）。
- 原版どおりにしている癖: 通常モードの計測中（Start が無効）は右クリックしても何も出ない。「やり直し (Esc)」だけのメニュー (`mnuEscape`) はコンパクトモードの計測中だけ。
- 作業内容:
  - [x] メイン画面背景右クリックおよび `[F11]` でコンテキストメニューを表示する（Apps キーは egui にキーがないので未対応）
  - [x] 起動後経過時間表示（`"00時間 00分 経過"`）とサブメニュー「練習続行」「あと１回で終了」「終了」を実装する
  - [x] 「あと１回で終了」選択時、次のトライアル完走（順位ダイアログ・TOP15・記録詳細を閉じたあと）に「終了します。」を出して終了する
  - [x] 計測中右クリック時は「やり直し (Esc)」のみ表示する (`mnuEscape`)。コンパクトモードだけ（押すと中断として数えてから待機画面へ）
  - [x] コンパクトモード時の右クリックメニュー（通常モード復帰・やり直し・練習モード・目標設定・結果表示・文字・画面サイズ設定）を実装する。コンパクトモードの窓は低く egui のポップアップでは切れるので、枠なしの別窓に描く（`popup.rs`。サブメニューは右にもうひとつ窓を出す）。目標設定はなしと自己ベスト系だけ、サイズは原版の 5 段階だけ

### [B-03] 記録詳細 `[F5]` 100位外のローカル順位取得 (`FormD.proc_52B86C`)
- 元解析: `../analysis/pseudo.txt` (`FormD.proc_52B86C` L16531-16665), `../ReadMe.txt` (L121-124)
- Rust対象: `src/detail.rs`, `src/records.rs`
- 作業内容:
- 実装: `src/detail.rs`（`deep_rank` / `DeepRank`）。
  - [x] `FormD`（記録詳細）で 100位圏外 (`- 位`) のときに `[F5]` で全完走履歴から正確な順位と打切り回数を算出・表示する
  - [x] 4桁以上の順位時のラベル配置調整、ツールチップ `"打切り N 回"`、32767件超時の `"OverFlow"`（ツールチップ `"順位取得不可"`）を再現する
  - [x] `src/detail.rs:13` と `../note.md:37` の誤認コメント（「全国ランキング用」）を修正する

### [B-04] 補足データ画面「For Heavy User」 (`frmHeavy` — 記録詳細の `[F6]`)
- 元解析: `../analysis/forms/forms.txt` (`frmHeavy` L3154-3341), `../analysis/pseudo.txt` (L16714-16729, L44721-45826)
- Rust対象: `src/detail.rs`, 新規モジュール `src/heavy.rs`（仮）
- 作業内容:
- 実装: `src/heavy.rs`。確認用の起動オプション `TWELLJR_OPEN=heavy`（前回の記録詳細と、データ取得済みの補足データを開く）。
- 原版と違う点: `*.twl` のキャッシュは持たず、データ取得のたびに全完走記録から数える（すぐ終わるので 21 マスは押した後に全部塗るだけ）。画面ロック中に作ったため、見た目は原版の画面写真とまだ突き合わせていない（計算は単体テストで確認）。
  - [x] 記録詳細で「リプレイ非再生・TOP100到達・日別履歴30日分以上」の条件で `[F6]` から起動できるようにする
  - [x] 全完走履歴を走査し、各ラップ1〜8・合計・ワースト1/2ラップ除外 (`w/o`, `参`) の Time / Lv / Speed / `%` / 同ラップ順位 `順(a)` / 全ラップ順位 `順(b)` を算出する
  - [x] 右側領域で `1〜9` キー（`Best Record`〜`9th Record`）および `0` キー（`Average 99`＋ラップ順傾向 `☆ ②..⑦ ●`）との比較切替を実装する
  - [x] データ取得ボタンと 21 セグメント進捗バー（キャッシュなし）を実装する

### [B-05] 参考指標一覧画面 (`frmReference` — メイン画面の `[F12]`)
- 元解析: `../analysis/forms/forms.txt` (`frmReference` L3060-3145), `../analysis/pseudo.txt` (L3746-3764, L42254-44565)
- Rust対象: `src/app.rs`, 新規モジュール `src/reference.rs`（仮）
- 作業内容:
- 実装: `src/reference.rs`。確認用の起動オプション `TWELLJR_OPEN=reference`。
- 原版どおりにしている癖: F12 は前回の記録があり、初速が 10 位まで埋まっているときだけ開く。Best Lap の Adjust 欄は 1/8、最高・最低速度は 1/20 で表示（最高・最低速度の Time 欄と Adjust 欄は出さない）。下線は前回・最高・1-4ミス・ノーミス・Place の行の中の最大値。
  - [x] メイン画面で記録があるときに `[F12]` で `Reference 〔 モード名 〕` ウィンドウを開けるようにする
  - [x] `LastTime`, `Best`, `Miss 4-1`, `No Miss`, `Possible`, `Best Lap`, `FstSpeed`, `TopSpeed`, `WstSpeed`, TOP100内換算スコア最大行 (`Place N`) を一覧表示する
  - [x] 各行の Time / Speed (`s/m`) / Lv / Ms / `Convert(pt)` (`(60 * (400 - misses)^3 / 160000) / (time + adjust)`、最大行に下線) / `Adjust` (`(初速10位 - Time/400) * 14`＋ツールチップ) を実装する

### [B-06] ミスの効果音（ビープ） (`mnuMissOto`)
- 元解析: `../analysis/forms/forms.txt` (`mnuMissOto`), `../analysis/keypress.txt` (`rtcBeep`)
- Rust対象: `src/settings.rs` (`miss_beep`), `src/views.rs`, `src/app.rs`, `Cargo.toml`
- 作業内容:
  - [x] クロスプラットフォーム（macOS / Windows / Linux）で低遅延に鳴らせるビープ音再生手段を導入する（`shell::beep`: macOS は `NSBeep`、Windows は `MessageBeep(MB_OK)`、Linux は `canberra-gtk-play -i bell`・なければ BEL。追加クレートなし）
  - [x] オプションメニュー「ミスの音設定」→「音を出す」「音を出さない」を追加し、`settings.miss_beep` と接続する
  - [x] ミス打鍵時（BackSpace 待ち中の誤打鍵含む）に `miss_beep` が有効なら音を鳴らす（苦手語句練習 `frmNigate` のミス・BackSpace 待ち中の誤打鍵も同じ。ミス制限を超えて中断する打鍵でも鳴る＝原版どおり）
  - [x] (移植版で追加) 音の種類を選べるようにする（`settings.miss_sound`: Default (短い「ピッ」。既定)・OSの警告音・Dose・Anki・Mine・Sushi・Z・Etai。設定には id を書き、知らない id (前の版でなくした音) は Default で読む。OS の警告音以外は `sound.rs` で WAV を作り、macOS は `NSSound`、Windows は `PlaySound`、Linux は `paplay` / `aplay`、Web 版は Web Audio で鳴らす。Web 版に OS の警告音はなく「ピッ」で鳴らす。メニューで選ぶと一度鳴らす。音高・音量は「音の設定」の窓で選ぶ）

### [B-07] フォント設定（ゴシック / 明朝 / UI Gothic 切替） (`mnuFont`)
- 元解析: `../analysis/forms/forms.txt` (`mnuFont`, `mnuFontA(0..2)`), `../analysis/pseudo.txt` (L996-1035, L8363-8396)
- Rust対象: `src/fonts.rs`, `src/settings.rs`, `src/views.rs`, `src/classic.rs`
- 作業内容:
  - [x] OS の明朝体・UI Gothic 相当フォントの検出と読み込みを `src/fonts.rs` に追加する（明朝: ＭＳ 明朝 / ＭＳ Ｐ明朝・ヒラギノ明朝 ProN・IPA 明朝・Noto Serif CJK、UI Gothic: msgothic.ttc の 1 面 = Windows だけ）。`gothic` / `pgothic` の 2 ファミリーを組で差し替える。メニューなど egui の部品はゴシックのまま
  - [x] `Settings` にフォント選択を保存し、オプションメニュー「フォント設定」から利用可能なフォントのみ有効化して切り替えられるようにする（`settings.font_set`、`fonts::available`。架空データで明朝の表示を確認済み、メニューからの切り替え操作は未確認）

### [B-08] キーのガイド完全版 (`KeyGuid`)
- 元解析: `../analysis/forms/forms.txt` (`KeyGuid` L1278-1330), `../analysis/pseudo.txt` (L9892-9903, L13762-13797), `../analysis/module1.txt` (`proc_52F7B4`)
- Rust対象: `src/views.rs`（または新規 `src/key_guide.rs`）, `src/app.rs`
- 作業内容:
  - [x] メイン画面内の `egui::Window` ではなく、メイン画面直下に配置される独立 Viewport ウィンドウ（最前面・フォーカス奪取しない）として実装する。位置は `KeyGuid.Form_Load` どおりメイン画面の左端・クライアント y=5040 (Label6)、開いたときだけ合わせる。スクラッチの架空データで、開いてもメイン画面のフォーカスが残ることを確認（練習中の打鍵での確認はしていない）
  - [x] 省略されている `\`・`\_`・左右 Shift キーを含む全 52 キー配列および元ソフトの指別配色を再現する（forms.txt の Key(0〜51) の位置・幅・BackColor をそのまま使う。スクラッチの架空データで表示を確認済み）
  - [x] Shift が要る文字で左右 Shift (Key 48 / 49) を点ける（`Module1.proc_52F7B4`: 大文字は反対の手の Shift、`$` は 4 + 右 Shift、`'` は 7 + 左 Shift）
  - [x] `key_guide_miss_only` + `backspace_mode` でミスしたとき、「ミスした文字キー」と「`BS` キー」の両方を赤く点灯させる（pseudo.txt L9892-9903。全文字ガイドでも BS 待ちの間は文字キーを消さない。Shift キー (Key 48/49) の点灯は 52 キー配列の項目と一緒に）

### [B-09] 設定ダイアログ群の個別化・元 UI 再現 (`frmSetting` / `frmIndicator` / `frmMiss` / `frmKeikaTime` / `frmKeikoku`)
- 元解析: `../analysis/forms/forms.txt` (`frmSetting`, `frmIndicator`, `frmMiss`, `frmKeikaTime`, `frmKeikoku`), `../analysis/pseudo.txt`
- Rust対象: `src/views.rs`, `src/app.rs`
- 作業内容:
  - [x] オプションメニューに「経過タイム等表示設定(&Q)...」「目標インジケーター設定(&M)...」の直接項目を追加する。原版の並び (mnuQQ の下に 経過タイム等 / ローマ字 / 目標インジケーター) で、それぞれ OK / キャンセル付きの別ダイアログ (`views::keika` / `views::indicator`)。Enter = OK・Esc = キャンセル。確認用 `TWELLJR_OPEN=keika,indicator,miss`
  - [x] 各設定ダイアログで OK / キャンセル（`Esc` で変更破棄）を実装する（経過タイム等・目標インジケーター・ミス制限。ミス制限設定 (frmMiss) も別ダイアログにした。数値欄の検査は proc_513874 / proc_51A780 どおり: 文字数超過・空・範囲外は説明行を赤くして入力欄を空に、数値でなければ「数値を入れてください。」。インジケーターは Text1 が正しければ Text2 が誤りでも Text1 だけ保存される。ローマ字表示設定は従来の「設定」ウィンドウのまま）
  - [x] `frmSetting`（ローマ字表示設定）で、固定表示だが複数表記可能な28カナ一覧と、大文字/小文字切替時のリアルタイムプレビューを再現する。forms.txt の座標で別ウィンドウ (`views::romaji`) に描き、OK / キャンセル (Esc)。選べない枠は固定の表記を紺で出す。今までの「設定」ウィンドウは Rust 独自項目用に「その他の設定...」として残した。確認用 `TWELLJR_OPEN=romaji`（架空データで表示を確認済み、クリック操作は未確認）
    - 確認済み: `RomajiPrefs::cha` の効き方 (`engine::expand` のパターン g / h / i) は原版の出題処理 (pseudo.txt L3356-3366 の g_6300BB) と同じ。settings.rs のコメント「0=ti/tya 1=chi/cha」の ti/chi の部分は語句データのパターン次第で、設定画面の「チ」枠 (TI 固定) とは別
  - [x] `frmIndicator`（目標インジケーター設定）の色ブロック見本を再現する（Shape1: 上回りは青 4 マス、下回りは黄 2 + 赤 2）
  - [x] `frmKeikoku`（警告ダイアログ）を元と同じ赤文字 (`#C00000`)・ＭＳ Ｐゴシック相当 9.75pt にする。中断メッセージだけ赤く、「終了します。」などの MsgBox は黒のまま (`App::message_keikoku`)
  - [x] `frmKeikoku` の中身を元の寸法（クライアント 4305×1320 twips、Label1 240,240、OK ボタン 1620,720 1095×375）で描く。枠は egui::Window のまま。確認用 `TWELLJR_OPEN=keikoku`（架空データで表示を確認済み）

### [B-10] 外部リプレイ参照（他人の `Dtld*.log` / リプレイファイル読み込み）
- 元解析: `../analysis/pseudo.txt` (L8460-8493, L17411-17430), `../ReadMe.txt` (L130-135)
- Rust対象: `src/main.rs`, `src/app.rs`, `src/detail.rs`, `src/records.rs`
- 実装: `src/dtld.rs`（パーサ）、`detail::Kind::External`、`App::open_files` / `open_external`。
- 原版どおりにしている癖: 開くのはファイルの 2 件目（最高記録）だけ。順位はファイルに保存された m8844 + 1 を出し、歴代ラップ・スピード・初速の順位や予想タイムの順位は手元の記録と比べない（`  -`）。コマンドラインで開いたときは記録詳細を閉じるとアプリも終了し、読めなかったときも OK で終了する。
- 原版と違う点: ウィンドウへのドロップでも開ける（こちらは閉じても終了しない）。F5 / F6 は効かない。記録した日時はファイルにないので更新日時を使う。Rust 版の JSON を外部リプレイとして開く機能は作っていない（Rust 版から Dtld を書き出す機能がないため、受け取る側だけ）。
- 作業内容:
  - [x] 元ソフトのバイナリ `Dtld{KHJY,KTKN,KNJ,KTWZ}.log` のパーサを実装する。並びは Wine で作った原版のファイルで確認（m0 String×400 / m1600 Single×400 / m3200 Long×400 / m4800 Single×400 / m6400 String×400 / m8000 Single / m8004 Single×8 / m8036 Long / m8040 String×201 / m8844 Integer＋2 バイト、これが 4 件。末尾に前の書き込みの余りが残ることがある）
  - [x] コマンドライン引数またはウィンドウへのドラッグ&ドロップで外部リプレイを直接 `FormD`（タイトル `- 外部リプレイファイル`、ローカル順位比較なし）で開けるようにする。原版のファイルで表示を確認済み
  - [x] 複数ファイル同時ドロップ時（「参照できるファイルはひとつだけです。」）・読み込み失敗時（「ファイルを読み込めませんでした。」）の警告表示を実装する

### [B-11] ヘルプ・起動・OS 連携機能
- 元解析: `../analysis/pseudo.txt` (`Form_Load`, `Start_Click`, `mnuReadMe_Click`)
- Rust対象: `src/main.rs`, `src/app.rs`, `src/settings.rs`, `src/views.rs`
- 作業内容:
  - [x] ヘルプメニューの `ReadMe` は省く（原版の ReadMe.txt は作者の文章で同梱できず、どの版でも開くものがない）
  - [x] ウィンドウ位置の保存・復元を実装する（メイン画面のみ。`settings.window_pos` に拡大率 1 の座標で保存）
  - [x] 初回起動時のローマ字設定ダイアログ自動表示を実装する（原版は ComJR.twl がない = m528 が 0 のとき frmSetting を開く。Rust 版は settings.json がないとき）。架空データで開くことを確認済み
  - [x] 多重起動防止を実装する（原版は `App.PrevInstance` で「すでに起動しています。」→ End。Rust 版はデータフォルダの `twelljr.lock` を `File::try_lock` でロックし、同じデータフォルダを使うものが動いていれば同じ文言だけの小窓を出して終わる）。2 つ目を起動して確認済み
  - [x] OS 別の IME 自動オフ：コードの追加は不要。原版は KeyDown の 229 と Timer2 で `ImmSetOpenStatus(0)` を呼ぶが、egui は入力欄にフォーカスがないとき `set_ime_allowed(false)` にし、winit はそのとき macOS では `interpretKeyEvents` を通さず（IME を通さずにキーの文字を渡す）、Windows では IME をウィンドウから外す。計測中は入力欄のフォーカスを外している（`App::logic`）。日本語入力をオンにしたままの実打鍵での確認はしていない
  - [x] スタート時のマウスカーソル退避（`Start_Click` の `SetCursorPos`：マウスがローマ字欄 lblMoji(400) の上にあれば、横はそのまま縦をクライアントの上端へ）。`ViewportCommand::CursorPosition`（winit。macOS は CGWarpMouseCursorPosition で権限は要らない）。実際にマウスが動くかは未確認

---

## C. 既存実装の細かな仕様差異・バグ修正

### [C-01] 日別練習履歴 (`frmAllRireki`) の細部修正とリアルタイム書き出し
- 元解析: `../analysis/disasm.txt` (L322708-322719), `../analysis/pseudo.txt` (`frmAllRireki`, `proc_531D88`, `proc_52C9B0`)
- Rust対象: `src/history.rs`, `src/records.rs`, `src/app.rs`
- 作業内容:
  - [x] バグ修正：`src/history.rs:1157` で種目選択時に `Label4(0)`（「Time」見出し）が黒固定になっているのを、他見出しと同じ `mode_color` に変更する（原版は `For i = 0 To 24 Step 2`）
  - [x] `?` ボタン（ヘルプ表示中）の挙動を元仕様に合わせる（`List1` を選択不可にし、下部の個別記録欄はクリアせず維持する）。`Command2_Click` は List1.Enabled=False・ヘルプ文・Average を「-」にするだけ。選択位置も覚えたまま。無効時の文字色 (灰色) は未確認なので変えていない
  - [x] `JR全履歴/yymmdd{t,e}.txt` の書き出しを「画面を開いた日だけ」ではなく、トライアル完走／中断時にも行う（その日の分を記録から作り直して書くので、追記と同じ中身になる。UTF-8・CRLF のまま）

### [C-02] 月別起動履歴 (`frmKidou`) のファイル出力と終了時 Esc 計上
- 元解析: `../analysis/pseudo.txt` (`frmMain.Form_Unload` L2195-2273, `frmKidou.List1_Click` L37015-37017)
- Rust対象: `src/app.rs`, `src/history.rs`, `src/records.rs`
- 作業内容:
  - [x] `src/app.rs:540-544` (`on_exit`) で計測中 (`self.busy()`) にアプリを閉じた場合、セッション保存前に `abort()` を呼んで Esc 回数・Esc 時間・中断記録を計上する
  - [x] アプリ終了時に `JR起動ログ/yymmBoot.txt` へ CSV 行を追記する
  - [x] 月別起動履歴表示時の当月空ファイル生成
  - [x] `frmKidou` で `List1` クリック時に `List2` へフォーカスを戻す（`List1_Click` は `List2.SetFocus` だけ）。行ハイライトは Win32 の ListBox ではフォーカスが外れても残るはずなので消していない（原版の画面では未確認）

### [C-03] 順位ダイアログ (`frmDialog`) のズーム対応
- 元解析: `../analysis/forms/forms.txt` (`frmDialog`)
- Rust対象: `src/dialog.rs`
- 作業内容:
  - [-] 不要：egui は `with_inner_size` / `with_position` に自分で zoom_factor を掛けるので、ここで掛けると z² 倍になる（記録詳細で余白だらけになった件と同じ）。位置も viewport の論理座標どうしで計算しているのでそのままでよい

### [C-04] メイン画面 (`frmMain`) の表示タイミング・状態遷移の修正
- 元解析: `../analysis/pseudo.txt` (`frmMain`, `core1.txt`)
- Rust対象: `src/classic.rs`, `src/app.rs`, `src/views.rs`
- 作業内容:
  - [x] 経過タイム／ラップ／ミス数の非表示設定を「計測中のみ」ではなく、元通り「待機中・カウントダウン中・計測中」通して非表示にし、完走後の順位ダイアログの間だけ表示する（`App::reveal`。原版は proc_543D18 の最初で文字色を戻し、ダイアログを閉じたあとの proc_557108 で ButtonFace 色にしてまた隠す）
  - [x] 完走直後もインジケーター先頭マスの点灯（目標達成=青／未達成=黄）を維持する（他のマスも止まった時の色のまま）
  - [x] 順位ダイアログ閉鎖後にメイン画面を待機状態（モード色単色面）へ戻す。READY もそれまで押せない。確認用の起動オプション `TWELLJR_AUTOTYPE=15`（計測中に正しいキーを 15ms ごとに自動で打つ）で完走させて確認した
    - 追加調査 (2026-12-04): proc_557108 は表示設定だけでなく画面も戻している（Label10="-"、lblMissNo=0、KeikaTime=" 0.0 "、LapTime 空、lblMoji / lblKana の Caption 空・かなの Alignment=2、インジケーター vt816(0〜19) を ButtonFace、Label9 非表示）。proc_543D18 はこれを TOP15 (g_630278) / 記録詳細 (g_630174) を Show する前に呼ぶ (pseudo.txt proc_543D18 の 08AF → 0908 など)
    - 決着 (2026-12-07): 順位ダイアログ frmDialog (g_63036C) の Show 1 は proc_557108 より前 (0450)。g_630278 は TOP15 で、順位ダイアログではなかった。原版を Wine で動かした画面 (`../analysis/captures/2306*`〜`2307*`) でも、順位ダイアログの間は完走した画面のまま、記録詳細を閉じたあとは待機画面
  - [x] 目標達成/未達成メッセージ (`Label9`) 表示中でも、目標ラベル (`Label8`) 領域のツールチップが出るようにする (`src/classic.rs:348-361`)
  - [x] 結果表示メニューの「トップ15」「トップ99」のキャプションを選択モードに応じて動的変更する（例: `基本常用語トップ15`、`漢　字トップ99出力`）(`src/views.rs:133, 137`)
  - [x] 細かい見た目調整：2文字レベル (`<76s`) 時の `GOTHIC` 切替 (`src/classic.rs:341`)、練習実績 `Label2` 高さ `255 -> 300` twips (`src/history.rs:665`)
  - [x] かな欄の中央寄せ（`み/の/ぬ/か/ふ/へ/が/ぶ/べ` のみ左寄せ、`src/classic.rs:317`）。根拠: forms.txt の lblKana(0〜263) は幅 240（行末 225）・Alignment=2、pseudo.txt L3427 で上の 9 文字だけ `0xEC(0)`（Alignment=0）にしている。練習中の画面での見た目は未確認

### [C-05] ショートカット・目標段階解放・画面サイズ5段階の整理
- 元解析: `../analysis/forms/forms.txt` (`frmMain`), `../analysis/proc_55312C.txt`, `../analysis/pseudo.txt` (L5429-5431)
- Rust対象: `src/app.rs`, `src/views.rs`
- 作業内容:
  - [x] 記録 0 件時に `F5` / `Ctrl+F5` / `Ctrl+S,B,F,O` ショートカットが無効になるようメニューと同じ条件チェックを追加する (`src/app.rs:349-370`)
  - [x] 単独 `F1〜F4` とコンパクトモード `F2` のキー割り当てを整理する。単独 `F2` は原版どおりコンパクトモードの切替にし、カタカナ語は `Ctrl+F2`（メニューにも `Ctrl+F2` と出す）。単独 `F1` / `F3` / `F4` は Rust 版の操作キーとしてモード切替のまま残した（原版では何もしない）。コンパクトモードでは `Ctrl+F1〜F4` は待機中だけ効く
    - 調査メモ: 原版の KeyDown (pseudo.txt L3763-3790) では単独 F2 (Shift なし) が `proc_51C018`（コンパクト切替）、単独 F1 / F3 / F4 は何もしない。Ctrl+F1〜F4 は通常モードではメニューの Shortcut、コンパクトモードでは KeyDown で処理。練習モードメニュー (`mnuTrial`) は計測中も有効なので Ctrl+F1〜F4 は計測中も効く。ただし note.md では単独 F1〜F4 を操作キーとして案内しており、macOS では Ctrl+F2〜F4 が OS のキーボード操作に取られることがあるため、単独キーを残すかはユーザー判断待ち（コンパクトモード実装時に F2 だけ切り替える案もある）
  - [x] 目標設定の段階的解放ロック（デフォルト `J` のみ、最高記録に応じて1段階上まで解放＋動的セパレータ）を実装する。`stats::target_locked` / `target_line_after`。閾値は proc_55312C のとおり「レベル表で 1 つ遅い側の上限秒以上なら無効」、Z / X / S サブメニューは ZJ / XJ / SJ と同じ扱い、記録なしは 999.9 秒扱い（J だけ選べる）。設定での切替は付けていない
  - [x] 文字・画面サイズに「最小（100%未満、約93%）」を含む5段階（最大/大/中/小/最小）を追加する。倍率は原版のフォーム寸法から 最大 1.357 / 大 1.286 / 中 1.143 / 小 1.0 / 最小 0.931。Mac 版で足していた 125% / 150% / 200% は区切り線の下に残した
  - [x] （任意）最小のとき 日別練習履歴・月別起動履歴・全国ランキング のメニューを無効にする（`proc_551C48`。ほかのサイズを選ぶと `mnuPoint_Click` で有効に戻る）。Ctrl+F7 / Shift+F7 も効かなくした。全国ランキングは Rust 版にないので対象外

### [C-06] 記録詳細 (`FormD`)・TOP15 (`FormT`) の細部修正
- 元解析: `../analysis/forms/forms.txt` (`FormD`, `FormT`), `../analysis/pseudo.txt`
- Rust対象: `src/detail.rs`, `src/ranking.rs`, `src/words.rs`
- 作業内容:
  - [x] `TOP15` (`src/ranking.rs:322-324`): 表示切替ボタン3つにツールチップ `"表示切替"` を追加する
  - [x] `FormD` (`src/detail.rs:254, 361`): 前回・今回・最高の順位表示に記録保存時点のスナップショット順位 (`rank_at`) を使う（ノーミス／1-4ミスのみ現TOP100検索）。`TrialRecord::rank_at` を追加し、完走時に m8844 と同じ値（同タイムは最初の位置、圏外は 100）を保存する。この変更より前の記録は `rank_at` がないので、今までどおり今の上位 100 から探す
  - [x] `FormD` (`src/detail.rs:948, 1041-1043, 1055`): グラフ右・速度メーター右・平均/瞬間レベル欄でも `level_font(...)` を適用する
  - [x] `FormD` (`src/detail.rs:547`): `Escape` キーで閉じる挙動を元通り無効にする（FormD のボタンは Replay と OK だけで Cancel=True がなく、`Form_FormEvent15` も 27 を見ていない）。記録なしの仮画面は Rust 独自なので Esc で閉じるまま
  - [x] タイトル／見出しの `"漢字"` を元と同じ `"漢　字"`（全角スペース入り）にする（原版 exe の文字列で確認。`Mode::label`）

### [C-07] タイピングエンジン・統計ロジックの細部整合
- 元解析: `../analysis/core1.txt`, `../analysis/proc_53BCC8.txt`
- Rust対象: `src/engine.rs`, `src/stats.rs`, `src/app.rs`
- 作業内容:
  - [x] `src/stats.rs:79-91` (`speed_window`): 20打合計 `0.0` 秒時のゼロ除算ガード（`.max(1)`）追加および浮動小数点誤差回避（整数 ms で足し引き）
  - [x] 1ラップ > 99.9秒で中断したときの Esc ログ保存条件を元仕様（Escログに書かない）に合わせる。`AbortReason::LapTooSlow` を分けた。原版で Esc 保存 `proc_52C9B0` を呼ぶのは Esc / やり直し / ミス超過 (KeyPress 2 か所) / 400 秒超過 (Timer1) で、ラップ超過 (`proc_5286BC`) だけ呼ばない
  - [x] タイマー不整合検知（経過差 > 0.5秒かつ合計 < 36秒で破棄）を入れる。原版は GO 時の `Timer` (m576) と完走時の `Timer` の差をラップ合計と比べる。Rust は GO 時の `SystemTime` と計測用 `Instant` の合計で比べ、ずれたら保存せずに「動作が不安定になっています。記録の保存に失敗しました。」を出す (`app::clock_mismatch`)

### [C-08] メニューの見出し・並び・アクセスキーを原版に合わせる
- 元解析: `../analysis/forms/forms.json` (`frmMain` のメニュー), `scripts/original-inventory.py`
- Rust対象: `crates/twelljr-egui/src/views.rs`, `src-tauri/src/menu.rs`
- 作業内容:
  - [x] 「TOP99保存設定(T)」の見出しと、項目「常に上書き保存する(U)」「日付単位で保存する(H)」を原版の文言にする
  - [x] 「キーのガイド設定(D)」を「結果表示設定」の後ろへ移し、項目を「全文字ガイドする(A)」「ミスした文字だけガイドする(M)」にする
  - [x] Tauri 版: 見出しの「(X)」を Windows / Linux のアクセスキー (`&X`) にする（macOS では muda が `&` を外す）。目標設定のレベル項目は「レベル - ZS　(S)」の形（`menu::level_caption`）。テスト `mnemonics_like_original`

---

## D. 意図的省略・検討中（オンライン系・元データ互換）

- [-] **[D-01] 全国ランキング閲覧 (`frmWebrkg` / `frmLoad` / `Ctrl+Z`)**
  - `JRlkg.csv` 読み込み、総合/モード別ランキング、現在⇔到達可能位置切替、秒⇔偏差値切替 (`F2`)、レベル分布棒グラフ＋ホバー人数、`JRmemo.txt` 出力 (`F1`)。配信終了に伴い省略中（ローカルの `JRlkg.csv` を置いた場合のみ有効化する形で移植することは可能）。
- [-] **[D-02] ネットランキング接続・記録送付 (`mnuSekai` / `FormSoufu` / `frmCopyOK` / `F8`・`F9`)**
  - 公式ホームページ接続、ハンドル名管理・6桁認証チェックNO.生成・応募テキスト作成＆クリップボードコピー／メーラー起動。配信終了に伴い省略。
- [-] **[D-03] 元ソフトのデータファイル (`ComJR.twl`, `Time*.log`, `Dtld*.log`, `Past.Log`, `Poor*.log`, `Bptn*.log`) のインポート／互換**
  - 現在は独自 JSON 形式（`settings.json`, `records_*.json`, `sessions.json`）。既存ユーザーの移行用に片方向インポータを作る場合はここを `- [ ]` にして着手。

---

## E. 移植済み（完了済み）メモ

以下は P-code 解析に基づき移植完了済み（`../note.md` の古い記述と現行コードの差分整理用）：

- [x] 全語句データ 10,742 語（基本常用語 2,155 / カタカナ語 3,181 / 漢字 3,331 / 慣用句・ことわざ 2,075、青色表示閾値含む） (`assets/words.json`, `src/words.rs`)
- [x] 出題生成・ローマ字展開・柔軟打鍵判定・ラップ計測・400秒制限・カウントダウン・ミス制限・BackSpace モード (`src/engine.rs`, `src/app.rs`)
- [x] レベル表 44 段階 (`ZS`〜`J`・76秒フォント境界含む) (`src/stats.rs`)
- [x] 目標インジケーター（20マス・先行/遅れステップ計算） (`src/app.rs`, `src/classic.rs`)
- [x] 記録詳細 (`FormD`) 本体（400打色分け・ホバー/クリック強調・速い/遅い語句・遅いローマ字・予想タイム・折れ線グラフ・F1速度メーター・F2リプレイ・F3単位切替・F4安定度・F7予想線・1-4ミス/ノーミス最高） (`src/detail.rs`)
- [x] TOP 15 (`FormT`) 本体（F1/F2/F3切替・100ms赤色アニメ・上位10ラップ下線・Possible・ツールチップ） (`src/ranking.rs`)
- [x] 総合成績 (`frmSougou`) 本体（ポイント計算・44段階バンド・`▼`位置・カテゴリ判定・`F2` 通常/1%以内/ノーミス切替・BS `*` 印） (`src/sougou.rs`)
- [x] 練習実績 (`frmRireki`) 本体（360日ページング・赤/青/黒色分け・F1〜F4アイコン＆操作・通算回数） (`src/history.rs`)
- [x] 日別練習履歴 (`frmAllRireki`) 本体（**`Stable` 正確式**・固定幅CSV整形・並び替え・Average・種目フィルタ） (`src/history.rs`)
- [x] 月別起動履歴 (`frmKidou`) 本体（並び替え・集計・1件時平均0の元の挙動含む） (`src/history.rs`)
- [x] 完了時順位ダイアログ (`frmDialog`) 本体（☆点滅・新記録斜線アニメ・半角12文字メモ・同タイム表記） (`src/dialog.rs`)
- [x] `../note.md` の古い記述（`Stable` 未解析の記載や、記録詳細 `F5`/`F6` を全国ランキング用とする誤記）の更新。F6 (frmHeavy) 移植済み・Stable / 苦手語句 / カナ別成績は元の式・ミス音は設定で鳴らす、に直した（note.md は git 管理外）

---

## F. Tauri 版への移植

Rust のコア (`crates/twelljr-core`) を egui 版と共用し、画面を HTML/CSS（Preact, `ui/src/`）で作り直す。画面に依らない状態・メニューの定義・画面へ送る中身は `crates/twelljr-app`（デスクトップ版と Web 版で共用）、Tauri 側 (`src-tauri/src/`) は OS の窓 (`screens.rs`)・OS のメニュー (`menu.rs`)・コマンド (`main.rs`) だけを持つ。  
順番と決めることは [tauri-roadmap.md](tauri-roadmap.md) にある。  
別窓は 1 枚ずつ、下の順（フォーム対応サマリーの表の順）に移す。1 枚ごとにコミットし、移したら `crates/twelljr-app/src/win.rs` の `Win::size` に元の大きさを入れ、画面側で `fitTo` を呼ぶ。

- [x] **[F-00] 土台**: ワークスペース化（core / egui / src-tauri）、Vite + Preact + TypeScript、アイコン、capabilities、窓のラベルで画面を選ぶ仕組み、二重起動の「起動中」窓、macOS で窓の中身が足りない分の補正 (`fit_window` / `Shared.extra`)、スキン（CSS 変数: modern / classic）、フォント設定（`font-set-N`）
- [ ] **[F-01] メイン画面と計測 (`frmMain` / `frmDialog` / `frmDialog2` / `frmKeikoku`)**
  - [x] 通常・コンパクト両方の画面、カウントダウン、打鍵の時刻（`KeyboardEvent.timeStamp` から GO 基準の ms）、ミス表示・ミス音、ラップ、目標インジケーター、流れる文字の枠
  - [x] 完走後の順位ダイアログ（☆点滅・新記録の斜線・メモ）、コンパクトモードの成績、メッセージ／警告
  - [x] メニューバー（macOS はアプリのメニュー、Windows / Linux は窓のメニュー）、右クリックメニュー、ホットキー
  - [x] コマンドラインのリプレイ指定（`Dtld*.log`。記録詳細を閉じたら終了）・メイン画面へのファイルのドロップ（`WindowEvent::DragDrop`）
  - [ ] ドロップの実機確認（osascript ではドラッグを送れないため未確認）
  - [ ] IME が入っているときの打鍵（`isComposing` で捨てている。日本語入力のまま打ったときの扱いを確かめる）
  - [ ] `[F11]` 経過時間メニュー（macOS では F11 が OS の「デスクトップを表示」に取られる。`Apps` キーと右クリックで出るかを Windows で確かめる）
  - [ ] スタート時にマウスをローマ字欄から退かす処理の実機確認（`setCursorPosition`）
  - [ ] Linux のメニューバーの高さ (`MENU_H`) と窓の大きさの確認
- [x] **[F-02] 記録詳細 (`FormD`)**: `ui/src/screens/detail/`。集計は core の `detail::Data` をそのまま送り、グラフ (Picture2) は canvas、それ以外は twips の絶対配置。キー R / F1 / F3 / F4 / F5 / F6 / F7 / Enter・Space。移植版だけの F8 で右上の枠を e-typing 換算 (スコア = WPM × 正確率³、打鍵数は区切りのスペースを除く) に切り替える (`etyping.ts`)。表示の設定 (F1 / F3 / F4) は設定に残す
  - 別窓の共通の仕組みもここで作った: `twelljr-app` の `views.rs` が窓ごとに { look, body } を作り、`sync` のたびに前回と違えば "screen" イベントで送る (`screen_view` は開いたときの 1 回)。拡大率は別窓にも掛ける。ツールチップは `TipLayer`（スキンで見た目を変えられる）
  - [x] 実機で確認: 語句表示・グラフ・F4 安定度・F7 予想線・速度メーター・リプレイ（途中と終了後）・外部リプレイ（タイトル・ミスの赤・ロス/打）・クラシック / モダン・125%
  - [ ] 実機で未確認: クリック・ホバーでの強調（語句・遅いローマ字・20 打・グラフのカーソルとポップアップ・平均のダブルクリック）、ツールチップ、F5（100 位より下の記録が必要）、F6（補足データ）
- [x] **[F-03] TOP15 (`FormT`)**: `ui/src/screens/Top15.tsx`。表は core の `ranking::Table` から `views.rs` で文字列まで作って送り、F1 / F2 / F3 の切り替えと Timer1 のアニメーションは画面側。OK・Enter・Space で閉じ、今回の記録から開いたときは記録詳細へ入れ替える。F5 でも閉じる
  - 別の画面の操作は `screen_act` コマンド 1 つ (`views::act`) にまとめた
  - [x] Web 版で確認: 3 回完走して赤の行・下線・F1 / F2 / F3・Possible・OK から記録詳細
- [x] **[F-04] 総合成績 (`frmSougou`)**: `ui/src/screens/Sougou.tsx`。計算は core の `sougou::Summary`。F2 の切り替えはタイトルも変わるので Core (`sougou_view`) に持ち、開くたびに通常に戻す
  - [x] Web 版で確認: 1 モードだけ・4 モード (ZS と ZB の帯・▼・Machine)・F2 のタイトル
- [x] **[F-05] 練習実績 (`frmRireki`)**: `ui/src/screens/history/Rireki.tsx`。表は core の `history::PastLog` から 360 日分を送り、ページ送り (F1〜F4・cmdKuri の絵のボタン) は画面側
  - [x] Web 版で確認: 90 日ぶんの記録で 6 ページ・赤 / 青 / 黒・ボタンの有効 / 無効
- [x] **[F-06] 日別練習履歴 (`frmAllRireki`)**: `ui/src/screens/history/AllRireki.tsx`。開いた日のファイルと種目は Core (`history` / `history_filter`) に持ち、開くたびに今日の完走のファイルから。種目・並び順は設定に残す。選んでいる行・「?」の説明は画面側
  - [x] Web 版で確認: ファイルの切り替え・↓ キーで選ぶ・種目と並び順・「?」・閉じて開き直したときの種目
- [x] **[F-07] 月別起動履歴 (`frmKidou`)**: `ui/src/screens/history/Kidou.tsx`。開いている月は Core (`boot_month`) に持ち、開くたびに今月から (当月の空の起動ログも作る)。並び順は設定に残す
  - [x] Web 版で確認: 月の切り替え・5 つの並び順・集計
- [x] **[F-08] キーのガイド (`KeyGuid`)**: `ui/src/screens/KeyGuide.tsx`。デスクトップ版は練習中も開いたままの窓で、開いたときの中身は `views.rs` (次のキー・BS 待ち)、打鍵ごとは "trial-now" を受けて描く。フォーカスを取らず、メイン画面の y = 5040 twips に最前面で開く。Web 版は同じ `KeyBoard` をメイン画面の下に並べる
  - [x] Web 版で確認: 計測中に次のキーが赤くなる
  - [ ] 実機で未確認: デスクトップ版の窓の位置・フォーカス
- [x] **[F-09] 苦手語句練習 (`frmNigate`)**: `ui/src/screens/Nigate.tsx`。進行は `crates/twelljr-app/src/nigate.rs` (egui 版の Data から egui を除いたもの、Core の `nigate`)。画面は打鍵の時刻 (スタートからの ms、`KeyboardEvent.timeStamp`) を測って `screen_act` の key で送り、かなの枠が落ちる様子を描く。線を越えたら tick を送り、時間切れは Core が決める。Esc / F1 / F2・Space / Enter (フォーカスのあるボタン)。デスクトップ版はメイン画面と同じ位置に開く
  - [x] Web 版で確認: F1 で選ぶ・時間切れ (「話になりません」とリトライ)・リトライして打ち切ると克服 (リストから消え、総数が減る)
  - [ ] 実機で未確認: デスクトップ版の窓の位置・ミスの音
- [x] **[F-10] 苦手語句設定 (`frmNigaSettei`)**: `ui/src/screens/settings/NigaSettei.tsx`。配置は原版の forms.txt のまま。検査は core の `nigate::validate`
  - [x] Web 版で確認: 範囲外のエラー・保存・開き直し
- [x] **[F-11] カナ別成績 (`frmRomeBetu`)**: `ui/src/screens/Kana.tsx`。集計は core の `kana::Stats` / `Marks` を開いたときだけ (Core の `kana_stats`)。ページと通常 / ミスの切り替えは画面側。カナにサンプル数のツールチップ
  - [x] Web 版で確認: 速い / 遅いの色・灰色・次へ / 前へ・ミス・Enter で閉じる
- [x] **[F-12] ローマ字表示設定 (`frmSetting`)**: `ui/src/screens/settings/Romaji.tsx`。配置は原版の forms.txt のまま (初回起動でも開く)。選べない 28 カナの枠は既定の表記を紺で選んだまま、ほかは使えない。表記は大文字 / 小文字の切り替えにすぐ合わせる
  - [x] Web 版で確認: ジ・チャ行・小文字の保存と開き直し
- [x] **[F-13] 目標インジケーター設定 (`frmIndicator`)**: `ui/src/screens/settings/Indicator.tsx`。配置は原版の forms.txt のまま。OK は Text1 を確かめて保存してから Text2 (原版どおり)
  - [x] Web 版で確認: 2 つ目の欄のエラー・保存・開き直し
- [x] **[F-14] ミス制限設定 (`frmMiss`)**: `ui/src/screens/settings/Miss.tsx`。配置は原版の forms.txt のまま。初期値は `views.rs`、OK の検査 (`check_num`) と保存は `views::act`。エラーは説明の行を赤にして欄を空にする
  - 設定ダイアログの部品 (TextBox・OptionButton・CheckBox・OK / キャンセル・下書き) は `ui/src/screens/settings/parts.tsx`
  - [x] Web 版で確認: 範囲外のエラー・保存・開き直し
- [x] **[F-15] 経過タイム等表示設定 (`frmKeikaTime`)**: `ui/src/screens/settings/Keika.tsx`。配置は原版の forms.txt のまま
  - [x] Web 版で確認: 切り替え・保存・Esc で取り消し
- [x] **[F-16] 補足データ (`frmHeavy`)**: `ui/src/screens/Heavy.tsx`。開いたときの記録詳細の記録と、データ取得の結果は Core (`heavy`) に持つ (core の `heavy::Left` / `Got`)。画面へは一覧を除いて送る。1〜9・0 キーで右側を切り替え、Enter・Space はデータ取得 (取得後は閉じる)、Esc で閉じる
  - [x] Web 版で確認: F6 で開く・データ取得・0 キー (☆ ②〜⑦ ●)・2 キー・Esc で記録詳細へ戻る
- [x] **[F-17] 参考指標一覧 (`frmReference`)**: `ui/src/screens/Reference.tsx`。計算は core の `reference::Reference`、タイトルは「Reference 〔 モード 〕」。Label1 のツールチップ、Enter・Space で閉じる。デスクトップ版はメイン画面の中央に開く
  - [x] Web 版で確認: F12 で開く・下線と灰色・ツールチップ・Space で閉じる
  - [ ] 実機で未確認: デスクトップ版の窓の位置
- [x] **[F-18] その他の設定**（移植版だけ。G 節）: `ui/src/screens/other/Settings.tsx`。ミスで中断した記録を専用に残すか (`save_miss_aborts`) とデータの保存先。デスクトップ版は「フォルダを開く」(`views::act` の "openDir")。ほかの移植版だけの設定はメニューにある
  - [x] Web 版で確認: 切り替え・保存・開き直し
  - [ ] 実機で未確認: 「フォルダを開く」
- [x] **[F-19] このソフトについて**: `ui/src/screens/other/About.tsx`。版・非公式の移植であること・データの保存先 (`views::data_place`)。Enter・Space・Esc で閉じる
  - [x] Web 版で確認: ヘルプから開く・Esc で閉じる
- [ ] **[F-20] 配布**: README、CI（Tauri のジョブ・Linux の webkit2gtk）、`scripts/` のバンドル作成、egui 版を残すかの判断

---

## G. 移植版だけの機能（原版にないもの）

原版との差を見落とさないよう、移植版で足したものをまとめておく。どれも原版の動作を変えないように入れている。

- スキン（modern / classic。Tauri 版は CSS 変数で切り替え）
- 「その他の設定」窓（データの保存先など）、「このソフトについて」窓
- 窓の大きさに合わせた拡大縮小（Tauri 版はメインの窓の大きさを自由に変えられ、変え終わると画面の縦横比に合わせる。Web 版はブラウザの窓に収まる倍率 × 文字・画面サイズの割合（最大で窓いっぱい、ほかは原版の倍率の比）で描く。文字・画面サイズのメニューは原版の 5 段階で、Tauri 版は選ぶとその大きさの窓になる。Web 版だけ、その下に「ウインドウ横幅に合わせる」「ウインドウ縦幅に合わせる」（その辺いっぱいにして、はみ出した辺はページをスクロール）と、メイン画面の幅を固定する「幅 800 / 1024 / 1280 / 1600px で固定」「幅を数値で指定...」（`Win::WebSize`、400〜3840px の整数）がある（`settings.web_fit` / `web_width`）。egui 版は 125% / 150% / 200% のまま）
- 画面の書体を同梱（BIZ UDゴシック / BIZ UDPゴシック。Tauri 版・Web 版）
- ファイルのドロップでリプレイ／記録詳細を開く
- 単独 `F1` / `F3` / `F4` でのモード切替（C-05）
- タイプ音（オプション →「タイプ音設定」。正しく打ったキーごとに短い音を鳴らす。既定は「鳴らさない」で、メカニカル・パンタグラフ・静音・タイプライター・ポップ・ウッド・ティックから選ぶ。`settings.type_sound`、音は `sound.rs` の `TypeSound` で作り、`shell::click` で鳴らす。ミスした打鍵はミスの音だけを鳴らし、ミスの音を出さない設定ならタイプ音を鳴らす。同じ音が続いても機械的に聞こえないよう、高さを少し変えた 4 通りを打つたびに替える。ミスの音とは別に鳴らすが、Windows の `PlaySound` は一度に一つしか鳴らせないので、ミスの音が鳴っている間はタイプ音を鳴らさない。苦手語句練習でも鳴る）
- ラップの音（オプション →「ラップの音設定」。50 打ごとのラップを通過したとき（8 つ目は打ち終わり）に鳴らす。既定は「鳴らさない」で、チャイム・ベル・マリンバ・コイン・ピコン・キラキラ・タイプライター（マージンベル）から選ぶ。どのラップも同じ音。`settings.lap_sound`、音は `sound.rs` の `LapSound`、鳴らすのは `shell::lap`。苦手語句練習にはラップがないので鳴らない。Windows では、ラップの音が鳴っている間はタイプ音を鳴らさない）
- 音の設定（オプション →「音の設定...」。ミスの音・タイプ音・ラップの音の設定のサブメニューの最後にもある。`Win::Sound`、画面は `ui/src/screens/settings/Sound.tsx`）。音ごとに音の種類・音高・音量を選ぶ。音高・音量は 1〜5 の 5 段階（`sound.rs` の `Level`。3 が「ふつう」で作った音のまま。二つ合わせて `Tone`）。音高は 1 段で半音 3 つ（ラップの音は前の版と同じ 4 つ）、音量は 1 段でおよそ 6dB（倍率 0.25・0.5・1・1.6・2.5）。どちらも WAV を作るときに入れる（Windows の `PlaySound` は大きさを変えられないので、鳴らす側では変えない）。タイプ音の作り分けの高さはこの上にかかる。選び直すたびにその音を一度鳴らし、OK で保存する（`settings.miss_pitch` / `miss_volume` / `type_pitch` / `type_volume` / `lap_pitch` / `lap_volume`。`lap_pitch` は前の版の設定をそのまま読む）。ミスの音の「鳴らさない」は「音を出さない」(`miss_beep`) と同じ。OS の警告音は音高・音量を変えられない
- 環境変数: `TWELLJR_OPEN`（起動時に画面を開く・確認用）、`TWELLJR_AUTOTYPE`（自動打鍵・確認用。Tauri 版）、`TWELLJR_FONT_GOTHIC` / `TWELLJR_FONT_PGOTHIC`（フォントの差し替え）
- 実行ファイルの隣に `TWellJR-data` フォルダがあればそこにデータを置く（ポータブル）
- 二重起動を防ぐロックファイル
- データは独自 JSON 形式（D-03）

---

## H. 原版との突き合わせの記録

`scripts/original-inventory.py` で、原版の全フォームのメニュー・コントロール・イベント手続きを `../analysis/forms/forms.json` と `pseudo.txt` から書き出し、移植版と見比べた（`--missing` で、移植版のソースにも porting.md にも名前の出てこない手続きを出す）。オンライン系（D 節）以外の手続きはどれも移植済みの機能のどこかに当たる。名前だけではわからないものの中身は次のとおり（VB6 のイベント名は P-code 解析での仮の名前で、実際のイベントとずれているものがある）:

| 手続き | 中身 | 移植先 |
|---|---|---|
| `frmMain.Start_GotFocus` | KeyDown（`[F11]` / `Apps` の経過時間メニュー、F2 コンパクト切替など） | B-02, C-05 |
| `frmMain.lblBack_LostFocus` | 右クリックの MouseUp（`mnuEscape` のポップアップ） | B-02 |
| `frmMain.Timer2_Timer` | カウントダウンの数字 | E |
| `FormT.Command4_Click` | 表示切替 | E (FormT) |
| `KeyGuid.Key_DragOver` | 右ボタンのとき frmMain のメソッド `0x2A8` を呼ぶ（`mnuGuid_Click` の最後と同じ呼び出し。メイン画面へフォーカスを戻すものと見ている。未確定） | B-08 |
| `FormD.Label1_MouseDown` | ローマ字のマスをクリックするとその位置の速度メーターを出す | E (FormD) |
| `FormD.lblRekidaiT_MouseDown`, `FormD.lblRekidaiW_MouseDown`, `FormD.Label22_MouseDown`, `FormD.Label23_MouseDown` | 最速／最遅の 20 打区間を強調 | E (FormD) |
| `FormD.BW_MouseDown`, `FormD.GW_MouseDown` | 遅い／速い語句の出現位置を強調 | E (FormD) |
| `FormD.Frame2_DragOver`〜`FormD.Frame5_DragOver`（Frame3_DragOver, Frame4_DragOver を含む） | マウスが離れたら強調を戻す | E (FormD) |
| `FormD.Label13_DblClick`, `FormD.Label18_DblClick`, `FormD.Label21_DblClick` | `proc_50DA60`: `[F3]` 秒/打 ⇔ 打/秒 の切替 | E (FormD) |
| `FormD.Label14_MouseDown`, `FormD.Label37_MouseDown`, `FormD.Label43_MouseDown`, `FormD.Label44_MouseDown`, `FormD.Picture2_LinkClose`, `FormD.Picture3_LinkClose` | `proc_517E14`: カーソル位置（`GetCursorPos`）に速度メーターを出す | E (FormD) |
| `FormD.Timer2_Timer` | リプレイ | E (FormD) |
| `frmDialog.Timer2_Timer` | ☆の点滅 | E (frmDialog) |
| `frmDialog.Command1_GotFocus`, `frmDialog2.Command1_GotFocus`, `frmNigate.Command2_GotFocus`, `frmNigate.Command3_GotFocus` | KeyPress（スペースでボタンを押させない） | E, A-01 |
| `frmRireki.cmdKuri_MouseDown` / `cmdKuri_Click` | 送りボタンのツールチップ（「一番古い実績へ [F1]」など）とページ送り | E (frmRireki) |
| `frmAllRireki.List4_Click`, `frmAllRireki.List5_Click`, `frmKidou.List4_Click` | ファイル・種目の選択 | E |
| `frmSetting.OptCha_Click`, `OptFu_Click`, `OptJi_Click`, `OptKa_Click`, `OptN_Click`, `OptSha_Click`, `OptWho_Click`, `Option1_Click` | ローマ字の表記の選択 | B-09 |
| `frmIndicator.Text1_DragOver`, `frmIndicator.Text2_DragOver` | 入力欄のカーソルを末尾へ | B-09 |
| `frmRomeBetu.Page1_Click`, `frmRomeBetu.Page2_Click` | ページの切替 | A-02 |

あわせて見つかった差（メニューの見出し・並び・アクセスキー）は C-08 で直した。
