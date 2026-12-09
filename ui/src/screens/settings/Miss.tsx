// ミス制限設定 (frmMiss: クライアント 4545×2625 twips)。配置は原版の forms.txt のまま。
// ミスできる回数の上限 (0〜99) と、ミスしたときに BackSpace を使うか。検査と保存は twelljr-app views::act ("ok")

import { tw } from "../../main/logic";
import { Frame, Text, useFit, useScreen } from "../common";
import { Choice, hintColor, OkCancel, TextBox, useDraft } from "./parts";

interface MissView {
  title: string;
  limit: string;
  backspace: boolean;
}

const RANGE = "0回 ～ 99回の間で設定してください。";

export function Miss() {
  const s = useScreen<MissView>();
  const ref = useFit(s?.look.zoom);
  const v = s?.body;
  const { draft, setDraft, error, submit, refocus } = useDraft(v ? { limit: v.limit, backspace: v.backspace } : undefined);
  return (
    <div ref={ref} class="screen sub form" style={{ width: tw(4545), height: tw(2625) }}>
      {draft && (
        <>
          <Frame l={240} t={240} w={4095} h={1215} caption="ミスできる回数の上限を設定します。" capColor="#000">
            <Text l={360} t={360} cls="g" pt={9} c={hintColor(error)}>
              {error?.error ?? RANGE}
            </Text>
            <Text l={360} t={750} cls="g" pt={9}>
              デフォルトは 99回です。
            </Text>
            <TextBox l={2760} t={690} w={735} h={270} value={draft.limit} set={(limit) => setDraft({ ...draft, limit })} focus refocus={refocus} />
            <Text l={3600} t={750} pt={9}>
              回
            </Text>
          </Frame>
          <Choice l={240} t={1650} w={3735} h={255} type="checkbox" cls="g" checked={draft.backspace} onChange={(backspace) => setDraft({ ...draft, backspace })}>
            ミスした時 [BackSpace] を使用します。
          </Choice>
          <OkCancel ok={[2040, 2040]} cancel={[3240, 2040]} onOk={() => submit(draft, (d) => ({ ...d, limit: "" }))} />
        </>
      )}
    </div>
  );
}
