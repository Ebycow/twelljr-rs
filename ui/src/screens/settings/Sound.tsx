// 音の設定 (移植版だけの画面。原版の配置はないので 6600×4875 twips で作った)。
// ミスの音・タイプ音・ラップの音ごとに、音の種類と、音高・音量 (5 段階) を選ぶ。
// 選び直すたびに "play" でその音を一度鳴らし (保存はしない)、OK ("ok") で保存する。twelljr-app views::act

import { api } from "../../api";
import { box, tw } from "../../main/logic";
import { Frame, Text, useFit, useScreen } from "../common";
import { Choice, OkCancel, useDraft } from "./parts";

type Which = "miss" | "type" | "lap";

/** 一つの音の設定。sound は音の id ("off" は鳴らさない)、pitch・volume は Level::id */
interface One {
  sound: string;
  pitch: string;
  volume: string;
}

interface SoundView {
  title: string;
  miss: One;
  type: One;
  lap: One;
  /** 選べる音 [id, 表示] */
  sounds: Record<Which, [string, string][]>;
  /** 音高・音量を変えられない音 (OS の警告音) */
  fixed: string[];
}

type Draft = Record<Which, One>;

const ROWS: [Which, string][] = [
  ["miss", "ミスの音"],
  ["type", "タイプ音"],
  ["lap", "ラップの音"],
];

/** 5 段階 (低い順)。sound.rs の Level::id */
const LEVELS = ["very_low", "low", "normal", "high", "very_high"];

const H = 4875;
const FRAME_H = 1290;
const NOTE = "#555";

/** 音高・音量の 1 行: 見出し・両端の言葉・1〜5 のボタン */
function LevelRow(props: { t: number; caption: string; low: string; high: string; value: string; disabled: boolean; set: (v: string) => void }) {
  return (
    <>
      <Text l={240} t={props.t + 15} pt={9} c={props.disabled ? NOTE : undefined}>
        {props.caption}
      </Text>
      <Text l={1200} t={props.t + 15} w={600} pt={9} c={NOTE}>
        {props.low}
      </Text>
      {LEVELS.map((id, i) => (
        <Choice l={1920 + 560 * i} t={props.t} w={480} h={210} type="radio" checked={props.value === id} disabled={props.disabled} onChange={() => props.set(id)}>
          {i + 1}
        </Choice>
      ))}
      <Text l={4780} t={props.t + 15} pt={9} c={NOTE}>
        {props.high}
      </Text>
    </>
  );
}

export function Sound() {
  const s = useScreen<SoundView>();
  const ref = useFit(s?.look.zoom);
  const v = s?.body;
  const { draft, setDraft, submit } = useDraft<Draft>(v ? { miss: v.miss, type: v.type, lap: v.lap } : undefined);
  /** その音を (保存せずに) 一度鳴らす */
  const play = (which: Which, one: One) => {
    if (one.sound !== "off") void api.act("play", { which, ...one });
  };
  const set = (which: Which, patch: Partial<One>) => {
    if (!draft) return;
    const one = { ...draft[which], ...patch };
    setDraft({ ...draft, [which]: one });
    play(which, one);
  };
  return (
    <div ref={ref} class="screen sub form" style={{ width: tw(6600), height: tw(H) }}>
      {draft && v && (
        <>
          {ROWS.map(([which, caption], k) => {
            const one = draft[which];
            const off = one.sound === "off";
            const fixed = off || v.fixed.includes(one.sound);
            return (
              <Frame l={240} t={120 + (FRAME_H + 120) * k} w={6120} h={FRAME_H} caption={caption} capColor="#000">
                <Text l={240} t={345} pt={9}>
                  音の種類
                </Text>
                <select
                  class="pg dd"
                  style={box(1200, 270, 3000, 330)}
                  tabIndex={-1}
                  value={one.sound}
                  onChange={(e) => set(which, { sound: (e.currentTarget as HTMLSelectElement).value })}
                >
                  {v.sounds[which].map(([id, label]) => (
                    <option value={id}>{label}</option>
                  ))}
                </select>
                <button class="btn" style={box(4800, 255, 1080, 375)} tabIndex={-1} disabled={off} onClick={() => play(which, one)}>
                  鳴らす
                </button>
                <LevelRow t={720} caption="音高" low="低い" high="高い" value={one.pitch} disabled={fixed} set={(pitch) => set(which, { pitch })} />
                <LevelRow t={1000} caption="音量" low="小さい" high="大きい" value={one.volume} disabled={fixed} set={(volume) => set(which, { volume })} />
              </Frame>
            );
          })}
          <Text l={240} t={4440} w={3800} h={300} cls="pg wrap" pt={8} c={NOTE}>
            {v.fixed.length ? "3 が元の音です。OSの警告音は音高・音量を変えられません。" : "3 が元の音です。"}
          </Text>
          <OkCancel ok={[4200, 4380]} cancel={[5385, 4380]} onOk={() => submit(draft, (d) => d)} />
        </>
      )}
    </div>
  );
}
