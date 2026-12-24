import { BookMarked, Bot, House, LayoutGrid, LoaderCircle, Newspaper, Settings as Gear, BotMessageSquare, Trophy } from "lucide-react";
import { useEffect, useState } from "react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { useAccount } from "./account";
import { getRepo, type Repo, type SearchParams } from "./api";
import mark from "./brand/mark.svg";
import wordmark from "./brand/wordmark.svg";
import Achievements from "./Achievements";
import Agents from "./Agents";
import Assistant from "./Assistant";
import { LevelBadge } from "./Badge";
import Discover from "./Discover";
import Home from "./Home";
import { describe, initialLocale, messages, type Locale } from "./i18n";
import Library, { type Shelf } from "./Library";
import News from "./News";
import { latestItems, type NewsItem } from "./newsData";
import type { NoticeTarget } from "./notices";
import NewsPage from "./NewsPage";
import { useProgress } from "./progress";
import Profile from "./Profile";
import ProjectPage from "./ProjectPage";
import Rewards from "./Rewards";
import Settings from "./Settings";
import { useClones } from "./useClones";
import { FavoritesContext, useFavorites } from "./useFavorites";
import { useNotices } from "./useNotices";
import { useEditions } from "./useEditions";
import { useReleases } from "./useReleases";
import { syncTray } from "./tray";

type Tab = "home" | "catalog" | "library" | "agents" | "achievements" | "news" | "settings" | "profile";

