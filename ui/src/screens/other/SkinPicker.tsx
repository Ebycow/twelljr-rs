// スキンの設定 (移植版だけの画面。原版の配置はないので 9840×6300 twips で作った)。
// 部品の形・画面の配色・Web 版のページの背景 (自分で選んだ画像も) を選ぶ。選んだらすぐ変わる (twelljr-app views::act "set")

import type { JSX } from "preact";
import { useEffect, useMemo, useRef, useState } from "preact/hooks";
import { api } from "../../api";
import { useLookVersion } from "../../look";
import { tw } from "../../main/logic";
import { BACKDROP_GROUPS, BACKDROPS, findBackdrop, IMAGE_GROUP, IMAGE_ID, type Backdrop } from "../../skins/backdrops";
import { ensurePageImage, pageImageUrl, removePageImage, savePageImage } from "../../skins/pageImage";
import { customId, customPalette, findPalette, GROUPS, PALETTES, swatch, type Palette } from "../../skins/palettes";
import { closeWindow, useFit, useScreen } from "../common";
import "./skin-picker.css";

interface SkinView {
  title: string;
  /** Web 版か (ページの背景を選べる) */
  web: boolean;
  /** [id, メニューの表示] */
  skins: [string, string][];
}

const MINE = "自分で選ぶ";
const ALL = "すべて";

const set = (v: { skin?: string; palette?: string; pageBg?: string }) => api.act("set", v);
const pick = <T,>(xs: T[]) => xs[Math.floor(Math.random() * xs.length)];

export function SkinPicker() {
  const s = useScreen<SkinView>();
  const ref = useFit(s?.look.zoom);
  const v = s?.body;
  const look = s?.look;
  const [tab, setTab] = useState<"palette" | "page">("palette");
  const cur = look ? findPalette(look.palette, look.skin) : null;
  const [group, setGroup] = useState<string | null>(null);
  const [bgGroup, setBgGroup] = useState<string | null>(null);

  useEffect(() => {
    const h = (e: KeyboardEvent) => {
      if (e.key === "Escape") closeWindow();
    };
    window.addEventListener("keydown", h);
    return () => window.removeEventListener("keydown", h);
  }, []);

  if (!v || !look || !cur) return <div ref={ref} class="screen sub skin-picker" style={{ width: tw(9840), height: tw(6300) }} />;

  const shownGroup = group ?? (customPalette(look.palette) ? MINE : cur.group);
  const curBg = findBackdrop(look.pageBg);
  const shownBg = bgGroup ?? (curBg ? curBg.group || MINE : "単色");
  const skinId = look.skin.toLowerCase();

  const random = () => {
    if (tab === "palette") set({ palette: pick(PALETTES.filter((p) => p.id !== cur.id)).id });
    else set({ pageBg: pick(BACKDROPS.filter((b) => b.id !== look.pageBg)).id });
  };

  return (
    <div ref={ref} class="screen sub skin-picker" style={{ width: tw(9840), height: tw(6300) }}>
      <div class="sp-head">
        <span class="sp-cap">形</span>
        {v.skins.map(([id, label]) => (
          <button class={`btn sp-shape ${id === skinId ? "default" : ""}`} tabIndex={-1} onClick={() => set({ skin: id })}>
            {label.replace(/\(.\)$/, "")}
          </button>
        ))}
        <span class="sp-fill" />
        <button class="btn sp-small" tabIndex={-1} onClick={random} title="一覧から選び直す">
          おまかせ
        </button>
      </div>

      {v.web && (
        <div class="sp-tabs">
          <button class={`sp-tab ${tab === "palette" ? "on" : ""}`} tabIndex={-1} onClick={() => setTab("palette")}>
            画面の配色
          </button>
          <button class={`sp-tab ${tab === "page" ? "on" : ""}`} tabIndex={-1} onClick={() => setTab("page")}>
            画面の外の背景
          </button>
        </div>
      )}

      <div class="sp-main">
        {tab === "palette" ? (
          <>
            <Groups list={[...GROUPS, MINE]} cur={shownGroup} onPick={setGroup} />
            {shownGroup === MINE ? (
              <div class="sp-list">
                <CustomPalette now={cur} onApply={(face, accent) => set({ palette: customId(face, accent) })} />
              </div>
            ) : (
              <Paged
                id={`palette:${shownGroup}`}
                items={PALETTES.filter((p) => p.group === shownGroup).map((p) => ({ on: p.id === cur.id, el: <PaletteCard p={p} on={p.id === cur.id} onPick={() => set({ palette: p.id })} /> }))}
              />
            )}
          </>
        ) : (
          <>
            <Groups list={[...BACKDROP_GROUPS, MINE, IMAGE_GROUP, ALL]} cur={shownBg} onPick={setBgGroup} />
            {shownBg === MINE ? (
              <div class="sp-list">
                <CustomBackdrop now={look.pageBg} onApply={(id) => set({ pageBg: id })} />
              </div>
            ) : shownBg === IMAGE_GROUP ? (
              <div class="sp-list">
                <ImageBackdrop on={look.pageBg === IMAGE_ID} onApply={(id) => set({ pageBg: id })} />
              </div>
            ) : (
              <Paged
                id={`page:${shownBg}`}
                items={[
                  { on: look.pageBg === "", el: <BackdropCard b={null} on={look.pageBg === ""} onPick={() => set({ pageBg: "" })} /> },
                  ...BACKDROPS.filter((b) => shownBg === ALL || b.group === shownBg).map((b) => ({
                    on: b.id === look.pageBg,
                    el: <BackdropCard b={b} on={b.id === look.pageBg} onPick={() => set({ pageBg: b.id })} />,
                  })),
                ]}
              />
            )}
          </>
        )}
        <Preview />
      </div>

      <div class="sp-foot">
        <span class="sp-now">
          配色「{cur.name}」{v.web && <>　背景「{curBg ? curBg.name : "配色に合わせる"}」</>}
        </span>
        <span class="sp-fill" />
        <span class="sp-hint">選ぶとすぐに変わります</span>
        <button class="btn sp-close" tabIndex={-1} onClick={() => closeWindow()}>
          閉じる
        </button>
      </div>
    </div>
  );
}

