// メイン画面の進行: カウントダウン・GO・打鍵の時刻・バックエンドへの送り順。
//
// 打鍵の時刻は KeyboardEvent.timeStamp (performance.now() と同じ時計) から GO 基準のミリ秒にする。
// 描画のフレームや IPC の待ちに丸められないよう、イベントが起きた時刻をそのまま使う。
// バックエンドへの呼び出しは 1 本の列に積み、打った順に処理させる。

import { useEffect, useState } from "preact/hooks";
import { getCurrentWindow, LogicalPosition } from "@tauri-apps/api/window";
import { api, onView, type MainView, type TrialNow } from "../api";

/** 打鍵として送る特殊キー以外のキー (frmMain の KeyDown・メニューのショートカット) */
const HOTKEYS = new Set(["Enter", "Escape", " ", "ContextMenu", "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F11", "F12"]);
const CTRL_KEYS = new Set(["s", "b", "f", "o", "n"]);

class Session {
  view: MainView | null = null;
  /** GO の時刻 (performance.now) */
  goAt = 0;
  /** カウントダウンを始めた時刻 */
  cdStart = 0;
  /** 画面側の進行。GO はバックエンドの返事を待たずにこちらで決める */
  running = false;
  /** マウスの位置 (CSS px)。スタート時にローマ字欄の上なら退かす */
  mouse: [number, number] | null = null;
  private queue: Promise<unknown> = Promise.resolve();
  private cdTimer = 0;
  private tickTimer = 0;
  private listeners = new Set<() => void>();
  /** 確認用 (TWELLJR_AUTOTYPE): 正しいキーを自動で打つ間隔 */
  private autotype: number | null = null;
  private autoTimer = 0;

  subscribe(f: () => void) {
    this.listeners.add(f);
    return () => this.listeners.delete(f);
  }

  private emit() {
    for (const f of this.listeners) f();
  }

  /** バックエンドへの呼び出しを打った順に並べる */
  private enqueue<T>(f: () => Promise<T>): Promise<T> {
    const p = this.queue.then(f);
    this.queue = p.catch((e) => console.error(e));
    return p;
  }

  set(v: MainView) {
    const prev = this.view;
    this.view = v;
    if (v.phase === "countdown" && prev?.phase !== "countdown" && !this.running) this.beginCountdown();
    if (v.phase !== "countdown" && v.phase !== "running") this.stopClock();
    this.emit();
  }

  private setNow(n: TrialNow) {
    if (!this.view) return;
    this.view = { ...this.view, now: n };
    this.emit();
  }

  private stopClock() {
    this.running = false;
    clearTimeout(this.cdTimer);
    clearInterval(this.tickTimer);
    clearInterval(this.autoTimer);
  }

  private beginCountdown() {
    const v = this.view!;
    this.cdStart = performance.now();
    clearTimeout(this.cdTimer);
    this.cdTimer = window.setTimeout(() => this.fireGo(), v.countdown * 1000);
    this.moveCursorOff();
  }

  /** カウントダウンの残り秒 */
  countdownLeft(): number {
    const v = this.view;
    if (!v) return 0;
    return v.countdown - (performance.now() - this.cdStart) / 1000;
  }

  /** GO からの経過秒 (計測中だけ) */
  elapsed(): number {
    return this.running ? Math.max(0, (performance.now() - this.goAt) / 1000) : 0;
  }

  private fireGo() {
    const v = this.view;
    if (!v || v.phase !== "countdown" || this.running) return;
    clearTimeout(this.cdTimer);
    // 理論上の GO の瞬間を基準にする (タイマーの遅れを打鍵の時刻に入れない)
    this.goAt = this.cdStart + v.countdown * 1000;
    this.running = true;
    this.enqueue(api.go).then((nv) => this.set(nv));
    // Timer1: 400 秒を超えたら中断
    this.tickTimer = window.setInterval(() => {
      const ms = Math.round(performance.now() - this.goAt);
      this.enqueue(() => api.tick(ms)).then((nv) => nv && this.set(nv));
    }, 1000);
    if (this.autotype) {
      let busy = false;
      this.autoTimer = window.setInterval(() => {
        const c = this.view?.now?.nextChar;
        if (busy || !c || !this.running) return;
        busy = true;
        this.sendKey(c === "_" ? " " : c, Math.round(performance.now() - this.goAt));
        this.queue.then(() => (busy = false));
      }, this.autotype);
    }
    this.emit();
  }

