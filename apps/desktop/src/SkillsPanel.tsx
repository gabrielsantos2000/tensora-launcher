import { CircleAlert, CircleCheck, Sparkles } from "lucide-react";
import { useEffect, useState } from "react";
import { getLibrary, toAppError, type AppError, type CloneProgress, type LibraryItem } from "./api";
import { describe, type Locale, type Messages } from "./i18n";
import { progressLabel } from "./ProjectPage";
import ReviewDialog, { Warnings } from "./ReviewDialog";
import {
  AGENT_NAMES, cancelFindSkills, findSkills, getAgents, getExtensionHint, planPlugin, planSkills,
  type AgentId, type AgentStatus, type Found, type Plan,
} from "./skills";

export default function SkillsPanel({ fullName, t, locale, onAgents }: {
  fullName: string; t: Messages; locale: Locale; onAgents: () => void;
}) {
  // undefined: ainda não sabemos; null: só dá para saber baixando.
  const [hint, setHint] = useState<{ skills: number; plugins: boolean } | null | undefined>();
  const [found, setFound] = useState<Found | null>(null);
  const [progress, setProgress] = useState<CloneProgress | null>(null);
  const [agents, setAgents] = useState<AgentStatus[]>([]);
  const [projects, setProjects] = useState<LibraryItem[]>([]);
  const [chosen, setChosen] = useState<string[]>([]);
  const [targets, setTargets] = useState<AgentId[]>([]);
  const [project, setProject] = useState<number | null>(null);
  const [plan, setPlan] = useState<Plan | null>(null);
  const [planning, setPlanning] = useState(false);
  const [installed, setInstalled] = useState<"skill" | "plugin" | null>(null);
  const [error, setError] = useState<AppError | null>(null);

  useEffect(() => {
    let current = true;
    getExtensionHint(fullName).then((h) => current && setHint(h), () => current && setHint(null));
    return () => {
      current = false;
      void cancelFindSkills(fullName);
    };
  }, [fullName]);

  if (hint === undefined || (hint && !hint.skills && !hint.plugins)) return null;

  async function find() {
    setError(null);
    setProgress({ phase: "connecting" });
    try {
      const [result, status, library] = await Promise.all([findSkills(fullName, setProgress), getAgents(), getLibrary()]);
      const usable = result.skills.filter((s) => !s.problem);
      setFound(result);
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

  async function review(make: () => Promise<Plan>) {
    setError(null);
    setInstalled(null);
    setPlanning(true);
    try {
      setPlan(await make());
    } catch (e) {
      setError(toAppError(e));
    }
    setPlanning(false);
  }

  const toggle = <T,>(list: T[], item: T) => (list.includes(item) ? list.filter((i) => i !== item) : [...list, item]);

  const skills = found?.skills ?? [];
  const plugins = found?.plugins?.plugins ?? [];
  const hasClaude = agents.some((a) => a.agent === "claudeCode" && a.command);
  const scope = (
    <label>
      {t.scope}
      <select value={project ?? ""} onChange={(e) => setProject(e.target.value ? Number(e.target.value) : null)}>
        <option value="">{t.scopeUser}</option>
        {projects.map((p) => <option key={p.id} value={p.id}>{t.scopeProject} {p.fullName}</option>)}
      </select>
    </label>
  );

  return (
    <section className="clone skills" aria-label={t.extensionsTitle}>
      <h2><Sparkles aria-hidden /> {t.extensionsTitle}</h2>
      {!found && (
        <>
          <p className="path">{hint ? [hint.skills > 0 && `${t.skillsFound} ${hint.skills}.`, hint.plugins && t.pluginsFound].filter(Boolean).join(" ") : t.skillsMaybe} {t.skillsHint}</p>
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
      {found && !skills.length && !plugins.length && <p className="path">{t.skillsNone}</p>}
      {skills.length > 0 && (
        <>
          <h3>{t.skillsTitle}</h3>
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
                  <span>{AGENT_NAMES[a.agent]} {!a.command && <span className="meta">({a.config ? t.agentConfigOnly : t.agentAbsent})</span>}</span>
                </label>
              ))}
            </fieldset>
            {scope}
          </div>
          <div className="actions">
            <button type="button" className="primary" disabled={planning || !chosen.length || !targets.length}
              onClick={() => void review(() => planSkills(fullName, chosen, targets, project))}>{t.review}</button>
            <span className="meta">{t.reviewPromise}</span>
          </div>
        </>
      )}
      {plugins.length > 0 && (
        <>
          <h3>{t.pluginsTitle}</h3>
          <p className="path">{t.pluginsHint}</p>
          {!hasClaude && <p className="problem"><CircleAlert aria-hidden /> {t.claudeMissing}</p>}
          <div className="choices">{scope}</div>
          <ul className="skill-list">
            {plugins.map((plugin) => (
              <li key={plugin.name} className="plugin">
                <div>
                  <strong>{plugin.name}</strong> {plugin.version && <span className="meta">{plugin.version}</span>}
                  <span className="skill-text">{plugin.problem ? t.problems[plugin.problem] : plugin.description}</span>
                  {!plugin.problem && plugin.active.length > 0 && (
                    <p className="meta">{t.activeOnly} {plugin.active.map((dir) => dir.split("/").pop()).join(", ")}</p>
                  )}
                  <Warnings warnings={plugin.warnings} t={t} />
                </div>
                {!plugin.problem && (
                  <button type="button" disabled={planning || !hasClaude} aria-label={`${t.review}: ${plugin.name}`}
                    onClick={() => void review(() => planPlugin(fullName, plugin.name, project))}>{t.review}</button>
                )}
              </li>
            ))}
          </ul>
        </>
      )}
      <div role="status">
        {installed && (
          <p className="success"><CircleCheck aria-hidden /> {installed === "plugin" ? t.installedPlugin : t.installed}{" "}
            <button type="button" className="link" onClick={onAgents}>{t.seeAgents}</button>
          </p>
        )}
        {error && <p className="problem"><CircleAlert aria-hidden /> {describe(error, t, locale)}</p>}
      </div>
      {plan && <ReviewDialog plan={plan} t={t} locale={locale} onClose={(ok) => { setPlan(null); setInstalled(ok ? (plan.plugin ? "plugin" : "skill") : null); }} />}
    </section>
  );
}
