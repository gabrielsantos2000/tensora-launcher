import { ArrowRight } from "lucide-react";
import DotArt from "./DotArt";
import type { Locale, Messages } from "./i18n";
import { artOf, editions, period, type NewsItem } from "./newsData";

const SHOWN = 4;

/** Destaques da última edição: uma notícia grande e as seguintes ao lado. */
export default function HomeNews({ t, locale, onOpen, onAll }: {
  t: Messages; locale: Locale; onOpen: (item: NewsItem) => void; onAll: () => void;
}) {
  const [edition] = editions;
  const [lead, ...others] = [...edition.items.filter((n) => n.highlight), ...edition.items.filter((n) => !n.highlight)].slice(0, SHOWN);
  return (
    <section className="home-news" aria-labelledby="home-news">
      <div className="section-title">
        <div>
          <h2 id="home-news">{t.weekNews}</h2>
          <p className="meta">{period(edition, locale)}</p>
        </div>
        <button type="button" className="quiet" onClick={onAll}>{t.seeAllNews} <ArrowRight aria-hidden /></button>
      </div>
      <div className="front-page">
        <article className="card lead-news">
          <DotArt src={artOf(lead)} />
          <div>
            <p className="meta">{t.newsTopics[lead.topic]} · {lead.source}</p>
            <h3><button type="button" className="cover" onClick={() => onOpen(lead)}>{lead.title[locale]}</button></h3>
            <p className="description">{lead.summary[locale]}</p>
          </div>
        </article>
        <ul>
          {others.map((item) => (
            <li key={item.id}>
              <article className="card side-news">
                <DotArt src={artOf(item)} />
                <div>
                  <p className="meta">{t.newsTopics[item.topic]} · {item.source}</p>
                  <h3><button type="button" className="cover" onClick={() => onOpen(item)}>{item.title[locale]}</button></h3>
                </div>
              </article>
            </li>
          ))}
        </ul>
      </div>
    </section>
  );
}
