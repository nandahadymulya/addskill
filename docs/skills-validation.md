# Skill validation

Run the strict portable validator from the repository root with Ruby 3.1 or
newer. It reads Markdown and YAML without running bundled commands or scripts.

```sh
ruby scripts/validate-skills.rb
ruby scripts/validate-skills.rb plugins/knowledge/skills/second-brain
ruby tests/validate-skills-test.rb
```

The first command checks every package under `plugins/*/skills/`. Use the
second form for a specific skill directory or `SKILL.md` file. Errors fail validation;
warnings flag review points without failing it.

## Frontmatter

The [YAML policy](../scripts/validation/skills.yml) defines the allowed
`SKILL.md` frontmatter keys. The [manifest schemas](plugin-framework.md#manifest-schemas)
cover `marketplace.json` and `plugin.json` separately.
Missing required fields, unknown keys, and explicitly forbidden keys are errors.
Client adapters are outside this portable profile. A bundled
`agents/openai.yaml` sidecar is a package-level error.

<!-- markdownlint-disable MD013 -->

| Field | Error | Warning |
| --- | --- | --- |
| `name` | Not a string, over 64 characters, mismatched folder, or invalid Skillkit slug | None |
| `description` | Empty, not a string, or over 1,024 characters | No recognized negative trigger |
| `license` | Empty or not a string | None; prefer an SPDX identifier such as MIT, or name the bundled license file |
| `compatibility` | Empty, not a string, or over 500 characters | Names a client; check that the dependency is real |
| `metadata` | Not a string-to-string map, or a `logo` or `logo-small` path is missing or escapes the package | None |

<!-- markdownlint-enable MD013 -->

A Skillkit name starts with a lowercase ASCII letter. Use lowercase ASCII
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
- A Markdown link into `references/`, `scripts/`, or `assets/` whose target
  is missing or resolves outside the skill directory, including via a symlink.

Warnings:

- The Markdown body exceeds 500 lines. Move detail into `references/`.
- An instruction explicitly tells the reader to invoke a client-specific
  command, such as `run /skill-name` or `use $skill-name`.

Body checks scan prose and inline code, skipping fenced examples. Link checks
cover common inline Markdown links and reference definitions on one line.
These are portability checks, not a full Markdown parser, a security scan, or
proof of runtime compatibility. See the [compatibility matrix](skills-compatibility.md).
