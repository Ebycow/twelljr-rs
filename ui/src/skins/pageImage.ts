// Web 版のページの背景に使う、自分で選んだ画像。設定 (Settings::page_bg) には id "image" だけを残し、
// 画像そのものは IndexedDB (記録とは別のデータベース) に Blob で置く。記録の vfs に混ぜると起動のたびに WebAssembly に読み込まれるため

const DB = "twelljr-page-image";
const STORE = "image";
const KEY = "page-bg";
/** これより大きい画像は縮めてから置く (長い辺の画素数) */
const MAX_SIDE = 3840;
/** これより大きいファイルも縮める */
const MAX_BYTES = 8 * 1024 * 1024;

let url: string | null = null;
let dark = false;
let loading: Promise<void> | null = null;
let version = 0;
const subs = new Set<() => void>();

function req<T>(r: IDBRequest<T>): Promise<T> {
  return new Promise((ok, ng) => {
    r.onsuccess = () => ok(r.result);
    r.onerror = () => ng(r.error);
  });
}

function openDb(): Promise<IDBDatabase> {
  const r = indexedDB.open(DB, 1);
  r.onupgradeneeded = () => r.result.createObjectStore(STORE);
  return req(r);
}

/** 画像の明るさ (下の注意書きを白で書くか) を、小さく縮めて平均をとって決める */
function isDarkImage(img: ImageBitmap): boolean {
  const c = document.createElement("canvas");
  c.width = c.height = 16;
  const g = c.getContext("2d");
  if (!g) return false;
  g.drawImage(img, 0, 0, 16, 16);
  const d = g.getImageData(0, 0, 16, 16).data;
  let sum = 0;
  let n = 0;
  for (let i = 0; i < d.length; i += 4) {
    const a = d[i + 3] / 255;
    sum += a * (0.2126 * d[i] + 0.7152 * d[i + 1] + 0.0722 * d[i + 2]) + (1 - a) * 255;
    n++;
  }
  return sum / n < 128;
}

async function show(blob: Blob | null) {
  if (url) URL.revokeObjectURL(url);
  url = null;
  dark = false;
  if (blob) {
    try {
      const img = await createImageBitmap(blob);
      dark = isDarkImage(img);
      img.close();
      url = URL.createObjectURL(blob);
    } catch {
      // 読めない画像は無いものとする
    }
  }
  version++;
  for (const f of subs) f();
}

/** 置いてある画像を読む (初めて背景に使うときに 1 回だけ) */
export function ensurePageImage(): Promise<void> {
  loading ??= (async () => {
    try {
      const d = await openDb();
      const b = await req(d.transaction(STORE).objectStore(STORE).get(KEY));
      d.close();
      await show(b instanceof Blob ? b : null);
    } catch {
      await show(null);
    }
  })();
  return loading;
}

/** 大きすぎる画像は縮めて JPEG にする。そうでなければそのまま */
async function shrink(file: File): Promise<Blob> {
  const img = await createImageBitmap(file);
  try {
    const long = Math.max(img.width, img.height);
    if (long <= MAX_SIDE && file.size <= MAX_BYTES) return file;
    const k = Math.min(1, MAX_SIDE / long);
    const c = document.createElement("canvas");
    c.width = Math.max(1, Math.round(img.width * k));
    c.height = Math.max(1, Math.round(img.height * k));
    c.getContext("2d")?.drawImage(img, 0, 0, c.width, c.height);
    return await new Promise<Blob>((ok, ng) => c.toBlob((b) => (b ? ok(b) : ng(new Error("toBlob"))), "image/jpeg", 0.9));
  } finally {
    img.close();
  }
}

/** ファイル選択で選んだ画像を置く。画像として読めなければ例外 */
export async function savePageImage(file: File): Promise<void> {
  const blob = await shrink(file);
  const d = await openDb();
  try {
    await req(d.transaction(STORE, "readwrite").objectStore(STORE).put(blob, KEY));
  } finally {
    d.close();
  }
  loading = Promise.resolve();
  await show(blob);
}

/** 置いてある画像を消す */
export async function removePageImage(): Promise<void> {
  const d = await openDb();
  try {
    await req(d.transaction(STORE, "readwrite").objectStore(STORE).delete(KEY));
  } finally {
    d.close();
  }
  loading = Promise.resolve();
  await show(null);
}

/** 置いてある画像の object URL。まだ読んでいない・置いていないときは null */
export const pageImageUrl = () => url;
export const pageImageDark = () => dark;
/** 画像が変わるたびに変わる数 */
export const pageImageVersion = () => version;

/** 画像が読めた・変わったときに呼ぶ */
export function onPageImage(f: () => void): () => void {
  subs.add(f);
  return () => void subs.delete(f);
}
