import { spawnSync } from "node:child_process";
import { appendFileSync } from "node:fs";

const SHA = /^[a-f0-9]{40}$(?![\s\S])/;
const VERSION = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$(?![\s\S])/;
const REPOSITORY = /^[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+$/;

function versionParts(version) {
  const match = typeof version === "string" && VERSION.exec(version);
  if (!match) throw new Error("Expected an exact stable release version X.Y.Z.");
  return match.slice(1).map(BigInt);
}

export function nextTag(previous, current) {
  if (previous === current) return null;
  const oldParts = versionParts(previous);
  const parts = versionParts(current);
  const firstChange = parts.findIndex((number, index) => number !== oldParts[index]);
  if (firstChange < 0 || parts[firstChange] < oldParts[firstChange] || current === "0.0.0") {
    throw new Error("The release version must increase.");
  }
  return `v${current}`;
}

export function verifyReleasePR({ tag, sha, repo, pulls }) {
  if (!SHA.test(sha) || !REPOSITORY.test(repo) || !VERSION.test(tag.slice(1)) || !tag.startsWith("v")) {
    throw new Error("Invalid release input.");
  }
  const approved = pulls.filter((pr) => (
    pr.state === "closed" && pr.merged_at && pr.merge_commit_sha === sha
    && pr.base?.ref === "main" && pr.base?.repo?.full_name === repo
    && (pr.head?.ref === `release/${tag}` || pr.head?.ref === "changeset-release/main")
    && pr.head?.repo?.full_name === repo
  ));
  if (approved.length !== 1) {
    throw new Error(`Expected one merged same-repository Changesets or release/${tag} PR for this main commit.`);
  }
  return approved[0].number;
}

async function verifyMain(api, sha) {
  const main = await api("git/ref/heads/main");
  if (main.object?.sha !== sha) {
    throw new Error("main moved. Do not tag or dispatch a build for a different commit.");
  }
}

async function resolveTag(api, tag) {
  const ref = await api(`git/ref/tags/${tag}`, { missing: true });
  if (!ref) return null;
  return (await api(`commits/${tag}`)).sha;
}

export async function tagRelease(api, { tag, sha }) {
  await verifyMain(api, sha);
  const existing = await resolveTag(api, tag);
  if (existing && existing !== sha) throw new Error(`Tag ${tag} points to a different commit.`);
  if (!existing) {
    await api("git/refs", { method: "POST", body: { ref: `refs/tags/${tag}`, sha } });
  }
  if (await resolveTag(api, tag) !== sha) throw new Error("Could not verify the release tag.");
  return !existing;
}

export async function dispatchBuild(api, { tag, sha }) {
  await verifyMain(api, sha);
  if (await resolveTag(api, tag) !== sha) throw new Error("Build must match the verified tag.");
  const runs = await api(`actions/workflows/build.yml/runs?branch=main&event=workflow_dispatch&head_sha=${sha}`);
  const existing = runs.workflow_runs?.find((run) => (
    run.path === ".github/workflows/build.yml" && run.head_branch === "main"
    && run.event === "workflow_dispatch" && run.head_sha === sha && run.display_title === `Build release ${tag}`
  ));
  if (existing) return existing.html_url ?? "verified Build already exists";
  await verifyMain(api, sha);
  await api("actions/workflows/build.yml/dispatches", { method: "POST", body: { ref: "main", inputs: { expected_sha: sha, release_tag: tag } } });
  return null;
}

function workspaceVersion(sha) {
  if (!SHA.test(sha)) throw new Error("Expected an exact Git commit SHA.");
  const r = spawnSync("git", ["show", `${sha}:package.json`], { encoding: "utf8" });
  if (r.error || r.status !== 0) throw new Error("Could not read the workspace version from Git.");
  const pkg = JSON.parse(r.stdout);
  if (pkg.name !== "addskill" || pkg.private !== true) throw new Error("Expected the private AddSkill workspace package.");
  return pkg.version;
}

function apiClient(repo, token) {
  return async (endpoint, { method = "GET", body, missing = false } = {}) => {
    const response = await fetch(`https://api.github.com/repos/${repo}/${endpoint}`, {
      method,
      headers: {
        Accept: "application/vnd.github+json",
        Authorization: `Bearer ${token}`,
        "X-GitHub-Api-Version": "2022-11-28",
        "Content-Type": "application/json",
      },
      body: body && JSON.stringify(body),
      signal: AbortSignal.timeout(15000),
      redirect: "error",
    });
    if (missing && response.status === 404) return null;
    if (!response.ok) throw new Error(`GitHub ${method} ${endpoint} failed (HTTP ${response.status}).`);
    if (response.status === 204) return null;
    return response.json();
  };
}

async function main() {
  const mode = process.argv[2];
  const { GITHUB_REPOSITORY: repo, GITHUB_SHA: sha, GITHUB_REF: ref, GH_TOKEN: token,
    BEFORE_SHA: before, RELEASE_TAG: tag, GITHUB_OUTPUT: output } = process.env;
  if (!repo || !REPOSITORY.test(repo) || !token || !sha || !SHA.test(sha) || ref !== "refs/heads/main") {
    throw new Error("Release preparation requires authenticated execution on main.");
  }
  const api = apiClient(repo, token);
  if (mode === "plan") {
    const candidate = nextTag(workspaceVersion(before ?? ""), workspaceVersion(sha));
    if (!candidate) {
      console.log("Workspace version unchanged; no tag or release build.");
      return;
    }
    const pr = verifyReleasePR({ tag: candidate, sha, repo, pulls: await api(`commits/${sha}/pulls?per_page=100`) });
    if (!output) throw new Error("Missing GitHub Actions output path.");
    appendFileSync(output, `tag=${candidate}\n`);
    console.log(`Verified PR #${pr} for ${candidate} at ${sha}.`);
    return;
  }
  if (!tag?.startsWith("v") || !VERSION.test(tag.slice(1))) throw new Error("Missing stable release tag.");
  if (mode === "tag") {
    const created = await tagRelease(api, { tag, sha });
    console.log(created ? `Created ${tag} at ${sha}.` : `${tag} already points to ${sha}.`);
  } else if (mode === "build") {
    const existing = await dispatchBuild(api, { tag, sha });
    console.log(existing ? `Build already started: ${existing}` : `Started Build for ${tag}.`);
  } else {
    throw new Error("Expected plan, tag, or build.");
  }
}

if (import.meta.main) {
  try {
    await main();
  } catch (error) {
    console.error(`addskill release preparation: ${error.message}`);
    process.exitCode = 1;
  }
}
