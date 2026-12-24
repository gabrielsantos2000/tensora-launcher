// Junta as licenças das bibliotecas que vão dentro do app. Rode depois de mudar as dependências.
// Uso: node design/licenses.mjs
import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = fileURLToPath(new URL("..", import.meta.url));
const APP = join(ROOT, "apps/desktop");
const OUT = join(APP, "public/licenses/third-party.txt");
const TARGET = "x86_64-pc-windows-msvc";

const cargo = (...args) => execFileSync("cargo", [...args, "--locked"], { cwd: ROOT, encoding: "utf8", maxBuffer: 1 << 28 });

/** Textos de licença do pacote e do código que ele traz junto, como libgit2 e SQLite. */
function texts(dir, depth = 2) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return depth && !["node_modules", "tests"].includes(entry.name) ? texts(path, depth - 1) : [];
    return /^(un)?(licen[sc]e|copying|notice)([-._].*)?$/i.test(entry.name) && !/\.(rs|js|html|spdx)$/i.test(entry.name)
      ? [readFileSync(path, "utf8").replace(/\r\n/g, "\n").trim()] : [];
  });
}

// Só o que entra no executável, sem ferramentas de compilação e de teste.
const used = new Set(cargo("tree", "-p", "tensora", "-e", "normal", "--target", TARGET, "--prefix", "none", "-f", "{p}")
  .split("\n").map((line) => line.trim().split(" ").slice(0, 2).join(" ")));
const crates = JSON.parse(cargo("metadata", "--format-version", "1", "--filter-platform", TARGET)).packages
  .filter((p) => p.source && used.has(`${p.name} v${p.version}`))
  .map((p) => ({ ...p, dir: dirname(p.manifest_path) }));

const lock = JSON.parse(readFileSync(join(APP, "package-lock.json"), "utf8")).packages;
const modules = Object.entries(lock)
  .filter(([path, p]) => path && !p.dev && !p.optional && !path.includes("@fontsource") && !path.endsWith("lucide-react"))
  .map(([path, p]) => ({ name: path.replace(/^.*node_modules\//, ""), version: p.version, license: p.license, dir: join(APP, path) }));

const byText = new Map();
const missing = [];
const packages = [...crates, ...modules].sort((a, b) => a.name.localeCompare(b.name));
for (const p of packages) {
  const found = [...new Set(texts(p.dir))];
  if (!found.length) missing.push(p);
  for (const text of found) byText.set(text, [...(byText.get(text) ?? []), p]);
}

const line = (p) => `${p.name} ${p.version} (${p.license})`;
const rule = "=".repeat(80);
writeFileSync(OUT, [
  "O Tensora Launcher usa as bibliotecas abaixo. Cada uma continua sob a própria licença.",
  "Tensora Launcher uses the libraries below. Each one remains under its own license.",
  ...(missing.length ? [`${rule}\nSem texto no pacote / No text in the package\n\n${missing.map((p) =>
    `${line(p)}\n  ${p.authors?.join(", ") ?? ""}\n  ${p.repository ?? ""}`).join("\n")}`] : []),
  ...[...byText].map(([text, list]) => `${rule}\n${list.map(line).join("\n")}\n\n${text}`),
].join("\n\n") + "\n");
console.log(`${packages.length} bibliotecas, ${byText.size} textos, ${missing.length} sem texto`);
