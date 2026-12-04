import { chmodSync, constants, copyFileSync, lstatSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { isMap, parseDocument } from "yaml";
import { readMarketplaceManifest, readPluginManifest } from "./marketplace.mjs";

const slug = /^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$/;
const device = /^(?:con|prn|aux|nul|com[1-9¹²³]|lpt[1-9¹²³])(?:\.|$)/i;
export const allowedName = (name) => slug.test(name) && name.length <= 64 && !device.test(name);

export function requireKind(path, kind) {
  let info;
  try {
    info = lstatSync(path);
  } catch (error) {
    if (error.code !== "ENOENT") throw error;
  }
  if (kind === "directory" ? !info?.isDirectory() : !info?.isFile()) {
    throw new Error(`Expected a real ${kind}: ${path}`);
  }
  return info;
}

function optionalDirectory(path) {
  let info;
  try { info = lstatSync(path); }
  catch (error) {
    if (error.code === "ENOENT") return false;
    throw error;
  }
  if (!info.isDirectory()) throw new Error(`Expected a real directory: ${path}`);
  return true;
}

export function readCatalog(root) {
  requireKind(root, "directory");
  const manifestPath = join(root, "marketplace.json");
  requireKind(manifestPath, "file");
  const marketplace = readMarketplaceManifest(manifestPath);
  if (!allowedName(marketplace.name)) throw new Error("Invalid marketplace name.");
  requireKind(join(root, "plugins"), "directory");
  const plugins = new Map();
  const skills = new Map();
  const names = new Set();
  for (const domain of marketplace.plugins) {
    if (!allowedName(domain)) throw new Error(`Invalid domain name: ${domain}.`);
    const folder = join(root, "plugins", domain);
    requireKind(folder, "directory");
    const manifest = join(folder, "plugin.json");
    requireKind(manifest, "file");
    const plugin = readPluginManifest(manifest);
    if (!allowedName(plugin.name) || names.has(plugin.name)) {
      throw new Error(`Invalid or duplicate plugin name: ${plugin.name}.`);
    }
    names.add(plugin.name);
    const packages = new Map();
    const skillRoot = join(folder, "skills");
    if (optionalDirectory(skillRoot)) {
      for (const name of readdirSync(skillRoot).sort()) {
        if (!allowedName(name) || skills.has(name)) {
          throw new Error(`Invalid or duplicate skill in ${marketplace.name}: ${name}.`);
        }
        const path = join(skillRoot, name);
        requireKind(path, "directory");
        requireKind(join(path, "SKILL.md"), "file");
        const skill = { name, path, version: plugin.version, root, marketplace: marketplace.name };
        skills.set(name, skill);
        packages.set(name, skill);
      }
    }
    plugins.set(domain, { plugin, packages });
  }
  return { marketplace, plugins, skills };
}

export function selectDependency(dep, catalogs) {
  const catalog = catalogs.get(dep.marketplace);
  if (!catalog) throw new Error(`Provide --catalog for the ${dep.marketplace} marketplace.`);
  const selection = dep.skill
    ? [catalog.skills.get(dep.skill)].filter(Boolean)
    : [...(catalog.plugins.get(dep.domain)?.packages.values() ?? [])];
  if (!selection.length) {
    throw new Error(`No ${dep.skill ? "skill" : "domain"} ${dep.skill ?? dep.domain} in ${dep.marketplace}.`);
  }
  for (const skill of selection) {
    if (skill.version !== dep.version) {
      throw new Error(`${dep.marketplace}/${skill.name} has version ${skill.version}; expected ${dep.version}.`);
    }
  }
  const aliases = typeof dep.expose === "object" ? dep.expose : {};
  for (const name of Object.keys(aliases)) {
    if (!selection.some((skill) => skill.name === name)) {
      throw new Error(`expose names unselected skill ${name}.`);
    }
  }
  return selection.map((skill) => ({
    ...skill,
    alias: Object.hasOwn(aliases, skill.name) ? aliases[skill.name] : skill.name,
    exposed: dep.expose === true || Object.hasOwn(aliases, skill.name),
  }));
}

export function copySkillTree(from, to) {
  mkdirSync(to);
  for (const name of readdirSync(from)) {
    if (/^[.]git$/i.test(name)
        || /[<>:"\\|?*\x00-\x1f]|[. ]$/.test(name)
        || device.test(name)) {
      throw new Error(`Unsupported file name in skill: ${join(from, name)}`);
    }
    const source = join(from, name);
    const dest = join(to, name);
    const info = lstatSync(source);
    if (info.isDirectory()) {
      copySkillTree(source, dest);
    } else if (info.isFile()) {
      copyFileSync(source, dest, constants.COPYFILE_EXCL);
      chmodSync(dest, info.mode & 0o777);
    } else {
      throw new Error(`Only files and directories can be exported: ${source}`);
    }
  }
}

export function adjustFrontmatter(path, skill, client = "claude") {
  if (skill.exposed === undefined) return; // Locally authored skills are not changed.
  const text = readFileSync(path, "utf8");
  const match = /^---\r?\n([\s\S]*?)\r?\n---(?:\r?\n|$)/.exec(text);
  if (!match) throw new Error(`Missing SKILL.md frontmatter: ${path}`);
  const doc = parseDocument(match[1], { strict: true, uniqueKeys: true });
  if (doc.errors.length || !isMap(doc.contents) || doc.get("name") !== skill.name) {
    throw new Error(`Invalid SKILL.md frontmatter for ${skill.name}: ${path}`);
  }
  doc.set("name", skill.alias);
  if (client === "claude") doc.set("user-invocable", skill.exposed);
  writeFileSync(path, `---\n${doc.toString()}---\n${text.slice(match[0].length)}`);
}

export function copyNotices(from, to) {
  for (const name of ["LICENSE", "NOTICE"]) {
    let info;
    try { info = lstatSync(join(from, name)); }
    catch (error) {
      if (error.code === "ENOENT") continue;
      throw error;
    }
    if (!info.isFile()) throw new Error(`Expected a regular notice file: ${join(from, name)}`);
    mkdirSync(to, { recursive: true });
    copyFileSync(join(from, name), join(to, name), constants.COPYFILE_EXCL);
  }
}
