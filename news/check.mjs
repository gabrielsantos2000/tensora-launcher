// Confere as edições antes de publicar: as que vêm com o app e as da pasta de rascunhos.
// Uso: node news/check.mjs [pasta de rascunhos] [--links]
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

const BUNDLED = new URL("../apps/desktop/src/editions/", import.meta.url);
const drafts = process.argv.slice(2).find((a) => !a.startsWith("--"));
const DIRS = [BUNDLED, ...(drafts ? [pathToFileURL(`${drafts}/`)] : [])];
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

const files = DIRS.flatMap((dir) => readdirSync(dir).filter((f) => f.endsWith(".json")).sort().map((file) => ({ dir, file })));
for (const { dir, file } of files) {
  const fail = (text) => problems.push(`${file}: ${text}`);
  const edition = JSON.parse(readFileSync(new URL(file, dir), "utf8"));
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
    const art = new URL(`art/${item.id}.svg`, dir);
    const svg = existsSync(art) ? readFileSync(art, "utf8") : "";
    if (!svg.startsWith("<svg") || svg.length > 200_000) fail(`ilustração ausente ou inválida: ${item.id}`);
    if (/<script|<foreignObject|<image|\son\w+=|href="(?!#)/i.test(svg)) fail(`ilustração com conteúdo externo: ${item.id}`);
    for (const locale of ["pt-BR", "en"]) {
      if (!(item.body?.[locale]?.length >= 3)) fail(`texto de ${item.id} com menos de 3 parágrafos em ${locale}`);
    }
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
  // A edição do dia é curta: até 6 notícias, com 1 destaque.
  const daily = edition.from === edition.to;
  if (!edition.items.length || (daily && edition.items.length > 6)) fail("a edição do dia tem de 1 a 6 notícias");
  if (highlights.length !== (daily ? 1 : 3)) fail(`a edição precisa de ${daily ? "1 destaque" : "3 destaques"}`);
  const most = daily ? 2 : 3;
  for (const [company, pattern] of Object.entries(COMPANIES)) {
    const count = (items) => items.filter((item) => pattern.test(item.title.en)).length;
    if (count(edition.items) > most || count(highlights) > 1) fail(`notícias demais sobre ${company}`);
  }
  // Os links das edições antigas já foram conferidos.
  if (process.argv.includes("--links") && file === files.at(-1).file) {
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
