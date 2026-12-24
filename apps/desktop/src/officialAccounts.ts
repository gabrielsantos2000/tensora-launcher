import type { Repo } from "./api";

/**
 * Contas oficiais no GitHub, pelo número da conta: o nome pode ser trocado e registrado por outra pessoa.
 * Regra para entrar: domínio verificado pelo GitHub, ou o site oficial aponta para a conta. Conferidas em 23/12/2026.
 */
const OFFICIAL: Record<string, string> = {
  76263028: "Anthropic",
  14957082: "OpenAI",
  134168893: "Nous Research",
  1342004: "Google",
  16785467: "Google", // googleapis
  161781182: "Google", // google-gemini
  8596759: "Google DeepMind",
  6154722: "Microsoft",
  6844498: "Microsoft", // Azure
  9141961: "Microsoft", // dotnet
  9919: "GitHub",
  59704711: "GitHub", // cli
  69631: "Meta",
  153379578: "Meta", // meta-llama
  16943930: "Meta", // facebookresearch
  10639145: "Apple",
  2232217: "Amazon Web Services",
  1728152: "NVIDIA",
  25720743: "Hugging Face",
  132372032: "Mistral AI",
  148330874: "DeepSeek",
  141221163: "Qwen",
  129152888: "Moonshot AI",
  223098841: "Z.ai",
  130314967: "xAI",
  54850923: "Cohere",
  126733545: "LangChain",
  151674099: "Ollama",
  134263123: "ggml",
  136984999: "vLLM",
  182288589: "Model Context Protocol",
  66570915: "Anomaly",
  252820863: "OpenClaw",
  126759922: "Cursor",
  45487711: "n8n",
  14985020: "Vercel",
  54469796: "Supabase",
  314135: "Cloudflare",
  856813: "Stripe",
  5429470: "Docker",
  13629408: "Kubernetes",
  7195757: "Grafana Labs",
  45120: "MongoDB",
  1529926: "Redis",
  878437: "JetBrains",
  5430905: "Rust",
  1525981: "Python",
  9950313: "Node.js",
  4314092: "Go",
  42048915: "Deno",
  108928776: "Bun",
  54536011: "Tauri",
  13409222: "Electron",
  102812: "React",
  6128107: "Vue",
  139426: "Angular",
  23617963: "Svelte",
  67109815: "Tailwind Labs",
  14101776: "Flutter",
  6318500: "Godot",
  21003710: "PyTorch",
};

/** Quem é o dono oficial, ou `null`. O número vem no endereço da foto que a API do GitHub devolve. */
export function officialOwner(repo: Repo): string | null {
  const id = repo.avatarUrl.match(/^https:\/\/avatars\.githubusercontent\.com\/u\/(\d+)(?:\?|$)/)?.[1];
  return (id && OFFICIAL[id]) || null;
}
