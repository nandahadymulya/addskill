import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const targets = [
  ["Darwin:arm64", "darwin-arm64", "on_macos", "on_arm"],
  ["Darwin:x86_64", "darwin-x64", "on_macos", "on_intel"],
  ["Linux:aarch64|Linux:arm64", "linux-arm64", "on_linux", "on_arm"],
  ["Linux:x86_64", "linux-x64", "on_linux", "on_intel"],
];

function stage() {
  const [input, output, extra] = process.argv.slice(2);
  if (!input || !output || extra) throw new Error("Usage: bun cli/distribution/stage.mjs <binaries> <new-output-dir>");
  const { version } = JSON.parse(readFileSync(new URL("../../package.json", import.meta.url)));
  if (!/^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/.test(version)) {
    throw new Error("Distribution requires an x.y.z version.");
  }
  const cargo = readFileSync(new URL("../Cargo.toml", import.meta.url), "utf8");
  if (cargo.match(/^version = "([^"]+)"$/m)?.[1] !== version) throw new Error("Cargo version differs from Skillkit.");
  const template = readFileSync(new URL("launcher.sh.in", import.meta.url), "utf8");
  const assets = targets.map(([pattern, platform, os, arch]) => {
    const name = `addskill-${platform}`;
    const bytes = readFileSync(join(input, name));
    if (!bytes.length) throw new Error(`Empty binary: ${name}`);
    const sha = createHash("sha256").update(bytes).digest("hex");
    return { pattern, name, os, arch, sha, bytes };
  });
  const dir = resolve(output);
  mkdirSync(dir);
  const release = join(dir, "release");
  const npm = join(dir, "npm");
  const formula = join(dir, "Formula");
  for (const path of [release, npm, formula]) mkdirSync(path);
  for (const { name, bytes } of assets) writeFileSync(join(release, name), bytes, { mode: 0o755 });
  const cases = assets.map(({ pattern, name, sha }) => `  ${pattern}) asset='${name}'; sha='${sha}' ;;`).join("\n");
  const launcher = (mode) => template.replace("@VERSION@", version).replace("@MODE@", mode).replace("@TARGETS@", cases);
  writeFileSync(join(release, "install.sh"), launcher("install"), { mode: 0o755 });
  writeFileSync(join(npm, "addskill"), launcher("run"), { mode: 0o755 });
  writeFileSync(join(npm, "package.json"), JSON.stringify({
    name: "addskill", version, description: "Run the Skillkit CLI",
    license: "MIT", repository: { type: "git", url: "git+https://github.com/nandahadymulya/skillkit.git" },
    bin: { addskill: "addskill" }, files: ["addskill"], os: ["darwin", "linux"], cpu: ["arm64", "x64"],
  }, null, 2) + "\n");
  copyFileSync(new URL("../../LICENSE", import.meta.url), join(npm, "LICENSE"));
  const sources = assets.map(({ os, arch, name, sha }) => `  ${os} do
    ${arch} do
      url "https://github.com/nandahadymulya/skillkit/releases/download/v${version}/${name}"
      sha256 "${sha}"
    end
  end`).join("\n\n");
  const install = assets.map(({ arch, os, name }) => `    bin.install "${name}" => "addskill" if OS.${os.slice(3)}? && Hardware::CPU.${arch === "on_arm" ? "arm" : "intel"}?`).join("\n");
  writeFileSync(join(formula, "addskill.rb"), `class Addskill < Formula
  desc "Install and maintain Skillkit skills"
  homepage "https://github.com/nandahadymulya/skillkit"
  version "${version}"
  license "MIT"

${sources}

  def install
${install}
    (bin/"addskill").chmod(0755)
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/addskill --version")
  end
end
`);
  console.log(`Staged addskill ${version}: release/, npm/, Formula/`);
}

try {
  stage();
} catch (error) {
  console.error(`addskill: ${error.message}`);
  process.exitCode = 1;
}
