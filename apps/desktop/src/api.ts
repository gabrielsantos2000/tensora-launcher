import { Channel, invoke } from "@tauri-apps/api/core";
import type { Edition } from "./newsData";
import type { AgentId } from "./skills";

export interface SearchParams {
  text: string;
  language: string;
  topic: string;
  minStars: number;
  /** AAAA-MM-DD; vazia não filtra. */
  createdAfter: string;
  page: number;
}

export interface Repo {
  id: number;
  fullName: string;
  description: string | null;
  url: string;
  avatarUrl: string;
  language: string | null;
  license: string | null;
  stars: number;
  pushedAt: string | null;
  topics: string[];
  forks: number;
  openIssues: number;
  homepage: string | null;
  createdAt: string | null;
  sizeKb: number;
  archived: boolean;
}

export interface RepoDetails {
  languages: { name: string; bytes: number }[];
  contributors: { login: string; avatarUrl: string; url: string; contributions: number }[];
  release: { tag: string; url: string; publishedAt: string | null } | null;
}

export type AppError =
  | { kind: "rateLimited"; resetAt: number | null }
  | { kind: "unexpected" | "claudeFailed" | "agentFailed"; detail: string }
  | { kind: "duplicateSkill" | "skillUnsupported" | "marketplaceTaken" | "collectionExists"; name: string }
  | {
      kind:
        | "skillGone" | "planOutdated" | "outsideProject" | "passedReview" | "claudeMissing" | "agentMissing"
        | "offline" | "invalidQuery" | "parentMissing" | "folderExists" | "folderChanged"
        | "alreadyCloning" | "cancelled" | "localChanges" | "diverged" | "editorMissing"
        | "loginDenied" | "loginExpired" | "agentTimeout" | "agentUnclear";
    };

export interface SearchOutcome {
  total: number;
  repos: Repo[];
  page: number;
  fetchedAt: number;
  staleBecause: AppError | null;
}

export const EMPTY_SEARCH: SearchParams = { text: "", language: "", topic: "", minStars: 0, createdAfter: "", page: 1 };
export const PER_PAGE = 30;
export const MAX_PAGE = 34;

export const searchRepos = (params: SearchParams) =>
  invoke<SearchOutcome>("search_repos", { params });

export type AssistantSearch = Omit<SearchParams, "page">;

export interface AssistantAnswer {
  reply: string;
  searches: AssistantSearch[];
  repos: Repo[];
}

export interface AgentModel {
  id: string;
  name: string;
}

export interface ChatTurn {
  question: string;
  answer: AssistantAnswer;
}

export interface ChatSummary {
  id: number;
  title: string;
  updatedAt: number;
}

export const getAgentModels = (agent: AgentId) => invoke<AgentModel[]>("get_agent_models", { agent });
export const getChats = () => invoke<ChatSummary[]>("get_chats");
export const getChat = (id: number) => invoke<ChatTurn[]>("get_chat", { id });
/** Sem número, começa uma conversa. Devolve o número dela. */
export const saveChat = (id: number | null, turns: ChatTurn[]) => invoke<number>("save_chat", { id, turns });
/** Sem número, apaga todas. */
export const removeChat = (id: number | null) => invoke<void>("remove_chat", { id });

export const askAssistant = (
  agent: AgentId,
  model: string | null,
  history: { question: string; reply: string; searches: AssistantSearch[] }[],
  question: string,
) => invoke<AssistantAnswer>("ask_assistant", { agent, model, history, question, today: new Date().toLocaleDateString("sv") });
export const cancelQuestion = () => invoke<void>("cancel_question");

export function toAppError(error: unknown): AppError {
  if (typeof error === "object" && error !== null && "kind" in error) return error as AppError;
  return { kind: "unexpected", detail: String(error) };
}

export interface Project {
  id: number;
  fullName: string;
  description: string | null;
  language: string | null;
  path: string;
  clonedAt: number;
  lastUsedAt: number | null;
}

export type LibraryItem = Project & { exists: boolean };

