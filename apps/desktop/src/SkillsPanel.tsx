import { CircleAlert, CircleCheck, Sparkles } from "lucide-react";
import { useEffect, useState } from "react";
import { getLibrary, toAppError, type AppError, type CloneProgress, type LibraryItem } from "./api";
import { describe, type Locale, type Messages } from "./i18n";
import { progressLabel } from "./ProjectPage";
import ReviewDialog, { Warnings } from "./ReviewDialog";
import {
  AGENT_NAMES, cancelFindSkills, findSkills, getAgents, getSkillCount, planSkills,
  type AgentId, type AgentStatus, type Plan, type Skill,
} from "./skills";

export default function SkillsPanel({ fullName, t, locale, onAgents }: {
  fullName: string; t: Messages; locale: Locale; onAgents: () => void;
}) {
  // undefined: ainda não sabemos; null: só dá para saber baixando.
  const [count, setCount] = useState<number | null | undefined>();
  const [skills, setSkills] = useState<Skill[] | null>(null);
  const [progress, setProgress] = useState<CloneProgress | null>(null);
  const [agents, setAgents] = useState<AgentStatus[]>([]);
  const [projects, setProjects] = useState<LibraryItem[]>([]);
  const [chosen, setChosen] = useState<string[]>([]);
  const [targets, setTargets] = useState<AgentId[]>([]);
  const [project, setProject] = useState<number | null>(null);
  const [plan, setPlan] = useState<Plan | null>(null);
  const [planning, setPlanning] = useState(false);
  const [installed, setInstalled] = useState(false);
  const [error, setError] = useState<AppError | null>(null);

  useEffect(() => {
    let current = true;
    getSkillCount(fullName).then((n) => current && setCount(n), () => current && setCount(null));
    return () => {
      current = false;
      void cancelFindSkills(fullName);
    };
  }, [fullName]);

  if (count === undefined || count === 0) return null;

  async function find() {
    setError(null);
    setProgress({ phase: "connecting" });
    try {
      const [found, status, library] = await Promise.all([findSkills(fullName, setProgress), getAgents(), getLibrary()]);
      const usable = found.skills.filter((s) => !s.problem);
      setSkills(found.skills);
      setChosen(usable.length === 1 ? [usable[0].dir] : []);
      setAgents(status);
      setTargets(status.filter((a) => a.command).map((a) => a.agent));
      setProjects(library.filter((p) => p.exists));
    } catch (e) {
      const failure = toAppError(e);
      if (failure.kind !== "cancelled") setError(failure);
    }
    setProgress(null);
  }

  async function review() {
    setError(null);
    setInstalled(false);
    setPlanning(true);
    try {
      setPlan(await planSkills(fullName, chosen, targets, project));
    } catch (e) {
      setError(toAppError(e));
    }
    setPlanning(false);
  }

  const toggle = <T,>(list: T[], item: T) => (list.includes(item) ? list.filter((i) => i !== item) : [...list, item]);

  return (
    <section className="clone skills" aria-label={t.skillsTitle}>
      <h2><Sparkles aria-hidden /> {t.skillsTitle}</h2>
      {!skills && (
        <>
          <p className="path">{count ? `${t.skillsFound} ${count}.` : t.skillsMaybe} {t.skillsHint}</p>
          <div className="actions">
            {progress ? (
              <>
                <button type="button" onClick={() => void cancelFindSkills(fullName)}>{t.cancel}</button>
                <span className="meta">{progressLabel(progress, t, locale)}</span>
              </>
            ) : <button type="button" className="primary" onClick={() => void find()}>{t.seeSkills}</button>}
          </div>
        </>
      )}
      {skills?.length === 0 && <p className="path">{t.skillsNone}</p>}
      {skills && skills.length > 0 && (
        <>
          <ul className="skill-list">
            {skills.map((skill) => (
              <li key={skill.dir}>
                <label className="check">
                  <input type="checkbox" disabled={skill.problem !== null} checked={chosen.includes(skill.dir)}
                    onChange={() => setChosen(toggle(chosen, skill.dir))} />
                  <span>
                    <strong>{skill.name || skill.dir}</strong>
                    {skill.dir && <code>{skill.dir}</code>}
                    <span className="skill-text">{skill.problem ? t.problems[skill.problem] : skill.description}</span>
                  </span>
                </label>
                <Warnings warnings={skill.warnings} t={t} />
              </li>
            ))}
          </ul>
          <div className="choices">
            <fieldset>
              <legend>{t.installIn}</legend>
              {agents.map((a) => (
                <label className="check" key={a.agent}>
                  <input type="checkbox" checked={targets.includes(a.agent)}
                    onChange={() => setTargets(toggle(targets, a.agent))} />
                  <span>{AGENT_NAMES[a.agent]} {!a.command && <span className="meta">({a.config ? t.agentConfigOnly : t.agentMissing})</span>}</span>
                </label>
              ))}
            </fieldset>
            <label>
              {t.scope}
              <select value={project ?? ""} onChange={(e) => setProject(e.target.value ? Number(e.target.value) : null)}>
                <option value="">{t.scopeUser}</option>
                {projects.map((p) => <option key={p.id} value={p.id}>{t.scopeProject} {p.fullName}</option>)}
              </select>
            </label>
          </div>
          <div className="actions">
            <button type="button" className="primary" disabled={planning || !chosen.length || !targets.length}
              onClick={() => void review()}>{t.review}</button>
            <span className="meta">{t.reviewPromise}</span>
          </div>
        </>
      )}
      <div role="status">
        {installed && (
          <p className="success"><CircleCheck aria-hidden /> {t.installed}{" "}
            <button type="button" className="link" onClick={onAgents}>{t.seeAgents}</button>
          </p>
        )}
        {error && <p className="problem"><CircleAlert aria-hidden /> {describe(error, t, locale)}</p>}
      </div>
      {plan && <ReviewDialog plan={plan} t={t} locale={locale} onClose={(ok) => { setPlan(null); setInstalled(ok); }} />}
    </section>
  );
}
