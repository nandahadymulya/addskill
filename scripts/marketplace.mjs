import { lstatSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import Ajv2020 from "ajv/dist/2020.js";

const readJson = (path) => JSON.parse(readFileSync(path, "utf8"));
const marketplaceSchema = readJson(new URL("../schemas/v1/marketplace.schema.json", import.meta.url));
const pluginSchema = readJson(new URL("../schemas/v1/plugin.schema.json", import.meta.url));
const ajv = new Ajv2020({ strict: true, allErrors: true, ownProperties: true });
const validateMarketplace = ajv.compile(marketplaceSchema);
const validatePlugin = ajv.compile(pluginSchema);
const slug = new RegExp(marketplaceSchema.$defs.slug.pattern);
const version = new RegExp(pluginSchema.properties.version.pattern);
const domainLength = marketplaceSchema.$defs.slug.maxLength;

function checkShape(validate, path, value) {
  if (validate(value)) return;
  const problems = validate.errors.map(({ instancePath, keyword, params, message }) => {
    const at = instancePath || "/";
    if (keyword === "additionalProperties") return `${at} has unexpected property ${params.additionalProperty}`;
    if (keyword === "const" && instancePath === "/$schema") {
      return `${at} must reference the local schema ${params.allowedValue}`;
    }
    return `${at} ${message}`;
  });
  throw new Error(`${path}: ${problems.join("; ")}`);
}

export function readMarketplaceManifest(path) {
  const manifest = readJson(path);
  checkShape(validateMarketplace, path, manifest);
  return manifest;
}

export function readPluginManifest(path) {
  const manifest = readJson(path);
  checkShape(validatePlugin, path, manifest);
  return manifest;
}

function directories(path) {
  const entries = readdirSync(path, { withFileTypes: true });
  for (const entry of entries) {
    if (entry.isSymbolicLink()) throw new Error(`Unexpected symlink: ${join(path, entry.name)}`);
  }
  return entries.filter((entry) => entry.isDirectory()).map(({ name }) => name).sort();
}

export function checkMarketplace(root, mode = "check") {
  const read = (path) => readJson(join(root, path));
  const pkg = read("package.json");
  if (pkg.name !== "addskill" || pkg.private !== true ||
      typeof pkg.version !== "string" || !version.test(pkg.version)) {
    throw new Error("Expected the private versioned AddSkill root package.");
  }

  const updates = new Map();
  const skillNames = new Set();
  const domains = directories(join(root, "plugins"));
  const catalog = readMarketplaceManifest(join(root, "marketplace.json"));
  if (catalog.name !== pkg.name) {
    throw new Error("marketplace.json: name must match the root package name.");
  }
  const selected = new Set();
  for (const entry of catalog.plugins) {
    const legacy = typeof entry === "string";
    const domain = legacy ? entry : entry.source.slice("./plugins/".length);
    if (!legacy && entry.name !== `${catalog.name}-${domain}`) {
      throw new Error(`marketplace.json: ${entry.name} does not match source ${entry.source}`);
    }
    if (!domains.includes(domain)) throw new Error(`marketplace.json: unknown plugin domain: ${domain}`);
    if (selected.has(domain)) throw new Error(`marketplace.json: duplicate plugin domain: ${domain}`);
    selected.add(domain);
  }
  let skillCount = 0;
  for (const domain of domains) {
    const path = `plugins/${domain}`;
    const manifest = `${path}/plugin.json`;
    if (!slug.test(domain) || domain.length > domainLength ||
        !lstatSync(join(root, manifest)).isFile()) {
      throw new Error(`Invalid plugin package: ${path}`);
    }
    const plugin = readPluginManifest(join(root, manifest));
    const pluginId = `${catalog.name}-${domain}`;
    if (plugin.name !== pluginId) {
      throw new Error(`${manifest}: name must be ${pluginId}.`);
    }
    if (plugin.license !== "MIT") throw new Error(`${manifest}: AddSkill domains must use MIT.`);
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
    if (selected.has(domain)) skillCount += skills.length;
  }
  for (const [path, data] of updates) {
    writeFileSync(join(root, path), JSON.stringify(data, null, 2) + "\n");
  }
  return { plugins: selected.size, skills: skillCount, version: pkg.version };
}

export function runMarketplace(root, args) {
  try {
    const [flag, extra] = args;
    if (extra || (flag && !["--check", "--sync-version"].includes(flag))) {
      throw new Error("Use --check or --sync-version.");
    }
    const mode = flag === "--sync-version" ? "sync-version" : "check";
    const { plugins, skills, version } = checkMarketplace(root, mode);
    console.log(`AddSkill marketplace: ${plugins} domains, ${skills} skills, version ${version}`);
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  runMarketplace(fileURLToPath(new URL("../", import.meta.url)), process.argv.slice(2));
}
