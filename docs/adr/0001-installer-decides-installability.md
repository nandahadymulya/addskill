# The installer's catalog reading decides installability

The Rust code that reads the catalog for install, update and sync is the only
authority on whether a catalog is installable; `addskill validate` and CI ask
it, while the JavaScript scripts own authoring rules. When validation and the
installer disagree about a catalog layout, validation rejects the catalog
instead of the installer tolerating it, because released binaries keep their
own rules and must still install a newly published tag.

## Considered options

- Copy the install rules into JavaScript and share fixtures. This avoids a
  Rust build during validation but keeps two implementations.
- Add only a CI job that installs every domain. This tests the current catalog
  but reports problems late and leaves `addskill validate` wrong.
- Make the installer skip unexpected files. This helps only future binaries.

## Consequences

Validating a catalog needs a Rust toolchain or an `addskill` binary. Existing
overlapping checks in JavaScript stay, because version sync and the tag
workflow run without `addskill validate`.
