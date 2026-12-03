# Plugin framework

Maintain each skill once under `plugins/<domain>/skills/<skill-name>/` and
each installable domain's identity in its root `plugin.json`. The manifest
follows [Agent Plugins 1.0](https://agent-plugins.org/plugin-authors/manifest)
and uses the standard `skills/` layout. The root package owns the collection
version; Changesets updates that version and synchronizes every manifest.
The public wiki is a reading surface and does not ship as a plugin resource.

Edit the root [`marketplace.json`](../marketplace.json) for the marketplace
identity and the ordered list of domains available to install. The list uses
folder names, such as `knowledge`. A domain can exist in the repository and
pass validation without appearing in either client catalog. This is not an
access control: every committed file in the public repository is still public.

## Add a skill or domain

1. Extend the closest domain when its users would reasonably install both
   skills. Add a domain only when users need it as an independent install.
2. Follow the [skill spec](skills-spec.md). Keep names unique across the
   collection and include supporting files inside the skill. Port only
   workflows the rights holder has approved for public distribution.
3. For a new domain, copy a portable manifest and set its name to
   `skillkit-<domain>`. Keep the current collection version. Add its folder
   name to the root marketplace list when the domain is ready for discovery.
4. Run the checks and include a Changeset for changes to the install surface:

   ```sh
   npm run generate:marketplace
   npm run check:marketplace
   npm run test:marketplace
   ruby scripts/validate-skills.rb
   ```

Prefer a single command-line entry point? Use the [local authoring CLI](authoring-cli.md).

The adapters generate [Claude's catalog](../.claude-plugin/marketplace.json)
and [Codex's catalog](../.agents/plugins/marketplace.json). Commit these
outputs so clients can discover plugins directly from Git. Do not edit them
by hand. The marketplace check fails if either output is stale.

## Add a client adapter

An adapter projects the normalized catalog into the client's required format.
Start with a pure renderer under `scripts/marketplace/`, register its output
path in the generator, and test the generated output. Reuse the portable
package whenever a client can install it. If a client needs a different
package on disk, generate it as a release artifact; do not commit a second
maintained copy of the skills.

A generated manifest passing validation does not prove the client can install
or discover the skills. Test a fresh install and skill discovery before
documenting a client as supported.
