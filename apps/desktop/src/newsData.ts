import type { Locale } from "./i18n";

type Text = Record<Locale, string>;

export const TOPICS = ["models", "tools", "openSource", "security", "society", "brazil"] as const;
export type Topic = (typeof TOPICS)[number];

export interface NewsItem {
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
  /** Ilustração em SVG. Só nas edições que vêm da internet. */
  art?: string;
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
const urls = new Map<string, string>();
export function artOf(item: NewsItem) {
  if (!item.art) return art[`./editions/art/${item.id}.svg`];
  if (!urls.has(item.art)) urls.set(item.art, URL.createObjectURL(new Blob([item.art], { type: "image/svg+xml" })));
  return urls.get(item.art)!;
}

/** As que vêm com o app, para a primeira abertura sem internet. */
export const bundled = Object.values(import.meta.glob<Edition>("./editions/*.json", { eager: true, import: "default" }));

export const isDaily = (edition: Edition) => edition.from === edition.to;

const highlightsFirst = (items: NewsItem[]) => [...items.filter((n) => n.highlight), ...items.filter((n) => !n.highlight)];

/** Todas as notícias, da edição mais nova para a mais antiga, com os destaques de cada uma na frente. */
export const latestItems = (editions: Edition[]) => editions.flatMap((e) => highlightsFirst(e.items));

export const editionOf = (editions: Edition[], item: NewsItem) => editions.find((e) => e.items.some((n) => n.id === item.id));

// Meio-dia evita que o fuso horário troque o dia.
const day = (date: string) => new Date(`${date}T12:00:00`);

/** "Hoje", "ontem" ou a data curta. */
export function shortDay(edition: Edition, locale: Locale) {
  if (isDaily(edition)) {
    const today = new Date();
    today.setHours(12, 0, 0, 0);
    const ago = Math.round((today.getTime() - day(edition.to).getTime()) / 86_400_000);
    if (ago === 0 || ago === 1) {
      const name = new Intl.RelativeTimeFormat(locale, { numeric: "auto" }).format(-ago, "day");
      return name[0].toUpperCase() + name.slice(1);
    }
  }
  return new Intl.DateTimeFormat(locale, { day: "numeric", month: "short" }).formatRange(day(edition.from), day(edition.to));
}

export function period(edition: Edition, locale: Locale) {
  return new Intl.DateTimeFormat(locale, { day: "numeric", month: "long", year: "numeric" })
    .formatRange(day(edition.from), day(edition.to));
}
