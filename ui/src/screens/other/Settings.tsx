// その他の設定 (移植版だけの画面。原版の配置はないので 6600×4995 twips で作った)。
// ミスで中断した記録を専用に残すか (原版にない機能) と、データの保存先、記録の引き継ぎ・バックアップ。
// 保存は twelljr-app views::act ("ok")。バックアップは "backupSave" / "backupCheck" / "backupRestore" / "backupCancel"

import { useEffect, useRef, useState } from "preact/hooks";
import { api } from "../../api";
import { box, tw } from "../../main/logic";
import { Frame, Text, useFit, useScreen } from "../common";
import { Choice, OkCancel, useDraft } from "../settings/parts";

interface SettingsView {
  title: string;
  saveMissAborts: boolean;
  dir: string;
  canOpen: boolean;
  /** Web 版 (バックアップはブラウザにダウンロードさせる) */
  web: boolean;
}

/** 選んだ ZIP を確かめた結果 (twelljr-app backup::backup_check) */
type Check =
  | { ok: true; rows: [string, number, number, number, number][]; sessions: number; curSessions: number; settings: boolean }
  | { ok?: undefined; error: string };

const NOTE = "#555";
const RED = "#ff0000";
const H = 4995;

/** ファイルの中身を data: URL (Base64) で読む */
function readDataUrl(f: File): Promise<string> {
  return new Promise((ok, ng) => {
    const r = new FileReader();
    r.onload = () => ok(String(r.result));
    r.onerror = () => ng(r.error);
    r.readAsDataURL(f);
  });
}

const count = (n: number, done: number) => `${n} 回 (完走 ${done})`;

export function Settings() {
  const s = useScreen<SettingsView>();
  const ref = useFit(s?.look.zoom);
  const v = s?.body;
  const { draft, setDraft, submit } = useDraft(v ? { saveMissAborts: v.saveMissAborts } : undefined);
  /** バックアップの知らせ (保存した場所・エラー) */
  const [status, setStatus] = useState<{ text: string; error: boolean } | null>(null);
  const [busy, setBusy] = useState(false);
  /** 戻す前の確認 */
  const [check, setCheck] = useState<Extract<Check, { ok: true }> | null>(null);
  const file = useRef<HTMLInputElement>(null);

  const save = async () => {
    setBusy(true);
    const r = await api.act<{ saved?: string; error?: string }>("backupSave");
    setBusy(false);
    if (r?.error) setStatus({ text: r.error, error: true });
    else if (r?.saved) setStatus({ text: v?.web ? `${r.saved} をダウンロードしました。` : `保存しました: ${r.saved}`, error: false });
  };

  const pick = async (f: File | undefined) => {
    if (!f) return;
    setBusy(true);
    setStatus({ text: "読み込んでいます…", error: false });
    try {
      const r = await api.act<Check>("backupCheck", { data: await readDataUrl(f) });
      if (r?.ok) {
        setStatus(null);
        setCheck(r);
      } else setStatus({ text: r?.error ?? "ファイルを読めませんでした。", error: true });
    } catch {
      setStatus({ text: "ファイルを読めませんでした。", error: true });
    }
    setBusy(false);
  };

  const cancel = () => {
    setCheck(null);
    void api.act("backupCancel");
  };

  const restore = async () => {
    setBusy(true);
    const r = await api.act<{ error?: string } | null>("backupRestore");
    setBusy(false);
    // うまくいけば画面が閉じる
    if (r?.error) {
      setCheck(null);
      setStatus({ text: r.error, error: true });
    }
  };

  return (
    <div ref={ref} class="screen sub form" style={{ width: tw(6600), height: tw(H) }}>
      {draft && v && !check && (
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
          <Frame l={240} t={2160} w={6120} h={2040} caption="記録の引き継ぎ・バックアップ" capColor="#000">
            <Text l={240} t={300} w={5640} h={660} cls="pg wrap" pt={8} c={NOTE} style={{ lineHeight: 1.3 }}>
              {v.web
                ? "記録と設定をまとめて ZIP ファイルに保存し、別のブラウザやデスクトップ版へ引き継げます。ブラウザのデータを消すと記録も消えるので、ときどき保存してください。"
                : "記録と設定をまとめて ZIP ファイルにし、「ダウンロード」フォルダに保存します。Web 版や別のパソコンへ引き継げます。"}
            </Text>
            <button class="btn" style={box(240, 1020, 2640, 375)} tabIndex={-1} disabled={busy} onClick={save}>
              バックアップを保存
            </button>
            <button class="btn" style={box(3000, 1020, 2880, 375)} tabIndex={-1} disabled={busy} onClick={() => file.current?.click()}>
              バックアップから戻す...
            </button>
            <input
              ref={file}
              type="file"
              accept=".zip,application/zip"
              style={{ display: "none" }}
              onChange={(e) => {
                const el = e.currentTarget as HTMLInputElement;
                void pick(el.files?.[0]);
                // 同じファイルをもう一度選んでも onChange が来るように
                el.value = "";
              }}
            />
            {status && (
              <Text l={240} t={1470} w={5640} h={480} cls="pg wrap sel" pt={8} c={status.error ? RED : "#000080"} style={{ lineHeight: 1.3, wordBreak: "break-all" }}>
                {status.text}
              </Text>
            )}
          </Frame>
          <OkCancel ok={[4200, 4380]} cancel={[5385, 4380]} onOk={() => submit(draft, (d) => d)} />
        </>
      )}
      {v && check && <Confirm check={check} web={v.web} busy={busy} onOk={restore} onCancel={cancel} />}
    </div>
  );
}

