// 経過タイム等表示設定 (frmKeikaTime: クライアント 3600×3390 twips)。配置は原版の forms.txt のまま。
// 計測中の経過タイム・経過ラップタイム・経過ミス回数を「表示する / 表示しない」。保存は twelljr-app views::act ("ok")

import { tw } from "../../main/logic";
import { Frame, useFit, useScreen } from "../common";
import { Choice, OkCancel, useDraft } from "./parts";

interface KeikaView {
  title: string;
  show: [boolean, boolean, boolean];
}

const FRAMES = ["経過タイム", "経過ラップタイム", "経過ミス回数"];

export function Keika() {
  const s = useScreen<KeikaView>();
  const ref = useFit(s?.look.zoom);
  const v = s?.body;
  const { draft, setDraft, submit } = useDraft(v ? { show: v.show } : undefined);
  const set = (k: number, on: boolean) => {
    if (!draft) return;
    const show = [...draft.show] as [boolean, boolean, boolean];
    show[k] = on;
    setDraft({ show });
  };
  return (
    <div ref={ref} class="screen sub form" style={{ width: tw(3600), height: tw(3390) }}>
      {draft && (
        <>
          {FRAMES.map((cap, k) => (
            <Frame l={240} t={240 + 840 * k} w={3105} h={660} caption={cap} capColor="#000">
              <Choice l={240} t={300} w={1200} h={180} type="radio" checked={draft.show[k]} onChange={() => set(k, true)}>
                表示する
              </Choice>
              <Choice l={1680} t={300} w={1200} h={180} type="radio" checked={!draft.show[k]} onChange={() => set(k, false)}>
                表示しない
              </Choice>
            </Frame>
          ))}
          <OkCancel ok={[1080, 2790]} cancel={[2280, 2790]} onOk={() => submit(draft, (d) => d)} />
        </>
      )}
    </div>
  );
}
