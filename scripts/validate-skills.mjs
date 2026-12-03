import { lstatSync, readFileSync, readdirSync, realpathSync, statSync } from "node:fs";
import { basename, dirname, join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { parse, parseAllDocuments } from "yaml";

const root = fileURLToPath(new URL("../", import.meta.url));
const policy = parse(readFileSync(new URL("validation/skills.yml", import.meta.url), "utf8")).allowed_frontmatter_keys;
const namePattern = /^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$/;
const client = /\b(?:Claude(?: Code)?|Cursor|Codex|Antigravity|Gemini|Grok)\b/i;
const negative = /\b(?:do not use|don't use|not for|not when|avoid using|bukan untuk|jangan gunakan)\b/i;
const clientPath = /(?<![\w.])(?:\.claude|\.cursor|\.codex|\.agent|\.gemini)\//;
const argument = /(?<![\\\w])\$(?:ARGUMENTS|[0-9]+)(?!\w)/;
const command = /\b(?:run|use|type|invoke|call|jalankan|pakai|panggil|ketik)\s+[\x60"']?[/\$][a-z][a-z0-9]*(?:-[a-z0-9]+)*(?![\w/-])/i;
const link = /!?\[[^\]\n]*\]\(\s*(?:<([^>\n]+)>|([^\s)]+))/g;
const reference = /^\s{0,3}\[[^\]\n]+\]:\s*(?:<([^>\n]+)>|(\S+))/;
const bundled = /(?:^|\/)(?:references|scripts|assets)\//;
const absolute = /^(?:[a-z][a-z0-9+.-]*:|\/|~)/i;

function bundledPath(directory, path, directoryAllowed) {
  const candidate = resolve(directory, path);
  if (!candidate.startsWith(directory + sep)) return false;
  try {
    const canonical = realpathSync(candidate);
    if (!canonical.startsWith(directory + sep)) return false;
    const type = statSync(canonical);
    return type.isFile() || (directoryAllowed && type.isDirectory());
  } catch (error) {
    if (["ENOENT", "ENOTDIR", "ELOOP"].includes(error.code)) return false;
    throw error;
  }
}

function validateFile(file, report) {
  const error = (message, line) => report("ERROR", message, line);
  const warn = (message, line) => report("WARNING", message, line);
  if (!lstatSync(file).isFile()) {
    error("SKILL.md must be a regular file, not a symlink");
    return;
  }
  const directory = realpathSync(dirname(file));
  if (lstatSync(join(directory, "agents/openai.yaml"), { throwIfNoEntry: false })) {
    error("agents/openai.yaml belongs in a client adapter");
  }

  function checkPath(path, label, line, allowDirectory = false) {
    if (!path || absolute.test(path)) {
      error(`${label} must be relative to the skill directory: ${JSON.stringify(path)}`, line);
    } else if (!bundledPath(directory, path, allowDirectory)) {
      error(`${label} is missing or escapes the skill directory: ${JSON.stringify(path)}`, line);
    }
  }

  function checkFrontmatter(yaml) {
    const docs = parseAllDocuments(yaml);
    if (docs.length !== 1) {
      error("frontmatter must contain exactly one YAML document");
      return;
    }
    const doc = docs[0];
    for (const problem of [...doc.errors, ...doc.warnings]) {
      error(problem.code === "DUPLICATE_KEY" ? "duplicate YAML mapping keys" : `invalid YAML: ${problem.message}`);
    }
    if (doc.errors.length || doc.warnings.length) return;
    let data;
    try {
      data = doc.toJS({ mapAsMap: true, maxAliasCount: 0 });
    } catch (e) {
      error(`invalid YAML: ${e.message}`);
      return;
    }
    if (!(data instanceof Map) || [...data.keys()].some((key) => typeof key !== "string")) {
      error("frontmatter must be a YAML mapping with string keys");
      return;
    }
    const { required, optional, forbidden } = policy;
    for (const key of required) if (!data.has(key)) error(`missing required field ${key}`);
    for (const key of data.keys()) {
      if (!required.includes(key) && !optional.includes(key)) {
        error(`${key}: ${forbidden.includes(key) ? "forbidden in the portable profile" : "unknown field"}`);
      }
    }
    function checkText(key, limit = Infinity) {
      const value = data.get(key);
      if (typeof value === "string" && value.trim() && [...value].length <= limit) return true;
      error(`${key} must be a nonempty string${limit === Infinity ? "" : ` of at most ${limit} characters`}`);
      return false;
    }
    if (data.has("name")) {
      const name = data.get("name");
      if (typeof name !== "string" || name.length > 64 || !namePattern.test(name) || name !== basename(dirname(file))) {
        error("name must match its folder, start with a lowercase ASCII letter, use lowercase ASCII letters, digits, and single hyphens, and be at most 64 characters");
      }
    }
    if (data.has("description") && checkText("description", 1024) && !negative.test(data.get("description"))) {
      warn("description has no recognized negative trigger; review likely near-misses");
    }
    if (data.has("compatibility") && checkText("compatibility", 500) && client.test(data.get("compatibility"))) {
      warn("compatibility names a client; confirm this is a real requirement");
    }
    if (data.has("license")) checkText("license");
    if (!data.has("metadata")) return;
    const metadata = data.get("metadata");
    if (!(metadata instanceof Map) || [...metadata].some(([key, value]) => typeof key !== "string" || typeof value !== "string")) {
      error("metadata must be a map from strings to strings");
      return;
    }
    for (const key of ["logo", "logo-small"]) if (metadata.has(key)) checkPath(metadata.get(key), `metadata.${key}`);
  }

  const lines = readFileSync(file, "utf8").split(/\r?\n/);
  if (lines.at(-1) === "") lines.pop();
  const closing = lines.findIndex((line, index) => index > 0 && line === "---");
  if (lines[0] !== "---" || closing < 0) {
    error("expected YAML frontmatter delimited by ---");
    return;
  }
  checkFrontmatter(lines.slice(1, closing).join("\n"));
  if (lines.length - closing - 1 > 500) warn("Markdown body exceeds 500 lines; move detail to references/", closing + 2);
  let fence = null;
  for (let i = closing + 1; i < lines.length; i++) {
    const line = lines[i];
    const number = i + 1;
    if (fence) {
      if (new RegExp(`^ {0,3}${fence[0]}{${fence.length},}[ \\t]*$`).test(line)) fence = null;
      continue;
    }
    fence = line.match(/^ {0,3}(\x60{3,}|~{3,})/)?.[1];
    if (fence) continue;

    if (argument.test(line)) error("client-specific argument substitution", number);
    if (/(?<!\\)!\x60[^\x60\n]+\x60/.test(line)) error("client-specific inline shell execution", number);
    if (clientPath.test(line)) error("hardcoded client path", number);
    if (command.test(line)) warn("client-specific invocation; describe the action without / or $ syntax", number);

    const prose = line.replace(/(\x60+).*?\1/g, "");
    const destinations = [...prose.matchAll(link)];
    const definition = prose.match(reference);
    if (definition) destinations.push(definition);
    for (const [, angle, bare] of destinations) {
      const target = angle ?? bare;
      if (/^(?:[a-z][a-z0-9+.-]*:|\/\/|#)/i.test(target)) continue;
      const path = target.split(/[?#]/, 1)[0].replace(/(?:%[0-9a-f]{2})+/gi, (part) => {
        try { return decodeURIComponent(part); } catch { return part; }
      });
      if (bundled.test(path)) checkPath(path, "link", number, true);
    }
  }
}

function skillDirectories(directory) {
  return readdirSync(directory, { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .map(({ name }) => join(directory, name))
    .sort();
}

function main(args) {
  const paths = args.length ? args : skillDirectories(join(root, "plugins"))
    .flatMap((domain) => skillDirectories(join(domain, "skills")));
  const files = paths.map((path) => statSync(path, { throwIfNoEntry: false })?.isDirectory()
    ? join(path, "SKILL.md") : path);
  if (!files.length || files.some((path) => basename(path) !== "SKILL.md")) {
    console.error("Usage: bun scripts/validate-skills.mjs [skill-directory | SKILL.md ...]");
    return 2;
  }
  let errors = 0;
  let warnings = 0;
  for (const file of files) {
    const report = (level, message, line) => {
      if (level === "ERROR") errors++; else warnings++;
      console.log(`${line ? `${file}:${line}` : file}: ${level}: ${message}`);
    };
    try { validateFile(file, report); } catch (error) { report("ERROR", error.message); }
  }
  console.log(`${files.length} skill(s): ${errors} error(s), ${warnings} warning(s)`);
  return errors ? 1 : 0;
}

try {
  process.exitCode = main(process.argv.slice(2));
} catch (error) {
  console.error(`Skill validation: ${error.message}`);
  process.exitCode = 1;
}
