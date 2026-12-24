import { ExternalLink } from "lucide-react";
import DotArt from "./DotArt";
import type { Locale, Messages } from "./i18n";
import { artOf, type NewsItem } from "./newsData";

export default function NewsCard({ item, day, t, locale, onOpen, onLink }: {
  item: NewsItem;
  /** Só quando a lista mistura edições. */
  day?: string;
  t: Messages; locale: Locale; onOpen: (item: NewsItem) => void; onLink: (url: string) => void;
}) {
  return (
    <article className="card">
      <DotArt src={artOf(item)} />
      <div className="news-text">
        <p className="meta">{t.newsTopics[item.topic]} · {item.source}{day && ` · ${day}`}</p>
        <h3><button type="button" className="cover" onClick={() => onOpen(item)}>{item.title[locale]}</button></h3>
        <p>{item.summary[locale]}</p>
        <div className="actions">
          <button type="button" aria-label={`${t.readFull}: ${item.title[locale]}`} onClick={() => onLink(item.url)}>
            <ExternalLink aria-hidden /> {t.readFull}
          </button>
        </div>
      </div>
    </article>
  );
}
