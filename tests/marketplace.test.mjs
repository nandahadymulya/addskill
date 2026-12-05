import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { checkMarketplace, readPluginManifest } from "../scripts/marketplace.mjs";

function fixture(t) {
  const root = mkdtempSync(join(tmpdir(), "addskill-marketplace-"));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const write = (path, value) => writeFileSync(join(root, path), JSON.stringify(value));
  const read = (path) => JSON.parse(readFileSync(join(root, path), "utf8"));
  const setVersion = (version) => write("package.json", { name: "addskill", private: true, version });
  const add = (domain, skill) => {
    const plugin = `plugins/${domain}`;
    mkdirSync(join(root, plugin, "skills", skill), { recursive: true });
    writeFileSync(join(root, plugin, "skills", skill, "SKILL.md"), `---\nname: ${skill}\ndescription: A test skill\n---\n`);
    write(`${plugin}/plugin.json`, {
      $schema: "../../schemas/v1/plugin.schema.json",
      name: `addskill-${domain}`, version: "0.0.0", description: "Synthetic release fixture",
      author: { name: "Example" }, license: "MIT",
    });
  };
  const setCatalog = (plugins, metadata = {}) => write("marketplace.json", {
    $schema: "./schemas/v1/marketplace.schema.json",
    name: "addskill", displayName: "Fixture", owner: "Example",
    description: "Synthetic catalog", plugins, ...metadata,
  });
  setVersion("0.0.0");
  return { root, write, read, setVersion, add, setCatalog };
}

test("counts only listed skills while still validating other domains", (t) => {
  const f = fixture(t);
  f.add("tooling", "repo-scaffolding");
  f.add("knowledge", "second-brain");
  f.add("design", "visual-design");
  f.setCatalog(["tooling", "knowledge"]);
  assert.deepEqual(checkMarketplace(f.root), { plugins: 2, skills: 2, version: "0.0.0" });
  assert.throws(() => f.read(".claude-plugin/marketplace.json"), { code: "ENOENT" });
  assert.throws(() => f.read(".agents/plugins/marketplace.json"), { code: "ENOENT" });
  f.add("design", "repo-scaffolding");
  assert.throws(() => checkMarketplace(f.root), /duplicate skill/);
});

test("only the release mode synchronizes a changed root version", (t) => {
  const f = fixture(t);
  f.add("design", "visual-design");
  f.setCatalog(["design"]);
  f.setVersion("0.1.0");
  assert.throws(() => checkMarketplace(f.root), /expected version/);
  checkMarketplace(f.root, "sync-version");
  assert.equal(f.read("plugins/design/plugin.json").version, "0.1.0");
  assert.equal(checkMarketplace(f.root, "check").version, "0.1.0");
});

test("rejects unknown, duplicate, and malformed catalog entries during validation", (t) => {
  const f = fixture(t);
  f.add("tooling", "repo-scaffolding");
  f.setCatalog(["knowledge"]);
  assert.throws(() => checkMarketplace(f.root), /unknown plugin domain: knowledge/);
  f.setCatalog(["tooling", "tooling"]);
  assert.throws(() => checkMarketplace(f.root), /\/plugins.*duplicate/);
  f.setCatalog(["../tooling"]);
  assert.throws(() => checkMarketplace(f.root), /\/plugins\/0.*pattern/);
  f.setCatalog([]);
  assert.throws(() => checkMarketplace(f.root), /\/plugins.*fewer/);
  f.setCatalog(["tooling"], { owner: "" });
  assert.throws(() => checkMarketplace(f.root), /\/owner.*pattern/);
});

