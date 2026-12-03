# Product documentation layout

Keep permanent product documentation flat, with descriptive uppercase names
and no frontmatter by default. Select files by what is known and useful; do
not create empty placeholders to fill the tree. Preserve a project's existing
documentation conventions when they differ.

<!-- markdownlint-disable MD013 -->

| File | Start with |
| --- | --- |
| `docs/ARCHITECTURE.md` | Context, components, dependency direction, data and trust boundaries |
| `docs/SYSTEM_DESIGN.md` | Runtime flows, state and failure handling, deployment boundaries |
| `docs/FEATURES.md` | What works today, limits, differences by release or environment |
| `docs/ROADMAP.md` | Proposed next work and status; no invented delivery dates |
| `docs/USECASES.md` | Actor, goal, prerequisites, normal flow, and failure or fallback |
| `docs/CLI_CHEATSHEET.md` | Verified CLI commands, scope, and safe example inputs |

<!-- markdownlint-enable MD013 -->

Use a concise header and sections matching the file's purpose:

~~~markdown
# {{Document title}}

{{Scope and who should use this document.}}

## {{Principal concept or workflow}}

{{Describe actual behavior and link to the relevant source or evidence.}}

## {{Boundaries or failure cases}}

{{Describe known limits, missing verification, or conditions that change the
result. Mark planned behavior as planned.}}
~~~

Generate CLI docs only for projects with a CLI. Use sanitized examples for
public docs, and keep internal paths and runbooks access-scoped in private
repos. Link the docs directory from the README only when it exists.
