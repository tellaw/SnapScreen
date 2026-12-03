// Incrémente le numéro de release (0.1.3 → 0.1.4) avant un build de l'application,
// ou pose celle donnée en argument : `node scripts/bump.mjs 0.1.42` (intégration continue).
// La version vit dans tauri.conf.json ; package.json et Cargo.toml la suivent.
import fs from "node:fs";

const root = new URL("..", import.meta.url);
const read = (path) => fs.readFileSync(new URL(path, root), "utf8");
const write = (path, text) => fs.writeFileSync(new URL(path, root), text);

const config = JSON.parse(read("src-tauri/tauri.conf.json"));
const parts = config.version.split(".").map(Number);
if (parts.length !== 3 || parts.some((n) => !Number.isInteger(n))) {
  throw new Error(`version illisible dans tauri.conf.json : ${config.version}`);
}
parts[2] += 1;
const version = process.argv[2] ?? parts.join(".");
if (!/^\d+\.\d+\.\d+$/.test(version)) throw new Error(`version invalide : ${version}`);

// Remplacements ciblés : le reste des fichiers garde sa mise en forme.
const replace = (path, pattern) => {
  const text = read(path);
  if (!pattern.test(text)) throw new Error(`version introuvable dans ${path}`);
  write(path, text.replace(pattern, (_, before) => `${before}${version}"`));
};
replace("src-tauri/tauri.conf.json", /("version":\s*")[^"]*"/);
replace("package.json", /("version":\s*")[^"]*"/);
replace("src-tauri/Cargo.toml", /(\[package\][^[]*?\nversion\s*=\s*")[^"]*"/);

console.log(`SnapScreen ${config.version} → ${version}`);
