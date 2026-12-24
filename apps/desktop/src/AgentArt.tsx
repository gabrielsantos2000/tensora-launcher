import claude from "./brand/agents/claude.svg?url&no-inline";
import codex from "./brand/agents/codex.svg?url&no-inline";
import openCode from "./brand/agents/opencode.svg?url&no-inline";
import DotArt from "./DotArt";
import type { AgentId } from "./skills";

const ART: Record<AgentId, string> = { claudeCode: claude, codex, openCode };

/** Mascote do agente em pontos. Decorativo: o nome fica sempre escrito ao lado. */
export function AgentArt({ agent }: { agent: AgentId }) {
  return <div className="agent-art"><DotArt src={ART[agent]} cols={20} rows={20} /></div>;
}

/** Em tamanho de ícone, os pontos sumiriam. */
export const AgentIcon = ({ agent }: { agent: AgentId }) => <img className="agent-icon" src={ART[agent]} alt="" />;
