import {
  Archive, CalendarDays, ChevronUp, CircleDot, Code, GitFork, HardDrive, History, Scale, Star, Tag, type LucideIcon,
} from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { getRepoDetails, toAppError, type AppError, type Repo, type RepoDetails } from "./api";
import { describe, type Locale, type Messages } from "./i18n";
import { formatSize } from "./ProjectPage";

const SHOWN_LANGUAGES = 5;

export default function RepoAside({ repo, t, locale, onLink }: {
  repo: Repo; t: Messages; locale: Locale; onLink: (url: string) => void;
}) {
  const [details, setDetails] = useState<RepoDetails | null>(null);
  const [error, setError] = useState<AppError | null>(null);

  useEffect(() => {
    let current = true;
    getRepoDetails(repo.fullName).then((d) => current && setDetails(d), (e) => current && setError(toAppError(e)));
    return () => { current = false; };
  }, [repo.fullName]);

  const number = (n: number) => n.toLocaleString(locale);
  const date = (s: string) => new Date(s).toLocaleDateString(locale);
  const total = details?.languages.reduce((sum, l) => sum + l.bytes, 0) ?? 0;
  const languages = details?.languages.slice(0, SHOWN_LANGUAGES).map((l) => ({ ...l, share: l.bytes / total })).filter((l) => l.share > 0.0005) ?? [];
  const rest = 1 - languages.reduce((sum, l) => sum + l.share, 0);
  if (rest > 0.0005 && languages.length) languages.push({ name: t.otherLanguages, bytes: 0, share: rest });
  const percent = new Intl.NumberFormat(locale, { style: "percent", maximumFractionDigits: 1 });

  return (
    <aside className="aside">
      <Panel title={t.statistics}>
        <dl className="numbers">
          <Fact Icon={Star} label={t.stars}>{number(repo.stars)}</Fact>
          <Fact Icon={GitFork} label="Forks">{number(repo.forks)}</Fact>
          <Fact Icon={CircleDot} label={t.openIssues}>{number(repo.openIssues)}</Fact>
        </dl>
      </Panel>
      <Panel title={t.about}>
        <dl className="numbers">
          <Fact Icon={Code} label={t.language}>{repo.language ?? "—"}</Fact>
          <Fact Icon={Scale} label={t.license}>{repo.license ?? t.noLicenseShort}</Fact>
          <Fact Icon={HardDrive} label={t.repoSize}>{formatSize(repo.sizeKb * 1024, locale)}</Fact>
          {repo.createdAt && <Fact Icon={CalendarDays} label={t.createdOn}>{date(repo.createdAt)}</Fact>}
          {repo.pushedAt && <Fact Icon={History} label={t.updated}>{date(repo.pushedAt)}</Fact>}
          {repo.archived && <Fact Icon={Archive} label={t.status}>{t.archived}</Fact>}
        </dl>
      </Panel>
      {error && <p className="notice">{t.detailsFailed} {describe(error, t, locale)}</p>}
      {!details && !error && <div className="skeleton" aria-hidden />}
      {languages.length > 0 && (
        <Panel title={t.languages}>
          <div className="bar" aria-hidden>
            {languages.map((l, i) => <span key={l.name} className={`tone-${i}`} style={{ flexGrow: l.share }} />)}
          </div>
          <ul className="legend">
            {languages.map((l, i) => (
              <li key={l.name}><i className={`tone-${i}`} aria-hidden /> <span>{l.name}</span> <strong>{percent.format(l.share)}</strong></li>
            ))}
          </ul>
        </Panel>
      )}
      {details?.release && (
        <Panel title={t.latestRelease}>
          <button type="button" className="row-button" onClick={() => onLink(details.release!.url)}>
            <Tag aria-hidden /> <strong>{details.release.tag}</strong>
            {details.release.publishedAt && <span className="meta">{date(details.release.publishedAt)}</span>}
          </button>
        </Panel>
      )}
      {details && details.contributors.length > 0 && (
        <Panel title={t.contributors}>
          <ol className="people">
            {details.contributors.map((c, i) => (
              <li key={c.login}>
                <button type="button" className="row-button" onClick={() => onLink(c.url)}>
                  <span className="place">{i + 1}</span>
                  <img src={c.avatarUrl} alt="" width={28} height={28} loading="lazy" />
                  <strong>{c.login}</strong>
                  <span className="meta" title={t.commits}>{number(c.contributions)}</span>
                </button>
              </li>
            ))}
          </ol>
        </Panel>
      )}
    </aside>
  );
}

export function Panel({ title, children }: { title: string; children: ReactNode }) {
  return (
    <details className="panel" open>
      <summary><ChevronUp aria-hidden /> <h2>{title}</h2></summary>
      <div className="panel-body">{children}</div>
    </details>
  );
}

export function Fact({ Icon, label, children }: { Icon: LucideIcon; label: string; children: ReactNode }) {
  return <div><dt><Icon aria-hidden /> {label}</dt><dd>{children}</dd></div>;
}
