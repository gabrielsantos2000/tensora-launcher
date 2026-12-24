import { invoke } from "@tauri-apps/api/core";
import achievementArt from "./brand/notices/achievement.svg?url&no-inline";
import cloneArt from "./brand/notices/clone.svg?url&no-inline";
import releaseArt from "./brand/notices/release.svg?url&no-inline";
import type { AchievementId, Rarity } from "./progress";
import { drawDots, HEIGHT, loadImage, WIDTH } from "./dots";

export const NOTICE_KINDS = ["clones", "achievements", "releases", "news"] as const;
export type NoticeKind = (typeof NOTICE_KINDS)[number];

/** A tela que o clique abre. */
export type NoticeTarget =
  | { screen: "repo"; fullName: string }
  | { screen: "article"; id: string }
  | { screen: "achievements" | "releases" | "home" | "settings" };

/** O que a janela do aviso desenha. */
export interface NoticeView {
  kicker: string;
  title: string;
  body?: string;
  /** Texto do botão de fechar, para leitores de tela. */
  close: string;
  xp?: number;
  badge?: { id: AchievementId; rarity: Rarity };
  level?: number;
  art?: string;
  avatarUrl?: string;
  chip?: "cloned" | "failed" | "release" | "tray";
}

const ART: Record<NoticeKind, string> = {
  clones: cloneArt, achievements: achievementArt, releases: releaseArt, news: releaseArt,
};

export function noticePrefs(): Record<NoticeKind, boolean> {
  const all = { clones: true, achievements: true, releases: true, news: true };
  try {
    return { ...all, ...JSON.parse(localStorage.getItem("notices") ?? "{}") };
  } catch {
    return all;
  }
}

export const saveNoticePrefs = (prefs: Record<NoticeKind, boolean>) => localStorage.setItem("notices", JSON.stringify(prefs));

/** Um aviso perdido não atrapalha o resto do app. */
export function notify(kind: NoticeKind, view: NoticeView, target: NoticeTarget) {
  if (noticePrefs()[kind]) send(kind, view, target).catch(() => {});
}

/** Um de cada vez, para os avisos saírem na ordem em que as coisas aconteceram. */
let last: Promise<unknown> = Promise.resolve();
export function send(kind: NoticeKind, view: NoticeView, target: NoticeTarget) {
  const sent = last.then(() => deliver(kind, view, target));
  last = sent.catch(() => {});
  return sent;
}

async function deliver(kind: NoticeKind, view: NoticeView, target: NoticeTarget) {
  const art = () => artOf(view.art ?? ART[kind]);
  const icon = await (view.avatarUrl ? avatarOf(view.avatarUrl).catch(art) : art());
  await invoke("notify", { notice: { view, target, icon } });
}

/** Ícone quadrado para a Central de Notificações do Windows. */
async function artOf(src: string) {
  const dots = new OffscreenCanvas(WIDTH, HEIGHT);
  drawDots(dots.getContext("2d")!, await loadImage(src));
  const icon = new OffscreenCanvas(192, 192);
  const target = icon.getContext("2d")!;
  target.fillStyle = "#050505";
  target.fillRect(0, 0, 192, 192);
  target.drawImage(dots, (WIDTH - HEIGHT) / 2, 0, HEIGHT, HEIGHT, 0, 0, 192, 192);
  return pngOf(icon);
}

async function avatarOf(url: string) {
  const icon = new OffscreenCanvas(96, 96);
  icon.getContext("2d")!.drawImage(await loadImage(url), 0, 0, 96, 96);
  return pngOf(icon);
}

async function pngOf(canvas: OffscreenCanvas) {
  const blob = await canvas.convertToBlob({ type: "image/png" });
  return [...new Uint8Array(await blob.arrayBuffer())];
}
