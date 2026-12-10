// Genera `src/generated/sbom.json` per la pagina Informazioni (IMP-7).
//
// Fonti, tutte dentro il progetto:
//  - `../../Cargo.lock` per i componenti Rust (nome, versione, checksum);
//  - `node_modules/<pacchetto>/package.json` per i componenti npm della build;
//  - la cache locale dei sorgenti Cargo per la licenza dichiarata da ogni crate.
//
// Nessuna rete: se un crate non ha i sorgenti in cache, la licenza resta vuota e
// la pagina lo dichiara invece di inventarla.
//
// Uso: `bun run sbom` (oppure `node scripts/generate-sbom.mjs`).

import { readFileSync, writeFileSync, existsSync, readdirSync, mkdirSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const appRoot = resolve(here, "..");
const repoRoot = resolve(appRoot, "../..");

function read(path) {
  return readFileSync(path, "utf8");
}

/** Blocchi `[[package]]` di Cargo.lock: nome, versione e checksum. */
function rustPackages() {
  const lock = read(join(repoRoot, "Cargo.lock"));
  const packages = [];
  let current = null;
  for (const line of lock.split(/\r?\n/)) {
    if (line.trim() === "[[package]]") {
      if (current) packages.push(current);
      current = { name: "", version: "", checksum: null };
      continue;
    }
    if (!current) continue;
    const name = /^name = "(.+)"$/.exec(line.trim());
    if (name) {
      current.name = name[1];
      continue;
    }
    const version = /^version = "(.+)"$/.exec(line.trim());
    if (version) {
      current.version = version[1];
      continue;
    }
    const checksum = /^checksum = "(.+)"$/.exec(line.trim());
    if (checksum) current.checksum = checksum[1];
  }
  if (current) packages.push(current);
  return packages.filter((entry) => entry.name && entry.version);
}

function cargoHome() {
  return process.env.CARGO_HOME || join(homedir(), ".cargo");
}

/** Licenza dichiarata dal crate nella cache dei sorgenti, se presente. */
function rustLicense(name, version) {
  const registry = join(cargoHome(), "registry", "src");
  if (!existsSync(registry)) return null;
  for (const registryName of readdirSync(registry)) {
    const manifest = join(registry, registryName, `${name}-${version}`, "Cargo.toml");
    if (!existsSync(manifest)) continue;
    const text = read(manifest);
    const license = /^\s*license\s*=\s*"([^"]+)"/m.exec(text);
    if (license) return license[1];
    const licenseFile = /^\s*license-file\s*=\s*"([^"]+)"/m.exec(text);
    if (licenseFile) return `vedi ${licenseFile[1]}`;
  }
  return null;
}

function npmPackages() {
  const manifest = JSON.parse(read(join(appRoot, "package.json")));
  const groups = [
    ["runtime", manifest.dependencies ?? {}],
    ["build", manifest.devDependencies ?? {}],
  ];
  const components = [];
  for (const [kind, deps] of groups) {
    for (const [name, range] of Object.entries(deps)) {
      const installed = join(appRoot, "node_modules", name, "package.json");
      let version = String(range).replace(/^[^\d]*/, "");
      let license = null;
      if (existsSync(installed)) {
        const meta = JSON.parse(read(installed));
        version = meta.version ?? version;
        license =
          typeof meta.license === "string"
            ? meta.license
            : meta.license?.type ?? null;
      }
      components.push({ name, version, license, kind });
    }
  }
  return components;
}

// I crate del progetto non sono terze parti: restano fuori dall'SBOM.
const isWorkspace = (name) => name.startsWith("cifra-") || name === "xtask";
const rust = rustPackages()
  .filter((entry) => !isWorkspace(entry.name))
  .map((entry) => ({
    name: entry.name,
    version: entry.version,
    license: rustLicense(entry.name, entry.version),
    kind: "runtime",
    checksum: entry.checksum,
  }));
const npm = npmPackages();

const components = [...rust, ...npm].sort((left, right) =>
  `${left.kind}:${left.name}`.localeCompare(`${right.kind}:${right.name}`),
);

const counts = new Map();
for (const component of components) {
  const key = component.license ?? "da verificare";
  counts.set(key, (counts.get(key) ?? 0) + 1);
}
const licenses = [...counts.entries()]
  .map(([id, count]) => ({ id, count }))
  .sort((left, right) => right.count - left.count);

const totals = {
  components: components.length,
  rust: rust.length,
  npm: npm.length,
  declared: components.filter((component) => component.license).length,
  missing: components.filter((component) => !component.license).length,
};

const sbom = {
  generated_at: new Date().toISOString().slice(0, 10),
  generator: "scripts/generate-sbom.mjs",
  app: {
    name: "Cifra Desktop",
    version: JSON.parse(read(join(appRoot, "package.json"))).version,
  },
  sources: ["Cargo.lock", "package.json", "node_modules/*/package.json", "cache Cargo dei sorgenti"],
  totals,
  licenses,
  components,
};

const target = join(appRoot, "src", "generated", "sbom.json");
mkdirSync(dirname(target), { recursive: true });
writeFileSync(target, `${JSON.stringify(sbom, null, 2)}\n`, "utf8");
console.log(
  `sbom.json scritto: ${totals.components} componenti (${totals.rust} Rust, ${totals.npm} npm), ` +
    `${totals.declared} licenze dichiarate, ${totals.missing} da verificare`,
);