  /** スタートしたとき、マウスがローマ字欄 (lblMoji(400): 270,2880 9300×1935 twips) の上にあれば、
   *  横はそのまま、縦はクライアントの上端へ動かす (frmMain.Start_Click の SetCursorPos。コンパクトモードでは動かさない) */
  private moveCursorOff() {
    const v = this.view;
    const m = this.mouse;
    if (!v || v.compact || !m) return;
    const [x, y] = m;
    if (x >= 18 && x < 18 + 620 && y >= 192 && y < 192 + 129) {
      getCurrentWindow()
        .setCursorPosition(new LogicalPosition(x * v.zoom, 0))
        .catch(() => {});
    }
  }

  private keyMs(e: KeyboardEvent): number {
    // timeStamp が performance.now() の時計でない古い WebView なら、今の時刻を使う
    const t = Math.abs(e.timeStamp - performance.now()) < 60_000 ? e.timeStamp : performance.now();
    return Math.max(0, Math.round(t - this.goAt));
  }

  /** メイン画面のキー */
  onKey(e: KeyboardEvent) {
    const v = this.view;
    if (!v) return;
    // ダイアログのキーはダイアログが受ける
    if (v.dialog) return;
    if (e.isComposing) return;
    // カウントダウンのタイマーより先に打鍵が届いたら、ここで GO にする
    if (v.phase === "countdown" && !this.running && e.timeStamp >= this.cdStart + v.countdown * 1000) this.fireGo();
    const plain = !e.ctrlKey && !e.metaKey && !e.altKey;
    if (this.running) {
      if (plain && e.key.length === 1) {
        e.preventDefault();
        this.sendKey(e.key, this.keyMs(e));
        return;
      }
      if (e.key === "Backspace") {
        e.preventDefault();
        this.sendKey(null, this.keyMs(e));
        return;
      }
    }
    const key = e.key.length === 1 ? e.key.toLowerCase() : e.key;
    if (key === " " || key === "Backspace" || key === "Tab" || /^F\d+$/.test(key)) e.preventDefault();
    if (HOTKEYS.has(key) || (e.ctrlKey && CTRL_KEYS.has(key))) {
      e.preventDefault();
      this.enqueue(() => api.hotkey(key, e.ctrlKey, e.shiftKey, e.repeat)).then((nv) => this.set(nv));
    }
  }

  private sendKey(ch: string | null, ms: number) {
    this.enqueue(() => api.key(ch, ms)).then((r) => {
      if (r.view) this.set(r.view);
      else if (r.now) this.setNow(r.now);
    });
  }

  /** 画面のボタンなど */
  call(f: () => Promise<MainView>) {
    this.enqueue(f).then((nv) => this.set(nv));
  }

  async init() {
    this.autotype = await api.autotypeMs();
    await onView((v) => this.set(v));
    this.set(await api.mainView());
  }
}

export const session = new Session();

/** 画面を session に合わせて描き直す */
export function useSession(): MainView | null {
  const [, bump] = useState(0);
  useEffect(() => session.subscribe(() => bump((n) => n + 1)), []);
  return session.view;
}

/** 一定間隔で描き直す (経過タイム・インジケーター・流れる文字の枠など、時計で変わる部分だけ) */
export function useFrame(active: boolean) {
  const [, bump] = useState(0);
  useEffect(() => {
    if (!active) return;
    let id = 0;
    const loop = () => {
      bump((n) => n + 1);
      id = requestAnimationFrame(loop);
    };
    id = requestAnimationFrame(loop);
    return () => cancelAnimationFrame(id);
  }, [active]);
}
