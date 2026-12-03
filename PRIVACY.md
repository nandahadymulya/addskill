# Privacy

AddSkill runs locally. The CLI does not include telemetry or send your
project files to an AddSkill service.

- **Install:** The CLI uses Git to fetch the selected commit from the public
  AddSkill repository on GitHub. It stages the fetched data in a temporary
  directory and writes the requested skill files to the selected client's
  project skills directory. It does not run bundled skill scripts.
  With `--source`, it reads the local Git repository you specify instead.
- **Validate and author:** `addskill validate` reads local manifests and skill
  files in a trusted checkout. `addskill init skill` writes the new skill
  package locally.
- **Download:** The installers fetch binaries from GitHub Releases.
  Homebrew, npm, and other tools you use to get AddSkill may make their own
  network requests under their own policies.

This page covers AddSkill, not how an AI client uses a skill after installation.
