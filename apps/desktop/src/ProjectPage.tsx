import {
  ArrowLeft, Bot, CircleAlert, CircleCheck, Code, Download, ExternalLink, FolderOpen, FolderPlus, Globe, Star,
} from "lucide-react";
import { useContext, useEffect, useState } from "react";
import {
  getCloneParent, getLibrary, getReadme, openInEditor, pickFolder, toAppError,
  type AppError, type CloneProgress, type LibraryItem, type Repo, type SearchParams,
} from "./api";
import CollectionsDialog from "./CollectionsDialog";
import Explain from "./Explain";
import FavoriteButton from "./FavoriteButton";
import { describe, type Locale, type Messages } from "./i18n";
import Readme from "./Readme";
import RepoAside from "./RepoAside";
import Similar from "./Similar";
import { AGENT_NAMES, openInAgent } from "./skills";
import SkillsPanel from "./SkillsPanel";
import type { CloneState } from "./useClones";
import { FavoritesContext } from "./useFavorites";
import { useTools } from "./useTools";
import Verified from "./Verified";

interface Props {
  repo: Repo;
  clone: CloneState | undefined;
  t: Messages;
  locale: Locale;
  onBack: () => void;
  onLink: (url: string) => void;
  onClone: (parent: string) => void;
  onCancel: () => void;
  onLibrary: () => void;
  onAgents: () => void;
  onOpen: (repo: Repo) => void;
  onSearch: (params: Partial<SearchParams>) => void;
}

export default function ProjectPage(props: Props) {
  const { repo, clone, t, locale, onBack, onLink, onClone, onCancel, onLibrary, onAgents, onOpen, onSearch } = props;
  const [readme, setReadme] = useState<string | null | undefined>();
  const [readmeError, setReadmeError] = useState<AppError | null>(null);
  const [parent, setParent] = useState<string | null>(null);
  const [cloned, setCloned] = useState<LibraryItem | null>(null);
  const [actionError, setActionError] = useState<AppError | null>(null);
  const [organizing, setOrganizing] = useState(false);
  const favorite = useContext(FavoritesContext)!.find(repo.fullName) !== undefined;
  const [owner, name] = repo.fullName.split("/");
  const fail = (e: unknown) => setActionError(toAppError(e));
  const tools = useTools(fail);

  useEffect(() => {
    let current = true;
    getReadme(repo.fullName).then(
      (html) => current && setReadme(html),
      (e) => current && setReadmeError(toAppError(e)),
    );
    getCloneParent().then((p) => current && setParent((chosen) => chosen ?? p), () => {});
    return () => { current = false; };
  }, [repo.fullName]);

  useEffect(() => {
    let current = true;
    getLibrary().then(
      (all) => current && setCloned(all.find((p) => p.exists && p.fullName === repo.fullName) ?? null), () => {},
    );
    return () => { current = false; };
  }, [repo.fullName, clone?.status]);

  async function choose() {
    setActionError(null);
    try {
      const folder = await pickFolder(parent);
      if (folder) setParent(folder);
    } catch (e) {
      fail(e);
    }
  }

  function open(action: () => Promise<void>) {
    setActionError(null);
    action().catch(fail);
  }

  const separator = parent?.includes("\\") ? "\\" : "/";
  const target = parent && `${parent.replace(/[\\/]+$/, "")}${separator}${name}`;
  const error = actionError ?? (clone?.status === "failed" ? clone.error : null);
  const { agent, editors } = tools;

  return (
    <div className="view">
      <main className="repo-page">
        <section className="banner">
          <img className="banner-art" src={repo.avatarUrl} alt="" />
          <div className="banner-top">
            <button type="button" className="glass" onClick={onBack}><ArrowLeft aria-hidden /> {t.back}</button>
            <div className="actions">
              {favorite && (
                <button type="button" className="glass" onClick={() => setOrganizing(true)}><FolderPlus aria-hidden /> {t.collections}</button>
              )}
              <FavoriteButton repo={repo} t={t} labeled />
            </div>
          </div>
          <div className="head title">
            <img src={repo.avatarUrl} alt="" width={88} height={88} />
            <div className="name">
              <h1>{name}</h1>
              <p className="facts">
                <span>{owner}</span>
                <Verified repo={repo} t={t} labeled />
                <span title={t.stars}><Star aria-hidden /> {repo.stars.toLocaleString(locale)}</span>
                {repo.language && <span>{repo.language}</span>}
              </p>
            </div>
          </div>
          <div className="dock" role="group" aria-label={t.cloneTitle}>
            {clone?.status === "running" ? (
              <Progress clone={clone} t={t} locale={locale} onCancel={onCancel} />
            ) : (
              <>
                <div className="dock-text">
                  {cloned ? (
                    <><strong className="success"><CircleCheck aria-hidden /> {t.inLibrary}</strong><code title={cloned.path}>{cloned.path}</code></>
                  ) : target ? (
                    <><strong>{t.willCreate}</strong><code title={target}>{target}</code></>
                  ) : <strong>{t.noFolder}</strong>}
                </div>
                <div className="actions">
                  {repo.homepage && (
                    <button type="button" title={repo.homepage} onClick={() => onLink(repo.homepage!)}><Globe aria-hidden /> {t.website}</button>
                  )}
                  <button type="button" onClick={() => onLink(repo.url)}><ExternalLink aria-hidden /> {t.open}</button>
                  {cloned ? (
                    <>
                      {agent && (
                        <button type="button" title={AGENT_NAMES[agent]} onClick={() => open(() => openInAgent(cloned.id, agent))}>
                          <Bot aria-hidden /> {t.openAgent}
                        </button>
                      )}
                      <button type="button" className="primary" disabled={!editors.selected}
                        onClick={() => open(() => openInEditor(cloned.id))}><Code aria-hidden /> {t.openEditor}</button>
                    </>
                  ) : (
                    <>
                      <button type="button" className={parent ? "" : "primary"} onClick={() => void choose()}>
                        <FolderOpen aria-hidden /> {parent ? t.changeFolder : t.chooseFolder}
                      </button>
                      {parent && (
                        <button type="button" className="primary" onClick={() => { setActionError(null); onClone(parent); }}>
                          <Download aria-hidden /> {t.clone}
                        </button>
                      )}
                    </>
                  )}
                </div>
              </>
            )}
          </div>
        </section>

        <div role="status" className="banner-status">
          {clone?.status === "done" && (
            <p className="success"><CircleCheck aria-hidden /> {t.cloned}{" "}
              <button type="button" className="link" onClick={onLibrary}>{t.seeLibrary}</button>
            </p>
          )}
          {error && <p className="problem"><CircleAlert aria-hidden /> {describe(error, t, locale)}</p>}
        </div>

        <div className="repo-grid">
          <div className="repo-main">
            <section className="card">
              <p className="lead">{repo.description ?? t.noDescription}</p>
              {repo.topics.length > 0 && (
                <ul className="chips" aria-label={t.topics}>
                  {repo.topics.map((topic) => (
                    <li key={topic}><button type="button" onClick={() => onSearch({ topic })}>{topic}</button></li>
                  ))}
                </ul>
              )}
            </section>
            {readme && tools.agent && (
              <Explain key={tools.agent} fullName={repo.fullName} agent={tools.agent} tools={tools} t={t} locale={locale} />
            )}
            <SkillsPanel fullName={repo.fullName} t={t} locale={locale} onAgents={onAgents} />
            {readmeError ? <p className="notice">{describe(readmeError, t, locale)}</p>
              : readme === undefined ? <div className="skeleton tall" role="status" aria-label={t.readmeLoading} />
              : readme === null ? <p className="card meta">{t.readmeMissing}</p>
              : <Readme html={readme} fullName={repo.fullName} t={t} onLink={onLink} />}
            <Similar repo={repo} t={t} locale={locale} onOpen={onOpen} />
          </div>
          <RepoAside repo={repo} t={t} locale={locale} onLink={onLink} />
        </div>
      </main>
      {organizing && <CollectionsDialog fullName={repo.fullName} t={t} locale={locale} onClose={() => setOrganizing(false)} />}
    </div>
  );
}

