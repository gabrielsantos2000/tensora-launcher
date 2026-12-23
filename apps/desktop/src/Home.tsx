import { ArrowRight, Flame, Search, Star, TrendingUp } from "lucide-react";
import { useEffect, useState, type FormEvent } from "react";
import { EMPTY_SEARCH, searchRepos, toAppError, type AppError, type Repo, type SearchParams } from "./api";
import { describe, type Locale, type Messages } from "./i18n";
import RepoCard from "./RepoCard";

const SHOWN = 12;

const daysAgo = (days: number) => new Date(Date.now() - days * 86_400_000).toISOString().slice(0, 10);

/** O GitHub não informa o que está em alta, então usamos as estrelas de projetos recentes. */
const LISTS = {
  popular: { Icon: Flame, params: () => ({ minStars: 1000, createdAfter: daysAgo(365) }) },
  mostStarred: { Icon: Star, params: () => ({}) },
  trending: { Icon: TrendingUp, params: () => ({ minStars: 100, createdAfter: daysAgo(30) }) },
} satisfies Record<string, { Icon: typeof Flame; params: () => Partial<SearchParams> }>;
type List = keyof typeof LISTS;

interface Props {
  t: Messages;
  locale: Locale;
  hidden: boolean;
  onOpen: (repo: Repo) => void;
  onSearch: (text: string) => void;
}

export default function Home({ t, locale, hidden, onOpen, onSearch }: Props) {
  const [text, setText] = useState("");
  const [list, setList] = useState<List>("popular");
  const [found, setFound] = useState<Partial<Record<List, Repo[]>>>({});
  const [errors, setErrors] = useState<Partial<Record<List, AppError>>>({});
  const repos = found[list];
  const error = errors[list];

  function load() {
    setErrors((all) => ({ ...all, [list]: undefined }));
    searchRepos({ ...EMPTY_SEARCH, ...LISTS[list].params() }).then(
      (r) => setFound((all) => ({ ...all, [list]: r.repos.slice(0, SHOWN) })),
      (e) => setErrors((all) => ({ ...all, [list]: toAppError(e) })),
    );
  }
  // Cada lista só é buscada quando aberta, para poupar o limite do GitHub.
  useEffect(() => {
    if (!repos) load();
  }, [list]);

  function submit(event: FormEvent) {
    event.preventDefault();
    if (text.trim()) onSearch(text);
  }

  return (
    <div className="view" hidden={hidden}>
      <main>
        <section className="hero">
          <Planet />
          <h1>Explore beyond the code.</h1>
          <p>{t.tagline}</p>
          <form onSubmit={submit} role="search">
            <div className="search">
              <Search aria-hidden />
              <input type="search" aria-label={t.searchLabel} placeholder={t.searchPlaceholder} maxLength={200}
                value={text} onChange={(e) => setText(e.target.value)} />
            </div>
            <button type="submit" className="primary">{t.search}</button>
          </form>
        </section>

        <div className="segments home-lists" role="group" aria-label={t.projects}>
          {(Object.keys(LISTS) as List[]).map((id) => {
            const { Icon } = LISTS[id];
            return (
              <button key={id} type="button" aria-pressed={list === id} onClick={() => setList(id)}>
                <Icon aria-hidden /> {t.homeLists[id].title}
              </button>
            );
          })}
        </div>
        <div className="section-title">
          <div>
            <h2>{t.homeLists[list].title}</h2>
            <p className="meta">{t.homeLists[list].hint}</p>
          </div>
          <button type="button" className="quiet" onClick={() => onSearch("")}>{t.seeCatalog} <ArrowRight aria-hidden /></button>
        </div>
        {error && (
          <div className="notice" role="alert">
            <p>{describe(error, t, locale)}</p>
            <button type="button" onClick={load}>{t.retry}</button>
          </div>
        )}
        <ul className="repos" aria-busy={!repos && !error}>
          {repos?.map((repo) => (
            <li key={repo.id}><RepoCard repo={repo} t={t} locale={locale} onOpen={() => onOpen(repo)} /></li>
          )) ?? (!error && Array.from({ length: SHOWN }, (_, i) => <li key={i} className="skeleton" />))}
        </ul>
      </main>
    </div>
  );
}

function Planet() {
  return (
    <svg className="planet" viewBox="0 0 520 320" aria-hidden>
      <defs>
        <radialGradient id="planet-body" cx="0.22" cy="0.2" r="0.85">
          <stop offset="0" stopColor="var(--brand-primary)" />
          <stop offset="0.45" stopColor="var(--brand-soft)" />
          <stop offset="1" stopColor="var(--bg-primary)" />
        </radialGradient>
        <linearGradient id="planet-ring">
          <stop offset="0" stopColor="var(--brand-light)" />
          <stop offset="1" stopColor="var(--brand-soft)" />
        </linearGradient>
        <clipPath id="planet-front"><path d="M0 190 520 90V320H0Z" /></clipPath>
      </defs>
      <g fill="none" stroke="url(#planet-ring)" transform="rotate(-11 330 170)">
        <ellipse cx="330" cy="170" rx="250" ry="52" strokeWidth="3" />
      </g>
      <circle cx="330" cy="170" r="138" fill="url(#planet-body)" />
      <g clipPath="url(#planet-front)">
        <ellipse cx="330" cy="170" rx="250" ry="52" fill="none" stroke="url(#planet-ring)" strokeWidth="5" transform="rotate(-11 330 170)" />
      </g>
    </svg>
  );
}
