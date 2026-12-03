import { lstatSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const schema = "https://agent-plugins.org/schemas/1.0.0/plugin.schema.json";
const slug = /^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$/;
const fields = new Set(["$schema", "name", "version", "description", "author", "license"]);
function directories(path) {
  const entries = readdirSync(path, { withFileTypes: true });
  for (const entry of entries) {
    if (entry.isSymbolicLink()) throw new Error(`Unexpected symlink: ${join(path, entry.name)}`);
  }
  return entries.filter((entry) => entry.isDirectory()).map(({ name }) => name).sort();
}

function selectDomains(catalog, domains) {
  const { name, displayName, owner, description, plugins } = catalog ?? {};
  const metadata = [name, displayName, owner, description];
  if (metadata.some((value) => typeof value !== "string" || !value.trim()) ||
      !slug.test(name) || !Array.isArray(plugins) || !plugins.length ||
      Object.keys(catalog).length !== metadata.length + 1) {
    throw new Error("marketplace.json: invalid marketplace metadata or empty plugins list.");
  }
  const selected = new Set();
  for (const domain of plugins) {
    if (typeof domain !== "string" || !slug.test(domain)) {
      throw new Error("marketplace.json: invalid plugin domain.");
    }
    if (selected.has(domain)) throw new Error(`marketplace.json: duplicate plugin domain: ${domain}`);
    if (!domains.includes(domain)) throw new Error(`marketplace.json: unknown plugin domain: ${domain}`);
    selected.add(domain);
  }
  return plugins;
}

export function checkMarketplace(root, mode = "check") {
  const read = (path) => JSON.parse(readFileSync(join(root, path), "utf8"));
  const pkg = read("package.json");
  if (pkg.name !== "skillkit" || pkg.private !== true ||
      !/^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-[0-9A-Za-z.-]+)?$/.test(pkg.version)) {
    throw new Error("Expected the private versioned Skillkit root package.");
  }

  const updates = new Map();
  const skillNames = new Set();
  const domains = directories(join(root, "plugins"));
  const catalog = read("marketplace.json");
  const selected = selectDomains(catalog, domains);
  let skillCount = 0;
  for (const domain of domains) {
    const path = `plugins/${domain}`;
    const manifest = `${path}/plugin.json`;
    if (!slug.test(domain) || domain.length > 55 ||
        !lstatSync(join(root, manifest)).isFile()) {
      throw new Error(`Invalid plugin package: ${path}`);
    }
    const plugin = read(manifest);
    const author = plugin.author;
    if (plugin.$schema !== schema || plugin.name !== `skillkit-${domain}` ||
        typeof plugin.version !== "string" || typeof plugin.description !== "string" ||
        !plugin.description.trim() || Object.keys(plugin).some((key) => !fields.has(key)) ||
        !author || typeof author.name !== "string" || !author.name.trim() ||
        Object.keys(author).some((key) => key !== "name") || plugin.license !== "MIT") {
      throw new Error(`Invalid Skillkit portable manifest: ${manifest}`);
    }
    if (plugin.version !== pkg.version) {
      if (mode !== "sync-version") {
        throw new Error(`${manifest}: expected version ${pkg.version}, got ${plugin.version}`);
      }
      plugin.version = pkg.version;
      updates.set(manifest, plugin);
    }
    const skillsRoot = join(root, path, "skills");
    if (!lstatSync(skillsRoot).isDirectory()) throw new Error(`Expected a real skills directory: ${path}`);
    const skills = directories(skillsRoot);
    if (!skills.length) throw new Error(`Plugin has no skills: ${path}`);
    for (const skill of skills) {
      if (!slug.test(skill) || skillNames.has(skill) ||
          !lstatSync(join(skillsRoot, skill, "SKILL.md")).isFile()) {
        throw new Error(`Invalid or duplicate skill: ${path}/skills/${skill}`);
      }
      skillNames.add(skill);
    }
    if (selected.includes(domain)) skillCount += skills.length;
  }
  for (const [path, data] of updates) {
    writeFileSync(join(root, path), JSON.stringify(data, null, 2) + "\n");
  }
  return { plugins: selected.length, skills: skillCount, version: pkg.version };
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const [flag, extra] = process.argv.slice(2);
  if (extra || (flag && !["--check", "--sync-version"].includes(flag))) {
    throw new Error("Use --check or --sync-version.");
  }
  const root = fileURLToPath(new URL("../", import.meta.url));
  const mode = flag === "--sync-version" ? "sync-version" : "check";
  const { plugins, skills, version } = checkMarketplace(root, mode);
  console.log(`Skillkit marketplace: ${plugins} domains, ${skills} skills, version ${version}`);
}
