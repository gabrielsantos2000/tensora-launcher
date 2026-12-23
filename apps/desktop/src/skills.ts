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
  | { kind: "inlineCommands" | "servers" | "executables" | "nodePackages" };

export interface Skill {
  dir: string;
  name: string;
  description: string;
  files: number;
  bytes: number;
  warnings: SkillWarning[];
  problem: "invalidHeader" | "invalidName" | "tooLarge" | "unsafeFiles"
    | "externalSource" | "dependencies" | "invalidPlugin" | null;
}

export interface Plugin extends Skill {
  version: string | null;
  active: string[];
}

export interface Found {
  commit: string;
  skills: Skill[];
  plugins: { name: string; plugins: Plugin[] } | null;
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
  plugin: boolean;
  commands: string[];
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

export interface InstalledPlugin {
  id: number;
  source: string;
  commit: string;
  pluginId: string;
  projectPath: string | null;
  state: "ok" | "disabled" | "missing" | "unknown";
}

function progress(report: (p: CloneProgress) => void) {
  const channel = new Channel<CloneProgress>();
  channel.onmessage = report;
  return channel;
}

export const getAgents = () => invoke<AgentStatus[]>("get_agents");
export const getExtensionHint = (fullName: string) =>
  invoke<{ skills: number; plugins: boolean } | null>("get_extension_hint", { fullName });
export const findSkills = (fullName: string, report: (p: CloneProgress) => void) =>
  invoke<Found>("find_skills", { fullName, onProgress: progress(report) });
export const cancelFindSkills = (fullName: string) => invoke<void>("cancel_find_skills", { fullName });
export const planSkills = (fullName: string, dirs: string[], agents: AgentId[], project: number | null) =>
  invoke<Plan>("plan_skills", { fullName, dirs, agents, project });
export const applyPlan = (id: number) => invoke<void>("apply_plan", { id });
export const getExtensions = () => invoke<Extension[]>("get_extensions");
export const getLatestCommit = (fullName: string) => invoke<string>("get_latest_commit", { fullName });
export const planUpdate = (id: number, report: (p: CloneProgress) => void) =>
  invoke<Plan>("plan_update", { id, onProgress: progress(report) });
export const removeExtension = (id: number) => invoke<void>("remove_extension", { id });
export const planPlugin = (fullName: string, name: string, project: number | null) =>
  invoke<Plan>("plan_plugin", { fullName, name, project });
export const getPlugins = () => invoke<InstalledPlugin[]>("get_plugins");
export const planPluginUpdate = (id: number, report: (p: CloneProgress) => void) =>
  invoke<Plan>("plan_plugin_update", { id, onProgress: progress(report) });
export const removePlugin = (id: number) => invoke<void>("remove_plugin", { id });
export const openInAgent = (id: number, agent: AgentId) => invoke<void>("open_in_agent", { id, agent });
