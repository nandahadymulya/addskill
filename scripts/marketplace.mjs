import { lstatSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { claude } from "./marketplace/claude.mjs";
import { codex } from "./marketplace/codex.mjs";

const schema = "https://agent-plugins.org/schemas/1.0.0/plugin.schema.json";
const slug = /^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$/;
const fields = new Set(["$schema", "name", "version", "description", "author", "license"]);
const adapters = [
  ["claude", ".claude-plugin/marketplace.json", claude],
  ["codex", ".agents/plugins/marketplace.json", codex],
];

function directories(path) {
  const entries = readdirSync(path, { withFileTypes: true });
  for (const entry of entries) {
    if (entry.isSymbolicLink()) throw new Error(`Unexpected symlink: ${join(path, entry.name)}`);
  }
  return entries.filter((entry) => entry.isDirectory()).map(({ name }) => name).sort();
}

export function generate(root, mode = "write", target = "all") {
  const selected = adapters.filter(([id]) => target === "all" || id === target);
  if (!selected.length || (mode === "sync-version" && target !== "all")) {
    throw new Error("Invalid marketplace target for this mode.");
  }
  const read = (path) => JSON.parse(readFileSync(join(root, path), "utf8"));
  const pkg = read("package.json");
  if (pkg.name !== "skillkit" || pkg.private !== true ||
      !/^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-[0-9A-Za-z.-]+)?$/.test(pkg.version)) {
    throw new Error("Expected the private versioned Skillkit root package.");
  }

  const files = new Map();
  const skillNames = new Set();
  const domains = directories(join(root, "plugins"));
  if (!domains.length) throw new Error("No plugin domains found.");
  const plugins = domains.map((domain) => {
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
      files.set(manifest, plugin);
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
    return { name: plugin.name, version: plugin.version, description: plugin.description, path: `./${path}` };
  });

  const catalog = {
    name: "skillkit",
    displayName: "Skillkit",
    owner: "Nanda Hady Mulya",
    description: "Portable agent skills for engineering, knowledge, and design.",
    plugins,
  };

  for (const [, path, render] of selected) files.set(path, render(catalog));
  for (const [path, data] of files) {
    const destination = join(root, path);
    const rendered = JSON.stringify(data, null, 2) + "\n";
    if (mode === "check") {
      if (readFileSync(destination, "utf8") !== rendered) {
        throw new Error(`${path} is stale; run npm run generate:marketplace.`);
      }
    } else {
      mkdirSync(dirname(destination), { recursive: true });
      writeFileSync(destination, rendered);
    }
  }
  return { plugins: plugins.length, skills: skillNames.size, version: pkg.version };
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const args = process.argv.slice(2);
  let mode = "write";
  let target = "all";
  if (args.length === 1 && args[0] === "--check") mode = "check";
  else if (args.length === 1 && args[0] === "--sync-version") mode = "sync-version";
  else if (args.length === 2 && args[0] === "--target") target = args[1];
  else if (args.length) throw new Error("Use --check, --sync-version, or --target <all|claude|codex>.");
  const root = fileURLToPath(new URL("../", import.meta.url));
  const { plugins, skills, version } = generate(root, mode, target);
  console.log(`Skillkit marketplace: ${plugins} plugins, ${skills} skills, version ${version}`);
}
