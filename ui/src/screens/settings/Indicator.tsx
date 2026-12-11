// 目標インジケーター設定 (frmIndicator: クライアント 4575×4665 twips)。配置は原版の forms.txt のまま。
// インジケーターの 1 ブロックが目標との差何秒か (0.1〜2.0 秒、小数第 1 位まで)。検査と保存は twelljr-app views::act ("ok")

import { box, tw } from "../../main/logic";
import { Frame, Text, useFit, useScreen } from "../common";
import { hintColor, OkCancel, TextBox, useDraft } from "./parts";

interface IndicatorView {
  title: string;
  ahead: string;
  behind: string;
}

const RANGE = "0.1秒 ～ 2.0秒（小数点第１位まで）の間で設定してください。";
const BLUE = "var(--ahead)";
const YELLOW = "var(--behind)";
const RED = "var(--red)";

export function Indicator() {
  const s = useScreen<IndicatorView>();
  const ref = useFit(s?.look.zoom);
  const v = s?.body;
  const { draft, setDraft, error, submit, refocus } = useDraft(v ? { ahead: v.ahead, behind: v.behind } : undefined);
  return (
    <div ref={ref} class="screen sub form" style={{ width: tw(4575), height: tw(4665) }}>
      {draft && (
        <>
          <Text l={285} t={240} w={4005} h={540} cls="g wrap" pt={9}>
            目標インジケーターによって、目標スピードと現在のスピードとの差をリアルタイムで確認することができます。
          </Text>
          <Text l={285} t={840} w={4005} h={375} cls="g wrap" pt={9}>
            インジケーターの１ブロックが、目標との差何秒に相当するかを設定します。
          </Text>
          <Frame l={240} t={1320} w={4095} h={2535}>
            <Text l={360} t={360} w={3495} h={375} cls="g wrap" pt={9} c={hintColor(error)}>
              {error?.error ?? RANGE}
            </Text>
            <Text l={360} t={960} cls="g" pt={9}>
              目標を上回っている場合
            </Text>
            <TextBox l={2700} t={915} w={735} h={270} value={draft.ahead} set={(ahead) => setDraft({ ...draft, ahead })} focus={error?.field !== 1} refocus={refocus} />
            <Text l={3600} t={960} pt={9}>
              秒
            </Text>
            {/* Shape1: 先行は青 4 マス、遅れは黄 2 マス + 赤 2 マス (見本) */}
            {[BLUE, BLUE, BLUE, BLUE].map((c, i) => (
              <div class="ind-sample" style={{ ...box(360 + 150 * i, 1290, 135, 135), background: c }} />
            ))}
            <Text l={1920} t={1290} cls="g" pt={9}>
              （デフォルトは 0.5秒）
            </Text>
            <Text l={360} t={1740} cls="g" pt={9}>
              目標を下回っている場合
            </Text>
            <TextBox l={2700} t={1695} w={735} h={270} value={draft.behind} set={(behind) => setDraft({ ...draft, behind })} focus={error?.field === 1} refocus={refocus} />
            <Text l={3600} t={1740} pt={9}>
              秒
            </Text>
            {[YELLOW, YELLOW, RED, RED].map((c, i) => (
              <div class="ind-sample" style={{ ...box(360 + 150 * i, 2070, 135, 135), background: c }} />
            ))}
            <Text l={1920} t={2070} cls="g" pt={9}>
              （デフォルトは 1.0秒）
            </Text>
          </Frame>
          <OkCancel ok={[2040, 4080]} cancel={[3240, 4080]} onOk={() => submit(draft, (d, f) => (f === 0 ? { ...d, ahead: "" } : { ...d, behind: "" }))} />
        </>
      )}
    </div>
  );
}
