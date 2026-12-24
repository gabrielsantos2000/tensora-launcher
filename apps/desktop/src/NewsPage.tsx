import { ArrowLeft, ExternalLink, FolderGit2 } from "lucide-react";
import { useState } from "react";
import { getRepo, toAppError, type AppError, type Repo } from "./api";
import DotArt from "./DotArt";
import { describe, type Locale, type Messages } from "./i18n";
import { artOf, editionOf, latestItems, period, shortDay, type Edition, type NewsItem } from "./newsData";
import NewsCard from "./NewsCard";

const RELATED = 3;

export default function NewsPage({ item, editions, t, locale, onBack, onOpen, onRepo, onLink }: {
  item: NewsItem; editions: Edition[]; t: Messages; locale: Locale; onBack: () => void;
  onOpen: (item: NewsItem) => void; onRepo: (repo: Repo) => void; onLink: (url: string) => void;
}) {
  const [error, setError] = useState<AppError | null>(null);
  // Uma edição pode sair do ar com a notícia aberta.
  const edition = editionOf(editions, item);
  const others = (edition?.items ?? []).filter((n) => n.id !== item.id);
  // Primeiro as do mesmo tema; as outras da edição e as dos dias anteriores completam a fileira.
  const related = [
    ...others.filter((n) => n.topic === item.topic), ...others.filter((n) => n.topic !== item.topic),
    ...latestItems(editions.filter((e) => e !== edition)),
  ].slice(0, RELATED);
  const dayOf = (other: NewsItem) => {
    const own = editionOf(editions, other)!;
    return own === edition ? undefined : shortDay(own, locale);
  };

  function openRepo(fullName: string) {
    setError(null);
    getRepo(fullName).then(onRepo, (e) => setError(toAppError(e)));
  }

  return (
    <div className="view">
      <main className="news-page">
        <div className="news-cover">
          <DotArt src={artOf(item)} />
          <button type="button" className="glass" onClick={onBack}><ArrowLeft aria-hidden /> {t.back}</button>
        </div>
        <article className="news-article">
          <p className="meta">{t.newsTopics[item.topic]} · {item.source}{edition && ` · ${period(edition, locale)}`}</p>
          <h1>{item.title[locale]}</h1>
          <p className="news-summary">{item.summary[locale]}</p>
          {item.body[locale].map((text) => <p key={text}>{text}</p>)}
          {item.sources && (
            <p className="meta">
              {t.otherSources}:{" "}
              {item.sources.map((s, i) => (
                <span key={s.url}>{i > 0 && ", "}<button type="button" className="link" onClick={() => onLink(s.url)}>{s.name}</button></span>
              ))}
            </p>
          )}
          <div className="actions">
            <button type="button" className="primary" onClick={() => onLink(item.url)}><ExternalLink aria-hidden /> {t.readFull}</button>
            {item.repo && (
              <button type="button" onClick={() => openRepo(item.repo!)}><FolderGit2 aria-hidden /> {t.viewProject}</button>
            )}
          </div>
          {error && <p className="notice" role="alert">{describe(error, t, locale)}</p>}
        </article>
        <section className="news-related" aria-labelledby="news-related">
          <div className="section-title"><h2 id="news-related">{t.moreNews}</h2></div>
          <ul className="news-list">
            {related.map((n) => <li key={n.id}><NewsCard item={n} day={dayOf(n)} t={t} locale={locale} onOpen={onOpen} onLink={onLink} /></li>)}
          </ul>
        </section>
      </main>
    </div>
  );
}
