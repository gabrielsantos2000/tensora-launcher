import { listen } from "@tauri-apps/api/event";
import { useEffect, useRef } from "react";
import type { Release, Repo } from "./api";
import type { Locale, Messages } from "./i18n";
import { artOf, type Edition } from "./newsData";
import { notify, send, type NoticeTarget } from "./notices";
import type { Reward } from "./progress";

const idOf = (r: Release) => `${r.fullName}@${r.tag}`;

/** Transforma o que acontece no app em avisos do Windows. */
export function useNotices({ t, locale, edition, releases, watching, rewards, avatarOf, onOpen }: {
  t: Messages; locale: Locale; releases: Release[] | null;
  /** A mais nova, depois da primeira consulta. */
  edition: Edition | null;
  /** A pessoa já está olhando a lista de versões. */
  watching: boolean;
  rewards: Reward[]; avatarOf: (fullName: string) => string | undefined; onOpen: (target: NoticeTarget) => void;
}) {
  const open = useRef(onOpen);
  open.current = onOpen;

  useEffect(() => {
    const stop = listen<NoticeTarget>("notice-opened", ({ payload }) => open.current(payload));
    return () => void stop.then((f) => f());
  }, []);

  // Só na primeira vez, para ninguém achar que o app fechou.
  useEffect(() => {
    const stop = listen("hidden", () => {
      if (localStorage.getItem("trayTold")) return;
      localStorage.setItem("trayTold", "yes");
      send("news", {
        kicker: t.trayKicker, title: t.trayTitle, body: t.trayBody, close: t.close, chip: "tray",
      }, { screen: "settings" }).catch(() => {});
    });
    return () => void stop.then((f) => f());
  }, [t]);

  // Cada versão avisa uma vez só, mesmo que continue sem ser vista.
  useEffect(() => {
    if (!releases) return;
    const unseen = releases.filter((r) => !r.seen);
    const told: string[] = JSON.parse(localStorage.getItem("noticedReleases") ?? "[]");
    const fresh = unseen.filter((r) => !told.includes(idOf(r)));
    localStorage.setItem("noticedReleases", JSON.stringify(unseen.map(idOf)));
    if (!fresh.length || (watching && document.hasFocus())) return;
    const [first] = fresh;
    const one = fresh.length === 1;
    const name = (r: Release) => r.fullName.split("/")[1];
    notify("releases", {
      kicker: t.noticeRelease, title: one ? `${name(first)} ${first.tag}` : t.noticeReleases.replace("{n}", String(fresh.length)),
      body: one ? t.noticeReleaseBody : fresh.map(name).join(", "), close: t.close, chip: "release",
      avatarUrl: one ? avatarOf(first.fullName) : undefined,
    }, { screen: "releases" });
  }, [releases]);

  // Com a janela em uso, o aviso do próprio app já aparece.
  const lastReward = useRef(-1);
  useEffect(() => {
    for (const reward of rewards) {
      if (reward.key <= lastReward.current) continue;
      lastReward.current = reward.key;
      if (document.hasFocus()) continue;
      const xp = reward.xp || undefined;
      for (const { id, rarity } of reward.achievements) {
        notify("achievements", {
          kicker: t.noticeBadge, title: t.achievementNames[id], body: t.achievementGoals[id], close: t.close, xp, badge: { id, rarity },
        }, { screen: "achievements" });
      }
      if (reward.level) {
        notify("achievements", {
          kicker: t.levelUp, title: `${t.level} ${reward.level}`, close: t.close, level: reward.level,
          xp: reward.achievements.length ? undefined : xp,
        }, { screen: "achievements" });
      }
    }
  }, [rewards]);

  // Na primeira abertura, a edição do dia não é novidade: a pessoa acabou de chegar.
  useEffect(() => {
    if (!edition) return;
    const told = localStorage.getItem("noticedEdition");
    localStorage.setItem("noticedEdition", edition.to);
    if (!told || told >= edition.to) return;
    const lead = edition.items.find((n) => n.highlight) ?? edition.items[0];
    notify("news", {
      kicker: t.latestNews, title: lead.title[locale], close: t.close, art: artOf(lead),
    }, { screen: "article", id: lead.id });
  }, [edition?.to]);

  return {
    cloned(repo: Repo, failed: boolean) {
      if (document.hasFocus()) return;
      notify("clones", {
        kicker: failed ? t.noticeCloneFailed : t.noticeCloned, title: repo.fullName.split("/")[1],
        body: failed ? t.noticeCloneFailedBody : t.noticeClonedBody, close: t.close, avatarUrl: repo.avatarUrl, chip: failed ? "failed" : "cloned",
      }, { screen: "repo", fullName: repo.fullName });
    },
  };
}