test("rejects shapes that violate the first-party schemas", (t) => {
  const f = fixture(t);
  f.add("tooling", "repo-scaffolding");
  f.setCatalog(["tooling"], { tags: ["unexpected"] });
  assert.throws(() => checkMarketplace(f.root), /marketplace\.json.*unexpected property tags/);
  f.setCatalog(["tooling"]);
  const path = "plugins/tooling/plugin.json";
  const original = f.read(path);
  f.write(path, { ...original, author: ["Example"] });
  assert.throws(() => checkMarketplace(f.root), /plugin\.json.*\/author.*object/);
  f.write(path, { ...original, $schema: "https://example.invalid/schema.json" });
  assert.throws(() => checkMarketplace(f.root), /plugin\.json.*\/\$schema.*local/);
});

test("keeps marketplace and domain IDs in the same namespace", (t) => {
  const f = fixture(t);
  f.add("tooling", "repo-scaffolding");
  f.setCatalog(["tooling"], { name: "other-marketplace" });
  assert.throws(() => checkMarketplace(f.root), /match the root package name/);
  f.setCatalog(["tooling"]);
  const path = "plugins/tooling/plugin.json";
  f.write(path, { ...f.read(path), name: "old-marketplace-tooling" });
  assert.throws(() => checkMarketplace(f.root), /name must be addskill-tooling/);
});

test("accepts Claude-shaped owner, author and local plugin entries", (t) => {
  const f = fixture(t);
  f.add("knowledge", "second-brain");
  const entry = { name: "addskill-knowledge", source: "./plugins/knowledge" };
  f.setCatalog([entry], { owner: { name: "Example", url: "https://example.invalid" } });
  const path = "plugins/knowledge/plugin.json";
  f.write(path, {
    ...f.read(path),
    author: { name: "Example", email: "author@example.invalid", url: "https://example.invalid" },
  });
  assert.deepEqual(checkMarketplace(f.root), { plugins: 1, skills: 1, version: "0.0.0" });
  f.setCatalog([entry], { owner: { email: "author@example.invalid" } });
  assert.throws(() => checkMarketplace(f.root), /owner.*required property.*name/);
});

test("rejects ambiguous domain entries and nonlocal sources", (t) => {
  const f = fixture(t);
  f.add("knowledge", "second-brain");
  const entry = { name: "addskill-knowledge", source: "./plugins/knowledge" };
  for (const source of ["./plugins/../knowledge", "https://example.invalid/plugin", "./plugins/knowledge/skills"]) {
    f.setCatalog([{ ...entry, source }]);
    assert.throws(() => checkMarketplace(f.root), /plugins.*source.*pattern/);
  }
  f.setCatalog([{ ...entry, name: "addskill-other" }]);
  assert.throws(() => checkMarketplace(f.root), /does not match source/);
  f.setCatalog(["knowledge", entry]);
  assert.throws(() => checkMarketplace(f.root), /duplicate plugin domain: knowledge/);
});

test("v1 schemas declare Draft 2020-12 and distinct canonical IDs", () => {
  const base = "https://raw.githubusercontent.com/nandahadymulya/addskills/main/schemas/v1/";
  for (const file of ["marketplace.schema.json", "plugin.schema.json"]) {
    const schema = JSON.parse(readFileSync(new URL(`../schemas/v1/${file}`, import.meta.url), "utf8"));
    assert.equal(schema.$schema, "https://json-schema.org/draft/2020-12/schema");
    assert.equal(schema.$id, base + file);
    assert.ok(schema.$defs);
  }
});

test("the plugin schema matches the shared team manifest examples", () => {
  const directory = fileURLToPath(new URL("fixtures/team-manifests/", import.meta.url));
  const index = JSON.parse(readFileSync(join(directory, "index.json"), "utf8"));
  assert.deepEqual(
    index.map(({ file }) => file).sort(),
    readdirSync(directory).filter((file) => file !== "index.json").sort(),
  );
  for (const { file, schema, sync, reason } of index) {
    assert.equal(Boolean(reason), schema !== sync, `${file}: give a reason exactly when the answers differ`);
    const read = () => readPluginManifest(join(directory, file));
    if (schema) assert.doesNotThrow(read, file);
    else assert.throws(read, file);
  }
});
