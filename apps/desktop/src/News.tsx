import { Newspaper } from "lucide-react";
import { useState } from "react";
import type { Locale, Messages } from "./i18n";
import { editionOf, isDaily, latestItems, period, shortDay, TOPICS, type Edition, type NewsItem, type Topic } from "./newsData";
import NewsCard from "./NewsCard";

export default function News({ editions, t, locale, hidden, onOpen, onLink }: {
  editions: Edition[]; t: Messages; locale: Locale; hidden: boolean; onOpen: (item: NewsItem) => void; onLink: (url: string) => void;
}) {
  // Sem escolha, fica sempre na edição mais nova.
  const [day, setDay] = useState<string | null>(null);
  const [topic, setTopic] = useState<Topic | null>(null);
  const [source, setSource] = useState("");

  function openEdition(next: Edition) {
    setDay(next === editions[0] ? null : next.to);
    setTopic(null);
    setSource("");
  }

  const edition = editions.find((e) => e.to === day) ?? editions[0];
  // Os filtros procuram em todos os dias: uma edição diária tem poucas notícias.
  const all = latestItems(editions);
  const filtered = topic !== null || source !== "";
  const matches = all.filter((n) => (!topic || n.topic === topic) && (!source || n.source === source));
  const sources = [...new Set(all.map((n) => n.source))].sort((a, b) => a.localeCompare(b));
  const topics = TOPICS.filter((id) => all.some((n) => n.topic === id));
  const groups = filtered
    ? [{ id: "results", title: `${t.newsResults} (${matches.length})`, items: matches }]
    : isDaily(edition)
    ? [{ id: "highlights", title: t.dayNews, items: latestItems([edition]) }]
    : [
        { id: "highlights", title: t.highlights, items: edition.items.filter((n) => n.highlight) },
        ...topics.map((id) => ({ id, title: t.newsTopics[id], items: edition.items.filter((n) => n.topic === id && !n.highlight) })),
      ];

  return (
    <div className="view" hidden={hidden}>
      <header>
        <h1>{t.news}</h1>
        <p className="hint">{t.newsHint}</p>
      </header>
      <main className="news">
        {editions.length > 1 && (
          <div className="segments" role="group" aria-label={t.editions}>
            {editions.map((e) => (
              <button key={e.to} type="button" aria-pressed={!filtered && e === edition} onClick={() => openEdition(e)}>{shortDay(e, locale)}</button>
            ))}
          </div>
        )}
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
        {!filtered && (
          <section className="card edition">
            <p className="state"><Newspaper aria-hidden /> {isDaily(edition) ? t.dayEdition : t.weekEdition} · {period(edition, locale)}</p>
            <h2>{edition.title[locale]}</h2>
            <p>{edition.intro[locale]}</p>
          </section>
        )}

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
                <li key={item.id}><NewsCard item={item} day={filtered && editions.length > 1 ? shortDay(editionOf(editions, item)!, locale) : undefined} t={t} locale={locale} onOpen={onOpen} onLink={onLink} /></li>
              ))}
            </ul>
          </section>
        ))}
      </main>
    </div>
  );
}
