// Web 版のバックエンド: crates/twelljr-web (WebAssembly) を呼び、記録を IndexedDB に置き、画面を URL (#/detail など) で切り替える。
// コマンドの名前・引数・戻り値はデスクトップ版 (src-tauri/src/main.rs) と同じにして、画面のコードは同じものを使う

import init, * as w from "twelljr-wasm";
import type { Item } from "./Menu";

const MAIN = "main";
const P = JSON.parse;

// ---- 知らせ ----

type Listener = (payload: never) => void;
const listeners = new Map<string, Set<Listener>>();

export function on<T>(event: string, f: (payload: T) => void): () => void {
  let s = listeners.get(event);
  if (!s) listeners.set(event, (s = new Set()));
  s.add(f as Listener);
  return () => s.delete(f as Listener);
}

function emit(event: string, payload: unknown) {
  for (const f of listeners.get(event) ?? []) f(payload as never);
}

// ---- 保存 (IndexedDB) ----
// キーは vfs のパス ("/TWellJR/records_kihon.json" など)、値はファイルの中身 (Uint8Array)

const STORE = "files";
let db: IDBDatabase | null = null;

function req<T>(r: IDBRequest<T>): Promise<T> {
  return new Promise((ok, ng) => {
    r.onsuccess = () => ok(r.result);
    r.onerror = () => ng(r.error);
  });
}

async function openDb(): Promise<IDBDatabase> {
  const r = indexedDB.open("twelljr", 1);
  r.onupgradeneeded = () => r.result.createObjectStore(STORE);
  return req(r);
}

async function loadFiles(d: IDBDatabase): Promise<[string, Uint8Array][]> {
  const s = d.transaction(STORE).objectStore(STORE);
  const [keys, values] = await Promise.all([req(s.getAllKeys()), req(s.getAll())]);
  return keys.map((k, i) => [String(k), values[i] as Uint8Array]);
}

/** 書いたファイルを IndexedDB に書き戻す */
function flush(): [string, Uint8Array | null][] {
  const dirty = w.take_dirty();
  if (dirty.length && db) store(db, dirty);
  return dirty;
}

function store(d: IDBDatabase, files: [string, Uint8Array | null][]) {
  const s = d.transaction(STORE, "readwrite").objectStore(STORE);
  for (const [path, bytes] of files) {
    if (bytes) s.put(bytes, path);
    else s.delete(path);
  }
}

// ページを閉じるときの書き込み (起動ログ・セッション) は IndexedDB が終わる前にページが消えることがあるので、
// localStorage にも同期で書いておき、次に開いたときに取り込む。ファイルはどれも UTF-8 の文字列
const PENDING = "twelljr-pending";

function savePending(files: [string, Uint8Array | null][]) {
  if (!files.length) return;
  const dec = new TextDecoder();
  try {
    localStorage.setItem(PENDING, JSON.stringify(files.map(([p, b]) => [p, b ? dec.decode(b) : null])));
  } catch {
    // 入りきらないときは IndexedDB だけ
  }
}

function takePending(): [string, Uint8Array | null][] {
  try {
    const s = localStorage.getItem(PENDING);
    localStorage.removeItem(PENDING);
    const enc = new TextEncoder();
    return s ? (JSON.parse(s) as [string, string | null][]).map(([p, t]) => [p, t == null ? null : enc.encode(t)]) : [];
  } catch {
    return [];
  }
}

// ---- 画面の切り替え ----

let label = MAIN;
const routeOf = () => /^#\/([a-z0-9_]+)$/.exec(location.hash)?.[1] ?? MAIN;

export const currentLabel = () => label;

function setLabel(next: string) {
  const prev = label;
  if (prev === next) return;
  label = next;
  lastScreen = "";
  if (prev !== MAIN) emit("view", P(w.window_closed(prev)));
  if (next !== MAIN) w.window_opened(next);
  after();
  emit("label", next);
}

/** 別の画面を開く (ブラウザの履歴に積むので、「戻る」でメイン画面に戻る) */
function open(l: string) {
  if (label !== l) location.hash = `#/${l}`;
}

/** 別の画面 from を閉じて to を開く。履歴は積まないので、「戻る」でメイン画面に戻る */
function replace(from: string, to: string) {
  if (label === from) location.replace(`#/${to}`);
  else open(to);
}

/** 今の画面を閉じて、ひとつ前の画面に戻る */
export function closeScreen(l?: string) {
  if (label !== MAIN && (l == null || l === label)) history.back();
}

