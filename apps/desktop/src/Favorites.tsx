import { FolderPlus, Pencil, Trash2 } from "lucide-react";
import { useContext, useEffect, useRef, useState, type FormEvent } from "react";
import {
  addFavorite, getRepo, removeCollection, renameCollection, toAppError, type AppError, type Collection, type Repo,
} from "./api";
import CollectionsDialog from "./CollectionsDialog";
import { describe, type Locale, type Messages } from "./i18n";
import RepoCard from "./RepoCard";
import { FavoritesContext } from "./useFavorites";

export default function Favorites({ t, locale, collection, onCollection, onOpen }: {
  t: Messages; locale: Locale; collection: number | null; onCollection: (id: number | null) => void; onOpen: (repo: Repo) => void;
}) {
  const { favorites, collections, reload } = useContext(FavoritesContext)!;
  const [organizing, setOrganizing] = useState<string | null>(null);
  const [editing, setEditing] = useState<"rename" | "remove" | null>(null);
  const current = collections.find((c) => c.id === collection);
  const shown = current ? favorites.filter((f) => f.collections.includes(current.id)) : favorites;

  /** Abre com os dados de agora; sem internet, com os guardados. */
  async function open(saved: Repo) {
    const current = await getRepo(saved.fullName).catch(() => null);
    onOpen(current ?? saved);
    if (current) await addFavorite(current).then(reload, () => {});
  }

  if (!favorites.length && !collections.length) return <p className="empty">{t.noFavorites}</p>;
  return (
    <>
      <div className="collection-bar">
        <div className="chips" role="group" aria-label={t.collections}>
          <button type="button" aria-pressed={!current} onClick={() => onCollection(null)}>{t.allFavorites} <span>{favorites.length}</span></button>
          {collections.map((c) => (
            <button key={c.id} type="button" aria-pressed={c === current} onClick={() => onCollection(c.id)}>
              {c.name} <span>{favorites.filter((f) => f.collections.includes(c.id)).length}</span>
            </button>
          ))}
        </div>
        {current && (
          <div className="actions">
            <button type="button" className="quiet" onClick={() => setEditing("rename")}><Pencil aria-hidden /> {t.rename}</button>
            <button type="button" className="quiet" onClick={() => setEditing("remove")}><Trash2 aria-hidden /> {t.deleteCollection}</button>
          </div>
        )}
      </div>
      {shown.length === 0 && <p className="empty">{current ? t.emptyCollection : t.noFavorites}</p>}
      <ul className="repos">
        {shown.map(({ repo }) => (
          <li key={repo.fullName}>
            <RepoCard repo={repo} t={t} locale={locale} onOpen={() => void open(repo)}>
              <button type="button" className="quiet icon" title={t.collections} aria-label={`${t.collections}: ${repo.fullName}`}
                onClick={() => setOrganizing(repo.fullName)}><FolderPlus aria-hidden /></button>
            </RepoCard>
          </li>
        ))}
      </ul>
      {organizing && <CollectionsDialog fullName={organizing} t={t} locale={locale} onClose={() => setOrganizing(null)} />}
      {current && editing && (
        <EditDialog collection={current} removing={editing === "remove"} t={t} locale={locale}
          onClose={(changed) => { setEditing(null); if (changed) void reload(); }} />
      )}
    </>
  );
}

function EditDialog({ collection, removing, t, locale, onClose }: {
  collection: Collection; removing: boolean; t: Messages; locale: Locale; onClose: (changed: boolean) => void;
}) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [name, setName] = useState(collection.name);
  const [error, setError] = useState<AppError | null>(null);
  useEffect(() => dialog.current!.showModal(), []);

  function submit(event: FormEvent) {
    event.preventDefault();
    setError(null);
    (removing ? removeCollection(collection.id) : renameCollection(collection.id, name))
      .then(() => onClose(true), (e) => setError(toAppError(e)));
  }

  return (
    <dialog ref={dialog} aria-labelledby="edit-title" onCancel={(e) => { e.preventDefault(); onClose(false); }}>
      <h2 id="edit-title">{removing ? `${t.deleteCollection}: ${collection.name}` : t.rename}</h2>
      {removing && <p className="meta">{t.deleteCollectionHint}</p>}
      <form onSubmit={submit}>
        {!removing && <input autoFocus aria-label={t.newCollection} value={name} maxLength={40} onChange={(e) => setName(e.target.value)} />}
        {error && <p className="problem" role="alert">{describe(error, t, locale)}</p>}
        <div className="actions">
          <button type="submit" className={removing ? "danger" : "primary"} disabled={!removing && !name.trim()}>
            {removing ? t.deleteCollection : t.save}
          </button>
          <button type="button" className="quiet" onClick={() => onClose(false)}>{t.cancel}</button>
        </div>
      </form>
    </dialog>
  );
}