function Progress({ clone, t, locale, onCancel }: {
  clone: Extract<CloneState, { status: "running" }>; t: Messages; locale: Locale; onCancel: () => void;
}) {
  const p = clone.progress;
  const known = p.phase !== "connecting" && p.total > 0;
  return (
    <>
      <div className="dock-text">
        <strong>{clone.cancelling ? t.cancelling : progressLabel(p, t, locale)}</strong>
        <progress aria-label={t.clone} value={known ? p.done / p.total : undefined} />
      </div>
      <button type="button" disabled={clone.cancelling} onClick={onCancel}>{t.cancel}</button>
    </>
  );
}

export function progressLabel(p: CloneProgress, t: Messages, locale: Locale): string {
  if (p.phase === "connecting" || p.total === 0) return t.connecting;
  const percent = new Intl.NumberFormat(locale, { style: "percent" }).format(p.done / p.total);
  return p.phase === "receiving"
    ? `${t.receiving}: ${percent} (${formatSize(p.bytes, locale)})`
    : `${t.writing}: ${percent}`;
}

export function formatSize(bytes: number, locale: Locale): string {
  const units = ["kilobyte", "megabyte", "gigabyte"];
  let value = bytes / 1000;
  let unit = 0;
  while (value >= 1000 && unit < units.length - 1) {
    value /= 1000;
    unit++;
  }
  return new Intl.NumberFormat(locale, { style: "unit", unit: units[unit], maximumFractionDigits: 1 }).format(value);
}
