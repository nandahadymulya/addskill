import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { generate } from "../scripts/marketplace.mjs";

function fixture(t) {
  const root = mkdtempSync(join(tmpdir(), "skillkit-marketplace-"));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const write = (path, value) => writeFileSync(join(root, path), JSON.stringify(value));
  const read = (path) => JSON.parse(readFileSync(join(root, path), "utf8"));
  const setVersion = (version) => write("package.json", { name: "skillkit", private: true, version });
  const add = (domain, skill) => {
    const plugin = `plugins/${domain}`;
    mkdirSync(join(root, plugin, "skills", skill), { recursive: true });
    writeFileSync(join(root, plugin, "skills", skill, "SKILL.md"), `---\nname: ${skill}\ndescription: A test skill\n---\n`);
    write(`${plugin}/plugin.json`, {
      $schema: "https://agent-plugins.org/schemas/1.0.0/plugin.schema.json",
      name: `skillkit-${domain}`, version: "0.0.0", description: "Synthetic release fixture",
      author: { name: "Example" }, license: "MIT",
    });
  };
  const setCatalog = (plugins, metadata = {}) => write("marketplace.json", {
    name: "fixture-marketplace", displayName: "Fixture", owner: "Example",
    description: "Synthetic catalog", plugins, ...metadata,
  });
  setVersion("0.0.0");
  return { root, write, read, setVersion, add, setCatalog };
}

test("uses one catalog for both clients and omits unlisted domains", (t) => {
  const f = fixture(t);
  f.add("tooling", "repo-scaffolding");
  f.add("knowledge", "second-brain");
  f.add("design", "visual-design");
  f.setCatalog(["tooling", "knowledge"]);
  assert.deepEqual(generate(f.root), { plugins: 2, skills: 2, version: "0.0.0" });
  const claude = f.read(".claude-plugin/marketplace.json");
  const codex = f.read(".agents/plugins/marketplace.json");
  assert.deepEqual(claude.plugins.map((x) => x.name), ["skillkit-tooling", "skillkit-knowledge"]);
  assert.deepEqual(claude.plugins.map((x) => x.source), codex.plugins.map((x) => x.source.path));
  assert.equal(claude.plugins[0].source, "./plugins/tooling");
  assert.equal(claude.name, "fixture-marketplace");
  assert.equal(codex.name, claude.name);
  assert.equal(claude.owner.name, "Example");
  assert.equal(codex.interface.displayName, "Fixture");
  f.setCatalog(["tooling", "knowledge"], { displayName: "Changed title" });
  assert.throws(() => generate(f.root, "check"), /stale/);
  generate(f.root);
  assert.equal(generate(f.root, "check").skills, 2);
});

test("rejects catalog drift and duplicate names", (t) => {
  const f = fixture(t);
  f.add("tooling", "repo-scaffolding");
  f.setCatalog(["tooling"]);
  generate(f.root);
  f.write(".agents/plugins/marketplace.json", {});
  assert.throws(() => generate(f.root, "check"), /stale/);
  f.add("knowledge", "repo-scaffolding");
  assert.throws(() => generate(f.root), /duplicate skill/);
});

test("only the release mode synchronizes a changed root version", (t) => {
  const f = fixture(t);
  f.add("design", "visual-design");
  f.setCatalog(["design"]);
  f.setVersion("0.1.0");
  assert.throws(() => generate(f.root), /expected version/);
  generate(f.root, "sync-version");
  assert.equal(f.read("plugins/design/plugin.json").version, "0.1.0");
  assert.equal(f.read(".agents/plugins/marketplace.json").plugins[0].version, "0.1.0");
  assert.equal(generate(f.root, "check").version, "0.1.0");
});

test("rejects unknown, duplicate, and malformed catalog entries before rendering", (t) => {
  const f = fixture(t);
  f.add("tooling", "repo-scaffolding");
  f.setCatalog(["knowledge"]);
  assert.throws(() => generate(f.root), /unknown plugin domain: knowledge/);
  f.setCatalog(["tooling", "tooling"]);
  assert.throws(() => generate(f.root), /duplicate plugin domain: tooling/);
  f.setCatalog(["../tooling"]);
  assert.throws(() => generate(f.root), /invalid plugin domain/);
  f.setCatalog([]);
  assert.throws(() => generate(f.root), /invalid marketplace metadata/);
  f.setCatalog(["tooling"], { owner: "" });
  assert.throws(() => generate(f.root), /invalid marketplace metadata/);
});

test("a selected build writes only its own catalog", (t) => {
  const f = fixture(t);
  f.add("design", "visual-design");
  f.setCatalog(["design"]);
  generate(f.root, "write", "codex");
  assert.equal(f.read(".agents/plugins/marketplace.json").plugins.length, 1);
  assert.throws(() => f.read(".claude-plugin/marketplace.json"), { code: "ENOENT" });
  assert.throws(() => generate(f.root, "write", "unknown"), /Invalid marketplace target/);
  assert.throws(() => generate(f.root, "sync-version", "claude"), /Invalid marketplace target/);
});
