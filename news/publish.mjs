// Prepara uma edição aprovada para o app. Não envia nada: o envio é o `git push` da pasta.
// Uso: node news/publish.mjs <pasta> <data>            publica ou corrige a edição do dia
//      node news/publish.mjs <pasta> <data> --remove   tira a edição do ar
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const KEEP = 30;
const [root, date, option] = process.argv.slice(2);
if (!root || !/^\d{4}-\d\d-\d\d$/.test(date ?? "")) throw new Error("Uso: node news/publish.mjs <pasta> <data> [--remove]");

const read = (path) => readFileSync(`${root}/${path}`, "utf8");
const names = existsSync(`${root}/index.json`) ? JSON.parse(read("index.json")).editions : [];
const others = names.filter((name) => !name.startsWith(date));
const saveIndex = (editions) =>
  writeFileSync(`${root}/index.json`, `${JSON.stringify({ editions: editions.sort().reverse().slice(0, KEEP) }, null, 2)}\n`);

if (option === "--remove") {
  saveIndex(others);
  console.log(`Edição de ${date} fora do ar.`);
} else {
  execFileSync(process.execPath, [fileURLToPath(new URL("check.mjs", import.meta.url)), `${root}/drafts`], { stdio: "inherit" });
  const edition = JSON.parse(read(`drafts/${date}.json`));
  // O app baixa a edição em um arquivo só, com as ilustrações dentro.
  for (const item of edition.items) item.art = read(`drafts/art/${item.id}.svg`);
  // Um arquivo publicado nunca muda: uma correção ganha outro número, e o app baixa de novo.
  let revision = 1;
  while (existsSync(`${root}/editions/${date}-${revision}.json`)) revision++;
  const name = `${date}-${revision}`;
  mkdirSync(`${root}/editions`, { recursive: true });
  writeFileSync(`${root}/editions/${name}.json`, JSON.stringify(edition));
  saveIndex([...others, name]);
  console.log(`Edição ${name} pronta.`);
}
