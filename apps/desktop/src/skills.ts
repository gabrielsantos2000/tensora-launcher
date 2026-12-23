import { Channel, invoke } from "@tauri-apps/api/core";
import type { CloneProgress } from "./api";

export type AgentId = "claudeCode" | "codex" | "openCode";
export const AGENT_NAMES: Record<AgentId, string> = {
  claudeCode: "Claude Code",
  codex: "Codex",
  openCode: "OpenCode",
};

export interface AgentStatus {
  agent: AgentId;
  command: boolean;
  config: boolean;
  skillsDir: string;
}

export type SkillWarning =
  | { kind: "scripts"; count: number }
  | { kind: "hooks" }
  | { kind: "allowedTools"; tools: string }
  | { kind: "inlineCommands" };

export interface Skill {
  dir: string;
  name: string;
  description: string;
  files: number;
  bytes: number;
  warnings: SkillWarning[];
  problem: "invalidHeader" | "invalidName" | "tooLarge" | "unsafeFiles" | null;
}

export interface FileChange {
  path: string;
  status: "added" | "changed" | "removed";
  script: boolean;
  text: string | null;
}

export interface PlanStep {
  skill: Skill;
  agents: AgentId[];
  target: string;
  action: "install" | "replace" | "upToDate" | "conflict";
  modified: boolean;
  changes: FileChange[];
}

export interface Plan {
  id: number;
  source: string;
  commit: string;
  steps: PlanStep[];
}

export interface Extension {
  id: number;
  source: string;
  commit: string;
  name: string;
  agents: AgentId[];
  projectPath: string | null;
  path: string;
  state: "ok" | "modified" | "missing";
}

function progress(report: (p: CloneProgress) => void) {
  const channel = new Channel<CloneProgress>();
  channel.onmessage = report;
  return channel;
}

export const getAgents = () => invoke<AgentStatus[]>("get_agents");
export const getSkillCount = (fullName: string) => invoke<number | null>("get_skill_count", { fullName });
export const findSkills = (fullName: string, report: (p: CloneProgress) => void) =>
  invoke<{ commit: string; skills: Skill[] }>("find_skills", { fullName, onProgress: progress(report) });
export const cancelFindSkills = (fullName: string) => invoke<void>("cancel_find_skills", { fullName });
export const planSkills = (fullName: string, dirs: string[], agents: AgentId[], project: number | null) =>
  invoke<Plan>("plan_skills", { fullName, dirs, agents, project });
export const applyPlan = (id: number) => invoke<void>("apply_plan", { id });
export const getExtensions = () => invoke<Extension[]>("get_extensions");
export const getLatestCommit = (fullName: string) => invoke<string>("get_latest_commit", { fullName });
export const planUpdate = (id: number, report: (p: CloneProgress) => void) =>
  invoke<Plan>("plan_update", { id, onProgress: progress(report) });
export const removeExtension = (id: number) => invoke<void>("remove_extension", { id });
