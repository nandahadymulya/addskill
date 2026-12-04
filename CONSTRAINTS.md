# AddSkill constraints

1. **Upstream compatibility.** AddSkill-authored skills must follow the
   [Agent Skills specification](https://agentskills.io/specification) and the
   narrower [AddSkill validation policy](scripts/validation/skills.yml).
2. **Portable packages.** Bundled assets and required reference files must
   travel with the skill. Keep project-specific rules and paths in the
   consuming repository.
3. **Public-safe content.** Never publish secrets, private source material, or
   internal project details in skills, examples, logs, or fixtures.
4. **No permission escalation.** Skills and agent profiles do not grant
   permissions, waive approvals, or override consuming-project policy.
5. **Reviewable updates.** Pin shared skill imports to a commit. Review updates
   before adoption; never silently replace a pinned version with a moving
   branch.
6. **Human control.** A maintainer must authorize merges or releases. Review
   and validation results do not substitute for that authorization.
7. **Release integrity.** Build and draft assets must match the exact tagged
   `main` commit. Never move a release tag or bypass the required
   `github-release` reviewer. Passing CI or merging a version PR does not
   authorize publication. See [Releasing](docs/releasing.md).
