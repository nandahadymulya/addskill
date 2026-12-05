import { lstatSync, readFileSync, readdirSync, realpathSync, statSync } from "node:fs";
import { basename, dirname, join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { parse, parseAllDocuments } from "yaml";

const root = fileURLToPath(new URL("../", import.meta.url));
const policy = parse(readFileSync(new URL("validation/skills.yml", import.meta.url), "utf8"));
const limits = policy.frontmatter_limits;
const namePattern = new RegExp(policy.frontmatter_patterns.name);
const argumentPatterns = policy.portability.forbidden_syntax_patterns.map((pattern) => new RegExp(pattern));
const bodyLineLimit = policy.warnings.skill_md_max_lines;
const requiredHeadings = policy.sections.required_in_order;
const { heading: referencesHeading, min_links_if_present: minimumReferences } = policy.references;
if (policy.portability.forbid_root_escape !== true) throw new Error("The portable profile must forbid skill root escape.");
if (![limits.name, limits.description, limits.compatibility, bodyLineLimit, minimumReferences]
  .every((limit) => Number.isSafeInteger(limit) && limit > 0)) throw new Error("Skill validation limits must be positive integers.");
const client = /\b(?:Claude(?: Code)?|Cursor|Codex|Antigravity|Gemini|Grok)\b/i;
const negative = /\b(?:do not use|don't use|not for|not when|avoid using|bukan untuk|jangan gunakan)\b/i;
const clientPath = /(?<![\w.])(?:\.claude|\.cursor|\.codex|\.agents?|\.gemini|\.grok)\//;
const command = /\b(?:run|use|type|invoke|call|jalankan|pakai|panggil|ketik)\s+[\x60"']?[/\$][a-z][a-z0-9]*(?:-[a-z0-9]+)*(?![\w/-])/i;
const link = /!?\[[^\]\n]*\]\(\s*(?:<([^>\n]+)>|([^\s)]+))/g;
const reference = /^\s{0,3}\[[^\]\n]+\]:\s*(?:<([^>\n]+)>|(\S+))/;
const absolute = /^(?:[a-z][a-z0-9+.-]*:|\/|~)/i;

function within(directory, path) {
  return path === directory || path.startsWith(directory + sep);
}

function bundledPath(directory, base, path, directoryAllowed) {
  const candidate = resolve(base, path);
  if (!within(directory, candidate)) return false;
  try {
    // Preserve parent segments until symlinks have been resolved.
    const canonical = realpathSync.native(`${base}${sep}${path}`);
    if (!within(directory, canonical)) return false;
    const type = statSync(canonical);
    return type.isFile() || (directoryAllowed && type.isDirectory());
  } catch (error) {
    if (["ENOENT", "ENOTDIR", "ELOOP"].includes(error.code)) return false;
    throw error;
  }
}

// An unclosed fence or comment is reported, and the lines after its opener are still checked.
function* proseLines(lines, unclosed, start = 0) {
  let fence = null;
  let comment = false;
  let opener = 0;
  for (let i = start; i < lines.length; i++) {
    const line = lines[i];
    if (fence) {
      if (new RegExp(`^ {0,3}${fence[0]}{${fence.length},}[ \\t]*$`).test(line)) fence = null;
      continue;
    }
    if (comment || /^ {0,3}<!--/.test(line)) {
      if (!comment) opener = i;
      comment = !line.includes("-->");
      continue;
    }
    // A backtick later on the line makes it inline code, not a fence.
    fence = line.match(/^ {0,3}(\x60{3,}(?!.*\x60)|~{3,})/)?.[1];
    if (fence) opener = i;
    else yield [line, i + 1];
  }
  if (!fence && !comment) return;
  unclosed(fence ? "code fence" : "HTML comment", opener + 1);
  yield* proseLines(lines, unclosed, opener + 1);
}

function withoutInlineCode(line) {
  return line.replace(/(\x60+).*?\1/g, "");
}

function localDestination(target) {
  if (/^(?:[a-z][a-z0-9+.-]*:|\/\/|#)/i.test(target)) return null;
  return target.split(/[?#]/, 1)[0].replace(/(?:%[0-9a-f]{2})+/gi, (part) => {
    try { return decodeURIComponent(part); } catch { return part; }
  });
}

function* referenceFiles(directory) {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) yield* referenceFiles(path);
    else if (entry.isFile() && /\.md$/i.test(entry.name)) yield path;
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

  function checkPath(path, label, line, { base = directory, allowDirectory = false } = {}) {
    if (!path || absolute.test(path) || path.includes("\\")) {
      error(`${label} must be relative to the skill directory: ${JSON.stringify(path)}`, line);
    } else if (!bundledPath(directory, base, path, allowDirectory)) {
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
    const { required, optional, forbidden } = policy.allowed_frontmatter_keys;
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
      if (typeof name !== "string" || name.length > limits.name || !namePattern.test(name) || name !== basename(dirname(file))) {
        error(`name must match its folder, satisfy ${namePattern}, and be at most ${limits.name} characters`);
      }
    }
    if (data.has("description") && checkText("description", limits.description) && !negative.test(data.get("description"))) {
      warn("description has no recognized negative trigger; review likely near-misses");
    }
    if (data.has("compatibility") && checkText("compatibility", limits.compatibility) && client.test(data.get("compatibility"))) {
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
  if (lines.length - closing - 1 > bodyLineLimit) {
    warn(`Markdown body exceeds ${bodyLineLimit} lines; move detail to references/`, closing + 2);
  }

  function checkLinks(prose, number, base, reportPath = "link") {
    const destinations = [...prose.matchAll(link)];
    const definition = prose.match(reference);
    if (definition) destinations.push(definition);
    for (const [, angle, bare] of destinations) {
      const path = localDestination(angle ?? bare);
      if (path) checkPath(path, reportPath, number, { base, allowDirectory: true });
    }
  }

  const headings = new Set();
  const unclosed = (kind, number) => error(`unclosed ${kind}`, number);
  for (const [line, number] of proseLines(lines, unclosed, closing + 1)) {
    const heading = line.match(/^ {0,3}##(?=[ \t]|$)(.*)$/);
    if (heading) {
      const name = heading[1].replace(/[ \t]+#+[ \t]*$/, "").trim();
      if (!requiredHeadings.includes(name)) error(`unexpected heading ## ${name || "(empty)"}`, number);
      else if (headings.has(name)) error(`duplicate heading ## ${name}`, number);
      else headings.add(name);
    }
    if (argumentPatterns.some((pattern) => pattern.test(line))) error("client-specific argument substitution", number);
    if (/(?<!\\)!\x60[^\x60\n]+\x60/.test(line)) error("client-specific inline shell execution", number);
    if (clientPath.test(line)) error("hardcoded client path", number);
    if (command.test(line)) warn("client-specific invocation; describe the action without / or $ syntax", number);
    checkLinks(withoutInlineCode(line), number, directory);
  }
  for (const heading of requiredHeadings) {
    if (!headings.has(heading)) error(`missing heading ## ${heading}`);
  }
  const actualOrder = [...headings];
  if (actualOrder.length === requiredHeadings.length && actualOrder.some((name, i) => name !== requiredHeadings[i])) {
    error(`headings must appear in this order: ${requiredHeadings.join(", ")}`);
  }

  const references = join(directory, "references");
  if (!lstatSync(references, { throwIfNoEntry: false })?.isDirectory()) return;
  for (const doc of referenceFiles(references)) {
    const label = doc.slice(directory.length + 1);
    let section;
    function checkSection() {
      if (section && section.links < minimumReferences) {
        error(`${label}: ## ${referencesHeading} must contain at least ${minimumReferences} source link(s)`, section.line);
      }
    }
    const unclosedHere = (kind, number) => error(`${label}: unclosed ${kind}`, number);
    for (const [line, number] of proseLines(readFileSync(doc, "utf8").split(/\r?\n/), unclosedHere)) {
      const heading = line.match(/^ {0,3}(#{1,6})[ \t]+(.+?)[ \t]*#*[ \t]*$/);
      if (heading && heading[1].length <= 2) {
        checkSection();
        section = heading[1] === "##" && heading[2] === referencesHeading ? { line: number, links: 0 } : undefined;
      }
      const prose = withoutInlineCode(line);
      if (section) {
        section.links += [...prose.matchAll(link)].filter(([match, angle, bare]) => {
          const target = angle ?? bare;
          const local = localDestination(target);
          return !match.startsWith("!") && (/^https?:\/\//i.test(target) || (local && !absolute.test(local)));
        }).length;
        section.links += [...prose.replace(link, "").matchAll(/<https?:\/\/[^>\s]+>/gi)].length;
      }
      checkLinks(prose, number, dirname(doc), `${label}: link`);
    }
    checkSection();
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
