import { Search } from "lucide-react";
import { useEffect, useRef, useState, type FormEvent } from "react";
import {
  EMPTY_SEARCH, MAX_PAGE, PER_PAGE, searchRepos, toAppError,
  type AppError, type Repo, type SearchOutcome, type SearchParams,
} from "./api";
import { describe, type Locale, type Messages } from "./i18n";
import RepoCard from "./RepoCard";

const LANGUAGES = [
  "C", "C#", "C++", "Dart", "Go", "Java", "JavaScript", "Kotlin", "Lua", "PHP",
  "Python", "Ruby", "Rust", "Shell", "Swift", "TypeScript", "Zig",
];
const STARS = [10, 100, 1000, 10000];

/** Uma busca vinda de outra tela pode usar um valor fora da lista; ele precisa aparecer no filtro. */
const withCurrent = <T,>(list: T[], value: T) => (!value || list.includes(value) ? list : [value, ...list]);

interface Props {
  t: Messages;
  locale: Locale;
  hidden: boolean;
  onOpen: (repo: Repo) => void;
  /** Busca pedida por outra tela. Um objeto novo dispara uma busca nova. */
  request: Partial<SearchParams> | null;
}

export default function Discover({ t, locale, hidden, onOpen, request }: Props) {
  const [form, setForm] = useState(EMPTY_SEARCH);
  const [active, setActive] = useState(EMPTY_SEARCH);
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

  useEffect(() => {
    if (!request) return;
    const params = { ...EMPTY_SEARCH, ...request };
    params.language = LANGUAGES.find((l) => l.toLowerCase() === params.language.toLowerCase()) ?? params.language;
    setForm(params);
    void run(params);
  }, [request]);

  // A primeira busca espera o catálogo ser aberto, para poupar o limite do GitHub.
  useEffect(() => {
    if (!hidden && latest.current === 0) void run(EMPTY_SEARCH);
  }, [hidden]);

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
        <h1>{t.title}</h1>
        <p className="hint">{t.catalogHint}</p>
        <form onSubmit={submit} role="search">
          <label className="grow">
            {t.searchLabel}
            <span className="search">
              <Search aria-hidden />
              <input type="search" value={form.text} placeholder={t.searchPlaceholder} maxLength={200}
                onChange={(e) => setForm({ ...form, text: e.target.value })} />
            </span>
          </label>
          <label>
            {t.language}
            <select value={form.language} onChange={(e) => setForm({ ...form, language: e.target.value })}>
              <option value="">{t.anyLanguage}</option>
              {withCurrent(LANGUAGES, form.language).map((l) => <option key={l}>{l}</option>)}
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
              {withCurrent(STARS, form.minStars).map((s) => <option key={s} value={s}>{number.format(s)}+</option>)}
            </select>
          </label>
          {form.createdAfter && (
            <label>
              {t.createdAfter}
              <input type="date" value={form.createdAfter} onChange={(e) => setForm({ ...form, createdAfter: e.target.value })} />
            </label>
          )}
          <button type="submit" className="primary">{t.search}</button>
        </form>
      </header>

      <main ref={scroller} aria-busy={loading}>
        <p className="status" role="status">
          {loading ? t.loading : outcome && (unfiltered ? t.homeLists.mostStarred.title : `${number.format(outcome.total)} ${t.results}`)}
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
          <nav className="pages" aria-label={t.page}>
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
