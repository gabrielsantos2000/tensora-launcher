import { ExternalLink, FolderGit2, Newspaper } from "lucide-react";
import { useState } from "react";
import { getRepo, toAppError, type AppError, type Repo } from "./api";
import DotArt from "./DotArt";
import { describe, type Locale, type Messages } from "./i18n";

type Text = Record<Locale, string>;

const TOPICS = ["models", "tools", "openSource", "security", "society", "brazil"] as const;
type Topic = (typeof TOPICS)[number];

interface NewsItem {
  /** Também é o nome da ilustração. */
  id: string;
  topic: Topic;
  highlight?: boolean;
  source: string;
  url: string;
  /** Projeto citado, para abrir no Tensora. */
  repo?: string;
  title: Text;
  summary: Text;
}

interface Edition {
  from: string;
  to: string;
  title: Text;
  intro: Text;
  items: NewsItem[];
}

// `no-inline` porque a CSP não aceita imagens embutidas no código.
const art = import.meta.glob<string>("./editions/art/*.svg", { eager: true, query: "?url&no-inline", import: "default" });

/** Da mais nova para a mais antiga. */
const editions = Object.values(import.meta.glob<Edition>("./editions/*.json", { eager: true, import: "default" }))
  .sort((a, b) => b.to.localeCompare(a.to));

export default function News({ t, locale, onOpen, onLink }: {
  t: Messages; locale: Locale; onOpen: (repo: Repo) => void; onLink: (url: string) => void;
}) {
  const [edition, setEdition] = useState(editions[0]);
  const [topic, setTopic] = useState<Topic | null>(null);
  const [source, setSource] = useState("");
  const [error, setError] = useState<AppError | null>(null);

  // Meio-dia evita que o fuso horário troque o dia.
  const day = (date: string) => new Date(`${date}T12:00:00`);
  const period = (e: Edition) =>
    new Intl.DateTimeFormat(locale, { day: "numeric", month: "long", year: "numeric" }).formatRange(day(e.from), day(e.to));

  function openRepo(fullName: string) {
    setError(null);
    getRepo(fullName).then(onOpen, (e) => setError(toAppError(e)));
  }

  function openEdition(next: Edition) {
    setEdition(next);
    setTopic(null);
    setSource("");
  }

  const filtered = topic !== null || source !== "";
  const matches = edition.items.filter((n) => (!topic || n.topic === topic) && (!source || n.source === source));
  const sources = [...new Set(edition.items.map((n) => n.source))].sort((a, b) => a.localeCompare(b));
  const topics = TOPICS.filter((id) => edition.items.some((n) => n.topic === id));
  const groups = filtered
    ? [{ id: "results", title: `${t.newsResults} (${matches.length})`, items: matches }]
    : [
        { id: "highlights", title: t.highlights, items: edition.items.filter((n) => n.highlight) },
        ...topics.map((id) => ({ id, title: t.newsTopics[id], items: edition.items.filter((n) => n.topic === id && !n.highlight) })),
      ];

  return (
    <div className="view" key={edition.to}>
      <header>
        <h1>{t.news}</h1>
        <p className="hint">{t.newsHint}</p>
      </header>
      <main className="news">
        <section className="card edition">
          <p className="state"><Newspaper aria-hidden /> {t.edition} · {period(edition)}</p>
          <h2>{edition.title[locale]}</h2>
          <p>{edition.intro[locale]}</p>
        </section>
        <div className="news-filters" role="group" aria-label={t.filterNews}>
          <div className="segments">
            <button type="button" aria-pressed={topic === null} onClick={() => setTopic(null)}>{t.allTopics}</button>
            {topics.map((id) => (
              <button key={id} type="button" aria-pressed={topic === id} onClick={() => setTopic(id)}>{t.newsTopics[id]}</button>
            ))}
          </div>
          <select aria-label={t.newsSource} value={source} onChange={(e) => setSource(e.target.value)}>
            <option value="">{t.allSources}</option>
            {sources.map((s) => <option key={s}>{s}</option>)}
          </select>
        </div>
        {error && <p className="notice" role="alert">{describe(error, t, locale)}</p>}

        {filtered && matches.length === 0 && (
          <div className="empty">
            <p>{t.noNews}</p>
            <button type="button" onClick={() => { setTopic(null); setSource(""); }}>{t.clearFilters}</button>
          </div>
        )}
        {groups.filter((group) => group.items.length > 0).map((group) => (
          <section key={group.id} aria-labelledby={`news-${group.id}`}>
            <div className="section-title"><h2 id={`news-${group.id}`}>{group.title}</h2></div>
            <ul className={group.id === "highlights" ? "news-list top-news" : "news-list"}>
              {group.items.map((item) => (
                <li key={item.id} className="card">
                  <DotArt src={art[`./editions/art/${item.id}.svg`]} />
                  <div className="news-text">
                    <p className="meta">{t.newsTopics[item.topic]} · {item.source}</p>
                    <h3>{item.title[locale]}</h3>
                    <p>{item.summary[locale]}</p>
                    <div className="actions">
                      <button type="button" aria-label={`${t.readFull}: ${item.title[locale]}`} onClick={() => onLink(item.url)}>
                        <ExternalLink aria-hidden /> {t.readFull}
                      </button>
                      {item.repo && (
                        <button type="button" aria-label={`${t.viewProject}: ${item.repo}`} onClick={() => openRepo(item.repo!)}>
                          <FolderGit2 aria-hidden /> {t.viewProject}
                        </button>
                      )}
                    </div>
                  </div>
                </li>
              ))}
            </ul>
          </section>
        ))}

        {editions.length > 1 && (
          <section>
            <div className="section-title"><h2>{t.otherEditions}</h2></div>
            <ul className="news-list">
              {editions.filter((e) => e !== edition).map((e) => (
                <li key={e.to} className="card">
                  <div className="news-text">
                    <p className="meta">{period(e)}</p>
                    <h3><button type="button" className="cover" onClick={() => openEdition(e)}>{e.title[locale]}</button></h3>
                  </div>
                </li>
              ))}
            </ul>
          </section>
        )}
      </main>
    </div>
  );
}
