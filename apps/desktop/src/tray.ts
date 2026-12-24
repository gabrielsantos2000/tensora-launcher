import { invoke } from "@tauri-apps/api/core";
import type { Messages } from "./i18n";

/** Ligado por padrão: sem o app aberto, nenhum aviso chega. */
export const trayOn = () => localStorage.getItem("tray") !== "off";

export function saveTray(on: boolean, t: Messages) {
  localStorage.setItem("tray", on ? "on" : "off");
  return syncTray(t);
}

export const syncTray = (t: Messages) =>
  invoke<void>("set_tray", { labels: trayOn() ? { open: t.trayOpen, quit: t.trayQuit } : null });
