import { createContext, useEffect, useState } from "react";
import { addFavorite, getFavorites, removeFavorite, toAppError, type AppError, type FavoritesView, type Repo } from "./api";

const same = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();

/** Favoritos e coleções, compartilhados por todas as telas. */
export function useFavorites() {
  const [view, setView] = useState<FavoritesView>({ favorites: [], collections: [] });
  const [error, setError] = useState<AppError | null>(null);

  const reload = () => getFavorites().then(setView, (e) => setError(toAppError(e)));
  useEffect(() => { void reload(); }, []);

  const find = (fullName: string) => view.favorites.find((f) => same(f.repo.fullName, fullName));
  return {
    ...view,
    error,
    find,
    reload,
    async toggle(repo: Repo) {
      setError(null);
      try {
        await (find(repo.fullName) ? removeFavorite(repo.fullName) : addFavorite(repo));
      } catch (e) {
        setError(toAppError(e));
      }
      await reload();
    },
  };
}

export type FavoritesStore = ReturnType<typeof useFavorites>;
export const FavoritesContext = createContext<FavoritesStore | null>(null);
