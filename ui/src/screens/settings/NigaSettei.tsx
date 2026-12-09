// 苦手語句設定 (frmNigaSettei: クライアント 4575×2850 twips)。配置は原版の forms.txt のまま。
// １位の記録の秒/打に対して、何秒遅い語句を苦手語句とするか (0.01〜0.50 秒、既定 0.15 秒)。
// 検査は twelljr-core の nigate::validate、保存は twelljr-app views::act ("ok")

import { tw } from "../../main/logic";
import { Frame, Text, useFit, useScreen } from "../common";
import { hintColor, OkCancel, TextBox, useDraft } from "./parts";

interface NigaSetteiView {
  title: string;
  text: string;
}

const RANGE = "0.01秒 ～ 0.50秒（小数点第２位まで）の間で設定してください。";

export function NigaSettei() {
  const s = useScreen<NigaSetteiView>();
  const ref = useFit(s?.look.zoom);
  const v = s?.body;
  const { draft, setDraft, error, submit, refocus } = useDraft(v ? { text: v.text } : undefined);
  return (
    <div ref={ref} class="screen sub form" style={{ width: tw(4575), height: tw(2850) }}>
      {draft && (
        <>
          <Text l={285} t={240} w={4095} h={375} cls="g wrap" pt={9}>
            １位の記録の秒/打に対して、何秒遅い語句を苦手語句とするかを設定します。
          </Text>
          <Frame l={240} t={720} w={4095} h={1335}>
            <Text l={360} t={360} w={3495} h={375} cls="g wrap" pt={9} c={hintColor(error)}>
              {error?.error ?? RANGE}
            </Text>
            <Text l={360} t={855} cls="g" pt={9}>
              デフォルトは 0.15秒です。
            </Text>
            <TextBox l={2760} t={810} w={735} h={270} value={draft.text} set={(text) => setDraft({ text })} focus refocus={refocus} />
            <Text l={3600} t={855} pt={9}>
              秒
            </Text>
          </Frame>
          <OkCancel ok={[2040, 2280]} cancel={[3240, 2280]} onOk={() => submit(draft, () => ({ text: "" }))} />
        </>
      )}
    </div>
  );
}
