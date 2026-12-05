# The sync reader decides which team manifests are accepted

The Rust code that `sync` uses is the authority on which team manifests are
accepted; the plugin schema mirrors its dependency rules as far as JSON Schema
can express them, and one shared set of examples checks both. `sync`
deliberately reads only `$schema`, `name`, and `dependencies`, although the
schema also requires `version`, `description`, `author`, and `license` and
rejects unknown fields, because the schema also describes AddSkill's own domain
manifests and requiring those fields would break team manifests that sync today.

## Considered options

- Generate one rule set from the other, or run a schema validator in the CLI.
  This adds a dependency and still cannot express rules such as Windows-reserved
  aliases.
- Make `sync` as strict as the schema. This breaks working team manifests
  without changing what gets installed.

## Consequences

A manifest can pass the schema and still fail `sync`, or sync and fail the
schema. Each such difference is listed in the shared examples with its reason.
`addskill validate` checks the dependencies of AddSkill's own domain manifests
with the schema only.
