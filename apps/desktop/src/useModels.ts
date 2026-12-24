import { useEffect, useState } from "react";
import { getAgentModels, type AgentModel } from "./api";
import type { AgentId } from "./skills";

const keyOf = (agent: AgentId) => `model:${agent}`;

/** Modelos do agente e o escolhido para ele. Cada agente lembra o seu. */
export function useModels(agent: AgentId | null) {
  const [lists, setLists] = useState<Partial<Record<AgentId, AgentModel[]>>>({});
  const [, redraw] = useState(0);
  const models = agent ? lists[agent] : undefined;

  useEffect(() => {
    if (!agent || models) return;
    // Sem a lista, vale o modelo padrão do agente.
    getAgentModels(agent).catch(() => []).then((list) => setLists((all) => ({ ...all, [agent]: list })));
  }, [agent]);

  const saved = agent && localStorage.getItem(keyOf(agent));
  return {
    models: models ?? [],
    // Um modelo que saiu da lista volta para o padrão. Enquanto ela carrega, vale o que foi escolhido.
    model: saved && (!models || models.some((m) => m.id === saved)) ? saved : null,
    pick(id: string) {
      if (!agent) return;
      if (id) localStorage.setItem(keyOf(agent), id);
      else localStorage.removeItem(keyOf(agent));
      redraw((n) => n + 1);
    },
  };
}
