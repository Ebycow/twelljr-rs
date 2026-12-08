// 窓のラベルで画面を選ぶ。メイン画面は "main"、別窓は src-tauri/src/screens.rs の Win::label

import { render } from "preact";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { applyLook } from "./look";
import { Main } from "./main/Main";
import { Already } from "./screens/Already";
import { Detail } from "./screens/detail/Detail";
import { Placeholder } from "./screens/Placeholder";
import "./styles/base.css";
import "./styles/skins/modern.css";
import "./styles/skins/classic.css";
import "./styles/screens.css";

const label = getCurrentWindow().label;
document.documentElement.dataset.window = label;
// 別窓はメイン画面の設定を読むまでモダン・ゴシックで描く
applyLook("Modern", 0);
// WebView の既定の右クリックメニュー (再読み込み・検査) は出さない
window.addEventListener("contextmenu", (e) => e.preventDefault());

function App() {
  switch (label) {
    case "main":
      return <Main />;
    case "already":
      return <Already />;
    case "detail":
      return <Detail />;
    default:
      return <Placeholder />;
  }
}

render(<App />, document.getElementById("app")!);
