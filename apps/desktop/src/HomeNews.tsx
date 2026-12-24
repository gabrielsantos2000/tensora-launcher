import { ArrowRight } from "lucide-react";
import DotArt from "./DotArt";
import type { Locale, Messages } from "./i18n";
import { artOf, editionOf, latestItems, period, shortDay, type Edition, type NewsItem } from "./newsData";

const SHOWN = 4;

/** Uma notícia grande e as seguintes ao lado. Em dia curto, as edições anteriores completam. */
export default function HomeNews({ editions, t, locale, onOpen, onAll }: {
  editions: Edition[]; t: Messages; locale: Locale; onOpen: (item: NewsItem) => void; onAll: () => void;
}) {
  const [edition] = editions;
  const [lead, ...others] = latestItems(editions).slice(0, SHOWN);
  const dayOf = (item: NewsItem) => {
    const own = editionOf(editions, item)!;
    return own === edition ? "" : ` · ${shortDay(own, locale)}`;
  };
  return (
    <section className="home-news" aria-labelledby="home-news">
      <div className="section-title">
        <div>
          <h2 id="home-news">{t.latestNews}</h2>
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
                  <p className="meta">{t.newsTopics[item.topic]} · {item.source}{dayOf(item)}</p>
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
