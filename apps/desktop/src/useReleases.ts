import { useEffect, useRef, useState } from "react";
import { checkReleases, getReleases, markReleasesSeen, toAppError, type AppError, type Release } from "./api";

const EVERY = 60 * 60 * 1000;
const idOf = (r: Release) => `${r.fullName}@${r.tag}`;

/** Versões novas dos projetos clonados e favoritos. Consulta ao abrir o app e a cada hora. */
export function useReleases() {
  const [releases, setReleases] = useState<Release[] | null>(null);
  const [failure, setFailure] = useState<AppError | null>(null);
  const [checking, setChecking] = useState(false);
  const running = useRef<Promise<void> | null>(null);
  // Continuam destacadas nesta sessão, mesmo depois de vistas.
  const fresh = useRef(new Set<string>());

  function show(list: Release[]) {
    for (const release of list) if (!release.seen) fresh.current.add(idOf(release));
    setReleases(list);
  }

  /** Uma consulta por vez. */
  function check(force = false): Promise<void> {
    running.current ??= (async () => {
      setChecking(true);
      try {
        const feed = await checkReleases(force);
        show(feed.releases);
        setFailure(feed.failure);
      } catch (e) {
        setFailure(toAppError(e));
      }
      setChecking(false);
      running.current = null;
    })();
    return running.current;
  }

  useEffect(() => {
    getReleases().then((feed) => show(feed.releases), () => {}).then(() => check());
    const timer = setInterval(() => void check(), EVERY);
    return () => clearInterval(timer);
  }, []);

  return {
    releases,
    failure,
    checking,
    check,
    unseen: releases?.filter((r) => !r.seen).length ?? 0,
    isNew: (release: Release) => fresh.current.has(idOf(release)),
    markSeen() {
      markReleasesSeen().then(() => setReleases((all) => all && all.map((r) => ({ ...r, seen: true }))), () => {});
    },
  };
}

export type ReleasesStore = ReturnType<typeof useReleases>;
