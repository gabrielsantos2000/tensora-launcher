import { Plus } from "lucide-react";
import { useContext, useEffect, useRef, useState, type FormEvent } from "react";
import { createCollection, setInCollection, toAppError, type AppError } from "./api";
import { describe, type Locale, type Messages } from "./i18n";
import { FavoritesContext } from "./useFavorites";

/** Escolhe em quais coleções um favorito aparece. Cada marcação vale na hora. */
export default function CollectionsDialog({ fullName, t, locale, onClose }: {
  fullName: string; t: Messages; locale: Locale; onClose: () => void;
}) {
  const store = useContext(FavoritesContext)!;
  const dialog = useRef<HTMLDialogElement>(null);
  const [name, setName] = useState("");
  const [error, setError] = useState<AppError | null>(null);
  const chosen = store.find(fullName)?.collections ?? [];
  useEffect(() => dialog.current!.showModal(), []);

  async function run(action: () => Promise<void>) {
    setError(null);
    try {
      await action();
    } catch (e) {
      setError(toAppError(e));
    }
    await store.reload();
  }

  function create(event: FormEvent) {
    event.preventDefault();
    if (!name.trim()) return;
    void run(async () => {
      await setInCollection(await createCollection(name), fullName, true);
      setName("");
    });
  }

  return (
    <dialog ref={dialog} className="collections" aria-labelledby="collections-title" onCancel={(e) => { e.preventDefault(); onClose(); }}>
      <div>
        <h2 id="collections-title">{t.collections}</h2>
        <p className="meta">{fullName}</p>
      </div>
      {store.collections.length > 0 && (
        <ul className="collection-list">
          {store.collections.map((c) => (
            <li key={c.id}>
              <label className="check">
                <input type="checkbox" checked={chosen.includes(c.id)}
                  onChange={(e) => { const on = e.target.checked; void run(() => setInCollection(c.id, fullName, on)); }} />
                {c.name}
              </label>
            </li>
          ))}
        </ul>
      )}
      <form onSubmit={create}>
        <label className="grow">
          {t.newCollection}
          <input value={name} maxLength={40} placeholder={t.collectionExample} onChange={(e) => setName(e.target.value)} />
        </label>
        <button type="submit" disabled={!name.trim()}><Plus aria-hidden /> {t.create}</button>
      </form>
      {error && <p className="problem" role="alert">{describe(error, t, locale)}</p>}
      <div className="actions"><button type="button" className="primary" onClick={onClose}>{t.close}</button></div>
    </dialog>
  );
}
