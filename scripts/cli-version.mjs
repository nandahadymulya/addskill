import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { cargoPackage, versionParts } from "../cli/distribution/release-version.mjs";

const root = fileURLToPath(new URL("../", import.meta.url));
const cargoPath = "cli/Cargo.toml";
const lockPath = "cli/Cargo.lock";
const docsPath = "docs/cli-cheatsheet.md";
const read = (path) => readFileSync(join(root, path), "utf8");
const write = (path, content) => writeFileSync(join(root, path), content);

function getVersion(text, pattern, path) {
  const match = text.match(pattern);
  if (!match) throw new Error(`Missing CLI version in ${path}.`);
  return match[2];
}

function syncOrCheck(sync) {
  const { version } = JSON.parse(read("package.json"));
  versionParts(version);

  const cargo = cargoPackage(read(cargoPath));
  const lockPattern = /^(name = "addskill"\r?\nversion = ")([^"\r\n]+)(")$/m;
  const lockVersion = getVersion(read(lockPath), lockPattern, lockPath);
  const docs = read(docsPath);
  const docsPattern = /^(\*\*CLI version:\*\* \x60)([^\x60\r\n]+)(\x60 <!-- cli-version -->)$/m;
  const docsVersion = getVersion(docs, docsPattern, docsPath);
  const replaceVersion = (_match, before, _oldVersion, after) => `${before}${version}${after}`;

  if (sync) {
    if (cargo.version !== version) write(cargoPath, cargo.withVersion(version));
    if (lockVersion !== version) {
      const update = spawnSync(
        "cargo",
        ["update", "--workspace", "--offline", "--manifest-path", cargoPath],
        { cwd: root, stdio: "inherit" },
      );
      if (update.error || update.status !== 0) {
        throw new Error("Could not update cli/Cargo.lock. Cache the CLI dependencies and retry version sync.");
      }
    }
    if (docsVersion !== version) write(docsPath, docs.replace(docsPattern, replaceVersion));
    return syncOrCheck(false);
  }

  for (const [path, found] of [[cargoPath, cargo.version], [lockPath, lockVersion], [docsPath, docsVersion]]) {
    if (found !== version) {
      throw new Error(`${path}: expected CLI version ${version}, got ${found}. Run bun run sync:cli-version.`);
    }
  }
  console.log(`CLI and cheatsheet: ${version}`);
}

try {
  const [flag, extra] = process.argv.slice(2);
  if (extra || (flag && !["--check", "--sync-version"].includes(flag))) {
    throw new Error("Use --check or --sync-version.");
  }
  syncOrCheck(flag === "--sync-version");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
