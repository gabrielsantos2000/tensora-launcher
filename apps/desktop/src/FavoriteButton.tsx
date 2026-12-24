import { Heart } from "lucide-react";
import { useContext } from "react";
import type { Repo } from "./api";
import type { Messages } from "./i18n";
import { FavoritesContext } from "./useFavorites";

/** Coração do cartão. Com `labeled`, vira o botão da página do projeto. */
export default function FavoriteButton({ repo, t, labeled }: { repo: Repo; t: Messages; labeled?: boolean }) {
  const store = useContext(FavoritesContext)!;
  const on = store.find(repo.fullName) !== undefined;
  const label = on ? t.unfavorite : t.favorite;
  return (
    <button type="button" className={`heart ${labeled ? "glass" : "quiet icon"}`} aria-pressed={on} title={label}
      aria-label={labeled ? undefined : `${label}: ${repo.fullName}`} onClick={() => void store.toggle(repo)}>
      <Heart aria-hidden /> {labeled && (on ? t.favorited : t.favorite)}
    </button>
  );
}
