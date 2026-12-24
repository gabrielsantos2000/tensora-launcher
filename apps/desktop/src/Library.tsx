import { BookOpen, Bot, CircleAlert, CircleCheck, Code, FolderOpen, RefreshCw, Trash2 } from "lucide-react";
import { useContext, useEffect, useRef, useState } from "react";
import {
  checkUpdate, forgetProject, getLibrary, getProjectSize, getRepo, openFolder,
  openInEditor, toAppError, trashProject, updateProject,
  type AppError, type LibraryItem, type Repo, type UpdateStatus,
} from "./api";
import Favorites from "./Favorites";
import { describe, type Locale, type Messages } from "./i18n";
import { formatSize } from "./ProjectPage";
import Releases from "./Releases";
import { AGENT_NAMES, openInAgent, type AgentId } from "./skills";
import { AgentSelect, EditorSelect } from "./ToolSelects";
import { FavoritesContext } from "./useFavorites";
import type { ReleasesStore } from "./useReleases";
import { useTools } from "./useTools";

/** O que estava aberto na Biblioteca. Fica no App para continuar igual ao voltar de um projeto. */
export interface Shelf {
  section: "cloned" | "favorites" | "releases";
  collection: number | null;
}

export default function Library({ t, locale, shelf, onShelf, releases, onOpen, onLink }: {
  t: Messages; locale: Locale; shelf: Shelf; onShelf: (shelf: Shelf) => void; releases: ReleasesStore;
  onOpen: (repo: Repo) => void; onLink: (url: string) => void;
}) {
  const { favorites } = useContext(FavoritesContext)!;
  const [items, setItems] = useState<LibraryItem[] | null>(null);
  const [error, setError] = useState<AppError | null>(null);
  const [removing, setRemoving] = useState<LibraryItem | null>(null);

  const fail = (e: unknown) => setError(toAppError(e));
  const tools = useTools(fail);
  const reload = () => getLibrary().then(setItems, fail);

  useEffect(() => { void reload(); }, []);

  const sections = [
    { id: "cloned", label: t.clonedTab, count: items?.length ?? 0 },
    { id: "favorites", label: t.favorites, count: favorites.length },
    { id: "releases", label: t.releases, count: releases.unseen },
  ] as const;

  return (
    <div className="view">
      <header className="split">
        <div>
          <h1>{t.library}</h1>
          <p className="hint">{t.libraryHint}</p>
        </div>
        {shelf.section === "cloned" && <div className="tools">
          <label className="editor">{t.agent} <AgentSelect tools={tools} t={t} /></label>
          <label className="editor">{t.editor} <EditorSelect tools={tools} t={t} /></label>
        </div>}
      </header>
      <main>
        {error && <p className="notice" role="alert">{describe(error, t, locale)}</p>}
        <div className="segments shelf" role="group" aria-label={t.library}>
          {sections.map(({ id, label, count }) => (
            <button key={id} type="button" aria-pressed={shelf.section === id} onClick={() => onShelf({ ...shelf, section: id })}>
              {label} {count > 0 && <span className="count">{count}</span>}
            </button>
          ))}
        </div>
        {shelf.section === "favorites" && (
          <Favorites t={t} locale={locale} collection={shelf.collection} onCollection={(collection) => onShelf({ ...shelf, collection })} onOpen={onOpen} />
        )}
        {shelf.section === "releases" && (
          <Releases store={releases} tools={tools} t={t} locale={locale} onOpen={onOpen} onLink={onLink} />
        )}
        {shelf.section === "cloned" && items?.length === 0 && <p className="empty">{t.libraryEmpty}</p>}
        <ul className="library" hidden={shelf.section !== "cloned"}>
          {items?.map((item) => (
            <li key={item.id}>
              <Row item={item} t={t} locale={locale} hasEditor={tools.editors.selected !== null} agent={tools.agent}
                onOpen={onOpen} onUsed={reload} onRemove={() => setRemoving(item)} />
            </li>
          ))}
        </ul>
      </main>
      {removing && (
        <RemoveDialog item={removing} t={t} locale={locale}
          onClose={(changed) => { setRemoving(null); if (changed) void reload(); }} />
      )}
    </div>
  );
}

