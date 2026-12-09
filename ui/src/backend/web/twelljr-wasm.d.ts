// crates/twelljr-web を wasm-bindgen で出したもの (ui/wasm/twelljr_web.js。ビルドしてできるので git には入れない)。
// 型を調べるときにビルドしていなくてもよいよう、ここに書いておく。JSON を返すものは文字列

declare module "twelljr-wasm" {
  export default function init(opts?: { module_or_path?: unknown }): Promise<unknown>;
  export function put_file(path: string, bytes: Uint8Array): void;
  export function take_dirty(): [string, Uint8Array | null][];
  export function boot(): void;
  export function take_effects(): string;
  export function main_view(): string;
  export function title(): string;
  export function window_title(label: string): string;
  export function start(): string;
  export function go(): string;
  export function key(ch: string | null, ms: number): string;
  export function tick(ms: number): string;
  export function hotkey(key: string, ctrl: boolean, shift: boolean, repeat: boolean): string;
  export function close_message(): string;
  export function close_rank(memo: string | null): string;
  export function close_rank2(): string;
  export function menu_bar(): string;
  export function context_menu(): string;
  export function menu(id: string): string;
  export function screen_view(label: string): string;
  export function window_opened(label: string): void;
  export function window_closed(label: string): string;
  export function detail_toggle(what: string): string;
  export function detail_deep_rank(): string;
  export function detail_heavy(): string;
  export function open_files(files: [string, Uint8Array, number][]): string;
  export function shut_down(): void;
}
