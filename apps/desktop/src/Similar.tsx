import { useEffect, useState } from "react";
import { EMPTY_SEARCH, searchRepos, type Repo } from "./api";
import type { Locale, Messages } from "./i18n";
import RepoCard from "./RepoCard";

const GENERIC = ["hacktoberfest", "awesome", "open-source", "opensource", "library", "framework"];

const MIN_STARS = 100;
const ENOUGH = 3;

/** Os dois tópicos mais longos, que costumam ser os mais específicos. */
function mainTopics(repo: Repo): string[] {
  const own = [repo.language?.toLowerCase(), repo.fullName.split("/")[1].toLowerCase()];
  return repo.topics.filter((x) => !GENERIC.includes(x) && !own.includes(x)).sort((a, b) => b.length - a.length).slice(0, 2);
}

export default function Similar({ repo, t, locale, onOpen }: {
  repo: Repo; t: Messages; locale: Locale; onOpen: (repo: Repo) => void;
}) {
  const [found, setFound] = useState<{ topic: string; repos: Repo[] } | null>(null);

  useEffect(() => {
    let current = true;
    async function find() {
      for (const topic of mainTopics(repo)) {
        const result = await searchRepos({ ...EMPTY_SEARCH, topic, language: repo.language ?? "", minStars: MIN_STARS });
        const repos = result.repos.filter((r) => r.id !== repo.id).slice(0, 4);
        if (!current) return;
        if (repos.length >= ENOUGH) return setFound({ topic, repos });
      }
    }
    // É um extra: sem resposta, a seção simplesmente não aparece.
    find().catch(() => {});
    return () => { current = false; };
  }, [repo.id]);

  if (!found) return null;
  return (
    <section>
      <div className="section-title"><h2>{t.similar}</h2><span className="meta">{t.topic}: {found.topic}</span></div>
      <ul className="repos">
        {found.repos.map((r) => <li key={r.id}><RepoCard repo={r} t={t} locale={locale} onOpen={() => onOpen(r)} /></li>)}
      </ul>
    </section>
  );
}
