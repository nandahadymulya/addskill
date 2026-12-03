import { readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";

const fromRoot = (path) => new URL(`../${path}`, import.meta.url);
const read = (path) => JSON.parse(readFileSync(fromRoot(path), "utf8"));
const check = process.argv[2] === "--check";
if (process.argv.length > (check ? 3 : 2)) throw new Error("Expected only --check");

const pkg = read("package.json");
if (pkg.name !== "skillkit" || pkg.private !== true ||
    !/^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-[0-9A-Za-z.-]+)?$/.test(pkg.version)) {
  throw new Error("The root package must be private, named skillkit, and versioned.");
}

const manifests = [
  [".claude-plugin/plugin.json"],
  [".codex-plugin/plugin.json"],
  [".claude-plugin/marketplace.json", (doc) => doc.plugins?.[0]?.source === "./"],
  [".agents/plugins/marketplace.json", (doc) =>
    doc.plugins?.[0]?.source?.source === "local" &&
    doc.plugins?.[0]?.source?.path === "./"],
];

const documents = manifests.map(([path, validSource]) => {
  const doc = read(path);
  if (validSource && (doc.name !== "skillkit" || doc.plugins?.length !== 1 || !validSource(doc))) {
    throw new Error(`${path} must expose one local plugin from the repository root.`);
  }
  const entry = validSource ? doc.plugins[0] : doc;
  if (entry.name !== "skillkit-core" || typeof entry.version !== "string") {
    throw new Error(`${path} has an invalid plugin name or version field.`);
  }
  if (path === ".codex-plugin/plugin.json" && entry.skills !== "./skills/") {
    throw new Error(`${path} must reference the canonical skills directory.`);
  }
  return { path, doc, entry };
});

const skills = readdirSync(fromRoot("skills/"), { withFileTypes: true })
  .filter((entry) => entry.isDirectory());
if (!skills.length || !skills.every(({ name }) =>
  statSync(fromRoot(`skills/${name}/SKILL.md`), { throwIfNoEntry: false })?.isFile())) {
  throw new Error("Each bundled skill directory must contain SKILL.md.");
}

let failed = false;
for (const { path, doc, entry } of documents) {
  if (entry.version === pkg.version) continue;
  if (check) {
    console.error(`${path}: expected ${pkg.version}, found ${entry.version}`);
    failed = true;
  } else {
    entry.version = pkg.version;
    writeFileSync(fromRoot(path), JSON.stringify(doc, null, 2) + "\n");
  }
}
if (failed) process.exitCode = 1;
else console.log(`Skillkit marketplace: ${skills.length} skills, version ${pkg.version}`);
