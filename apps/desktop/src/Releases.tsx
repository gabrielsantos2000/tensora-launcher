import { ExternalLink, RefreshCw, ScrollText, X } from "lucide-react";
import { useEffect, useMemo, useRef, useState } from "react";
import { getRepo, summarizeRelease, toAppError, type AppError, type Release, type Repo } from "./api";
import { describe, type Locale, type Messages } from "./i18n";
import { clickedLink, safeHtml } from "./safeHtml";
import { AGENT_NAMES, type AgentId } from "./skills";
import { AgentSelect } from "./ToolSelects";
import { useReading } from "./useReading";
import type { ReleasesStore } from "./useReleases";
import type { Tools } from "./useTools";

export default function Releases({ store, tools, t, locale, onOpen, onLink }: {
  store: ReleasesStore; tools: Tools; t: Messages; locale: Locale; onOpen: (repo: Repo) => void; onLink: (url: string) => void;
}) {
  const { releases, checking, failure, unseen } = store;
  useEffect(() => { void store.check(); }, []);
  useEffect(() => { if (unseen > 0) store.markSeen(); }, [unseen]);

  return (
    <>
      <div className="section-title">
        <p className="meta">{t.releasesHint}</p>
        <div className="actions">
          {tools.agents.length > 1 && <label title={t.agent}><AgentSelect tools={tools} t={t} /></label>}
          <button type="button" disabled={checking} onClick={() => void store.check(true)}>
            <RefreshCw className={checking ? "spin" : ""} aria-hidden /> {checking ? t.checking : t.checkNow}
          </button>
        </div>
      </div>
      {failure && <p className="notice" role="alert">{describe(failure, t, locale)}</p>}
      {releases?.length === 0 && !checking && <p className="empty">{t.noReleases}</p>}
      <ul className="releases">
        {releases?.map((release) => (
          <li key={`${release.fullName}@${release.tag}@${tools.agent}`}>
            <ReleaseCard release={release} isNew={store.isNew(release)} agent={tools.agent}
              t={t} locale={locale} onOpen={onOpen} onLink={onLink} />
          </li>
        ))}
      </ul>
    </>
  );
}

function ReleaseCard({ release, isNew, agent, t, locale, onOpen, onLink }: {
  release: Release; isNew: boolean; agent: AgentId | null; t: Messages; locale: Locale; onOpen: (repo: Repo) => void; onLink: (url: string) => void;
}) {
  const [opening, setOpening] = useState(false);
  const [error, setError] = useState<AppError | null>(null);
  const summary = useReading(() => summarizeRelease(agent!, release.fullName, locale));
  const problem = error ?? summary.error;
  const notes = release.notes.trim();

  function open() {
    setError(null);
    setOpening(true);
    getRepo(release.fullName).then(onOpen, (e) => { setError(toAppError(e)); setOpening(false); });
  }

  return (
    <article className="card">
      <div className="head">
        <img src={`https://github.com/${release.fullName.split("/")[0]}.png?size=96`} alt="" width={48} height={48} loading="lazy" />
        <div className="name">
          <h2><button type="button" className="cover" disabled={opening} onClick={open}>{release.fullName}</button></h2>
          <span>
            {release.tag}{release.title && ` · ${release.title}`}
            {release.publishedAt && ` · ${new Date(release.publishedAt).toLocaleDateString(locale)}`}
          </span>
        </div>
        {isNew && <span className="xp">{t.newRelease}</span>}
      </div>
      <div className="release-body">
        {summary.result ? (
          <div>
            <ul className="bullets">{summary.result.map((change) => <li key={change}>{change}</li>)}</ul>
            <p className="meta">{t.summaryBy.replace("{agent}", AGENT_NAMES[agent!])}</p>
          </div>
        ) : !notes && <p className="meta">{t.noNotes}</p>}
        {notes && <Notes html={notes} preview={!summary.result} fullName={release.fullName} t={t} onLink={onLink} />}
        <div className="actions">
          {notes && agent && !summary.result && (summary.busy ? (
            <button type="button" onClick={summary.cancel}><X aria-hidden /> {t.summarizing}</button>
          ) : (
            <button type="button" title={t.usesAccount.replace("{agent}", AGENT_NAMES[agent])} onClick={() => void summary.start()}><ScrollText aria-hidden /> {t.summarize}</button>
          ))}
          <button type="button" className="quiet" onClick={() => onLink(release.url)}><ExternalLink aria-hidden /> {t.open}</button>
        </div>
        {problem && <p className="problem" role="alert">{describe(problem, t, locale)}</p>}
      </div>
    </article>
  );
}

/** Só texto. O documento do DOMParser não executa scripts nem carrega imagens. */
function previewOf(html: string): string {
  const { body } = new DOMParser().parseFromString(html.replaceAll("<", " <"), "text/html");
  for (const hidden of body.querySelectorAll("script, style")) hidden.remove();
  return body.textContent!.replace(/\s+/g, " ").trim().slice(0, 300);
}

function Notes({ html, fullName, preview: showPreview, t, onLink }: {
  html: string; fullName: string; preview: boolean; t: Messages; onLink: (url: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  const preview = useMemo(() => previewOf(html), [html]);

  // As notas só são montadas quando abertas: imagens de fora não carregam antes disso.
  useEffect(() => { if (open) box.current!.replaceChildren(safeHtml(html, fullName)); }, [open, html, fullName]);

  function click(event: React.MouseEvent) {
    const href = clickedLink(event);
    if (href && !href.startsWith("#") && event.button === 0) onLink(href);
  }

  return (
    <>
      {showPreview && !open && <p className="description">{preview}</p>}
      <details className="notes" onToggle={(e) => setOpen(e.currentTarget.open)}>
        <summary>{t.whatChanged}</summary>
        {open && <div ref={box} className="readme" onClick={click} onAuxClick={click} />}
      </details>
    </>
  );
}
