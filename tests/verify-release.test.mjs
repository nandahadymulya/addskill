import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";

const verifier = fileURLToPath(new URL("../cli/distribution/verify-release.mjs", import.meta.url));

test("binds release assets to the tagged Build run and refuses invalid npm publication inputs", (t) => {
  const cwd = mkdtempSync(join(tmpdir(), "addskill-release-test-"));
  t.after(() => rmSync(cwd, { force: true, recursive: true }));
  const run = (bin, args, overrides = {}) => spawnSync(bin, args, { cwd, encoding: "utf8", ...overrides });
  function exec(bin, ...args) {
    const ret = run(bin, args);
    assert.equal(ret.status, 0, ret.stderr);
    return ret.stdout.trim();
  }

  writeFileSync(join(cwd, "package.json"), '{"name":"addskill","private":true,"version":"0.1.0"}\n');
  exec("git", "init", "-q");
  exec("git", "add", "package.json");
  exec("git", "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-qm", "fixture");
  const commit = exec("git", "rev-parse", "HEAD");
  exec("git", "tag", "v0.1.0");
  exec("git", "update-ref", "refs/remotes/origin/main", commit);

  for (const dir of ["stage/release", "stage/Formula", "stage/packages", "pack/package", "bin", "published"]) {
    mkdirSync(join(cwd, dir), { recursive: true });
  }
  for (const file of ["addskill-darwin-universal", "addskill-linux-arm64", "addskill-linux-x64", "addskill-windows-x64.zip", "install.sh", "install.ps1"]) {
    writeFileSync(join(cwd, "stage/release", file), "staged fixture\n");
  }
  writeFileSync(join(cwd, "stage/Formula/addskill.rb"), 'version "0.1.0"\n');
  writeFileSync(join(cwd, "pack/package/package.json"), '{"name":"addskill","version":"0.1.0","bin":{"addskill":"addskill"}}\n');
  const tarball = "addskill-0.1.0.tgz";
  exec("tar", "-czf", `stage/packages/${tarball}`, "-C", "pack", "package");
  writeFileSync(join(cwd, "bin/gh"), `#!/bin/sh
set -eu
case "$1:$2" in
  api:*) printf '%s\\n' "$MOCK_RUN" ;;
  release:view) printf '%s\\n' "$MOCK_RELEASE" ;;
  run:download|release:download)
    kind=$1
    while [ "$1" != --dir ]; do shift; done
    if [ "$kind" = run ]; then cp -R stage/. "$2"; else cp published/* "$2"; fi
    ;;
  *) exit 2 ;;
esac
`, { mode: 0o755 });

  const build = { head_repository: { full_name: "owner/addskill" }, path: ".github/workflows/build.yml", event: "workflow_dispatch", head_branch: "main", head_sha: commit, conclusion: "success" };
  const release = { isDraft: false, isPrerelease: false, tagName: "v0.1.0" };
  const env = {
    ...process.env, PATH: `${join(cwd, "bin")}:${process.env.PATH}`,
    GITHUB_REPOSITORY: "owner/addskill", RELEASE_TAG: "v0.1.0", BUILD_RUN: "123", GITHUB_EVENT_NAME: "workflow_dispatch",
    GITHUB_OUTPUT: join(cwd, "output"),
    MOCK_RUN: JSON.stringify(build), MOCK_RELEASE: JSON.stringify(release),
  };
  function verify(args, overrides = {}) {
    return run(process.execPath, [verifier, ...args], { env: { ...env, ...overrides } });
  }

  let result = verify([], { MOCK_RUN: JSON.stringify({ ...build, head_sha: "not-the-tagged-commit" }) });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /exact tag commit/);
  result = verify([], { RELEASE_TAG: "v0.0.0" });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /not v0.0.0/);
  for (const invalid of [
    { ...build, head_repository: { full_name: "fork/addskill" } },
    { ...build, event: "pull_request" },
    { ...build, conclusion: "failure" },
  ]) {
    result = verify([], { MOCK_RUN: JSON.stringify(invalid) });
    assert.equal(result.status, 1);
  }

  const automatic = { GITHUB_EVENT_NAME: "push", GITHUB_REF: "refs/heads/main", GITHUB_SHA: commit, BUILD_RUN: "" };
  for (const invalid of [{ GITHUB_SHA: "another-commit" }, { GITHUB_REF: "refs/heads/feature" }, { BUILD_RUN: "123" }]) {
    result = verify([], { ...automatic, ...invalid });
    assert.equal(result.status, 1);
    assert.match(result.stderr, /same-run artifacts/);
  }
  result = verify([], automatic);
  assert.equal(result.status, 1, "automatic release needs the same-run artifact");
  result = verify([]);
  assert.equal(result.status, 0, result.stderr);
  rmSync(join(cwd, "release-assets"), { recursive: true });
  rmSync(join(cwd, "output"));
  exec("mv", "stage", "staged-cli-distribution");
  result = verify([], { ...automatic, MOCK_RUN: "not used" });
  assert.equal(result.status, 0, result.stderr);
  assert.equal(readFileSync(join(cwd, "output"), "utf8"), `commit=${commit}\ntag=v0.1.0\n`);

  for (const file of [tarball, "SHA256SUMS"]) copyFileSync(join(cwd, "release-assets", file), join(cwd, "published", file));
  result = verify(["--npm"], { MOCK_RELEASE: JSON.stringify({ ...release, isDraft: true }) });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /already be public/);
  result = verify(["--npm"]);
  assert.equal(result.status, 0, result.stderr);
  writeFileSync(join(cwd, "published", tarball), "tampered");
  result = verify(["--npm"]);
  assert.equal(result.status, 1);
  assert.match(result.stderr, /checksum does not match/);
});
