---
name: repo-scaffolding
description: >-
  Scaffolds a new local or hosted Git repository with tailored documentation.
  Use when asked to initialize a repository, prepare its baseline files, or
  create a new public or private remote. Not for changing an existing
  repository's visibility.
compatibility: >-
  Requires a writable workspace. Hosted creation requires authenticated
  access to the selected Git host and owner namespace.
metadata:
  author: nandahadymulya
  icon: folder
  logo: assets/logo.svg
  logo-small: assets/logo-small.svg
---

# Repo Scaffolding

1. Establish the repository name, purpose, target path, and whether the user
   wants a local scaffold or a hosted repository. For hosted creation, resolve
   the host, owner, and explicit visibility. If visibility or permission to
   publish is unclear, prepare files locally and ask before creating a remote
   or uploading files. Never infer approval from a template.
2. Check the destination for existing files and a matching hosted repository.
   Do not overwrite or change visibility. Use the
   [repository profile](references/specification.md) to select the files, and
   load only the templates needed.
3. Adapt the docs to the project's actual commands and permissions. Omit
   unsupported badges, contact channels, and setup claims. Choose no license
   unless the owner specifies one. Preserve required notices; load
   [NOTICE guidance](references/notice.md) when the chosen license or included
   material requires attribution or notice text.
4. Validate the selected files and local links. Before any authorized public
   push, inspect the staged content for secrets, internal paths, and private
   material. Push only the intended scaffold; do not import an existing
   history unless explicitly requested.
5. For hosted work, verify the actual owner, name, visibility, and default
   branch. Report the result and any omitted files or checks. Do not
   configure collaborators, integrations, secrets, or branch rules unless
   the user requests them.
