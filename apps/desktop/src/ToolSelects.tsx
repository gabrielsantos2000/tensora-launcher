import type { Messages } from "./i18n";
import { AGENT_NAMES } from "./skills";
import type { Tools } from "./useTools";

export function AgentSelect({ tools, t, id }: { tools: Tools; t: Messages; id?: string }) {
  return (
    <select id={id} disabled={!tools.agent} value={tools.agent ?? ""} onChange={(e) => tools.pickAgent(e.target.value)}>
      {!tools.agent && <option value="">{t.noAgent}</option>}
      {tools.agents.map((a) => <option key={a} value={a}>{AGENT_NAMES[a]}</option>)}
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
