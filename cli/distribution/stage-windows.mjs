import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

try {
  const [directory, extra] = process.argv.slice(2);
  if (!directory || extra) throw new Error("Usage: bun cli/distribution/stage-windows.mjs <artifact-dir>");
  const { version } = JSON.parse(readFileSync(new URL("../../package.json", import.meta.url)));
  const cargo = readFileSync(new URL("../Cargo.toml", import.meta.url), "utf8");
  if (!/^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/.test(version) ||
      cargo.match(/^version = "([^"]+)"$/m)?.[1] !== version) {
    throw new Error("Windows installer requires matching x.y.z workspace and Cargo versions.");
  }
  const archive = readFileSync(join(directory, "addskill-windows-x64.zip"));
  if (!archive.length) throw new Error("Empty Windows ZIP.");
  const hash = createHash("sha256").update(archive).digest("hex");
  const template = readFileSync(new URL("install.ps1.in", import.meta.url), "utf8");
  writeFileSync(join(directory, "install.ps1"), template.replace("@VERSION@", version).replace("@SHA256@", hash));
} catch (error) {
  console.error(`addskill: ${error.message}`);
  process.exitCode = 1;
}
