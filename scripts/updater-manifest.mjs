// Écrit latest.json, le fichier que SnapScreen consulte pour trouver une mise à jour.
// Usage : node scripts/updater-manifest.mjs <version> <archive.app.tar.gz> <url de l'archive> <sortie>
import fs from "node:fs";

const [version, archive, url, output] = process.argv.slice(2);
if (!output) throw new Error("usage : <version> <archive> <url> <sortie>");
const signature = fs.readFileSync(`${archive}.sig`, "utf8").trim();
// Une seule archive universelle, pour les Mac Apple Silicon comme Intel.
const platform = { signature, url };
const manifest = {
  version,
  notes: `SnapScreen ${version}`,
  pub_date: new Date().toISOString(),
  platforms: { "darwin-aarch64": platform, "darwin-x86_64": platform },
};
fs.writeFileSync(output, JSON.stringify(manifest, null, 2) + "\n");
console.log(`latest.json : ${version} → ${url}`);
