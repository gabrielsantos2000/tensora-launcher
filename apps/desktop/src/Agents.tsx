import { CircleAlert, CircleCheck, CircleDashed, RefreshCw, Trash2 } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { AgentArt } from "./AgentArt";
import { toAppError, type AppError } from "./api";
import { describe, type Locale, type Messages } from "./i18n";
import ReviewDialog from "./ReviewDialog";
import {
  AGENT_NAMES, getAgents, getExtensions, getLatestCommit, getPlugins, planPluginUpdate, planUpdate,
  removeExtension, removePlugin, type AgentStatus, type Plan,
} from "./skills";

/** Skill ou plugin, no formato que o cartão mostra. */
interface Item {
  key: string;
  id: number;
  plugin: boolean;
  name: string;
  path: string;
  source: string;
  commit: string;
  agents: string;
  projectPath: string | null;
  state: "ok" | "modified" | "disabled" | "missing" | "unknown";
}

async function loadItems(): Promise<Item[]> {
  const [skills, plugins] = await Promise.all([getExtensions(), getPlugins()]);
  return [
    ...plugins.map((p) => ({
      ...p, key: `plugin-${p.id}`, plugin: true, name: p.pluginId.split("@")[0], path: p.projectPath ?? p.pluginId,
      agents: AGENT_NAMES.claudeCode,
    })),
    ...skills.map((s) => ({
      ...s, key: `skill-${s.id}`, plugin: false, agents: s.agents.map((a) => AGENT_NAMES[a]).join(" + "),
    })),
  ];
}

export default function Agents({ t, locale }: { t: Messages; locale: Locale }) {
  const [agents, setAgents] = useState<AgentStatus[]>([]);
  const [items, setItems] = useState<Item[] | null>(null);
  const [latest, setLatest] = useState<Record<string, string>>({});
  const [plan, setPlan] = useState<Plan | null>(null);
  const [removing, setRemoving] = useState<Item | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<AppError | null>(null);

  const fail = (e: unknown) => setError(toAppError(e));
  const reload = () => loadItems().then(setItems);

  useEffect(() => {
    // Tudo de uma vez, para a página não se deslocar enquanto carrega.
    Promise.all([getAgents(), loadItems()]).then(([status, list]) => {
      setAgents(status);
      setItems(list);
      for (const source of new Set(list.map((i) => i.source))) {
        // Sem internet, simplesmente não há aviso de atualização.
        getLatestCommit(source).then((commit) => setLatest((all) => ({ ...all, [source]: commit })), () => {});
      }
    }, fail);
  }, []);

  async function update(item: Item) {
    setError(null);
    setBusy(item.key);
    try {
      setPlan(await (item.plugin ? planPluginUpdate : planUpdate)(item.id, () => {}));
    } catch (e) {
      fail(e);
    }
    setBusy(null);
  }

  return (
    <div className="view">
      <header>
        <h1>{t.agents}</h1>
        <p className="hint">{t.agentsHint}</p>
      </header>
      <main>
        <ul className="agents">
          {agents.map((a) => (
            <li key={a.agent} className={`card ${a.command ? "" : "absent"}`}>
              <AgentArt agent={a.agent} />
              <div>
                <h2>{AGENT_NAMES[a.agent]}</h2>
                {a.command ? <p className="success"><CircleCheck aria-hidden /> {t.agentReady}</p>
                  : <p className="meta state"><CircleDashed aria-hidden /> {a.config ? t.agentConfigOnly : t.agentAbsent}</p>}
                <p className="path"><code>{a.skillsDir}</code></p>
              </div>
            </li>
          ))}
        </ul>
        <div className="section-title"><h2>{t.installedSkills}</h2></div>
        {error && <p className="notice" role="alert">{describe(error, t, locale)}</p>}
        {items?.length === 0 && <p className="empty">{t.noExtensions}</p>}
        <ul className="library">
          {items?.map((item) => {
            const outdated = latest[item.source] && latest[item.source] !== item.commit;
            return (
              <li key={item.key}>
                <article className="card">
                  <div className="name">
                    <h2>{item.name}</h2>
                    <span title={item.path}>{item.path}</span>
                  </div>
                  <p className="meta">
                    {[item.plugin ? "Plugin" : "Skill", item.source, item.commit.slice(0, 7), item.agents,
                      item.projectPath ? t.scopeOne : t.scopeUser].join(" · ")}
                  </p>
                  {item.state === "missing" && <p className="problem"><CircleAlert aria-hidden /> {item.plugin ? t.pluginMissing : t.missing}</p>}
                  {item.state === "modified" && <p className="caution"><CircleAlert aria-hidden /> {t.extensionModified}</p>}
                  {item.state === "disabled" && <p className="meta">{t.pluginDisabled}</p>}
                  {item.state === "unknown" && <p className="caution"><CircleAlert aria-hidden /> {t.pluginUnknown}</p>}
                  <div className="actions">
                    {(outdated || item.state === "missing") && (
                      <button type="button" disabled={busy !== null} onClick={() => void update(item)}>
                        <RefreshCw className={busy === item.key ? "spin" : ""} aria-hidden />{" "}
                        {item.state === "missing" ? t.reinstall : t.reviewUpdate}
                      </button>
                    )}
                    <button type="button" className="quiet" disabled={busy !== null} onClick={() => setRemoving(item)}>
                      <Trash2 aria-hidden /> {t.remove}
                    </button>
                  </div>
                </article>
              </li>
            );
          })}
        </ul>
      </main>
      {plan && <ReviewDialog plan={plan} t={t} locale={locale}
        onClose={(ok) => { setPlan(null); if (ok) reload().catch(fail); }} />}
      {removing && <Remove item={removing} t={t} locale={locale}
        onClose={(ok) => { setRemoving(null); if (ok) reload().catch(fail); }} />}
    </div>
  );
}

function Remove({ item, t, locale, onClose }: {
  item: Item; t: Messages; locale: Locale; onClose: (removed: boolean) => void;
}) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<AppError | null>(null);
  useEffect(() => dialog.current!.showModal(), []);

  async function confirm() {
    setBusy(true);
    try {
      await (item.plugin ? removePlugin : removeExtension)(item.id);
      onClose(true);
    } catch (e) {
      setError(toAppError(e));
      setBusy(false);
    }
  }

  return (
    <dialog ref={dialog} aria-labelledby="remove-skill"
      onCancel={(e) => { e.preventDefault(); if (!busy) onClose(false); }}>
      <h2 id="remove-skill">{item.plugin ? t.removePlugin : t.removeSkill} {item.name}?</h2>
      <p className="path"><code>{item.path}</code></p>
      <p className="meta">{item.plugin ? t.removePluginHint : `${t.removeSkillHint} ${item.agents}.`}</p>
      {error && <p className="problem" role="alert">{describe(error, t, locale)}</p>}
      <div className="actions">
        <button type="button" className="danger" disabled={busy} onClick={() => void confirm()}>{item.plugin ? t.uninstall : t.moveToTrash}</button>
        <button type="button" className="quiet" autoFocus disabled={busy} onClick={() => onClose(false)}>{t.cancel}</button>
      </div>
    </dialog>
  );
}
