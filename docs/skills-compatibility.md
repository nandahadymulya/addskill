# Skill compatibility matrix

The matrix separates the [Agent Skills format](https://agentskills.io/specification)
from documented client behavior. "Not documented" does not mean a client
rejects the field, and "metadata only" does not promise a runtime effect.
Client columns are based on documentation, not runtime tests.

<!-- markdownlint-disable MD013 -->

| Field or file | AddSkill profile | Claude Code | Cursor / Grok Build Agents Window | Codex | Antigravity |
| --- | --- | --- | --- | --- | --- |
| `name` | Required | Skill name | Skill identifier | Skill discovery | Name; defaults to folder if omitted |
| `description` | Required | Model selection | Model selection | Model selection | Model selection |
| `license` | Optional | Not documented as a runtime field | Not documented as a runtime field | Not documented as a runtime field | Not documented as a runtime field |
| `compatibility` | Optional | No portable enforcement promised | No portable enforcement promised | No portable enforcement promised | No portable enforcement promised |
| `metadata` | Optional | No portable behavior promised | Documented for client-specific UI | Use Codex sidecar for UI metadata | No portable behavior promised |
| `disable-model-invocation` | Forbidden | Explicit-only invocation | Explicit-only invocation | Use sidecar policy | Not documented |
| `user-invocable` | Forbidden | Controls menu visibility | Not documented | Not documented | Not documented |
| `allowed-tools` | Forbidden; experimental upstream | Skill-scoped tool preapproval | No equivalent frontmatter documented | Sidecar dependencies are not permissions | No equivalent frontmatter documented |
| `context` / `agent` / `model` | Forbidden | Execution configuration | No equivalent frontmatter documented | No equivalent frontmatter documented | No equivalent frontmatter documented |
| `argument-hint` | Forbidden | Command UI hint | Not documented | Not documented | Not documented |
| `hooks` | Forbidden | Skill-scoped hooks | No equivalent frontmatter documented | No equivalent frontmatter documented | No equivalent frontmatter documented |
| `agents/openai.yaml` | Adapter only | Not documented | Not documented | Product-specific UI, dependencies, and policy | Not documented |

<!-- markdownlint-enable MD013 -->

Keep client-specific extensions in an adapter, outside the canonical skill
directory. Equivalent intent can have different controls, such as
`disable-model-invocation` in Claude Code and `policy.allow_implicit_invocation`
in Codex. Invocation settings are not permission boundaries.

Sources: [Claude Code skills](https://code.claude.com/docs/en/skills),
[Cursor skills documentation (now redirects to Grok Build)](https://cursor.com/docs/context/skills),
[Codex sidecar reference](https://github.com/openai/codex/blob/main/codex-rs/skills/src/assets/samples/skill-creator/references/openai_yaml.md),
and [Antigravity skills](https://antigravity.google/docs/skills/).

See [Skill Anatomy](skill-anatomy.md) and the [validator policy](../scripts/validation/skills.yml).
