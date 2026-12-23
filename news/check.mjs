// Confere as edições antes de publicar. Uso: node news/check.mjs [--links]
import { existsSync, readdirSync, readFileSync } from "node:fs";

const DIR = new URL("../apps/desktop/src/editions/", import.meta.url);
const TOPICS = ["models", "tools", "openSource", "security", "society", "brazil"];
// Nenhuma empresa domina a edição: até 3 manchetes, e só 1 em destaque.
const COMPANIES = {
  Anthropic: /Anthropic|Claude/,
  OpenAI: /OpenAI|GPT|Codex/,
  Google: /Google|Gemini|DeepMind/,
  Meta: /\bMeta\b|Muse|WhatsApp/,
  Microsoft: /Microsoft|GitHub|Copilot/,
  Amazon: /Amazon|Alexa/,
  Mistral: /Mistral/,
};
const ids = new Set();
const problems = [];

for (const file of readdirSync(DIR).filter((f) => f.endsWith(".json"))) {
  const fail = (text) => problems.push(`${file}: ${text}`);
  const edition = JSON.parse(readFileSync(new URL(file, DIR), "utf8"));
  const both = (name, value) => {
    for (const locale of ["pt-BR", "en"]) if (!value?.[locale]?.trim()) fail(`${name} sem ${locale}`);
  };
  if (file !== `${edition.to}.json`) fail("o nome do arquivo deve ser a data final");
  if (!(edition.from <= edition.to)) fail("período inválido");
  both("título", edition.title);
  both("introdução", edition.intro);
  const urls = new Set();
  for (const item of edition.items) {
    both(`título de ${item.url}`, item.title);
    both(`resumo de ${item.url}`, item.summary);
    const [pt, en] = ["pt-BR", "en"].map((locale) => item.body?.[locale]?.filter((text) => text.trim()).length ?? 0);
    if (pt < 3 || pt !== en) fail(`texto completo de ${item.id}: ${pt} parágrafos em pt-BR e ${en} em en`);
    if (!TOPICS.includes(item.topic)) fail(`tema desconhecido: ${item.topic}`);
    if (!/^[a-z0-9-]+$/.test(item.id) || ids.has(item.id)) fail(`id inválido ou repetido: ${item.id}`);
    ids.add(item.id);
    if (!existsSync(new URL(`art/${item.id}.svg`, DIR))) fail(`sem ilustração: ${item.id}`);
    if (!item.source) fail(`sem fonte: ${item.url}`);
    if (!item.url?.startsWith("https://")) fail(`link inválido: ${item.url}`);
    if (item.repo && !/^[\w.-]+\/[\w.-]+$/.test(item.repo)) fail(`repositório inválido: ${item.repo}`);
    if (urls.has(item.url)) fail(`link repetido: ${item.url}`);
    urls.add(item.url);
    for (const { name, url } of item.sources ?? []) {
      if (!name || !url?.startsWith("https://")) fail(`outra fonte inválida em ${item.id}`);
      urls.add(url);
    }
  }
  const highlights = edition.items.filter((item) => item.highlight);
  if (highlights.length !== 3) fail("a edição precisa de 3 destaques");
  for (const [company, pattern] of Object.entries(COMPANIES)) {
    const count = (items) => items.filter((item) => pattern.test(item.title.en)).length;
    if (count(edition.items) > 3 || count(highlights) > 1) fail(`notícias demais sobre ${company}`);
  }
  if (process.argv.includes("--links")) {
    await Promise.all([...urls].map(async (url) => {
      const status = await fetch(url, { signal: AbortSignal.timeout(20_000) }).then((r) => r.status, (e) => e.message);
      // 403 é site que recusa robôs: o link abre no navegador.
      if (status === 403) console.log(`confira no navegador: ${url}`);
      else if (status !== 200) fail(`${url} respondeu ${status}`);
    }));
  }
}

console.log(problems.join("\n") || "Edições ok");
process.exitCode = problems.length ? 1 : 0;
