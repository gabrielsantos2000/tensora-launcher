import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useRef, useState } from "react";

export type Rarity = "common" | "uncommon" | "rare" | "epic" | "legendary";
export type AchievementId = "firstClone" | "polyglot" | "collector" | "archaeologist" | "doubleAgent";
export type Rank =
  | "novice" | "scout" | "explorer" | "pathfinder" | "pioneer" | "architect" | "master" | "transcendent";

export interface Achievement {
  id: AchievementId;
  rarity: Rarity;
  goal: number;
  current: number;
  unlockedAt: number | null;
}

export interface Progress {
  xp: number;
  level: number;
  rank: Rank;
  levelXp: number;
  nextLevelXp: number;
  achievements: Achievement[];
  recent: { kind: "open" | "language" | "extension"; origin: string; points: number; at: number }[];
}

export interface Reward {
  key: number;
  xp: number;
  level: number | null;
  achievements: { id: AchievementId; rarity: Rarity }[];
}

/** Progresso atual e os avisos ainda na tela. */
export function useProgress() {
  const [progress, setProgress] = useState<Progress | null>(null);
  const [rewards, setRewards] = useState<Reward[]>([]);
  const next = useRef(0);

  useEffect(() => {
    // XP é um extra: se falhar, o resto do app continua igual.
    const load = () => invoke<Progress>("get_progress").then(setProgress, () => {});
    void load();
    const stop = listen<Omit<Reward, "key">>("reward", ({ payload }) => {
      const reward = { ...payload, key: next.current++ };
      setRewards((all) => [...all, reward].slice(-3));
      void load();
    });
    return () => void stop.then((f) => f());
  }, []);

  const dismiss = (key: number) => setRewards((all) => all.filter((r) => r.key !== key));
  return { progress, rewards, dismiss };
}
