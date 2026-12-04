import { expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { syncSkills } from "../scripts/sync-skills.mjs";

const plugin = {
  $schema: "../../schemas/v1/plugin.schema.json", name: "team-brain",
  version: "0.1.0", description: "Test catalog", author: { name: "Fixture" }, license: "MIT",
};
const dependency = { marketplace: "addskill", version: "0.1.0" };

function json(path, value) {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, JSON.stringify(value));
}

function setup(run) {
  const dir = mkdtempSync(join(tmpdir(), "addskill-sync-test-"));
  try {
    const project = join(dir, "project");
    const checkout = join(dir, "source");
    const manifest = join("plugins", "brain", "plugin.json");
    json(join(checkout, "marketplace.json"), {
      $schema: "./schemas/v1/marketplace.schema.json",
      name: "addskill", displayName: "AddSkills", owner: "Fixture", description: "Example",
      plugins: ["knowledge"],
    });
    json(join(checkout, "plugins/knowledge/plugin.json"), { ...plugin, name: "addskill-knowledge" });
    writeFileSync(join(checkout, "LICENSE"), "Upstream license notice\n");
    for (const skill of ["second-brain", "example-skill"]) {
      const base = join(checkout, "plugins/knowledge/skills", skill);
      mkdirSync(join(base, "references"), { recursive: true });
      writeFileSync(join(base, "SKILL.md"), `---\nname: ${skill}\ndescription: Example.\n---\n\nRead [notes](references/notes.md).\n`);
      writeFileSync(join(base, "references/notes.md"), "Companion resource.\n");
    }
    const set = (dependencies) => json(join(project, manifest), { ...plugin, dependencies });
    const sync = (client, apply = false) => syncSkills(project, manifest, client, [checkout], apply);
    return run({ project, checkout, set, sync });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

test("previews one skill and installs just its alias and supporting files", () => setup(({ project, set, sync }) => {
  set([{ ...dependency, skill: "second-brain", expose: { "second-brain": "kage-brain" } }]);
  expect(sync(".claude")).toEqual([{ name: "second-brain", alias: "kage-brain", version: "0.1.0" }]);
  expect(existsSync(join(project, ".claude"))).toBe(false);
  sync(".claude", true);
  expect(readdirSync(join(project, ".claude/skills"))).toEqual(["kage-brain"]);
  const installed = join(project, ".claude/skills/kage-brain");
  const text = readFileSync(join(installed, "SKILL.md"), "utf8");
  expect(text).toContain("name: kage-brain\n");
  expect(text).toContain("user-invocable: true");
  expect(readFileSync(join(installed, "references/notes.md"), "utf8")).toBe("Companion resource.\n");
  expect(readFileSync(join(installed, "licenses/addskill/LICENSE"), "utf8")).toBe("Upstream license notice\n");
  expect(() => sync(".claude", true)).toThrow("refusing to overwrite");
}));

test("selects an entire domain while keeping non-Claude frontmatter portable", () => setup(({ project, set, sync }) => {
  set([{ ...dependency, domain: "knowledge", expose: true }]);
  sync(".agents", true);
  expect(readdirSync(join(project, ".agents/skills"))).toEqual(["example-skill", "second-brain"]);
  expect(readFileSync(join(project, ".agents/skills/second-brain/SKILL.md"), "utf8"))
    .not.toContain("user-invocable");
}));

test("rejects invalid version, overlapping aliases, and impossible selections before writing", () => setup(({ project, set, sync }) => {
  const dep = { ...dependency, skill: "second-brain" };
  set([{ ...dep, version: "^0.1.0" }]);
  expect(() => sync(".claude", true)).toThrow("pattern");
  set([{ ...dep, version: "0.2.0" }]);
  expect(() => sync(".claude", true)).toThrow("expected 0.2.0");
  set([{ ...dep, domain: "knowledge" }]);
  expect(() => sync(".claude", true)).toThrow("oneOf");
  set([{ ...dep, expose: { "example-skill": "invalid" } }]);
  expect(() => sync(".claude", true)).toThrow("unselected skill");
  set([dep, { ...dependency, domain: "knowledge" }]);
  expect(() => sync(".claude", true)).toThrow("conflicting skill");
  set([{ ...dep, skill: "missing-skill" }]);
  expect(() => sync(".claude", true)).toThrow("No skill");
  expect(existsSync(join(project, ".claude"))).toBe(false);
}));

if (process.platform !== "win32") {
  test("does not follow symlinks and does not write an incomplete sync", () => setup(({ project, checkout, set, sync }) => {
    set([{ ...dependency, domain: "knowledge" }]);
    symlinkSync("SKILL.md", join(checkout, "plugins/knowledge/skills/second-brain/linked.md"));
    expect(() => sync(".claude", true)).toThrow("Only files and directories");
    expect(existsSync(join(project, ".claude"))).toBe(false);
  }));
}
