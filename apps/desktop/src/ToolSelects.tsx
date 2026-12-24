import type { Messages } from "./i18n";
import { AGENT_NAMES } from "./skills";
import type { useModels } from "./useModels";
import type { Tools } from "./useTools";

export function AgentSelect({ tools, t, id }: { tools: Tools; t: Messages; id?: string }) {
  return (
    <select id={id} disabled={!tools.agent} value={tools.agent ?? ""} onChange={(e) => tools.pickAgent(e.target.value)}>
      {!tools.agent && <option value="">{t.noAgent}</option>}
      {tools.agents.map((a) => <option key={a} value={a}>{AGENT_NAMES[a]}</option>)}
    </select>
  );
}

export function ModelSelect({ tools, choice, t }: { tools: Tools; choice: ReturnType<typeof useModels>; t: Messages }) {
  const { models, model, pick } = choice;
  // No Claude Code, o primeiro da lista já é o padrão.
  const first = tools.agent === "claudeCode" ? models[0]?.id : "";
  return (
    <select disabled={!models.length} value={model ?? first ?? ""} onChange={(e) => pick(e.target.value)} aria-label={t.model} title={t.model}>
      {!first && <option value="">{t.modelDefault}</option>}
      {models.map((m) => <option key={m.id} value={m.id}>{m.name}</option>)}
    </select>
  );
}

export function EditorSelect({ tools, t, id }: { tools: Tools; t: Messages; id?: string }) {
  const { installed, selected } = tools.editors;
  return (
    <select id={id} disabled={!installed.length} value={selected ?? ""} onChange={(e) => void tools.pickEditor(e.target.value)}>
      {!installed.length && <option value="">{t.noEditor}</option>}
      {installed.map((e) => <option key={e.id} value={e.id}>{e.name}</option>)}
    </select>
  );
}
