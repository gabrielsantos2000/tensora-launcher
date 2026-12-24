import { BadgeCheck } from "lucide-react";
import type { Repo } from "./api";
import type { Messages } from "./i18n";
import { officialOwner } from "./officialAccounts";

/** Selo de conta oficial. Com `labeled`, mostra também o texto. */
export default function Verified({ repo, t, labeled }: { repo: Repo; t: Messages; labeled?: boolean }) {
  const owner = officialOwner(repo);
  if (!owner) return null;
  const hint = t.verifiedHint.replace("{owner}", owner);
  if (labeled) return <span className="verified" title={hint}><BadgeCheck aria-hidden /> {t.verified}</span>;
  return <BadgeCheck className="verified" role="img" aria-label={hint}><title>{hint}</title></BadgeCheck>;
}
