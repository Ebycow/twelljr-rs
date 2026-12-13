// 画面のラベルで画面を選ぶ。メイン画面は "main"、別の画面は twelljr-app の Win::label。
// デスクトップ版は窓ごとにラベルが決まり、Web 版は URL (#/detail など) で切り替わる

import { render } from "preact";
import { useEffect, useState } from "preact/hooks";
import { backend, Shell } from "@backend";
import { applyLook } from "./look";
import { Main } from "./main/Main";
import { Already } from "./screens/Already";
import { Detail } from "./screens/detail/Detail";
import { KeyGuide } from "./screens/KeyGuide";
import { Placeholder } from "./screens/Placeholder";
import { Indicator } from "./screens/settings/Indicator";
import { Keika } from "./screens/settings/Keika";
import { Miss } from "./screens/settings/Miss";
import { NigaSettei } from "./screens/settings/NigaSettei";
import { WebSize } from "./screens/settings/WebSize";
import { Romaji } from "./screens/settings/Romaji";
import { Sound } from "./screens/settings/Sound";
import { About } from "./screens/other/About";
import { Reference } from "./screens/Reference";
import { Heavy } from "./screens/Heavy";
import { Kana } from "./screens/Kana";
import { Nigate } from "./screens/Nigate";
import { Settings } from "./screens/other/Settings";
import { SkinPicker } from "./screens/other/SkinPicker";
import { AllRireki } from "./screens/history/AllRireki";
import { Kidou } from "./screens/history/Kidou";
import { Rireki } from "./screens/history/Rireki";
import { Sougou } from "./screens/Sougou";
import { Top15 } from "./screens/Top15";
import "./styles/base.css";
import "./styles/skins/modern.css";
import "./styles/skins/classic.css";
import "./styles/skins/flat.css";
import "./styles/skins/emboss.css";
import "./styles/screens.css";

// 別窓はメイン画面の設定を読むまでモダン・ゴシックで描く
applyLook({ skin: "Modern", fontSet: 0 });
// WebView の既定の右クリックメニュー (再読み込み・検査) は出さない
window.addEventListener("contextmenu", (e) => e.preventDefault());

await backend.init();

function useLabel(): string {
  const [label, set] = useState(backend.label());
  useEffect(() => {
    const un = backend.onLabel(set);
    // 描いてから購読するまでに切り替わっていることがある
    set(backend.label());
    return un;
  }, []);
  useEffect(() => {
    document.documentElement.dataset.window = label;
  }, [label]);
  return label;
}

function screen(label: string) {
  switch (label) {
    case "main":
      return <Main />;
    case "already":
      return <Already />;
    case "detail":
      return <Detail key="detail" />;
    case "top15":
      return <Top15 key="top15" />;
    case "sougou":
      return <Sougou key="sougou" />;
    case "daily":
      return <Rireki key="daily" />;
    case "history":
      return <AllRireki key="history" />;
    case "key_guide":
      return <KeyGuide key="key_guide" />;
    case "miss":
      return <Miss key="miss" />;
    case "indicator":
      return <Indicator key="indicator" />;
    case "keika":
      return <Keika key="keika" />;
    case "nigate_settei":
      return <NigaSettei key="nigate_settei" />;
    case "romaji":
      return <Romaji key="romaji" />;
    case "about":
      return <About key="about" />;
    case "reference":
      return <Reference key="reference" />;
    case "heavy":
      return <Heavy key="heavy" />;
    case "kana":
      return <Kana key="kana" />;
    case "nigate":
      return <Nigate key="nigate" />;
    case "settings":
      return <Settings key="settings" />;
    case "skin":
      return <SkinPicker key="skin" />;
    case "sound":
      return <Sound key="sound" />;
    case "web_size":
      return <WebSize key="web_size" />;
    case "sessions":
      return <Kidou key="sessions" />;
    default:
      return <Placeholder key={label} />;
  }
}

function App() {
  const label = useLabel();
  if (!backend.singlePage) return screen(label);
  // Web 版: メイン画面は計測の状態を持つので、別の画面を出している間も隠すだけにする
  return (
    <Shell>
      <div class="stage-main" hidden={label !== "main"}>
        <Main />
      </div>
      {label !== "main" && screen(label)}
    </Shell>
  );
}

render(<App />, document.getElementById("app")!);