// ---- 状態が変わったあと ----

let lastScreen = "";
let lastMenu = "";
let screenTitle = "";

/** デスクトップ版の sync と同じ: 窓を開く・閉じる、メニューバー・別の画面・タイトルを合わせる。書いたファイルを保存する */
function after() {
  for (const e of P(w.take_effects()) as Record<string, string | boolean | string[]>[]) {
    if (typeof e.open === "string") open(e.open);
    else if (Array.isArray(e.replace)) replace(e.replace[0], e.replace[1]);
    else if (typeof e.close === "string") closeScreen(e.close);
    else if (e.contextMenu) emit("context-menu", { at: null, items: P(w.context_menu()) });
    else if (e.quit) emit("quit", null);
  }
  flush();
  if (label !== MAIN) {
    const s = w.screen_view(label);
    if (s !== lastScreen) {
      lastScreen = s;
      const v = P(s);
      screenTitle = v?.body?.title ?? "";
      if (v) emit("screen", v);
    }
  }
  const m = w.menu_bar();
  if (m !== lastMenu) {
    lastMenu = m;
    emit("menu", P(m));
  }
  document.title = label === MAIN ? w.title() : screenTitle || w.window_title(label);
}

const done = <T>(v: T): T => {
  after();
  return v;
};

/** 別の画面から状態を変えたとき: メイン画面にも新しい中身を送る */
const emitView = (json: string): null => {
  const v = P(json);
  after();
  emit("view", v);
  return null;
};

export const menuBar = (): Item[] => P(lastMenu || "[]");

/** メニューの項目を選んだ */
export function runMenu(id: string) {
  emitView(w.menu(id));
}

/** 外部リプレイ (Dtld*.log) のドロップ */
export async function dropFiles(files: File[]) {
  const list: [string, Uint8Array, number][] = await Promise.all(files.map(async (f) => [f.name, new Uint8Array(await f.arrayBuffer()), f.lastModified] as [string, Uint8Array, number]));
  emitView(w.open_files(list));
}

type Args = Record<string, unknown>;

/** デスクトップ版のコマンドと同じ名前で呼ぶ */
export function invoke(cmd: string, a: Args = {}): unknown {
  switch (cmd) {
    case "main_view":
      return P(w.main_view());
    case "start":
      return done(P(w.start()));
    case "go":
      return done(P(w.go()));
    case "key": {
      const r = P(w.key((a.ch as string | null) ?? null, a.ms as number));
      // 終わったときだけ記録を書き、メニューなどを合わせる (打鍵ごとには何もしない)
      return r.view ? done(r) : r;
    }
    case "tick": {
      const v = P(w.tick(a.ms as number));
      return v ? done(v) : v;
    }
    case "hotkey":
      return done(P(w.hotkey(a.key as string, !!a.ctrl, !!a.shift, !!a.repeat)));
    case "close_message":
      return done(P(w.close_message()));
    case "close_rank":
      return done(P(w.close_rank((a.memo as string | null) ?? null)));
    case "close_rank2":
      return done(P(w.close_rank2()));
    case "context_menu": {
      const items = P(w.context_menu());
      if (items) emit("context-menu", { at: [a.x, a.y], items });
      return null;
    }
    case "screen_view": {
      const s = w.screen_view(label);
      lastScreen = s;
      const v = P(s);
      screenTitle = v?.body?.title ?? "";
      if (screenTitle) document.title = screenTitle;
      return v;
    }
    case "screen_act": {
      const r = P(w.screen_act(label, a.what as string, JSON.stringify(a.arg ?? null)));
      after();
      emit("view", r.view);
      return r.out;
    }
    case "autotype_ms": {
      // 確認用: ?autotype=60 で、計測中に正しいキーを 60ms ごとに自動で打つ (デスクトップ版の TWELLJR_AUTOTYPE)
      const v = Number(new URLSearchParams(location.search).get("autotype"));
      return v > 0 ? v : null;
    }
    // デスクトップだけの操作
    case "fit_window":
    case "exit_app":
      return null;
    default:
      throw new Error(`Web 版にないコマンド: ${cmd}`);
  }
}

// ---- 音・ダウンロード (twelljr-web が呼ぶ) ----

