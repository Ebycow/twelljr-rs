// 画面の幅 (移植版だけ。Web 版の「文字・画面サイズ設定 → 幅を数値で指定...」)。形は苦手語句設定 (frmNigaSettei) にそろえる。
// メイン画面の幅を px で決めて固定する (ブラウザの窓の大きさに関係なく、その幅で描く)。検査と保存は twelljr-app views::act ("ok")

import { tw } from "../../main/logic";
import { Frame, Text, useFit, useScreen } from "../common";
import { hintColor, OkCancel, TextBox, useDraft } from "./parts";

interface WebSizeView {
  title: string;
  text: string;
}

const RANGE = "400px ～ 3840px（整数）の間で設定してください。";

export function WebSize() {
  const s = useScreen<WebSizeView>();
  const ref = useFit(s?.look.zoom);
  const v = s?.body;
  const { draft, setDraft, error, submit, refocus } = useDraft(v ? { text: v.text } : undefined);
  return (
    <div ref={ref} class="screen sub form" style={{ width: tw(4575), height: tw(2850) }}>
      {draft && (
        <>
          <Text l={285} t={240} w={4095} h={375} cls="g wrap" pt={9}>
            メイン画面の幅を決めて、ブラウザの窓の大きさに関係なくその大きさで表示します。
          </Text>
          <Frame l={240} t={720} w={4095} h={1335}>
            <Text l={360} t={360} w={3495} h={375} cls="g wrap" pt={9} c={hintColor(error)}>
              {error?.error ?? RANGE}
            </Text>
            <Text l={360} t={855} cls="g" pt={9}>
              デフォルトは 1024px です。
            </Text>
            <TextBox l={2760} t={810} w={735} h={270} value={draft.text} set={(text) => setDraft({ text })} focus refocus={refocus} />
            <Text l={3600} t={855} pt={9}>
              px
            </Text>
          </Frame>
          <OkCancel ok={[2040, 2280]} cancel={[3240, 2280]} onOk={() => submit(draft, () => ({ text: "" }))} />
        </>
      )}
    </div>
  );
}
