import { Bot, CircleAlert, CircleCheck, Code, FolderOpen, RefreshCw, Trash2 } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import {
  checkUpdate, chooseEditor, forgetProject, getEditors, getLibrary, getProjectSize, openFolder,
  openInEditor, toAppError, trashProject, updateProject,
  type AppError, type EditorChoice, type LibraryItem, type UpdateStatus,
} from "./api";
import { describe, type Locale, type Messages } from "./i18n";
import { formatSize } from "./ProjectPage";
import { AGENT_NAMES, getAgents, openInAgent, type AgentId } from "./skills";

export default function Library({ t, locale }: { t: Messages; locale: Locale }) {
  const [items, setItems] = useState<LibraryItem[] | null>(null);
  const [editors, setEditors] = useState<EditorChoice>({ installed: [], selected: null });
  const [agents, setAgents] = useState<AgentId[]>([]);
  const [chosenAgent, setChosenAgent] = useState(localStorage.getItem("agent"));
  const agent = agents.find((a) => a === chosenAgent) ?? agents[0] ?? null;
  const [error, setError] = useState<AppError | null>(null);
  const [removing, setRemoving] = useState<LibraryItem | null>(null);

  const fail = (e: unknown) => setError(toAppError(e));
  const reload = () => getLibrary().then(setItems, fail);

  useEffect(() => {
    void reload();
    getEditors().then(setEditors, fail);
    getAgents().then((list) => setAgents(list.filter((a) => a.command).map((a) => a.agent)), fail);
  }, []);

  async function pickEditor(id: string) {
    setError(null);
    try {
      await chooseEditor(id);
      setEditors({ ...editors, selected: id });
    } catch (e) {
      fail(e);
    }
  }

  return (
    <div className="view">
      <header className="split">
        <div>
          <h1>{t.library}</h1>
          <p className="hint">{t.libraryHint}</p>
        </div>
        <div className="tools">
        <label className="editor">
          {t.agent}
          <select disabled={!agent} value={agent ?? ""}
            onChange={(e) => { localStorage.setItem("agent", e.target.value); setChosenAgent(e.target.value); }}>
            {!agent && <option value="">{t.noAgent}</option>}
            {agents.map((a) => <option key={a} value={a}>{AGENT_NAMES[a]}</option>)}
          </select>
        </label>
        <label className="editor">
          {t.editor}
          <select disabled={!editors.installed.length} value={editors.selected ?? ""}
            onChange={(e) => void pickEditor(e.target.value)}>
            {!editors.installed.length && <option value="">{t.noEditor}</option>}
            {editors.installed.map((e) => <option key={e.id} value={e.id}>{e.name}</option>)}
          </select>
        </label>
        </div>
      </header>
      <main>
        {error && <p className="notice" role="alert">{describe(error, t, locale)}</p>}
        {items?.length === 0 && <p className="empty">{t.libraryEmpty}</p>}
        <ul className="library">
          {items?.map((item) => (
            <li key={item.id}>
              <Row item={item} t={t} locale={locale} hasEditor={editors.selected !== null} agent={agent}
                onUsed={reload} onRemove={() => setRemoving(item)} />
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

function Row({ item, t, locale, hasEditor, agent, onUsed, onRemove }: {
  item: LibraryItem; t: Messages; locale: Locale; hasEditor: boolean; agent: AgentId | null; onUsed: () => void; onRemove: () => void;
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

  const date = (s: number) => new Date(s * 1000).toLocaleDateString(locale);
  const facts = [
    item.language,
    size !== null && formatSize(size, locale),
    item.lastUsedAt ? `${t.lastUsed} ${date(item.lastUsedAt)}` : t.neverUsed,
  ];

  return (
    <article className="card">
      <div className="name">
        <h2>{item.fullName}</h2>
        <span title={item.path}>{item.path}</span>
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
