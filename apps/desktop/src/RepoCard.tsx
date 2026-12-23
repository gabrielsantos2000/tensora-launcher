import { Scale, Star } from "lucide-react";
import type { Repo } from "./api";
import type { Locale, Messages } from "./i18n";

export default function RepoCard({ repo, t, locale, onOpen }: { repo: Repo; t: Messages; locale: Locale; onOpen: () => void }) {
  const [owner, name] = repo.fullName.split("/");
  const stars = new Intl.NumberFormat(locale, { notation: "compact", maximumFractionDigits: 1 }).format(repo.stars);
  return (
    <article className="card">
      <div className="head">
        <img src={repo.avatarUrl} alt="" width={40} height={40} loading="lazy" />
        <div className="name">
          <h2 title={repo.fullName}><button type="button" className="cover" onClick={onOpen}>{name}</button></h2>
          <span>{owner}</span>
        </div>
      </div>
      <p className="description">{repo.description ?? t.noDescription}</p>
      <p className="facts">
        <span title={t.stars}><Star aria-hidden /> {stars}</span>
        {repo.language && <span>{repo.language}</span>}
        <span title={t.license}><Scale aria-hidden /> {repo.license ?? t.noLicenseShort}</span>
      </p>
    </article>
  );
}