export type CloneProgress =
  | { phase: "connecting" }
  | { phase: "receiving"; done: number; total: number; bytes: number }
  | { phase: "writing"; done: number; total: number };

export type UpdateStatus = "upToDate" | "available" | "unknown";

export interface EditorChoice {
  installed: { id: string; name: string }[];
  selected: string | null;
}

export function cloneProject(repo: Repo, parent: string, report: (p: CloneProgress) => void) {
  const onProgress = new Channel<CloneProgress>();
  onProgress.onmessage = report;
  const { fullName, description, language } = repo;
  return invoke<Project>("clone_project", {
    request: { fullName, description, language, parent },
    onProgress,
  });
}

export const getReadme = (fullName: string) => invoke<string | null>("get_readme", { fullName });
export const getRepo = (fullName: string) => invoke<Repo>("get_repo", { fullName });
export const getRepoDetails = (fullName: string) => invoke<RepoDetails>("get_repo_details", { fullName });
export const setCloneParent = (parent: string) => invoke<void>("set_clone_parent", { parent });
export const getCloneParent = () => invoke<string | null>("get_clone_parent");
export const pickFolder = (start: string | null) => invoke<string | null>("pick_folder", { start });
export const cancelClone = (fullName: string) => invoke<void>("cancel_clone", { fullName });
export const getLibrary = () => invoke<LibraryItem[]>("get_library");
export const getProjectSize = (id: number) => invoke<number>("get_project_size", { id });
export const checkUpdate = (id: number) => invoke<UpdateStatus>("check_update", { id });
export const updateProject = (id: number) => invoke<void>("update_project", { id });
export const forgetProject = (id: number) => invoke<void>("forget_project", { id });
export const trashProject = (id: number) => invoke<void>("trash_project", { id });
export const getEditors = () => invoke<EditorChoice>("get_editors");
export const chooseEditor = (id: string) => invoke<void>("choose_editor", { id });
export const openInEditor = (id: number) => invoke<void>("open_in_editor", { id });
export const openFolder = (id: number) => invoke<void>("open_folder", { id });

export interface Collection { id: number; name: string }

export interface FavoritesView {
  favorites: { repo: Repo; collections: number[] }[];
  collections: Collection[];
}

export const getFavorites = () => invoke<FavoritesView>("get_favorites");
/** Repetir atualiza os dados guardados do cartão. */
export const addFavorite = (repo: Repo) => invoke<void>("add_favorite", { repo });
export const removeFavorite = (fullName: string) => invoke<void>("remove_favorite", { fullName });
export const createCollection = (name: string) => invoke<number>("create_collection", { name });
export const renameCollection = (id: number, name: string) => invoke<void>("rename_collection", { id, name });
export const removeCollection = (id: number) => invoke<void>("remove_collection", { id });
export const setInCollection = (id: number, fullName: string, on: boolean) => invoke<void>("set_in_collection", { id, fullName, on });

export interface Release {
  fullName: string;
  tag: string;
  title: string | null;
  url: string;
  /** HTML de terceiros. */
  notes: string;
  publishedAt: string | null;
  seen: boolean;
}

export interface ReleaseFeed { releases: Release[]; failure: AppError | null }

/** Sem `refresh`, só as edições que já estão guardadas. */
export const getEditions = (refresh: boolean) => invoke<Edition[]>("get_editions", { refresh });
export const getReleases = () => invoke<ReleaseFeed>("get_releases");
export const checkReleases = (force: boolean) => invoke<ReleaseFeed>("check_releases", { force });
export const markReleasesSeen = () => invoke<void>("mark_releases_seen");

export interface Explanation { what: string; audience: string; start: string[]; caution: string }

export const explainRepo = (agent: AgentId, fullName: string, language: string) => invoke<Explanation>("explain_repo", { agent, fullName, language });
export const summarizeRelease = (agent: AgentId, fullName: string, language: string) => invoke<string[]>("summarize_release", { agent, fullName, language });
export const cancelReading = () => invoke<void>("cancel_reading");
