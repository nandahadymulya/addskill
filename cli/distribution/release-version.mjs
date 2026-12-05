import { readFileSync } from "node:fs";

// AddSkill releases stable versions only.
const STABLE = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$(?![\s\S])/;

export function versionParts(version) {
  const match = typeof version === "string" && STABLE.exec(version);
  if (!match) throw new Error(`Expected an exact stable release version X.Y.Z, got ${JSON.stringify(version)}.`);
  return match.slice(1).map(BigInt);
}

// v0.0.0 marks an unreleased workspace, so it is never tagged or released.
export function isReleaseTag(tag) {
  return typeof tag === "string" && tag.startsWith("v") && tag !== "v0.0.0" && STABLE.test(tag.slice(1));
}

// The crate version is the one in [package]. Other tables may carry version lines too.
export function cargoPackage(toml) {
  const sections = toml.split(/(?=^\[)/m);
  const index = sections.findIndex((section) => /^\[package\]\r?\n/.test(section));
  const pattern = /^(version = ")([^"\r\n]+)(" *)$/m;
  const version = sections[index]?.match(pattern)?.[2];
  if (!version) throw new Error("Missing CLI version in cli/Cargo.toml.");
  return {
    version,
    withVersion: (next) => sections.with(index, sections[index].replace(pattern, (_match, before, _old, after) => `${before}${next}${after}`)).join(""),
  };
}

// The version that distributions are staged for: stable, and the same in the workspace and the crate.
export function readReleaseVersion() {
  const read = (path) => readFileSync(new URL(path, import.meta.url), "utf8");
  const { version } = JSON.parse(read("../../package.json"));
  versionParts(version);
  const crate = cargoPackage(read("../Cargo.toml")).version;
  if (crate !== version) throw new Error(`cli/Cargo.toml: expected CLI version ${version}, got ${crate}.`);
  return version;
}
