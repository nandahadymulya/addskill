# Skill validation

Run the strict portable validator from the repository root with Bun and
the dependencies pinned in `bun.lock`. It reads Markdown and YAML without
running bundled commands or scripts.

```sh
bun run check:skills
bun run check:skills plugins/knowledge/skills/second-brain
bun run test:skills
```

The first command checks every package under `plugins/*/skills/`. Use the
second form for a specific skill directory or `SKILL.md` file. Errors fail validation;
warnings flag review points without failing it.

## Frontmatter

The [YAML policy](../scripts/validation/skills.yml) defines the allowed
`SKILL.md` frontmatter keys, limits, and name pattern. It also sets the
Markdown line warning, argument substitution patterns, root boundary, and
minimum links in a `## References` section.
The [manifest schemas](plugin-framework.md#manifest-schemas)
cover `marketplace.json` and `plugin.json` separately.
Missing required fields, unknown keys, and explicitly forbidden keys are errors.
Client adapters are outside this portable profile. A bundled
`agents/openai.yaml` sidecar is a package-level error.

<!-- markdownlint-disable MD013 -->

| Field | Error | Warning |
| --- | --- | --- |
| `name` | Not a string, over 64 characters, mismatched folder, or invalid AddSkill slug | None |
| `description` | Empty, not a string, or over 1,024 characters | No recognized negative trigger |
| `license` | Empty or not a string | None; prefer an SPDX identifier such as MIT, or name the bundled license file |
| `compatibility` | Empty, not a string, or over 500 characters | Names a client; check that the dependency is real |
| `metadata` | Not a string-to-string map, or a `logo` or `logo-small` path is missing or escapes the package | None |

<!-- markdownlint-enable MD013 -->

An AddSkill name starts with a lowercase ASCII letter. Use lowercase ASCII
letters and digits with single hyphens between segments. A negative trigger
describes a plausible request the skill should leave alone. The validator checks
recognizable phrases, not their quality; reviewers should check a near-miss prompt.

## Markdown body

Errors:

- Client-specific argument substitution such as `$ARGUMENTS`, `$1`, or `$2`.
- Claude-style inline shell execution (an exclamation mark followed directly
  by a backtick-delimited shell command).
- Hardcoded client paths such as `.claude/`, `.cursor/`, `.codex/`,
  `.agent/`, or `~/.gemini/`.
- A local Markdown link whose target is missing or resolves outside the
  skill directory, including via a symlink. `../` is allowed when its
  resolved target stays inside the package.

Warnings:

- The Markdown body exceeds 500 lines. Move detail into `references/`.
- An instruction explicitly tells the reader to invoke a client-specific
  command, such as `run /skill-name` or `use $skill-name`.

Body checks scan prose and inline code, skipping fenced examples. Link checks
cover common inline Markdown links and reference definitions on one line in
`SKILL.md` and Markdown files in `references/`.

## Sources in reference files

When a reference file has a `## References` section, it must contain a
source link. Direct Markdown links and angle-bracket HTTPS or HTTP links count;
images, links in fenced examples, and bare URLs do not. The validator does
not infer whether a file needs citations, verify remote URLs, or judge whether
a source supports a claim. Review sourced material against its originals.

These are portability checks, not a full Markdown parser, a security scan, or
proof of runtime compatibility. See the [compatibility matrix](skills-compatibility.md).
