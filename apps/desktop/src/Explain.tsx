import { BookOpenText, CircleAlert, X } from "lucide-react";
import { explainRepo } from "./api";
import { describe, type Locale, type Messages } from "./i18n";
import { AGENT_NAMES, type AgentId } from "./skills";
import { AgentSelect } from "./ToolSelects";
import { useReading } from "./useReading";
import type { Tools } from "./useTools";

/** O agente escolhido lê o README, sem ferramentas, e explica em linguagem simples. */
export default function Explain({ fullName, agent, tools, t, locale }: {
  fullName: string; agent: AgentId; tools: Tools; t: Messages; locale: Locale;
}) {
  const { result, error, busy, start, cancel } = useReading(() => explainRepo(agent, fullName, locale));
  return (
    <section className="card explain" aria-live="polite" aria-busy={busy}>
      <div className="explain-top">
        <BookOpenText aria-hidden />
        <div>
          <h2>{t.explain}</h2>
          <p className={busy ? "thinking" : "meta"}>{busy ? t.explaining : (result ? t.explainedBy : t.explainHint).replace("{agent}", AGENT_NAMES[agent])}</p>
        </div>
        {!busy && tools.agents.length > 1 && <label title={t.agent}><AgentSelect tools={tools} t={t} /></label>}
        {busy ? <button type="button" onClick={cancel}><X aria-hidden /> {t.cancel}</button>
          : !result && <button type="button" onClick={() => void start()}>{t.explainAction}</button>}
      </div>
      {error && <p className="problem" role="alert"><CircleAlert aria-hidden /> {describe(error, t, locale)}</p>}
      {result && (
        <div className="explanation">
          <p className="lead">{result.what}</p>
          {result.audience && <div><h3>{t.explainAudience}</h3><p>{result.audience}</p></div>}
          {result.start.length > 0 && <div><h3>{t.explainStart}</h3><ol>{result.start.map((step) => <li key={step}>{step}</li>)}</ol></div>}
          {result.caution && <div><h3>{t.explainCaution}</h3><p>{result.caution}</p></div>}
        </div>
      )}
    </section>
  );
}
