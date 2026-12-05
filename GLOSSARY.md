# AddSkill

The public collection of agent skills and the terms for publishing and installing them.

## Language

**Catalog**:
The set of domains and skills that AddSkill publishes at one revision.
_Avoid_: Marketplace tree, repository contents

**Domain**:
A named group of related skills in the catalog.
_Avoid_: Category, bundle

**Skill**:
A self-contained package of agent instructions that belongs to exactly one domain.
_Avoid_: Prompt, command

**Client**:
A coding tool that reads skills from a project directory. Several clients may share one directory.
_Avoid_: Agent, IDE, target

**Team manifest**:
A domain manifest kept outside the catalog that declares which catalog skills a project should receive.
_Avoid_: Plugin file, team plugin

**Dependency**:
One entry in a team manifest that selects a single skill or a whole domain at an exact version.
_Avoid_: Import, reference

**Installable catalog**:
A catalog in which every skill and every listed domain can be installed, including under an alias or for any supported client. Conflicts with files already in a user's project do not count against it.
_Avoid_: Valid catalog

**Authoring rules**:
Quality requirements on a skill's content that do not decide whether it can be installed.
_Avoid_: Install rules, validation rules
