# CITATION.cff template

Use when the owner requests a citation. Confirm project identity, author names
or organizations, and which URLs can be shared. Add an abstract, code URL, or
license only if verified. Do not disclose private author details or repository
locations in public output.

~~~yaml
cff-version: 1.2.0
message: "Please cite this software using the metadata below."
type: software
title: "{{project-name}}"
abstract: "{{verified short description}}"
authors:
  - family-names: "{{last name}}"
    given-names: "{{given names}}"
repository-code: "{{approved code URL}}"
url: "{{approved project URL}}"
license: "{{verified SPDX identifier}}"
~~~

For an organization author, use `name` instead of person fields. Remove
unverified optional fields and validate the result against the
[CFF 1.2.0 schema guide](https://github.com/citation-file-format/citation-file-format/blob/1.2.0/schema-guide.md).