function Row({ item, t, locale, hasEditor, agent, onOpen, onUsed, onRemove }: {
  item: LibraryItem; t: Messages; locale: Locale; hasEditor: boolean; agent: AgentId | null;
  onOpen: (repo: Repo) => void; onUsed: () => void; onRemove: () => void;
}) {
  const [size, setSize] = useState<number | null>(null);
  const [update, setUpdate] = useState<UpdateStatus>("unknown");
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<AppError | "updated" | null>(null);

  useEffect(() => {
    if (!item.exists) return;
    let current = true;
    getProjectSize(item.id).then((s) => current && setSize(s), () => {});
    // Sem internet, simplesmente não há aviso de atualização.
    checkUpdate(item.id).then((u) => current && setUpdate(u), () => {});
    return () => { current = false; };
  }, [item.id, item.exists]);

  async function act(action: () => Promise<void>, done?: () => void) {
    setMessage(null);
    setBusy(true);
    try {
      await action();
      done?.();
    } catch (e) {
      setMessage(toAppError(e));
    }
    setBusy(false);
  }

  const view = () => void act(async () => onOpen(await getRepo(item.fullName)));
  const date = (s: number) => new Date(s * 1000).toLocaleDateString(locale);
  const facts = [
    item.language,
    size !== null && formatSize(size, locale),
    item.lastUsedAt ? `${t.lastUsed} ${date(item.lastUsedAt)}` : t.neverUsed,
  ];

  return (
    <article className="card">
      <div className="head">
        <img src={`https://github.com/${item.fullName.split("/")[0]}.png?size=96`} alt="" width={48} height={48} loading="lazy" />
        <div className="name">
          <h2>
            <button type="button" className="cover" disabled={busy} title={item.path} onClick={view}>{item.fullName}</button>
          </h2>
          <span>{item.path}</span>
        </div>
      </div>
      {item.exists ? <p className="meta">{facts.filter(Boolean).join(" · ")}</p>
        : <p className="problem"><CircleAlert aria-hidden /> {t.missing}</p>}
      <div className="actions">
        {item.exists && (
          <>
            <button type="button" className="primary" disabled={busy || !hasEditor}
              onClick={() => void act(() => openInEditor(item.id), onUsed)}><Code aria-hidden /> {t.openEditor}</button>
            {agent && (
              <button type="button" disabled={busy} title={AGENT_NAMES[agent]}
                onClick={() => void act(() => openInAgent(item.id, agent), onUsed)}><Bot aria-hidden /> {t.openAgent}</button>
            )}
            <button type="button" disabled={busy}
              onClick={() => void act(() => openFolder(item.id), onUsed)}><FolderOpen aria-hidden /> {t.openFolder}</button>
          </>
        )}
        <button type="button" disabled={busy}
          onClick={view}><BookOpen aria-hidden /> {t.viewRepo}</button>
        <button type="button" className="quiet" disabled={busy} onClick={onRemove}><Trash2 aria-hidden /> {t.remove}</button>
        {update === "available" && (
          <span className="update">
            {t.updateAvailable}
            <button type="button" disabled={busy} onClick={() => void act(() => updateProject(item.id), () => {
              setUpdate("upToDate");
              setMessage("updated");
            })}><RefreshCw className={busy ? "spin" : ""} aria-hidden /> {busy ? t.updating : t.update}</button>
          </span>
        )}
      </div>
      <div role="status">
        {message === "updated" ? <p className="success"><CircleCheck aria-hidden /> {t.updatedNow}</p>
          : message && <p className="problem"><CircleAlert aria-hidden /> {describe(message, t, locale)}</p>}
      </div>
    </article>
  );
}

function RemoveDialog({ item, t, locale, onClose }: {
  item: LibraryItem; t: Messages; locale: Locale; onClose: (changed: boolean) => void;
}) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<AppError | null>(null);
  useEffect(() => dialog.current!.showModal(), []);

  async function run(action: (id: number) => Promise<void>) {
    setBusy(true);
    setError(null);
    try {
      await action(item.id);
      onClose(true);
    } catch (e) {
      setError(toAppError(e));
      setBusy(false);
    }
  }

  return (
    <dialog ref={dialog} aria-labelledby="remove-title"
      onCancel={(e) => { e.preventDefault(); if (!busy) onClose(false); }}>
      <h2 id="remove-title">{t.removeQuestion} {item.fullName}?</h2>
      <p className="path"><code>{item.path}</code></p>
      {item.exists && <p className="meta">{t.removeHint}</p>}
      {error && <p className="problem" role="alert">{describe(error, t, locale)}</p>}
      <div className="actions">
        <button type="button" autoFocus disabled={busy} onClick={() => void run(forgetProject)}>{t.removeKeep}</button>
        {item.exists && (
          <button type="button" className="danger" disabled={busy} onClick={() => void run(trashProject)}>{t.removeTrash}</button>
        )}
        <button type="button" className="quiet" disabled={busy} onClick={() => onClose(false)}>{t.cancel}</button>
      </div>
    </dialog>
  );
}
