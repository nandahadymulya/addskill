import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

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
  if (typeof version !== "string" ||
      !/^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-[0-9A-Za-z.-]+)?$/.test(version)) {
    throw new Error("Invalid Skillkit collection version in package.json.");
  }

  const cargo = read(cargoPath);
  const packageSections = cargo.split(/(?=^\[)/m);
  const index = packageSections.findIndex((section) => /^\[package\]\r?\n/.test(section));
  const cargoPattern = /^(version = ")([^"\r\n]+)(" *)$/m;
  const crateVersion = getVersion(packageSections[index] ?? "", cargoPattern, cargoPath);
  const lockPattern = /^(name = "addskill"\r?\nversion = ")([^"\r\n]+)(")$/m;
  const lockVersion = getVersion(read(lockPath), lockPattern, lockPath);
  const docs = read(docsPath);
  const docsPattern = /^(\*\*CLI version:\*\* \x60)([^\x60\r\n]+)(\x60 <!-- cli-version -->)$/m;
  const docsVersion = getVersion(docs, docsPattern, docsPath);
  const replaceVersion = (_match, before, _oldVersion, after) => `${before}${version}${after}`;

  if (sync) {
    if (crateVersion !== version) {
      packageSections[index] = packageSections[index].replace(cargoPattern, replaceVersion);
      write(cargoPath, packageSections.join(""));
    }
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

  for (const [path, found] of [[cargoPath, crateVersion], [lockPath, lockVersion], [docsPath, docsVersion]]) {
    if (found !== version) {
      throw new Error(`${path}: expected CLI version ${version}, got ${found}. Run pnpm run sync:cli-version.`);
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
