# Plugin framework

Maintain each skill once under `plugins/<domain>/skills/<skill-name>/` and
each installable domain's identity in its root `plugin.json`. The manifest
uses a first-party AddSkill schema. Plugins keep the standard `skills/` layout.
The root package owns the collection version; Changesets updates
that version and synchronizes every manifest.

Edit the root [`marketplace.json`](../marketplace.json) for the marketplace
identity and the ordered list of installable plugins. Follow the shape of the
[Claude Code marketplace reference](https://code.claude.com/docs/en/plugins/marketplace-reference#top-level-fields)
for the owner and catalog entries:

```json
{
  "owner": { "name": "Example Maintainer" },
  "plugins": [
    { "name": "addskill-knowledge", "source": "./plugins/knowledge" }
  ]
}
```

`owner.name` and `author.name` are required when using an object. Both accept
optional `email` and `url`. Add contact details only if they are public.
Each entry needs the same `name` as its domain manifest and a local
`source` of the form `./plugins/<domain>`. AddSkill does not fetch remote
sources from marketplace entries. Unlisted domains can exist and pass
validation without being installable through the CLI. They are still public
if committed to the public repository.

The AddSkill CLI that supports object entries also accepts older catalogs
with a string owner and domain strings. An older CLI can keep using its
existing release tag; upgrade it before targeting a tag with object entries.
These shapes do not make the files a native Claude marketplace. Claude's
[relevance signals](https://code.claude.com/docs/en/plugins/relevance#add-relevance-to-a-plugin-entry)
are not part of the portable AddSkill manifest.

## Manifest schemas

- [Marketplace v1](../schemas/v1/marketplace.schema.json) validates
  `marketplace.json`: identity and the list of installable domain directories.
- [Domain plugin v1](../schemas/v1/plugin.schema.json) validates
  `plugins/<domain>/plugin.json`: name, version, description, author, license,
  and the shape of optional `dependencies`.

Both schemas use [JSON Schema Draft 2020-12](https://json-schema.org/draft/2020-12/)
and have their own canonical `$id`. Each manifest still points at a local
file using `$schema`. The authoring check uses the same files and adds
repository checks for domain names, existing paths, unique skill names,
license, and version alignment. It
does not fetch schemas from the network. These files do not change the
[Agent Skills format](https://agentskills.io/specification) for `SKILL.md` or the installer.

For external references, use the canonical v1 schema URLs:

- [Marketplace schema](https://raw.githubusercontent.com/nandahadymulya/addskills/main/schemas/v1/marketplace.schema.json)
- [Plugin schema](https://raw.githubusercontent.com/nandahadymulya/addskills/main/schemas/v1/plugin.schema.json)

The GitHub repository is `nandahadymulya/addskills`; the CLI command and
marketplace ID remain `addskill`.

## Reuse AddSkill skills elsewhere

A `plugin.json` in your own repository can select AddSkill skills or domains
through `dependencies`. AddSkill is the only marketplace they can name. See
[Install from a team manifest](team-skills.md) for exact versions, rules, and
command names. The canonical manifest is not a native client marketplace
manifest.

## Add a skill or domain

1. Extend the closest domain when its users would reasonably install both
   skills. Add a domain only when users need it as an independent install.
2. Follow the [skill anatomy](skill-anatomy.md). Keep names unique across the
   collection and include supporting files inside the skill. Port only
   workflows the rights holder has approved for public distribution.
3. For a new domain, copy a portable manifest and set its name to
   `addskill-<domain>`. Keep the current collection version. Add its entry
   with `name` and `source` to the root marketplace list when the domain is
   ready for discovery.
4. Run the checks and include a Changeset for changes to the install surface:

   ```sh
   bun install --frozen-lockfile --ignore-scripts
   cargo run --manifest-path cli/Cargo.toml --locked -- validate
   bun run test:marketplace
   ```

For portable skill checks, see
[Validate skills](../CONTRIBUTING.md#validate-skills).
Prefer a single command-line entry point? Use the [local authoring CLI](authoring-cli.md).

## Add a client adapter

The CLI maps each [client](clients.md) to its project skill directory.
Extend the installer in [`cli/`](../cli/) to support another client. Keep
its path and behavior specific to that client. Do not create another
source catalog or a second copy of the skill definitions.

Verify installation in a fresh project and confirm that the intended
client discovers the resulting skills before documenting support.
