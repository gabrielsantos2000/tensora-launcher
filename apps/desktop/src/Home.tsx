import { ArrowRight, Search } from "lucide-react";
import { useEffect, useState, type FormEvent } from "react";
import { EMPTY_SEARCH, searchRepos, toAppError, type AppError, type Repo } from "./api";
import { describe, type Locale, type Messages } from "./i18n";
import RepoCard from "./RepoCard";

interface Props {
  t: Messages;
  locale: Locale;
  hidden: boolean;
  onOpen: (repo: Repo) => void;
  onSearch: (text: string) => void;
}

export default function Home({ t, locale, hidden, onOpen, onSearch }: Props) {
  const [text, setText] = useState("");
  const [repos, setRepos] = useState<Repo[] | null>(null);
  const [error, setError] = useState<AppError | null>(null);

  function load() {
    setError(null);
    searchRepos(EMPTY_SEARCH).then((r) => setRepos(r.repos.slice(0, 6)), (e) => setError(toAppError(e)));
  }
  useEffect(load, []);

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

        <div className="section-title">
          <h2>{t.popular}</h2>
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
          )) ?? (!error && Array.from({ length: 6 }, (_, i) => <li key={i} className="skeleton" />))}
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
