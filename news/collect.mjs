// Junta as notícias recentes para quem vai escrever a edição, sem as que já saíram.
// Uso: node news/collect.mjs [dias] [pasta de rascunhos] > candidatas.json
import { readdirSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const DAYS = Number(process.argv[2] ?? 1);
const DIRS = [fileURLToPath(new URL("../apps/desktop/src/editions", import.meta.url)), process.argv[3]].filter(Boolean);
const PER_SOURCE = 25;
const SOURCES = {
  OpenAI: "https://openai.com/news/rss.xml",
  "Google DeepMind": "https://deepmind.google/blog/rss.xml",
  Google: "https://blog.google/technology/ai/rss/",
  "Mistral AI": "https://mistral.ai/rss.xml",
  "Hugging Face": "https://huggingface.co/blog/feed.xml",
  "Microsoft Research": "https://www.microsoft.com/en-us/research/feed/",
  "GitHub Blog": "https://github.blog/ai-and-ml/feed/",
  "GitHub Changelog": "https://github.blog/changelog/feed/",
  "Simon Willison": "https://simonwillison.net/atom/entries/",
  "Import AI": "https://importai.substack.com/feed",
  "Last Week in AI": "https://lastweekin.ai/feed",
  Interconnects: "https://www.interconnects.ai/feed",
  "Latent Space": "https://www.latent.space/feed",
  TechCrunch: "https://techcrunch.com/category/artificial-intelligence/feed/",
  Tecnoblog: "https://tecnoblog.net/tema/inteligencia-artificial/feed/",
  "Olhar Digital": "https://olhardigital.com.br/tag/inteligencia-artificial/feed/",
  "Claude Code": "https://github.com/anthropics/claude-code/releases.atom",
  Codex: "https://github.com/openai/codex/releases.atom",
  OpenCode: "https://github.com/anomalyco/opencode/releases.atom",
  Ollama: "https://github.com/ollama/ollama/releases.atom",
  Transformers: "https://github.com/huggingface/transformers/releases.atom",
  vLLM: "https://github.com/vllm-project/vllm/releases.atom",
};

const since = Date.now() - DAYS * 86_400_000;
const entities = { lt: "<", gt: ">", amp: "&", quot: '"', apos: "'", nbsp: " " };
const decode = (s) =>
  s.replace(/&#(x?)([0-9a-f]+);/gi, (_, hex, n) => String.fromCodePoint(parseInt(n, hex ? 16 : 10)))
    .replace(/&(\w+);/g, (all, name) => entities[name] ?? all);
const text = (s) => {
  const raw = decode(s.replace(/<!\[CDATA\[|\]\]>/g, ""));
  return decode(raw.replace(/<[^>]+>/g, " ")).replace(/\s+/g, " ").trim();
};
const tag = (item, name) => item.match(new RegExp(`<${name}(?:\\s[^>]*)?>([\\s\\S]*?)</${name}>`))?.[1] ?? "";

async function get(url) {
  const response = await fetch(url, { headers: { "user-agent": "tensora" }, signal: AbortSignal.timeout(20_000) });
  if (!response.ok) throw new Error(`HTTP ${response.status}`);
  return response.text();
}

async function read([source, feed]) {
  const items = (await get(feed)).match(/<(item|entry)[\s>][\s\S]*?<\/\1>/g) ?? [];
  return items
    .map((item) => ({
      source,
      title: text(tag(item, "title")),
      url: text(tag(item, "link")) || decode(item.match(/<link[^>]*href="([^"]+)"/)?.[1] ?? ""),
      publishedAt: new Date(text(tag(item, "pubDate") || tag(item, "published") || tag(item, "updated"))),
      excerpt: text(tag(item, "description") || tag(item, "summary") || tag(item, "content")).slice(0, 400),
    }))
    .filter((n) => n.publishedAt.getTime() >= since && n.url.startsWith("https://"))
    .slice(0, PER_SOURCE);
}

/** Repercussão: o que a comunidade mais votou no período. */
async function hackerNews() {
  const filters = `points>150,created_at_i>${Math.floor(since / 1000)}`;
  const url = `https://hn.algolia.com/api/v1/search?tags=story&hitsPerPage=100&numericFilters=${encodeURIComponent(filters)}`;
  return JSON.parse(await get(url)).hits
    .filter((h) => h.url)
    .map((h) => ({ title: h.title, url: h.url, points: h.points }))
    .sort((a, b) => b.points - a.points);
}

const results = await Promise.allSettled(Object.entries(SOURCES).map(read));
const failed = Object.keys(SOURCES).filter((_, i) => results[i].status === "rejected");
if (failed.length) console.error(`Sem resposta: ${failed.join(", ")}`);
const news = results.flatMap((r) => r.value ?? []).sort((a, b) => b.publishedAt - a.publishedAt);
const used = new Set(DIRS.flatMap((dir) => readdirSync(dir).filter((f) => f.endsWith(".json"))
  .flatMap((f) => JSON.parse(readFileSync(`${dir}/${f}`, "utf8")).items.flatMap((n) => [n.url, ...(n.sources ?? []).map((s) => s.url)]))));
const fresh = (n) => !used.has(n.url);
console.log(JSON.stringify({ news: news.filter(fresh), hackerNews: (await hackerNews().catch(() => [])).filter(fresh) }, null, 2));
