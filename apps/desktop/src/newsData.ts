import type { Locale } from "./i18n";

type Text = Record<Locale, string>;

export const TOPICS = ["models", "tools", "openSource", "security", "society", "brazil"] as const;
export type Topic = (typeof TOPICS)[number];

export interface NewsItem {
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
  /** Parágrafos da página da notícia. */
  body: Record<Locale, string[]>;
  /** Fontes usadas além da principal. */
  sources?: { name: string; url: string }[];
}

export interface Edition {
  from: string;
  to: string;
  title: Text;
  intro: Text;
  items: NewsItem[];
}

// `no-inline` porque a CSP não aceita imagens embutidas no código.
const art = import.meta.glob<string>("./editions/art/*.svg", { eager: true, query: "?url&no-inline", import: "default" });
export const artOf = (item: NewsItem) => art[`./editions/art/${item.id}.svg`];

/** Da mais nova para a mais antiga. */
export const editions = Object.values(import.meta.glob<Edition>("./editions/*.json", { eager: true, import: "default" }))
  .sort((a, b) => b.to.localeCompare(a.to));

export function period(edition: Edition, locale: Locale) {
  // Meio-dia evita que o fuso horário troque o dia.
  const day = (date: string) => new Date(`${date}T12:00:00`);
  return new Intl.DateTimeFormat(locale, { day: "numeric", month: "long", year: "numeric" })
    .formatRange(day(edition.from), day(edition.to));
}
