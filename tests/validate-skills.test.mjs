import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";
import { stringify } from "yaml";

const validator = fileURLToPath(new URL("../scripts/validate-skills.mjs", import.meta.url));
const base = { name: "my-skill", description: "Validates JSON. Do not use for YAML." };
const anatomy = `# My Skill

## Overview
Validates JSON against a schema.

## When to Use
Use to check a JSON document.

## Core Process
1. Run the schema validator on the document.

## Common Rationalizations
A successful parse still leaves schema constraints unchecked.

## Red Flags
- The input was parsed without a schema.

## Verification
- Record the schema and validation result.`;

function fixture(label, {
  overrides = {}, body = "Read the [guide](references/guide.md).", yaml,
  exit = 0, expected = "0 error(s), 0 warning(s)", missing = false, sidecar = false, escape = false, referenceBody = "# Guide\n",
  structure = anatomy,
} = {}) {
  test(label, (t) => {
    const workspace = mkdtempSync(join(tmpdir(), "addskill-validator-"));
    t.after(() => rmSync(workspace, { recursive: true, force: true }));
    const skill = join(workspace, "my-skill");
    mkdirSync(join(skill, "references"), { recursive: true });
    if (!missing) writeFileSync(join(skill, "references/guide.md"), referenceBody);
    mkdirSync(join(skill, "assets"));
    writeFileSync(join(skill, "assets/example.svg"), "<svg />");
    if (sidecar) {
      mkdirSync(join(skill, "agents"));
      writeFileSync(join(skill, "agents/openai.yaml"), "interface: {}\n");
    }
    if (escape) {
      writeFileSync(join(workspace, "outside.md"), "# Outside\n");
      symlinkSync(join(workspace, "outside.md"), join(skill, "references/outside.md"));
      mkdirSync(join(workspace, "external-dir"));
      symlinkSync(join(workspace, "external-dir"), join(skill, "references/external-dir"));
    }
    writeFileSync(join(skill, "SKILL.md"), `---\n${yaml ?? stringify({ ...base, ...overrides })}---\n${structure}\n\n${body}\n`);
    const result = spawnSync(process.execPath, [validator, skill], { encoding: "utf8" });
    const output = result.stdout + result.stderr;
    assert.equal(result.status, exit, output);
    assert.ok(output.includes(expected), output);
  });
}

