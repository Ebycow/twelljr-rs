// デスクトップ版 (Tauri) のバックエンド: コマンドは invoke、知らせは Tauri のイベント、画面は OS の窓

import type { ComponentChildren } from "preact";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow, LogicalPosition } from "@tauri-apps/api/window";
import type { Backend } from "./types";

const win = getCurrentWindow();

export const backend: Backend = {
  singlePage: false,
  init: async () => {},
  label: () => win.label,
  onLabel: () => () => {},
  invoke: (cmd, args) => invoke(cmd, args),
  listen: (event, f) => listen(event, (e) => f(e.payload as never)),
  closeWindow: () => void win.close(),
  windowTitle: () => win.title(),
  setCursorPosition: (x, y, zoom) => void win.setCursorPosition(new LogicalPosition(x * zoom, y * zoom)).catch(() => {}),
};

/** 窓ごとに画面 1 つなので、まわりには何も足さない */
export function Shell(props: { children: ComponentChildren }) {
  return <>{props.children}</>;
}