export default function App() {
  const [locale, setLocale] = useState<Locale>(initialLocale);
  const [tab, setTab] = useState<Tab>("home");
  const [repo, setRepo] = useState<Repo | null>(null);
  const [article, setArticle] = useState<NewsItem | null>(null);
  const [newsOpened, setNewsOpened] = useState(false);
  const [newsSeen, setNewsSeen] = useState(() => localStorage.getItem("newsSeen"));
  const [chat, setChat] = useState(() => localStorage.getItem("assistant") === "open");
  const [request, setRequest] = useState<Partial<SearchParams> | null>(null);
  const [openFailed, setOpenFailed] = useState(false);
  const { available, account, setAccount } = useAccount(tab);
  const { progress, rewards, dismiss } = useProgress();
  const favorites = useFavorites();
  const releases = useReleases();
  const { editions, ready } = useEditions();
  const [shelf, setShelf] = useState<Shelf>({ section: "cloned", collection: null });
  const t = messages[locale];
  const notices = useNotices({
    t, locale, edition: ready ? editions[0] : null, releases: releases.releases, rewards, onOpen: openNotice,
    watching: tab === "library" && shelf.section === "releases" && !repo,
    avatarOf: (fullName) => favorites.find(fullName)?.repo.avatarUrl,
  });
  const { clones, start, cancel } = useClones(notices.cloned);

  useEffect(() => {
    document.documentElement.lang = locale;
    localStorage.setItem("locale", locale);
    // Sem a bandeja, fechar a janela encerra o app, como em qualquer programa.
    syncTray(messages[locale]).catch(() => {});
  }, [locale]);

  useEffect(() => localStorage.setItem("assistant", chat ? "open" : "closed"), [chat]);

  useEffect(() => {
    function toggle(event: KeyboardEvent) {
      if (!event.ctrlKey || event.shiftKey || event.altKey || event.key.toLowerCase() !== "l") return;
      event.preventDefault();
      setChat((open) => !open);
    }
    window.addEventListener("keydown", toggle);
    return () => window.removeEventListener("keydown", toggle);
  }, []);

  function go(next: Tab) {
    setTab(next);
    setRepo(null);
    setArticle(null);
    // Quem vê o contador e clica quer as novidades.
    if (next === "library" && releases.unseen > 0) setShelf((s) => ({ ...s, section: "releases" }));
    if (next === "news") {
      setNewsOpened(true);
      localStorage.setItem("newsSeen", editions[0].to);
      setNewsSeen(editions[0].to);
    }
  }

  function openNotice(target: NoticeTarget) {
    if (target.screen === "repo") {
      getRepo(target.fullName).then(setRepo, () => go("library"));
    } else if (target.screen === "releases") {
      go("library");
      setShelf((s) => ({ ...s, section: "releases" }));
    } else if (target.screen === "article") {
      go("news");
      setArticle(latestItems(editions).find((n) => n.id === target.id) ?? null);
    } else {
      go(target.screen);
    }
  }

  function search(params: Partial<SearchParams>) {
    setRequest({ ...params });
    go("catalog");
  }

  function openLink(url: string) {
    setOpenFailed(false);
    openUrl(url).catch(() => setOpenFailed(true));
  }

  const running = Object.values(clones).filter((c) => c.status === "running").length;
  const items = [
    { id: "home", label: t.home, Icon: House },
    { id: "news", label: t.news, Icon: Newspaper },
    { id: "catalog", label: t.title, Icon: LayoutGrid },
    { id: "library", label: t.library, Icon: BookMarked },
    { id: "agents", label: t.agents, Icon: Bot },
    { id: "achievements", label: t.achievements, Icon: Trophy },
    { id: "settings", label: t.settings, Icon: Gear },
  ] as const;

  return (
    <FavoritesContext value={favorites}>
    <div className="app">
      <aside className="sidebar">
        <div className="brand">
          <img className="mark" src={mark} alt="" />
          <img className="wordmark" src={wordmark} alt="Tensora Launcher" />
        </div>
        <nav>
          {items.map(({ id, label, Icon }) => (
            <button key={id} type="button" title={label} aria-current={tab === id ? "page" : undefined} onClick={() => go(id)}>
              <Icon aria-hidden /> <span>{label}</span>
              {id === "news" && newsSeen !== editions[0].to && <b className="unseen">{t.newRelease}</b>}
              {id === "library" && releases.unseen > 0 && <b className="unseen" aria-label={`${t.releases}: ${releases.unseen}`}>{releases.unseen}</b>}
            </button>
          ))}
        </nav>
        {running > 0 && (
          <p className="running" title={`${t.cloning}: ${running}`}>
            <LoaderCircle className="spin" aria-hidden /> <span>{t.cloning}: {running}</span>
          </p>
        )}
        <div className="sidebar-end">
          {account && (
            <button type="button" className="account" title={`${t.profile}: @${account.login}`}
              aria-current={tab === "profile" ? "page" : undefined} onClick={() => go("profile")}>
              <img src={account.avatarUrl} alt="" /> <span>{account.name ?? account.login}</span>
            </button>
          )}
          {progress && (
            <button type="button" className="level-button" onClick={() => go("achievements")}
              title={`${t.level} ${progress.level}: ${progress.xp} / ${progress.nextLevelXp} XP`}>
              <LevelBadge level={progress.level} />
              <span>
                {t.level} {progress.level}
                <progress aria-hidden max={progress.nextLevelXp - progress.levelXp} value={progress.xp - progress.levelXp} />
                <small>{progress.xp} / {progress.nextLevelXp} XP</small>
              </span>
            </button>
          )}
        </div>
      </aside>

      <div className="content">
        {openFailed && <p className="notice toast" role="alert">{t.openFailed}</p>}
        {favorites.error && <p className="notice toast" role="alert">{describe(favorites.error, t, locale)}</p>}
        {/* Início e Catálogo continuam montados para preservar a busca e a rolagem ao voltar. */}
        <Home editions={editions} t={t} locale={locale} hidden={tab !== "home" || repo !== null || article !== null} onOpen={setRepo}
          onNews={setArticle} onAllNews={() => go("news")}
          onSearch={(text) => (text ? search({ text }) : go("catalog"))} />
        <Discover t={t} locale={locale} hidden={tab !== "catalog" || repo !== null} onOpen={setRepo} request={request} />
        {repo && (
          <ProjectPage key={repo.id} repo={repo} clone={clones[repo.fullName]} t={t} locale={locale}
            onBack={() => setRepo(null)} onLink={openLink} onClone={(parent) => void start(repo, parent)}
            onCancel={() => cancel(repo.fullName)} onLibrary={() => go("library")} onAgents={() => go("agents")} onOpen={setRepo} onSearch={search} />
        )}
        {tab === "agents" && !repo && <Agents t={t} locale={locale} />}
        {tab === "achievements" && !repo && <Achievements progress={progress} t={t} locale={locale} />}
        {/* Depois de aberta, a lista continua montada para preservar os filtros e a rolagem. */}
        {newsOpened && <News editions={editions} t={t} locale={locale} hidden={tab !== "news" || repo !== null || article !== null}
          onOpen={setArticle} onLink={openLink} />}
        {article && !repo && <NewsPage key={article.id} item={article} editions={editions} t={t} locale={locale}
          onBack={() => setArticle(null)} onOpen={setArticle} onRepo={setRepo} onLink={openLink} />}
        {tab === "settings" && !repo && <Settings t={t} locale={locale} onLocale={setLocale}
          canLogin={available} account={account} onAccount={setAccount} onLink={openLink} />}
        {tab === "profile" && !repo && (account
          ? <Profile account={account} progress={progress} t={t} locale={locale} onOpen={setRepo} onLink={openLink} onTab={go} />
          : <p className="empty">{t.noAccount}</p>)}
        {tab === "library" && !repo && <Library t={t} locale={locale} shelf={shelf} onShelf={setShelf}
          releases={releases} onOpen={setRepo} onLink={openLink} />}
      </div>
      {!chat && (
        <div className="rail">
          <button type="button" className="quiet icon" onClick={() => setChat(true)} aria-label={t.openAssistant} title={`${t.openAssistant} (Ctrl+L)`}>
            <BotMessageSquare aria-hidden />
          </button>
        </div>
      )}
      {/* Fechado, o painel continua montado para guardar a conversa. */}
      <Assistant t={t} locale={locale} hidden={!chat} onClose={() => setChat(false)}
        onOpen={setRepo} onSearch={search} onAgents={() => go("agents")} />
      <Rewards rewards={rewards} t={t} onDismiss={dismiss} />
    </div>
    </FavoritesContext>
  );
}
