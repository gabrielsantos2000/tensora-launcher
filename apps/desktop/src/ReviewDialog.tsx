import { CircleAlert, FileCode, FileText, TriangleAlert } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { toAppError, type AppError } from "./api";
import { describe, type Locale, type Messages } from "./i18n";
import { AGENT_NAMES, applyPlan, type Plan, type PlanStep, type SkillWarning } from "./skills";

/** Mostra exatamente o que será copiado. Só o botão final altera algo no computador. */
export default function ReviewDialog({ plan, t, locale, onClose }: {
  plan: Plan; t: Messages; locale: Locale; onClose: (applied: boolean) => void;
}) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<AppError | null>(null);
  useEffect(() => dialog.current!.showModal(), []);

  const pending = plan.steps.filter((s) => s.action === "install" || s.action === "replace");
  const upToDate = plan.steps.every((s) => s.action === "upToDate");

  async function confirm() {
    setBusy(true);
    setError(null);
    try {
      await applyPlan(plan.id);
      onClose(true);
    } catch (e) {
      setError(toAppError(e));
      setBusy(false);
    }
  }

  return (
    <dialog ref={dialog} className="review" aria-labelledby="review-title"
      onCancel={(e) => { e.preventDefault(); if (!busy) onClose(false); }}>
      <div>
        <h2 id="review-title">{t.reviewTitle}</h2>
        <p className="meta">{plan.source} · <code>{plan.commit.slice(0, 7)}</code></p>
      </div>
      <p className="caution"><TriangleAlert aria-hidden /> {t.reviewHint}</p>
      {plan.commands.length > 0 && (
        <div className="commands">
          <p className="meta">{t.commandsHint}</p>
          <pre tabIndex={0}>{plan.commands.join("\n")}</pre>
        </div>
      )}
      <ul className="steps">
        {plan.steps.map((step) => <li key={step.target}><Step step={step} plugin={plan.plugin} t={t} /></li>)}
      </ul>
      {error && <p className="problem" role="alert"><CircleAlert aria-hidden /> {describe(error, t, locale)}</p>}
      <div className="actions">
        {(pending.length > 0 || upToDate) && !error && (
          <button type="button" className="primary" disabled={busy} onClick={() => void confirm()}>
            {upToDate ? t.done : busy ? t.installing : pending.some((s) => s.action === "install") ? t.install : t.update}
          </button>
        )}
        <button type="button" className="quiet" autoFocus disabled={busy} onClick={() => onClose(false)}>{t.cancel}</button>
      </div>
    </dialog>
  );
}

function Step({ step, plugin, t }: { step: PlanStep; plugin: boolean; t: Messages }) {
  return (
    <section className="step">
      <div className="step-title">
        <h3>{step.skill.name}</h3>
        <span className={`tag ${step.action}`}>{t.actions[step.action]}</span>
        <span className="meta">{step.agents.map((a) => AGENT_NAMES[a]).join(" + ")}</span>
      </div>
      <p className="path"><code>{step.target}</code></p>
      {step.action === "conflict" && <p className="problem"><CircleAlert aria-hidden /> {plugin ? t.pluginConflict : t.conflictHint}</p>}
      {plugin && step.action === "upToDate" && <p className="meta">{t.pluginCurrent}</p>}
      {step.action === "replace" && step.modified && (
        <p className="caution"><TriangleAlert aria-hidden /> {t.modifiedHint}</p>
      )}
      {step.changes.length > 0 && <Warnings warnings={step.skill.warnings} t={t} />}
      {step.changes.map((file) => (
        <details key={file.path}>
          <summary>
            {file.script ? <FileCode aria-hidden /> : <FileText aria-hidden />}
            <code>{file.path}</code>
            {file.script && <span className="tag script">{t.script}</span>}
            <span className="meta">{t.fileStatus[file.status]}</span>
          </summary>
          {file.text === null ? <p className="meta">{t.noPreview}</p> : <pre tabIndex={0}>{file.text}</pre>}
        </details>
      ))}
    </section>
  );
}

export function Warnings({ warnings, t }: { warnings: SkillWarning[]; t: Messages }) {
  if (!warnings.length) return null;
  return (
    <ul className="warnings">
      {warnings.map((w) => (
        <li key={w.kind}>
          <TriangleAlert aria-hidden />
          {w.kind === "scripts" ? `${t.warnings.scripts} ${w.count}`
            : w.kind === "allowedTools" ? `${t.warnings.allowedTools} ${w.tools}`
            : t.warnings[w.kind]}
        </li>
      ))}
    </ul>
  );
}
