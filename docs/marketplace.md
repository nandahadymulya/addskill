# Skillkit marketplace

Marketplace ID: `skillkit`. Plugin ID: `skillkit-core`. The plugin bundles the
same four portable skills found in the root `skills/` directory. The Claude Code
and Codex manifests point at that directory in the same repository. There are
no separate skill copies to keep in sync, and no standalone agents or hooks
are bundled.

## Claude Code

In Claude Code, add the repository marketplace and install the plugin:

```text
/plugin marketplace add nandahadymulya/skillkit
/plugin install skillkit-core@skillkit
```

## Codex

Add the repository marketplace from the CLI:

```sh
codex plugin marketplace add nandahadymulya/skillkit
```

Select Skillkit Core from the Skillkit source in the Plugins Directory.
Do not also copy the same skills into your project if you want to avoid
discovering them twice. Use the [manual install](../README.md#get-started)
when you want to pin a single skill in a consuming repository instead.

See [Claude Code marketplace docs](https://code.claude.com/docs/en/plugins/create-marketplace)
and [Codex plugin packaging](https://developers.openai.com/plugins/build/plugins).
