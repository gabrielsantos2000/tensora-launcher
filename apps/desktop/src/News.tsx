import { Newspaper } from "lucide-react";
import { useState } from "react";
import type { Locale, Messages } from "./i18n";
import { editions, period, TOPICS, type Edition, type NewsItem, type Topic } from "./newsData";
import NewsCard from "./NewsCard";

export default function News({ t, locale, hidden, onOpen, onLink }: {
  t: Messages; locale: Locale; hidden: boolean; onOpen: (item: NewsItem) => void; onLink: (url: string) => void;
}) {
  const [edition, setEdition] = useState(editions[0]);
  const [topic, setTopic] = useState<Topic | null>(null);
  const [source, setSource] = useState("");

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
    <div className="view" key={edition.to} hidden={hidden}>
      <header>
        <h1>{t.news}</h1>
        <p className="hint">{t.newsHint}</p>
      </header>
      <main className="news">
        <section className="card edition">
          <p className="state"><Newspaper aria-hidden /> {t.edition} · {period(edition, locale)}</p>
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
                <li key={item.id}><NewsCard item={item} t={t} locale={locale} onOpen={onOpen} onLink={onLink} /></li>
              ))}
            </ul>
          </section>
        ))}

        {editions.length > 1 && (
          <section>
            <div className="section-title"><h2>{t.otherEditions}</h2></div>
            <ul className="news-list">
              {editions.filter((e) => e !== edition).map((e) => (
                <li key={e.to}>
                  <article className="card">
                    <div className="news-text">
                      <p className="meta">{period(e, locale)}</p>
                      <h3><button type="button" className="cover" onClick={() => openEdition(e)}>{e.title[locale]}</button></h3>
                    </div>
                  </article>
                </li>
              ))}
            </ul>
          </section>
        )}
      </main>
    </div>
  );
}
