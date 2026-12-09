// その他の設定 (移植版だけの画面。原版の配置はないので 6600×2835 twips で作った)。
// ミスで中断した記録を専用に残すか (原版にない機能) と、データの保存先。保存は twelljr-app views::act ("ok")

import { api } from "../../api";
import { box, tw } from "../../main/logic";
import { Frame, Text, useFit, useScreen } from "../common";
import { Choice, OkCancel, useDraft } from "../settings/parts";

interface SettingsView {
  title: string;
  saveMissAborts: boolean;
  dir: string;
  canOpen: boolean;
}

const NOTE = "#555";

export function Settings() {
  const s = useScreen<SettingsView>();
  const ref = useFit(s?.look.zoom);
  const v = s?.body;
  const { draft, setDraft, submit } = useDraft(v ? { saveMissAborts: v.saveMissAborts } : undefined);
  return (
    <div ref={ref} class="screen sub form" style={{ width: tw(6600), height: tw(2835) }}>
      {draft && v && (
        <>
          <Frame l={240} t={120} w={6120} h={1020} caption="記録" capColor="#000">
            <Choice l={240} t={300} w={5640} h={240} type="checkbox" checked={draft.saveMissAborts} onChange={(on) => setDraft({ saveMissAborts: on })}>
              ミスで中断した記録を専用に残す
            </Choice>
            <Text l={540} t={600} w={5400} h={360} cls="pg wrap" pt={8} c={NOTE} style={{ lineHeight: 1.3 }}>
              原版にない機能です。ミス制限で中断した回を records_*.json の miss_aborts に残します。練習回数や苦手語句には数えません。
            </Text>
          </Frame>
          <Frame l={240} t={1260} w={6120} h={780} caption="データの保存先" capColor="#000">
            <Text l={240} t={300} w={v.canOpen ? 4200 : 5640} h={420} cls="pg wrap sel" pt={9} style={{ lineHeight: 1.3, wordBreak: "break-all" }}>
              {v.dir}
            </Text>
            {v.canOpen && (
              <button class="btn" style={box(4560, 300, 1320, 375)} tabIndex={-1} onClick={() => api.act("openDir")}>
                フォルダを開く
              </button>
            )}
          </Frame>
          <OkCancel ok={[4200, 2220]} cancel={[5385, 2220]} onOk={() => submit(draft, (d) => d)} />
        </>
      )}
    </div>
  );
}