fixture("portable fields", { overrides: { license: "MIT", metadata: { version: "1" } } });
fixture("missing required heading", {
  structure: anatomy.replace("## Verification", "### Verification"), exit: 1, expected: "missing heading ## Verification",
});
fixture("renamed heading", {
  structure: anatomy.replace("## Core Process", "## Workflow"), exit: 1, expected: "unexpected heading ## Workflow",
});
fixture("heading order", {
  structure: anatomy.replace("## Overview", "## When to Use").replace(/## When to Use(?=\nUse to)/, "## Overview"),
  exit: 1, expected: "headings must appear in this order",
});
fixture("duplicate heading", {
  body: "## Verification\nRecord the result again.", exit: 1, expected: "duplicate heading ## Verification",
});
fixture("headings only inside a fenced example", {
  structure: `~~~~markdown\n${anatomy}\n~~~~`, exit: 1, expected: "missing heading ## Overview",
});
fixture("headings hidden in an HTML comment", {
  structure: `<!--\n~~~\n${anatomy}\n-->`, exit: 1, expected: "missing heading ## Overview",
});
fixture("nested headings and examples are allowed", {
  body: "### Evidence notes\n\n```markdown\n## Extra example\n```\n\n<!--\n## Hidden note\n-->",
});
fixture("required description", { yaml: "name: my-skill\n", exit: 1, expected: "missing required field description" });
fixture("forbidden field", { overrides: { "allowed-tools": "Read" }, exit: 1, expected: "allowed-tools: forbidden" });
fixture("unknown field", { overrides: { custom: "value" }, exit: 1, expected: "custom: unknown" });
fixture("malformed YAML", { yaml: "name: [\n", exit: 1, expected: "invalid YAML" });
fixture("duplicate YAML key", {
  yaml: "name: my-skill\nname: my-skill\ndescription: JSON\n", exit: 1, expected: "duplicate YAML mapping keys",
});
fixture("aliases are rejected", {
  yaml: "name: &shared my-skill\ndescription: *shared\n", exit: 1, expected: "invalid YAML",
});
fixture("metadata keys must be strings", {
  yaml: "name: my-skill\ndescription: Do not use for YAML.\nmetadata:\n  1: value\n",
  exit: 1, expected: "metadata must be a map from strings to strings",
});
fixture("name syntax", { overrides: { name: "my--skill" }, exit: 1, expected: "name must match" });
fixture("description cap", { overrides: { description: "a".repeat(1025) }, exit: 1, expected: "at most 1024 characters" });
fixture("compatibility type", {
  overrides: { compatibility: false }, exit: 1, expected: "compatibility must be a nonempty string",
});
fixture("client hint", { overrides: { compatibility: "Requires Claude Code." }, expected: "0 error(s), 1 warning(s)" });
fixture("near-miss hint", { overrides: { description: "Validates JSON." }, expected: "0 error(s), 1 warning(s)" });
fixture("metadata types", {
  overrides: { metadata: { version: 1 } }, exit: 1, expected: "metadata must be a map from strings to strings",
});
fixture("missing logo", { overrides: { metadata: { logo: "assets/missing.svg" } }, exit: 1, expected: "metadata.logo is missing" });
fixture("client sidecar", { sidecar: true, exit: 1, expected: "belongs in a client adapter" });
fixture("argument substitution", { body: "Use `$ARGUMENTS` or `$1`.", exit: 1, expected: "client-specific argument substitution" });
fixture("inline shell", { body: "Run !`echo example`.", exit: 1, expected: "client-specific inline shell execution" });
const cliClients = readFileSync(new URL("../cli/src/client.rs", import.meta.url), "utf8");
const installDirectories = new Set(
  [...cliClients.matchAll(/=> "(\.[a-z]+)",/g)].map((match) => match[1]),
);
test("reads every install directory from the CLI", () => {
  assert.deepEqual([...installDirectories].sort(), [".agents", ".claude", ".grok"]);
});
for (const directory of new Set([...installDirectories, ".agent", ".codex", ".cursor", ".gemini"])) {
  fixture(`client path ${directory}`, {
    body: `Read \`~/${directory}/config\`.`, exit: 1, expected: "hardcoded client path",
  });
}
fixture("missing internal link", { missing: true, exit: 1, expected: "link is missing" });
fixture("missing reference definition", { body: "[guide]: ./references/no.md", exit: 1, expected: "link is missing" });
fixture("symlink escape", {
  body: "[guide](references/outside.md)", escape: true, exit: 1, expected: "escapes the skill directory",
});
fixture("client invocation", { body: "Use `$my-skill`.", expected: "0 error(s), 1 warning(s)" });
fixture("long body", { body: Array(501).fill("Line").join("\n"), expected: "exceeds 500 lines" });
fixture("fenced examples and external links", {
  body: "~~~~text\nUse $1 from .claude/\n~~~\n[missing](references/no.md)\n~~~~\n[ok](https://example.com/references/no.md)",
});

fixture("unclosed code fence", {
  body: "```text\nExample.", exit: 1, expected: "unclosed code fence",
});
fixture("lines after an unclosed fence are still checked", {
  body: "```text\nRead `.claude/config`.", exit: 1, expected: "hardcoded client path",
});
fixture("links after an unclosed fence are still checked", {
  body: "~~~\n[Outside](../outside.md)", escape: true, exit: 1, expected: "escapes the skill directory",
});
fixture("unclosed HTML comment", {
  body: "<!--\nRead `.claude/config`.", exit: 1, expected: "unclosed HTML comment",
});
fixture("lines after an unclosed comment are still checked", {
  body: "<!--\nRead `.claude/config`.", exit: 1, expected: "hardcoded client path",
});
fixture("unclosed fence in a reference", {
  referenceBody: "# Guide\n\n```text\nExample.\n", exit: 1, expected: "references/guide.md: unclosed code fence",
});
fixture("inline backticks at the start of a line do not open a fence", { body: "``` `code` ``` stays inline." });
fixture("argument token boundary", { body: "Read `$ARGUMENTS_EXTRA` when available." });
fixture("reference link can navigate within the package", {
  referenceBody: "# Guide\n\nRead the [asset](../assets/example.svg).\n",
});
fixture("reference link cannot escape the package", {
  referenceBody: "# Guide\n\nRead the [outside file](../../outside.md).\n",
  escape: true, exit: 1, expected: "escapes the skill directory",
});
fixture("non-bundled path cannot escape the package", {
  body: "[Outside](../outside.md)", escape: true, exit: 1, expected: "escapes the skill directory",
});
fixture("reference symlink cannot escape the package", {
  referenceBody: "# Guide\n\n[Outside](outside.md)\n",
  escape: true, exit: 1, expected: "escapes the skill directory",
});
fixture("references heading accepts real links", {
  referenceBody: "# Guide\n\n## References\n- [Upstream](https://example.com/doc)\n",
});
fixture("empty references heading is rejected", {
  referenceBody: "# Guide\n\n## References\nNo sources here.\n\n## Next\n[Unrelated](https://example.com)\n",
  exit: 1, expected: "must contain at least 1 source link",
});
fixture("image and fenced example do not count as source links", {
  referenceBody: "# Guide\n\n## References\n![Logo](../assets/example.svg)\n~~~md\n[Sample](https://example.com)\n~~~\n",
  exit: 1, expected: "must contain at least 1 source link",
});

fixture("parent segments are not flattened before symlink resolution", {
  referenceBody: "# Guide\n\n[Asset](external-dir/../guide.md)\n",
  escape: true, exit: 1, expected: "escapes the skill directory",
});