/** 1 ページに並べる見本の数 (4 列 × 3 行) */
const PER = 12;

/**
 * 見本の一覧。スクロールさせずにページで送る: Web 版は画面を transform で拡大しているので、中にスクロールする欄があると
 * ブラウザが画面を拡大前の大きさで別の層に描いてから引き伸ばし、文字がぼやける。
 * 開いたときは選んでいるもののあるページを出す。ホイールでも送れる
 */
function Paged(props: { id: string; items: { on: boolean; el: JSX.Element }[] }) {
  const [pages, setPages] = useState<Record<string, number>>({});
  const [wheelAt, setWheelAt] = useState(0);
  const n = Math.max(1, Math.ceil(props.items.length / PER));
  const sel = props.items.findIndex((i) => i.on);
  const page = Math.min(pages[props.id] ?? (sel >= 0 ? Math.floor(sel / PER) : 0), n - 1);
  const go = (d: number) => setPages({ ...pages, [props.id]: (page + d + n) % n });
  const wheel = (e: WheelEvent) => {
    if (n < 2 || Math.abs(e.deltaY) < 20 || e.timeStamp - wheelAt < 350) return;
    setWheelAt(e.timeStamp);
    go(e.deltaY > 0 ? 1 : -1);
  };
  return (
    <div class="sp-list" onWheel={wheel}>
      <div class="sp-grid">{props.items.slice(page * PER, page * PER + PER).map((i) => i.el)}</div>
      {n > 1 && (
        <div class="sp-pager">
          <button class="btn sp-page" tabIndex={-1} onClick={() => go(-1)} title="前のページ">
            ◀
          </button>
          <span>
            {page + 1} / {n}
          </span>
          <button class="btn sp-page" tabIndex={-1} onClick={() => go(1)} title="次のページ">
            ▶
          </button>
        </div>
      )}
    </div>
  );
}