/*
 * ミスの音。WAV は twelljr-core (sound.rs) が作り、Web Audio で鳴らす。
 *
 * <audio> は Safari では鳴り始めるまでの遅れが大きく (頭出しの currentTime = 0 も待たされる)、
 * タイプミスの音には使えない。Web Audio は鳴らした瞬間に鳴る。
 *
 * ただし Safari は窓が裏に回っているあいだにページのプロセスを止め (processWillSuspend)、戻ったあとは
 * AudioContext が state = "running" のまま、時計も進むのに音が出なくなる。そのとき開いたままの
 * AudioContext があると、新しく作ったものも同じ出力を使って鳴らない。そこで裏に回ったら AudioContext を
 * 閉じてしまい、戻ってきて最初にキーを押したときに作り直す。
 * AudioContext のないブラウザだけ <audio> で鳴らす。
 */

/** 音の id・高さ・大きさごとの波形 (一度だけ作る。AudioBuffer は AudioContext に縛られないので作り直しても使える) */
const beepBufs = new Map<string, AudioBuffer>();
let audio: AudioContext | null = null;
/** いま鳴っている (最後に鳴らした) 音 */
let beepNow: AudioBufferSourceNode | null = null;

/** ミスの音の波形 (id は MissSound::id、pitch・volume は高さ・大きさの Level::id) */
function beepBuffer(id: string, pitch: string, volume: string): AudioBuffer {
  const key = `${id}:${pitch}:${volume}`;
  let buf = beepBufs.get(key);
  if (!buf) {
    buf = wavToBuffer(w.miss_sound_wav(id, pitch, volume) as Uint8Array);
    beepBufs.set(key, buf);
  }
  return buf;
}

/** WAV (モノラル 16 ビット PCM) を AudioBuffer にする */
function wavToBuffer(b: Uint8Array): AudioBuffer {
  const v = new DataView(b.buffer, b.byteOffset, b.byteLength);
  const rate = b.byteLength >= 44 ? v.getUint32(24, true) : 44100;
  const n = Math.max(1, (b.byteLength - 44) >> 1);
  const pcm = new Float32Array(n);
  for (let i = 0; i < n && 44 + i * 2 + 1 < b.byteLength; i++) pcm[i] = v.getInt16(44 + i * 2, true) / 32768;
  const buf = new AudioBuffer({ length: n, sampleRate: rate, numberOfChannels: 1 });
  buf.copyToChannel(pcm, 0);
  return buf;
}

/** 鳴らせる AudioContext を返す。止まっていれば起こす (キー入力の中で呼ぶ) */
function audioContext(): AudioContext {
  if (!audio || audio.state === "closed") audio = new AudioContext({ latencyHint: "interactive" });
  if (audio.state !== "running") audio.resume().catch(() => {});
  return audio;
}

/** 裏に回ったら AudioContext を閉じる (戻ってきたら作り直す) */
function closeAudio() {
  const ctx = audio;
  audio = null;
  beepNow = null;
  ctx?.close().catch(() => {});
}

/** キーやマウスを押したら AudioContext を用意しておく (最初のミスの音が遅れないように) */
function wakeAudio() {
  if (document.visibilityState !== "visible" || typeof AudioContext === "undefined") return;
  try {
    audioContext();
  } catch {
    // 音を出せないブラウザでは鳴らさない
  }
}

/** AudioContext のないブラウザ: <audio> で鳴らす */
const beepEls = new Map<string, HTMLAudioElement>();
function beepByElement(id: string, pitch: string, volume: string) {
  const key = `${id}:${pitch}:${volume}`;
  let el = beepEls.get(key);
  if (!el) {
    el = new Audio(URL.createObjectURL(new Blob([w.miss_sound_wav(id, pitch, volume) as BlobPart], { type: "audio/wav" })));
    beepEls.set(key, el);
  }
  for (const e of beepEls.values()) if (e !== el) e.pause();
  el.currentTime = 0;
  el.play().catch(() => {});
}

/** ミスの音 (原版の Beep)。id は MissSound::id、pitch・volume は高さ・大きさ (Level::id) */
function beep(id: string, pitch: string, volume: string) {
  try {
    if (typeof AudioContext === "undefined") return beepByElement(id, pitch, volume);
    const ctx = audioContext();
    // 前の音が鳴りきっていなくても止めて頭から鳴らす (原版の Beep と同じく重ねない)
    try {
      beepNow?.stop();
    } catch {
      // もう止まっている
    }
    const src = new AudioBufferSourceNode(ctx, { buffer: beepBuffer(id, pitch, volume) });
    src.connect(ctx.destination);
    src.start();
    beepNow = src;
  } catch {
    // 音を出せないブラウザでは鳴らさない
  }
}

