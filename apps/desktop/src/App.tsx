import { useEffect, useState } from "react";
import { openUrl } from "@tauri-apps/plugin-opener";
import type { Repo } from "./api";
import Discover from "./Discover";
import { initialLocale, messages, type Locale } from "./i18n";
import Library from "./Library";
import ProjectPage from "./ProjectPage";
import { useClones } from "./useClones";

export default function App() {
  const [locale, setLocale] = useState<Locale>(initialLocale);
  const [tab, setTab] = useState<"discover" | "library">("discover");
  const [repo, setRepo] = useState<Repo | null>(null);
  const [openFailed, setOpenFailed] = useState(false);
  const { clones, start, cancel } = useClones();
  const t = messages[locale];

  useEffect(() => {
    document.documentElement.lang = locale;
    localStorage.setItem("locale", locale);
  }, [locale]);

  function go(next: typeof tab) {
    setTab(next);
    setRepo(null);
  }

  function openLink(url: string) {
    setOpenFailed(false);
    openUrl(url).catch(() => setOpenFailed(true));
  }

  const running = Object.values(clones).filter((c) => c.status === "running").length;

  return (
    <div className="app">
      <div className="bar">
        <nav className="tabs">
          <button type="button" aria-current={tab === "discover" ? "page" : undefined} onClick={() => go("discover")}>{t.title}</button>
          <button type="button" aria-current={tab === "library" ? "page" : undefined} onClick={() => go("library")}>{t.library}</button>
        </nav>
        {running > 0 && <span className="meta">{t.receiving}: {running}</span>}
        <button type="button" className="quiet" lang={locale === "en" ? "pt-BR" : "en"}
          onClick={() => setLocale(locale === "en" ? "pt-BR" : "en")}>
          {locale === "en" ? "Português" : "English"}
        </button>
      </div>
      {openFailed && <p className="notice toast" role="alert">{t.openFailed}</p>}

      {/* Continua montada para preservar a busca e a rolagem ao voltar. */}
      <Discover t={t} locale={locale} hidden={tab !== "discover" || repo !== null} onOpen={setRepo} />
      {tab === "discover" && repo && (
        <ProjectPage key={repo.id} repo={repo} clone={clones[repo.fullName]} t={t} locale={locale}
          onBack={() => setRepo(null)} onLink={openLink} onClone={(parent) => void start(repo, parent)}
          onCancel={() => cancel(repo.fullName)} onLibrary={() => go("library")} />
      )}
      {tab === "library" && <Library t={t} locale={locale} />}
    </div>
  );
}
