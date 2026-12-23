import { ArrowLeft, CircleAlert, CircleCheck, Download, ExternalLink, FolderOpen, Star } from "lucide-react";
import { useEffect, useState } from "react";
import { getCloneParent, getReadme, pickFolder, toAppError, type AppError, type CloneProgress, type Repo } from "./api";
import { describe, type Locale, type Messages } from "./i18n";
import Readme from "./Readme";
import SkillsPanel from "./SkillsPanel";
import type { CloneState } from "./useClones";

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
}

export default function ProjectPage({ repo, clone, t, locale, onBack, onLink, onClone, onCancel, onLibrary, onAgents }: Props) {
  const [readme, setReadme] = useState<string | null | undefined>();
  const [readmeError, setReadmeError] = useState<AppError | null>(null);
  const [parent, setParent] = useState<string | null>(null);
  const [folderError, setFolderError] = useState<AppError | null>(null);
  const [owner, name] = repo.fullName.split("/");

  useEffect(() => {
    let current = true;
    getReadme(repo.fullName).then(
      (html) => current && setReadme(html),
      (e) => current && setReadmeError(toAppError(e)),
    );
    getCloneParent().then((p) => current && setParent((chosen) => chosen ?? p), () => {});
    return () => { current = false; };
  }, [repo.fullName]);

  async function choose() {
    setFolderError(null);
    try {
      const folder = await pickFolder(parent);
      if (folder) setParent(folder);
    } catch (e) {
      setFolderError(toAppError(e));
    }
  }

  const separator = parent?.includes("\\") ? "\\" : "/";
  const target = parent && `${parent.replace(/[\\/]+$/, "")}${separator}${name}`;
  const error = folderError ?? (clone?.status === "failed" ? clone.error : null);
  const facts = [
    repo.language,
    repo.license ?? t.noLicense,
    repo.pushedAt && `${t.updated} ${new Date(repo.pushedAt).toLocaleDateString(locale)}`,
  ];

  return (
    <div className="view">
      <main>
        <div className="page">
          <button type="button" className="quiet" onClick={onBack}><ArrowLeft aria-hidden /> {t.back}</button>
          <div className="head title">
            <img src={repo.avatarUrl} alt="" width={56} height={56} />
            <div className="name">
              <h1>{name}</h1>
              <span>{owner}</span>
            </div>
            <button type="button" className="quiet" onClick={() => onLink(repo.url)}>{t.open} <ExternalLink aria-hidden /></button>
          </div>
          <p>{repo.description ?? t.noDescription}</p>
          <p className="meta facts">
            <span title={t.stars}><Star aria-hidden /> {new Intl.NumberFormat(locale).format(repo.stars)}</span>
            <span>{facts.filter(Boolean).join(" · ")}</span>
          </p>

          <section className="clone" aria-label={t.cloneTitle}>
            <h2>{t.cloneTitle}</h2>
            {clone?.status === "running" ? (
              <Progress clone={clone} t={t} locale={locale} onCancel={onCancel} />
            ) : (
              <>
                <p className="path">{target ? <>{t.willCreate} <code>{target}</code></> : t.noFolder}</p>
                <div className="actions">
                  <button type="button" className={parent ? "primary" : ""} disabled={!parent}
                    onClick={() => parent && onClone(parent)}><Download aria-hidden /> {t.clone}</button>
                  <button type="button" className={parent ? "" : "primary"} onClick={() => void choose()}>
                    <FolderOpen aria-hidden /> {parent ? t.changeFolder : t.chooseFolder}
                  </button>
                </div>
              </>
            )}
            <div role="status">
              {clone?.status === "done" && (
                <p className="success"><CircleCheck aria-hidden /> {t.cloned}{" "}
                  <button type="button" className="link" onClick={onLibrary}>{t.seeLibrary}</button>
                </p>
              )}
              {error && <p className="problem"><CircleAlert aria-hidden /> {describe(error, t, locale)}</p>}
            </div>
          </section>

          <SkillsPanel fullName={repo.fullName} t={t} locale={locale} onAgents={onAgents} />

          {readmeError ? <p className="notice">{describe(readmeError, t, locale)}</p>
            : readme === undefined ? <p className="status">{t.readmeLoading}</p>
            : readme === null ? <p className="status">{t.readmeMissing}</p>
            : <Readme html={readme} fullName={repo.fullName} onLink={onLink} />}
        </div>
      </main>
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
      <progress aria-label={t.clone} value={known ? p.done / p.total : undefined} />
      <div className="actions">
        <button type="button" disabled={clone.cancelling} onClick={onCancel}>{t.cancel}</button>
        <span className="meta">{clone.cancelling ? t.cancelling : progressLabel(p, t, locale)}</span>
      </div>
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
