import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import test from "node:test";
import { parse } from "yaml";

const directory = new URL("../.github/workflows/", import.meta.url);
const read = (file) => parse(readFileSync(new URL(file, directory), "utf8"));
const rank = { none: 0, read: 1, write: 2 };

// GitHub refuses to start a run when a called job asks for more than its caller grants.
test("callers grant every permission that a called workflow's jobs request", () => {
  const missing = [];
  let calls = 0;
  for (const file of readdirSync(directory).filter((name) => /\.ya?ml$/.test(name))) {
    const caller = read(file);
    for (const [id, job] of Object.entries(caller.jobs)) {
      if (!job.uses?.startsWith("./.github/workflows/")) continue;
      calls += 1;
      const granted = job.permissions ?? caller.permissions;
      assert.equal(typeof granted, "object", `${file} ${id}: list its permissions`);
      const callee = read(job.uses.slice("./.github/workflows/".length));
      for (const [calledId, called] of Object.entries(callee.jobs)) {
        for (const [scope, level] of Object.entries(called.permissions ?? callee.permissions ?? {})) {
          if (rank[level] > rank[granted[scope] ?? "none"]) {
            missing.push(`${file} ${id} -> ${job.uses} ${calledId}: ${scope}: ${level}`);
          }
        }
      }
    }
  }
  assert.ok(calls > 0, "no reusable workflow calls found");
  assert.deepEqual(missing, []);
});
