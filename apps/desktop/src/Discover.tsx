import { useEffect, useRef, useState, type FormEvent } from "react";
import {
  MAX_PAGE, PER_PAGE, searchRepos, toAppError,
  type AppError, type Repo, type SearchOutcome, type SearchParams,
} from "./api";
import { describe, type Locale, type Messages } from "./i18n";

const LANGUAGES = [
  "C", "C#", "C++", "Dart", "Go", "Java", "JavaScript", "Kotlin", "Lua", "PHP",
  "Python", "Ruby", "Rust", "Shell", "Swift", "TypeScript", "Zig",
];
const STARS = [10, 100, 1000, 10000];
const EMPTY: SearchParams = { text: "", language: "", topic: "", minStars: 0, page: 1 };

interface Props {
  t: Messages;
  locale: Locale;
  hidden: boolean;
  onOpen: (repo: Repo) => void;
}

export default function Discover({ t, locale, hidden, onOpen }: Props) {
  const [form, setForm] = useState(EMPTY);
  const [active, setActive] = useState(EMPTY);
  const [outcome, setOutcome] = useState<SearchOutcome | null>(null);
  const [error, setError] = useState<AppError | null>(null);
  const [loading, setLoading] = useState(true);
  const latest = useRef(0);
  const scroller = useRef<HTMLElement>(null);

  async function run(params: SearchParams) {
    const request = ++latest.current;
    setActive(params);
    setLoading(true);
    setError(null);
    try {
      const result = await searchRepos(params);
      if (request !== latest.current) return; // chegou depois de uma busca mais nova
      setOutcome(result);
      scroller.current?.scrollTo({ top: 0 });
    } catch (e) {
      if (request !== latest.current) return;
      setOutcome(null);
      setError(toAppError(e));
    }
    setLoading(false);
  }

  useEffect(() => void run(EMPTY), []);

  function submit(event: FormEvent) {
    event.preventDefault();
    void run({ ...form, page: 1 });
  }

  const number = new Intl.NumberFormat(locale);
  const pages = outcome ? Math.min(MAX_PAGE, Math.ceil(outcome.total / PER_PAGE)) : 0;
  const unfiltered = !active.text.trim() && !active.language && !active.topic.trim() && !active.minStars;

  return (
    <div className="view" hidden={hidden}>
      <header>
        <form onSubmit={submit} role="search">
          <label className="grow">
            {t.searchLabel}
            <input type="search" value={form.text} placeholder={t.searchPlaceholder} maxLength={200}
              onChange={(e) => setForm({ ...form, text: e.target.value })} />
          </label>
          <label>
            {t.language}
            <select value={form.language} onChange={(e) => setForm({ ...form, language: e.target.value })}>
              <option value="">{t.anyLanguage}</option>
              {LANGUAGES.map((l) => <option key={l}>{l}</option>)}
            </select>
          </label>
          <label>
            {t.topic}
            <input className="topic" value={form.topic} placeholder={t.topicPlaceholder} maxLength={50}
              onChange={(e) => setForm({ ...form, topic: e.target.value })} />
          </label>
          <label>
            {t.stars}
            <select value={form.minStars} onChange={(e) => setForm({ ...form, minStars: Number(e.target.value) })}>
              <option value={0}>{t.anyStars}</option>
              {STARS.map((s) => <option key={s} value={s}>{number.format(s)}+</option>)}
            </select>
          </label>
          <button type="submit">{t.search}</button>
        </form>
      </header>

      <main ref={scroller} aria-busy={loading}>
        <p className="status" role="status">
          {loading ? t.loading : outcome && (unfiltered ? t.popular : `${number.format(outcome.total)} ${t.results}`)}
        </p>
        {!loading && outcome?.staleBecause && (
          <p className="notice" role="alert">
            {describe(outcome.staleBecause, t, locale)} {t.stale}{" "}
            {new Date(outcome.fetchedAt * 1000).toLocaleString(locale, { dateStyle: "short", timeStyle: "short" })}.
          </p>
        )}
        {error && (
          <div className="notice" role="alert">
            <p>{describe(error, t, locale)}</p>
            <button type="button" onClick={() => void run(active)}>{t.retry}</button>
          </div>
        )}
        {!loading && outcome?.repos.length === 0 && <p className="empty">{t.empty}</p>}

        <ul className={loading ? "repos dim" : "repos"}>
          {outcome?.repos.map((repo) => (
            <li key={repo.id}>
              <RepoCard repo={repo} t={t} locale={locale} onOpen={() => onOpen(repo)} />
            </li>
          ))}
        </ul>

        {outcome && pages > 1 && (
          <nav aria-label={t.page}>
            <button type="button" disabled={loading || outcome.page <= 1}
              onClick={() => void run({ ...active, page: outcome.page - 1 })}>{t.previous}</button>
            <span>{t.page} {outcome.page} / {pages}</span>
            <button type="button" disabled={loading || outcome.page >= pages}
              onClick={() => void run({ ...active, page: outcome.page + 1 })}>{t.next}</button>
          </nav>
        )}
      </main>
    </div>
  );
}

function RepoCard({ repo, t, locale, onOpen }: { repo: Repo; t: Messages; locale: Locale; onOpen: () => void }) {
  const [owner, name] = repo.fullName.split("/");
  const stars = new Intl.NumberFormat(locale, { notation: "compact", maximumFractionDigits: 1 }).format(repo.stars);
  return (
    <article>
      <div className="head">
        <img src={repo.avatarUrl} alt="" width={40} height={40} loading="lazy" />
        <div className="name">
          <h2 title={repo.fullName}><button type="button" className="cover" onClick={onOpen}>{name}</button></h2>
          <span>{owner}</span>
        </div>
        <span className="stars" title={t.stars}>★ {stars}</span>
      </div>
      <p className="description">{repo.description ?? t.noDescription}</p>
      <p className="meta">
        {[repo.language, repo.license ?? t.noLicense,
          repo.pushedAt && `${t.updated} ${new Date(repo.pushedAt).toLocaleDateString(locale)}`]
          .filter(Boolean).join(" · ")}
      </p>
    </article>
  );
}
