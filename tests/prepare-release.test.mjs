import { expect, test } from "bun:test";
import { nextTag, tagRelease, verifyReleasePR } from "../cli/distribution/prepare-release.mjs";

const repo = "example/addskill";
const sha = "a".repeat(40);
const other = "b".repeat(40);
const tag = "v0.3.0";
const release = { tag, sha };
const repoInfo = { full_name: repo };
const pr = {
  number: 27, state: "closed", merged_at: "2026-12-04T02:30:00Z", merge_commit_sha: sha,
  base: { ref: "main", repo: repoInfo }, head: { ref: "release/v0.3.0", repo: repoInfo },
};

test("an unchanged version does not prepare a release", () => {
  expect(nextTag("0.2.0", "0.2.0")).toBeNull();
  expect(nextTag("0.2.0", "0.2.1")).toBe("v0.2.1");
  expect(nextTag("0.2.9", "0.3.0")).toBe(tag);
  for (const invalid of ["0.1.9", "0.3.0-rc.1", "0.03.0", "0.3.0\n"]) {
    expect(() => nextTag("0.2.0", invalid)).toThrow();
  }
});

test("only the matching merged internal release PR is accepted", () => {
  expect(verifyReleasePR({ tag, sha, repo, pulls: [pr] })).toBe(27);
  const generated = { ...pr, head: { ...pr.head, ref: "changeset-release/main" } };
  expect(verifyReleasePR({ tag, sha, repo, pulls: [generated] })).toBe(27);
  for (const bad of [
    { ...generated, head: { ...generated.head, repo: { full_name: "fork/addskill" } } },
    { ...generated, head: { ...generated.head, ref: "changeset-release/develop" } },
    { ...pr, merged_at: null },
    { ...pr, merge_commit_sha: other },
    { ...pr, base: { ...pr.base, ref: "develop" } },
    { ...pr, head: { ...pr.head, ref: "feature/something" } },
    { ...pr, head: { ...pr.head, repo: { full_name: "fork/addskill" } } },
  ]) {
    expect(() => verifyReleasePR({ tag, sha, repo, pulls: [bad] })).toThrow("release/v0.3.0");
  }
  expect(() => verifyReleasePR({ tag, sha, repo, pulls: [pr, pr] })).toThrow();
});

function fakeGitHub({ main = sha, target = null } = {}) {
  const writes = [];
  const api = async (path, { method = "GET", body } = {}) => {
    if (method === "POST") {
      writes.push([path, body]);
      if (path === "git/refs") target = body.sha;
      return null;
    }
    if (path === "git/ref/heads/main") return { object: { sha: main } };
    if (path === `git/ref/tags/${tag}`) return target ? { object: { sha: target } } : null;
    if (path === `commits/${tag}`) return { sha: target };
    throw new Error(`Unexpected request: ${method} ${path}`);
  };
  return { api, writes };
}

test("rerunning tag creation reuses the matching tag without moving it", async () => {
  const { api, writes } = fakeGitHub();
  expect(await tagRelease(api, release)).toBe(true);
  expect(await tagRelease(api, release)).toBe(false);
  expect(writes).toEqual([["git/refs", { ref: `refs/tags/${tag}`, sha }]]);
  const mismatched = fakeGitHub({ target: other });
  await expect(tagRelease(mismatched.api, release)).rejects.toThrow("different commit");
  expect(mismatched.writes).toEqual([]);
  const moved = fakeGitHub({ main: other });
  await expect(tagRelease(moved.api, release)).rejects.toThrow("main moved");
  expect(moved.writes).toEqual([]);
});