function Groups(props: { list: readonly string[]; cur: string; onPick: (g: string) => void }) {
  return (
    <div class="sp-groups">
      {props.list.map((g) => (
        <button class={`sp-group ${g === props.cur ? "on" : ""}`} tabIndex={-1} onClick={() => props.onPick(g)}>
          {g}
        </button>
      ))}
    </div>
  );
}

/** 配色の見本: 地の色の上に欄 (文字と差し色) */
function PaletteCard(props: { p: Palette; on: boolean; onPick: () => void }) {
  const [face, paper, accent, ink] = useMemo(() => swatch(props.p), [props.p]);
  return (
    <button class={`sp-card ${props.on ? "on" : ""}`} tabIndex={-1} onClick={props.onPick} title={props.p.name}>
      <span class="sp-sw" style={{ background: face }}>
        <span class="sp-sw-paper" style={{ background: paper, color: ink }}>
          あa
        </span>
        <span class="sp-sw-accent" style={{ background: accent }} />
      </span>
      <span class="sp-name">{props.p.name}</span>
    </button>
  );
}

/** 背景の見本。b = null は「配色に合わせる」 */
function BackdropCard(props: { b: Backdrop | null; on: boolean; onPick: () => void }) {
  const b = props.b;
  const style = b ? { background: b.bg, backgroundSize: b.size } : { background: "var(--page)" };
  return (
    <button class={`sp-card ${props.on ? "on" : ""}`} tabIndex={-1} onClick={props.onPick} title={b?.name ?? "配色に合わせる"}>
      <span class="sp-sw" style={style}>
        <span class="sp-sw-win" />
      </span>
      <span class="sp-name">{b?.name ?? "配色に合わせる"}</span>
    </button>
  );
}

/** 自分で選ぶ配色: 地の色と差し色 */
function CustomPalette(props: { now: Palette; onApply: (face: string, accent: string) => void }) {
  const [face, setFace] = useState(props.now.face);
  const [accent, setAccent] = useState(props.now.accent);
  const p = customPalette(customId(face, accent));
  return (
    <div class="sp-custom">
      <label>
        <input type="color" value={face} onInput={(e) => setFace(e.currentTarget.value)} />
        画面の地の色
      </label>
      <label>
        <input type="color" value={accent} onInput={(e) => setAccent(e.currentTarget.value)} />
        差し色 (選んだ行・既定のボタン)
      </label>
      <div class="sp-custom-row">
        {p && <PaletteCard p={p} on={false} onPick={() => props.onApply(face, accent)} />}
        <button class="btn default sp-small" tabIndex={-1} onClick={() => props.onApply(face, accent)}>
          この色にする
        </button>
      </div>
      <p class="sp-note">文字の色・枠・欄の色は地の色の明るさから決まります。暗い色を選ぶと暗い画面になります。</p>
    </div>
  );
}

/** 自分で選ぶ背景: 単色か、2 色のグラデーション */
function CustomBackdrop(props: { now: string; onApply: (id: string) => void }) {
  const [a0, b0] = /^#/.test(props.now) ? props.now.split(":") : ["#6c8ebf", undefined];
  const [a, setA] = useState(a0);
  const [b, setB] = useState(b0 ?? "#f7b6cf");
  const [two, setTwo] = useState(b0 != null);
  const id = two ? `${a}:${b}` : a;
  return (
    <div class="sp-custom">
      <label>
        <input type="color" value={a} onInput={(e) => setA(e.currentTarget.value)} />
        背景の色
      </label>
      <label>
        <input type="checkbox" checked={two} onChange={(e) => setTwo(e.currentTarget.checked)} />
        グラデーションにする
        <input type="color" value={b} disabled={!two} onInput={(e) => setB(e.currentTarget.value)} />
      </label>
      <div class="sp-custom-row">
        <BackdropCard b={findBackdrop(id)} on={false} onPick={() => props.onApply(id)} />
        <button class="btn default sp-small" tabIndex={-1} onClick={() => props.onApply(id)}>
          この背景にする
        </button>
      </div>
    </div>
  );
}