/** タイプ音・ラップの音の波形 ("種類:id:高さ:大きさ:番号" ごと)。WAV は twelljr-core (sound.rs の TypeSound / LapSound) が作る */
const extraBufs = new Map<string, AudioBuffer>();

/** 移植版で足した音 (タイプ音・ラップの音) を鳴らす。ミスの音と違い、前の音を止めずに重ねる。
 *  AudioContext のないブラウザでは鳴らさない (<audio> では遅れて鳴ってかえって邪魔になる) */
function playExtra(key: string, wav: () => Uint8Array) {
  try {
    if (typeof AudioContext === "undefined") return;
    const ctx = audioContext();
    let buf = extraBufs.get(key);
    if (!buf) {
      buf = wavToBuffer(wav());
      extraBufs.set(key, buf);
    }
    const src = new AudioBufferSourceNode(ctx, { buffer: buf });
    src.connect(ctx.destination);
    src.start();
  } catch {
    // 音を出せないブラウザでは鳴らさない
  }
}

/** タイプ音 (正しく打つたびの音。速く打つと重なって鳴る)。pitch・volume は高さ・大きさ (Level::id)、variant は作り分けの番号 */
function click(id: string, pitch: string, volume: string, variant: number) {
  playExtra(`type:${id}:${pitch}:${volume}:${variant}`, () => w.type_sound_wav(id, pitch, volume, variant) as Uint8Array);
}

/** ラップの音 (50 打ごとのラップを通過したときの音)。pitch・volume は高さ・大きさ (Level::id) */
function lap(id: string, pitch: string, volume: string) {
  playExtra(`lap:${id}:${pitch}:${volume}`, () => w.lap_sound_wav(id, pitch, volume) as Uint8Array);
}

/** ファイルをダウンロードさせる (デスクトップ版がファイルを開くところ: TOP99 出力など。記録のバックアップは ZIP) */
function download(name: string, bytes: Uint8Array) {
  const type = name.toLowerCase().endsWith(".zip") ? "application/zip" : "text/plain";
  const url = URL.createObjectURL(new Blob([bytes as BlobPart], { type }));
  const a = document.createElement("a");
  a.href = url;
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 10_000);
}

// ---- 起動 ----

export async function start() {
  (globalThis as Record<string, unknown>).twelljrHost = { beep, click, lap, download };
  // 窓が裏に回ると Safari がページを止めて AudioContext が鳴らなくなることがある。裏に回ったら閉じておく
  document.addEventListener("visibilitychange", () => {
    if (document.visibilityState === "hidden") closeAudio();
  });
  window.addEventListener("pagehide", closeAudio);
  window.addEventListener("keydown", wakeAudio, true);
  window.addEventListener("pointerdown", wakeAudio, true);
  await init();
  let files: [string, Uint8Array | null][] = [];
  try {
    db = await openDb();
    files = await loadFiles(db);
  } catch (e) {
    // IndexedDB が使えない (プライベートブラウズなど) ときは保存せずに動かす
    console.warn("記録を保存できません", e);
    db = null;
  }
  // 前に閉じたときの書き込みが残っていれば、そちらが新しい
  const pending = takePending();
  if (pending.length && db) store(db, pending);
  const all = new Map(files);
  for (const [p, b] of pending) all.set(p, b);
  for (const [path, bytes] of all) if (bytes) w.put_file(path, bytes);
  w.boot();
  try {
    const [id, pitch, volume] = w.miss_sound();
    beepBuffer(id, pitch, volume);
  } catch {
    // AudioBuffer のないブラウザ
  }
  // 別の画面の URL で開いたときは、メイン画面から始める
  if (routeOf() !== MAIN) history.replaceState(null, "", location.pathname + location.search);
  window.addEventListener("hashchange", () => setLabel(routeOf()));
  // ページを閉じるとき: デスクトップ版の終了と同じく、起動ログとセッションを書く
  window.addEventListener("pagehide", () => {
    w.shut_down();
    savePending(flush());
  });
  // 戻る・進むのキャッシュから戻ったときは、終了の処理をしたあとなので読み込み直す
  window.addEventListener("pageshow", (e) => {
    if (e.persisted) location.reload();
  });
  after();
}