/** 戻す前の確認: バックアップと今の記録の数を並べる。Enter で置き換え、Esc でやめる */
function Confirm(props: { check: Extract<Check, { ok: true }>; web: boolean; busy: boolean; onOk: () => void; onCancel: () => void }) {
  const { check: c } = props;
  const keys = useRef(props);
  keys.current = props;
  useEffect(() => {
    const h = (e: KeyboardEvent) => {
      if (e.isComposing || e.repeat) return;
      if (e.key === "Enter" && !keys.current.busy) {
        e.preventDefault();
        keys.current.onOk();
      } else if (e.key === "Escape") {
        e.preventDefault();
        keys.current.onCancel();
      }
    };
    window.addEventListener("keydown", h);
    return () => window.removeEventListener("keydown", h);
  }, []);
  const row = (t: number, cells: string[], bold = false) =>
    cells.map((text, i) => (
      <Text key={`${t}-${i}`} l={[480, 2640, 4440][i]} t={t} w={[2040, 1680, 1680][i]} h={240} pt={9} cls={`pg ${i ? "right" : ""}`} style={bold ? { fontWeight: "bold" } : undefined}>
        {text}
      </Text>
    ));
  return (
    <>
      <Text l={240} t={240} w={6120} h={240} pt={9} style={{ fontWeight: "bold" }}>
        このバックアップで、今の記録と設定をすべて置き換えます。
      </Text>
      {row(660, ["", "バックアップ", "今の記録"], true)}
      {c.rows.map(([name, n, done, cn, cdone], i) => row(960 + i * 300, [name, count(n, done), count(cn, cdone)]))}
      {row(960 + c.rows.length * 300, ["起動の記録", `${c.sessions} 回`, `${c.curSessions} 回`])}
      <Text l={240} t={2580} w={6120} h={660} cls="pg wrap" pt={8} c={NOTE} style={{ lineHeight: 1.4 }}>
        {props.web
          ? "置き換える前に、今の記録を TWellJR-before-restore-(日時).zip としてダウンロードします。"
          : "置き換える前に、今の記録を「ダウンロード」フォルダに TWellJR-before-restore-(日時).zip として保存します。"}
        {c.settings ? "" : " このバックアップには設定が入っていないので、設定は最初の状態に戻ります。"}
      </Text>
      <button class="btn" style={box(3300, 4380, 1680, 375)} tabIndex={-1} disabled={props.busy} onClick={props.onOk}>
        置き換える
      </button>
      <button class="btn" style={box(5100, 4380, 1260, 375)} tabIndex={-1} disabled={props.busy} onClick={props.onCancel}>
        やめる
      </button>
    </>
  );
}
