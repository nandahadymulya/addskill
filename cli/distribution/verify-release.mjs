import { createHash } from "node:crypto";
import { spawnSync } from "node:child_process";
import { appendFileSync, copyFileSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const binaries = ["addskill-darwin-universal", "addskill-linux-arm64", "addskill-linux-x64", "addskill-windows-x64.zip"];
const tagPattern = /^v(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/;
const sha256 = (file) => createHash("sha256").update(readFileSync(file)).digest("hex");

function command(bin, ...args) {
  const result = spawnSync(bin, args, { encoding: "utf8" });
  if (result.error) throw result.error;
  if (result.status !== 0) {
    throw new Error(`${bin} ${args.slice(0, 2).join(" ")} failed: ${result.stderr.trim()}`);
  }
  return result.stdout.trim();
}

function checkNpm(tarball, version) {
  const pkg = JSON.parse(command("tar", "-xOf", tarball, "package/package.json"));
  if (pkg.name !== "addskill" || pkg.version !== version || pkg.bin?.addskill !== "addskill" || pkg.private || pkg.scripts) {
    throw new Error("Expected the versioned public AddSkill launcher package without lifecycle scripts.");
  }
}

function copy(source, dest) {
  const info = lstatSync(source);
  if (!info.isFile() || !info.size) throw new Error(`Not a nonempty release file: ${source}`);
  copyFileSync(source, dest);
}

function verify(tmp) {
  const [mode, extra] = process.argv.slice(2);
  const { GITHUB_REPOSITORY: repository, BUILD_RUN: runId, GITHUB_EVENT_NAME: event,
    GITHUB_REF: ref, GITHUB_SHA: sha, RELEASE_TAG: tag } = process.env;
  if (extra || (mode && mode !== "--npm")) throw new Error("Use no arguments or --npm.");
  if (!repository) throw new Error("GITHUB_REPOSITORY is required.");
  if (!tagPattern.test(tag ?? "") || tag === "v0.0.0") throw new Error("Use an existing stable vX.Y.Z release tag, not v0.0.0.");
  const version = tag.slice(1);
  const commit = command("git", "rev-parse", `refs/tags/${tag}^{commit}`);
  command("git", "merge-base", "--is-ancestor", commit, "refs/remotes/origin/main");
  const source = JSON.parse(command("git", "show", `${commit}:package.json`));
  if (source.name !== "addskill" || source.private !== true || source.version !== version) {
    throw new Error("The AddSkill workspace version at the tag does not match the release.");
  }

  const tarball = `addskill-${version}.tgz`;
  if (mode === "--npm") {
    const release = JSON.parse(command("gh", "release", "view", tag, "--repo", repository,
      "--json", "isDraft,isPrerelease,tagName"));
    if (release.isDraft || release.isPrerelease || release.tagName !== tag) throw new Error("The stable GitHub Release must already be public.");
    command("gh", "release", "download", tag, "--repo", repository, "--dir", tmp,
      "--pattern", tarball, "--pattern", "SHA256SUMS");
    const artifact = join(tmp, tarball);
    if (!readFileSync(join(tmp, "SHA256SUMS"), "utf8").split("\n").includes(`${sha256(artifact)}  ${tarball}`)) {
      throw new Error("Published npm tarball checksum does not match SHA256SUMS.");
    }
    checkNpm(artifact, version);
    mkdirSync("npm-package");
    copy(artifact, join("npm-package", tarball));
    console.log(`Verified published npm package ${tarball}.`);
    return;
  }

  let stage = tmp;
  if (event === "push") {
    if (ref !== "refs/heads/main" || sha !== commit || runId) {
      throw new Error("Automatic Release requires the tagged main commit and its same-run artifacts.");
    }
    stage = "staged-cli-distribution";
  } else {
    if (event !== "workflow_dispatch" || !/^[1-9]\d*$/.test(runId ?? "")) {
      throw new Error("Enter a successful numeric Build workflow run ID for manual recovery.");
    }
    const run = JSON.parse(command("gh", "api", `repos/${repository}/actions/runs/${runId}`));
    if (run.path !== ".github/workflows/build.yml" || run.event !== "workflow_dispatch" ||
        run.head_repository?.full_name !== repository || run.head_branch !== "main" ||
        run.head_sha !== commit || run.conclusion !== "success") {
      throw new Error("Use a successful dispatched Build run on main for this exact tag commit.");
    }
    command("gh", "run", "download", runId, "--repo", repository, "--dir", tmp, "--name", "staged-cli-distribution");
  }
  const files = [
    ...[...binaries, "install.sh", "install.ps1"].map((name) => [name, join(stage, "release", name)]),
    ["addskill.rb", join(stage, "Formula", "addskill.rb")],
    [tarball, join(stage, "packages", tarball)],
  ];
  checkNpm(join(stage, "packages", tarball), version);
  if (!readFileSync(join(stage, "Formula/addskill.rb"), "utf8").includes(`version "${version}"`)) {
    throw new Error("Homebrew formula version does not match the release.");
  }
  mkdirSync("release-assets");
  for (const [name, local] of files) copy(local, join("release-assets", name));
  writeFileSync("release-assets/SHA256SUMS", files.map(([name]) => `${sha256(join("release-assets", name))}  ${name}\n`).join(""));
  if (process.env.GITHUB_OUTPUT) appendFileSync(process.env.GITHUB_OUTPUT, `commit=${commit}\ntag=${tag}\n`);
  console.log(`Verified ${tag} assets from ${runId ? `Build run ${runId}` : "the same workflow run"}.`);
}

const temp = mkdtempSync(join(tmpdir(), "addskill-release-"));
try {
  verify(temp);
} catch (error) {
  console.error(`addskill release: ${error.message}`);
  process.exitCode = 1;
} finally {
  rmSync(temp, { force: true, recursive: true });
}
