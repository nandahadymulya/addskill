import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";
import { verifyReleasePR } from "../cli/distribution/prepare-release.mjs";

const source = fileURLToPath(new URL("../", import.meta.url));
// No test may reach the network.
const offline = "data:text/javascript,globalThis.fetch = async () => { throw new Error('network used') }";
const cargoToml = (version) => `[package]\nname = "addskill"\nversion = "${version}"\n`;

// The scripts find the workspace relative to themselves, so run copies of them.
function workspace(t, { version, cargo = cargoToml(version) }) {
  const root = mkdtempSync(join(tmpdir(), "addskill-version-test-"));
  t.after(() => rmSync(root, { force: true, recursive: true }));
  const write = (path, content) => {
    mkdirSync(dirname(join(root, path)), { recursive: true });
    writeFileSync(join(root, path), content);
  };
  for (const path of ["cli/distribution", "scripts"]) {
    cpSync(join(source, path), join(root, path), { recursive: true });
  }
  write("package.json", JSON.stringify({ name: "addskill", private: true, version }));
  write("cli/Cargo.toml", cargo);
  write("cli/Cargo.lock", `name = "addskill"\nversion = "${version}"\n`);
  write("docs/cli-cheatsheet.md", `**CLI version:** \`${version}\` <!-- cli-version -->\n`);
  write("binaries/addskill-windows-x64.zip", "zip fixture\n");
  const env = {
    ...process.env, GITHUB_REPOSITORY: "example/addskill", GITHUB_SHA: "a".repeat(40),
    GITHUB_REF: "refs/heads/main", GH_TOKEN: "fixture", RELEASE_TAG: "v0.0.0",
  };
  const run = (script, ...args) => spawnSync(process.execPath, ["--import", offline, join(root, script), ...args], { cwd: root, encoding: "utf8", env });
  return { root, run };
}

test("the version check rejects a prerelease", (t) => {
  const { run } = workspace(t, { version: "0.5.0-rc.1" });
  const result = run("scripts/cli-version.mjs", "--check");
  assert.equal(result.status, 1);
  assert.match(result.stderr, /exact stable release version X\.Y\.Z/);
});

test("the version check accepts the unreleased 0.0.0", (t) => {
  const { run } = workspace(t, { version: "0.0.0" });
  const result = run("scripts/cli-version.mjs", "--check");
  assert.equal(result.status, 0, result.stderr);
});

// A version line outside [package] must not stand in for the crate version.
const misleadingCargo = `[workspace.package]\nversion = "0.5.0"\n\n${cargoToml("0.4.0")}`;

for (const [script, ...args] of [
  ["cli/distribution/stage.mjs", "binaries", "dist"],
  ["cli/distribution/stage-windows.mjs", "binaries"],
  ["scripts/cli-version.mjs", "--check"],
]) {
  test(`${script} reads the Cargo version from [package]`, (t) => {
    const { run } = workspace(t, { version: "0.5.0", cargo: misleadingCargo });
    const result = run(script, ...args);
    assert.equal(result.status, 1);
    assert.match(result.stderr, /Cargo\.toml.*0\.5\.0.*0\.4\.0/);
  });
}

test("the Windows installer is staged for matching versions", (t) => {
  const { root, run } = workspace(t, { version: "0.5.0" });
  const result = run("cli/distribution/stage-windows.mjs", "binaries");
  assert.equal(result.status, 0, result.stderr);
  assert.match(readFileSync(join(root, "binaries/install.ps1"), "utf8"), /0\.5\.0/);
});

test("version sync rewrites the [package] version only", (t) => {
  const cargo = `[workspace.package]\nversion = "9.9.9"\n\n${cargoToml("0.4.0")}`;
  const { root, run } = workspace(t, { version: "0.5.0", cargo });
  writeFileSync(join(root, "cli/Cargo.lock"), 'name = "addskill"\nversion = "0.5.0"\n');
  const result = run("scripts/cli-version.mjs", "--sync-version");
  assert.equal(result.status, 0, result.stderr);
  assert.equal(readFileSync(join(root, "cli/Cargo.toml"), "utf8"), cargo.replace('"0.4.0"', '"0.5.0"'));
});

test("release preparation refuses v0.0.0 as a release tag", () => {
  const sha = "a".repeat(40);
  const repo = { full_name: "example/addskill" };
  const pull = {
    number: 1, state: "closed", merged_at: "2026-12-04T02:30:00Z", merge_commit_sha: sha,
    base: { ref: "main", repo }, head: { ref: "release/v0.0.0", repo },
  };
  assert.throws(() => verifyReleasePR({ tag: "v0.0.0", sha, repo: repo.full_name, pulls: [pull] }), /Invalid release input/);
});

test("tag creation refuses v0.0.0 before contacting GitHub", (t) => {
  const { run } = workspace(t, { version: "0.0.0" });
  const result = run("cli/distribution/prepare-release.mjs", "tag");
  assert.equal(result.status, 1);
  assert.match(result.stderr, /Missing stable release tag/);
});
