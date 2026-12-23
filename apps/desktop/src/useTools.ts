import { useEffect, useState } from "react";
import { chooseEditor, getEditors, type EditorChoice } from "./api";
import { getAgents, type AgentId } from "./skills";

/** Editor e agente padrão, usados na Biblioteca, na página do projeto e nos Ajustes. */
export function useTools(fail: (e: unknown) => void) {
  const [editors, setEditors] = useState<EditorChoice>({ installed: [], selected: null });
  const [agents, setAgents] = useState<AgentId[]>([]);
  const [chosen, setChosen] = useState(localStorage.getItem("agent"));

  useEffect(() => {
    getEditors().then(setEditors, fail);
    getAgents().then((list) => setAgents(list.filter((a) => a.command).map((a) => a.agent)), fail);
  }, []);

  return {
    editors,
    agents,
    agent: agents.find((a) => a === chosen) ?? agents[0] ?? null,
    pickEditor: (id: string) =>
      chooseEditor(id).then(() => setEditors((all) => ({ ...all, selected: id })), fail),
    pickAgent(id: string) {
      localStorage.setItem("agent", id);
      setChosen(id);
    },
  };
}

export type Tools = ReturnType<typeof useTools>;