/** 自分で選んだ画像の背景: ファイル選択で画像を選ぶと、置いてすぐ背景にする。消すと背景は「配色に合わせる」に戻す */
function ImageBackdrop(props: { on: boolean; onApply: (id: string) => void }) {
  useLookVersion(); // 画像が読めたら描き直す
  const input = useRef<HTMLInputElement>(null);
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState("");
  useEffect(() => void ensurePageImage(), []);
  const has = pageImageUrl() != null;
  const choose = async (e: { currentTarget: HTMLInputElement }) => {
    const el = e.currentTarget;
    const f = el.files?.[0];
    el.value = ""; // 同じファイルを選び直しても変わるように
    if (!f) return;
    setBusy(true);
    setErr("");
    try {
      await savePageImage(f);
      props.onApply(IMAGE_ID);
    } catch {
      setErr("この画像は読み込めませんでした。PNG・JPEG・WebP などの画像を選んでください。");
    } finally {
      setBusy(false);
    }
  };
  const remove = async () => {
    if (!confirm("選んだ画像を削除しますか？")) return;
    setBusy(true);
    setErr("");
    try {
      await removePageImage();
      if (props.on) props.onApply("");
    } catch {
      setErr("画像を削除できませんでした。");
    } finally {
      setBusy(false);
    }
  };
  return (
    <div class="sp-custom">
      <input ref={input} type="file" accept="image/*" hidden onChange={choose} />
      <div class="sp-custom-row">
        {has && <BackdropCard b={findBackdrop(IMAGE_ID)} on={props.on} onPick={() => props.onApply(IMAGE_ID)} />}
        <div class="sp-img-btns">
          <button class="btn default sp-small" tabIndex={-1} disabled={busy} onClick={() => input.current?.click()}>
            {busy ? "読み込み中…" : has ? "別の画像を選ぶ…" : "画像を選ぶ…"}
          </button>
          {has && !props.on && (
            <button class="btn sp-small" tabIndex={-1} onClick={() => props.onApply(IMAGE_ID)}>
              この画像にする
            </button>
          )}
          {has && (
            <button class="btn sp-small" tabIndex={-1} disabled={busy} onClick={remove}>
              画像を削除
            </button>
          )}
        </div>
      </div>
      {err && <p class="sp-note sp-err">{err}</p>}
      <p class="sp-note">画像はページいっぱいに広げて表示します。選んだ画像はこのブラウザの中にだけ保存され、どこにも送られません。大きな画像は縮めて保存します。</p>
    </div>
  );
}

/** 今の形と配色で描いた部品の見本 */
function Preview() {
  return (
    <div class="sp-preview">
      <div class="sp-pv-cap navy">見本</div>
      <div class="kana-card sp-pv-kana">
        <span class="pg kana">
          <span class="k-typed">たいぷ</span>
          <span class="k-miss">う</span>
          <span class="k-ink">ぇる</span>
          <span class="k-blue">国語</span>
        </span>
      </div>
      <div class="sp-pv-row">
        <div class="sunken white sp-pv-num">
          <span class="pg right num">12.345</span>
        </div>
        <span class="pg s9 label-dim">秒</span>
      </div>
      <div class="sp-pv-row">
        {["ahead", "ahead", "", "behind", "late"].map((k) => (
          <span class={`sp-pv-ind ${k}`} />
        ))}
      </div>
      <div class="sp-pv-row">
        <button class="btn sp-pv-btn" tabIndex={-1}>
          キャンセル
        </button>
        <button class="btn default sp-pv-btn" tabIndex={-1}>
          OK
        </button>
      </div>
      <div class="sp-pv-list">
        <div class="lb-row-pv">基本常用語</div>
        <div class="lb-row-pv sel">カタカナ語</div>
        <div class="lb-row-pv">慣用句・ことわざ</div>
      </div>
      <div class="pg s9 sp-pv-text">
        <span class="red">ミス 2</span>　<span class="blue">ラップ</span>　<span class="maroon">苦手</span>
      </div>
    </div>
  );
}
