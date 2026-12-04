import { lstatSync, mkdirSync, mkdtempSync, readdirSync, renameSync, rmSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { readPluginManifest } from "./marketplace.mjs";
import {
  adjustFrontmatter, allowedName, copyNotices, copySkillTree, readCatalog, requireKind, selectDependency,
} from "./skill-dependencies.mjs";

function lookup(path) {
  try { return lstatSync(path); }
  catch (error) {
    if (error.code !== "ENOENT") throw error;
    return null;
  }
}

function checkDirectory(path) {
  const info = lookup(path);
  if (info && !info.isDirectory()) throw new Error(`Expected a real directory: ${path}.`);
}

export function syncSkills(project, manifest, client, catalogPaths, apply = false) {
  if (![".claude", ".agents", ".grok"].includes(client)) {
    throw new Error("Unknown client directory.");
  }
  requireKind(resolve(project), "directory");
  requireKind(resolve(project, manifest), "file");
  const source = readPluginManifest(resolve(project, manifest));
  if (!source.dependencies?.length) throw new Error("No dependencies declared.");
  const catalogs = new Map();
  for (const path of catalogPaths) {
    const catalog = readCatalog(resolve(project, path));
    if (catalogs.has(catalog.marketplace.name)) {
      throw new Error(`Multiple checkouts supplied for ${catalog.marketplace.name}.`);
    }
    catalogs.set(catalog.marketplace.name, catalog);
  }
  const skills = new Map();
  for (const dep of source.dependencies) {
    for (const skill of selectDependency(dep, catalogs)) {
      if (!allowedName(skill.alias) || skills.has(skill.alias)) {
        throw new Error(`Invalid or conflicting skill name: ${skill.alias}.`);
      }
      skills.set(skill.alias, skill);
    }
  }
  const clientRoot = resolve(project, client);
  const skillRoot = join(clientRoot, "skills");
  checkDirectory(clientRoot);
  checkDirectory(skillRoot);
  for (const name of skills.keys()) {
    if (lookup(join(skillRoot, name))) {
      throw new Error(`${name} already exists in ${client}/skills; refusing to overwrite it.`);
    }
  }
  const result = [...skills.values()].map(({ name, alias, version }) => ({ name, alias, version }));
  if (!apply) return result;

  const stage = mkdtempSync(join(project, ".addskill-sync-"));
  const created = [];
  try {
    for (const [name, skill] of skills) {
      const dir = join(stage, name);
      copySkillTree(skill.path, dir);
      copyNotices(skill.root, join(dir, "licenses", skill.marketplace));
      adjustFrontmatter(join(dir, "SKILL.md"), skill, client === ".claude" ? "claude" : "portable");
    }
    if (!lookup(clientRoot)) mkdirSync(clientRoot);
    if (!lookup(skillRoot)) mkdirSync(skillRoot);
    checkDirectory(clientRoot);
    checkDirectory(skillRoot);
    for (const name of skills.keys()) {
      const dest = join(skillRoot, name);
      // Claim the exact target with an exclusive directory creation before moving files.
      mkdirSync(dest);
      created.push(dest);
      for (const entry of readdirSync(join(stage, name))) {
        renameSync(join(stage, name, entry), join(dest, entry));
      }
    }
  } catch (error) {
    for (const dir of created) rmSync(dir, { recursive: true, force: true });
    throw error;
  } finally {
    rmSync(stage, { recursive: true, force: true });
  }
  return result;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    const [manifest, client, mode, ...catalogs] = process.argv.slice(2);
    if (!manifest || !["preview", "apply"].includes(mode)) throw new Error("Use addskill sync.");
    const result = syncSkills(process.cwd(), manifest, client, catalogs, mode === "apply");
    for (const skill of result) {
      console.log(`${mode === "apply" ? "Installed" : "Would install"} ${skill.name} ${skill.version} → ${client}/skills/${skill.alias}`);
    }
    if (mode === "preview") console.log("Preview only. Add --apply to write files.");
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}
