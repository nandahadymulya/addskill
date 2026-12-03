# frozen_string_literal: true

require "fileutils"
require "open3"
require "rbconfig"
require "tmpdir"

VALIDATOR = File.expand_path("../scripts/validate-skills.rb", __dir__)
BASE = { "name" => "my-skill", "description" => "Validates JSON. Do not use for YAML." }.freeze

require "yaml"

def check(label, overrides: {}, body: "Read the [guide](references/guide.md).",
          yaml: nil, expected_exit: 0, expected: "0 error(s), 0 warning(s)",
          missing: [], sidecar: false, escape: false)
  Dir.mktmpdir do |workspace|
    skill = File.join(workspace, "my-skill")
    FileUtils.mkdir_p(File.join(skill, "references"))
    File.write(File.join(skill, "references/guide.md"), "# Guide\n")
    unless missing.empty?
      missing.each { |entry| FileUtils.rm_f(File.join(skill, entry)) }
    end
    if sidecar
      FileUtils.mkdir_p(File.join(skill, "agents"))
      File.write(File.join(skill, "agents/openai.yaml"), "interface: {}\n")
    end
    if escape
      File.write(File.join(workspace, "outside.md"), "# Outside\n")
      File.symlink(File.join(workspace, "outside.md"), File.join(skill, "references/outside.md"))
    end

    frontmatter = yaml || YAML.dump(BASE.merge(overrides))
    File.write(File.join(skill, "SKILL.md"), "#{frontmatter}---\n#{body}\n")
    output, status = Open3.capture2e(RbConfig.ruby, VALIDATOR, skill)
    unless status.exitstatus == expected_exit && output.include?(expected)
      abort "#{label}: expected exit #{expected_exit} and #{expected.inspect}; got #{status.exitstatus}\n#{output}"
    end
    puts "PASS #{label}"
  end
end

check("portable fields", overrides: { "license" => "MIT", "metadata" => { "version" => "1" } })
check("required description", yaml: "---\nname: my-skill\n",
      expected_exit: 1, expected: "missing required field description")
check("forbidden field", overrides: { "allowed-tools" => "Read" },
      expected_exit: 1, expected: "allowed-tools: forbidden")
check("unknown field", overrides: { "custom" => "value" },
      expected_exit: 1, expected: "custom: unknown")
check("malformed YAML", yaml: "---\nname: [\n", expected_exit: 1, expected: "invalid YAML")
check("duplicate YAML key", yaml: "---\nname: my-skill\nname: my-skill\ndescription: JSON\n",
      expected_exit: 1, expected: "duplicate YAML mapping keys")
check("name syntax", overrides: { "name" => "my--skill" },
      expected_exit: 1, expected: "name must match")
check("description cap", overrides: { "description" => "a" * 1025 },
      expected_exit: 1, expected: "at most 1024 characters")
check("compatibility type", overrides: { "compatibility" => false },
      expected_exit: 1, expected: "compatibility must be a nonempty string")
check("client hint", overrides: { "compatibility" => "Requires Claude Code." },
      expected: "0 error(s), 1 warning(s)")
check("near-miss hint", overrides: { "description" => "Validates JSON." },
      expected: "0 error(s), 1 warning(s)")
check("metadata types", overrides: { "metadata" => { "version" => 1 } },
      expected_exit: 1, expected: "metadata must be a map from strings to strings")
check("missing logo", overrides: { "metadata" => { "logo" => "assets/missing.svg" } },
      expected_exit: 1, expected: "metadata.logo is missing")
check("client sidecar", sidecar: true, expected_exit: 1, expected: "belongs in a client adapter")
check("argument substitution", body: 'Use `$ARGUMENTS` or `$1`.', expected_exit: 1,
      expected: "client-specific argument substitution")
check("inline shell", body: 'Run !`echo example`.', expected_exit: 1,
      expected: "client-specific inline shell execution")
check("client paths", body: 'Read `~/.gemini/config`.', expected_exit: 1,
      expected: "hardcoded client path")
check("missing internal link", missing: ["references/guide.md"],
      expected_exit: 1, expected: "link is missing")
check("missing reference definition", body: "[guide]: ./references/no.md",
      expected_exit: 1, expected: "link is missing")
check("symlink escape", body: "[guide](references/outside.md)", escape: true,
      expected_exit: 1, expected: "escapes the skill directory")
check("client invocation", body: 'Use `$my-skill`.', expected: "0 error(s), 1 warning(s)")
check("long body", body: ("Line\n" * 501).chomp, expected: "exceeds 500 lines")
check("fenced examples and external links",
      body: "~~~~text\nUse $1 from .claude/\n~~~\n[missing](references/no.md)\n~~~~\n" \
            "[ok](https://example.com/references/no.md)")
