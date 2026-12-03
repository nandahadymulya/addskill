#!/usr/bin/env ruby
# frozen_string_literal: true

require "uri"
require "yaml"

class SkillValidator
  ROOT = File.expand_path("..", __dir__)
  POLICY = YAML.safe_load_file(File.join(ROOT, "config/skills-validation.yml"))
               .fetch("allowed_frontmatter_keys")
  NAME = /\A[a-z][a-z0-9]*(?:-[a-z0-9]+)*\z/
  CLIENT = /\b(?:Claude(?: Code)?|Cursor|Codex|Antigravity|Gemini|Grok)\b/i
  NEGATIVE = /\b(?:do not use|don't use|not for|not when|avoid using|bukan untuk|jangan gunakan)\b/i
  CLIENT_PATH = %r{(?<![\w.])(?:\.claude|\.cursor|\.codex|\.agent|\.gemini)/}
  ARGUMENT = /(?<![\\\w])\$(?:ARGUMENTS|[0-9]+)(?!\w)/
  COMMAND = %r{\b(?:run|use|type|invoke|call|jalankan|pakai|panggil|ketik)\s+[\x60"']?[/\$][a-z][a-z0-9]*(?:-[a-z0-9]+)*(?![\w/-])}i
  LINK = /!?\[[^\]\n]*\]\(\s*(?:<([^>\n]+)>|([^\s)]+))/
  REFERENCE = /^\s{0,3}\[[^\]\n]+\]:\s*(?:<([^>\n]+)>|(\S+))/
  BUNDLED = %r{(?:\A|/)(?:references|scripts|assets)/}

  attr_reader :errors, :warnings

  def initialize
    @errors = @warnings = 0
  end

  def validate(file)
    @file = file
    @directory = File.realpath(File.dirname(file))
    if File.symlink?(file)
      issue(:error, "SKILL.md must be a regular file, not a symlink")
      return
    end
    sidecar = File.join(@directory, "agents/openai.yaml")
    if File.exist?(sidecar) || File.symlink?(sidecar)
      issue(:error, "agents/openai.yaml belongs in a client adapter")
    end
    lines = File.read(file, encoding: "UTF-8").lines
    closing = lines.each_index.find { |i| i.positive? && lines[i].chomp == "---" }
    unless lines.first&.chomp == "---" && closing
      issue(:error, "expected YAML frontmatter delimited by ---")
      return
    end

    yaml = lines[1...closing].join
    validate_frontmatter(yaml)
    validate_body(lines.drop(closing + 1), closing + 2)
  rescue SystemCallError, ArgumentError => e
    issue(:error, e.message)
  end

  private

  def issue(level, message, line = nil)
    @errors += 1 if level == :error
    @warnings += 1 if level == :warning
    location = line ? "#{@file}:#{line}" : @file
    puts "#{location}: #{level.to_s.upcase}: #{message}"
  end

  def reject_duplicate_keys(node)
    if node.is_a?(Psych::Nodes::Mapping)
      keys = node.children.each_slice(2).map(&:first)
      names = keys.grep(Psych::Nodes::Scalar).map(&:value)
      issue(:error, "duplicate YAML mapping keys") if names.uniq.size != names.size
    end
    node.children&.each { |child| reject_duplicate_keys(child) }
  end

  def validate_frontmatter(yaml)
    ast = Psych.parse_stream(yaml)
    if ast.children.size != 1
      issue(:error, "frontmatter must contain exactly one YAML document")
      return
    end
    reject_duplicate_keys(ast)
    data = YAML.safe_load(yaml, aliases: false)
    unless data.is_a?(Hash) && data.keys.all?(String)
      issue(:error, "frontmatter must be a YAML mapping with string keys")
      return
    end

    required, optional, forbidden = POLICY.values_at("required", "optional", "forbidden")
    (required - data.keys).each { |key| issue(:error, "missing required field #{key}") }
    (data.keys - required - optional).each do |key|
      reason = forbidden.include?(key) ? "forbidden in the portable profile" : "unknown field"
      issue(:error, "#{key}: #{reason}")
    end

    if data.key?("name")
      name = data["name"]
      unless name.is_a?(String) && name.length <= 64 && NAME.match?(name) &&
             name == File.basename(File.dirname(@file))
        issue(:error, "name must match its folder, start with a lowercase ASCII letter, " \
                      "use lowercase ASCII letters, digits, and single hyphens, and be at most 64 characters")
      end
    end

    if data.key?("description") && valid_text(data, "description", 1024)
      unless NEGATIVE.match?(data["description"])
        issue(:warning, "description has no recognized negative trigger; review likely near-misses")
      end
    end
    if data.key?("compatibility") && valid_text(data, "compatibility", 500) &&
       CLIENT.match?(data["compatibility"])
      issue(:warning, "compatibility names a client; confirm this is a real requirement")
    end
    valid_text(data, "license") if data.key?("license")

    return unless data.key?("metadata")

    metadata = data["metadata"]
    unless metadata.is_a?(Hash) && metadata.all? { |key, value| key.is_a?(String) && value.is_a?(String) }
      issue(:error, "metadata must be a map from strings to strings")
      return
    end
    %w[logo logo-small].each do |key|
      check_bundled_file(metadata[key], "metadata.#{key}") if metadata.key?(key)
    end
  rescue Psych::Exception => e
    issue(:error, "invalid YAML: #{e.message}")
  end

  def valid_text(data, key, maximum = nil)
    value = data[key]
    return true if value.is_a?(String) && !value.strip.empty? && (!maximum || value.length <= maximum)

    suffix = maximum ? " of at most #{maximum} characters" : ""
    issue(:error, "#{key} must be a nonempty string#{suffix}")
    false
  end

  def validate_body(lines, first_line)
    issue(:warning, "Markdown body exceeds 500 lines; move detail to references/", first_line) if lines.size > 500
    fence = nil
    lines.each_with_index do |line, index|
      number = first_line + index
      if fence
        fence = nil if line.match?(/^ {0,3}#{Regexp.escape(fence[0])}{#{fence.length},}[ \t]*$/)
        next
      end
      opener = line.match(/^ {0,3}(\x60{3,}|~{3,})/)
      if opener
        fence = opener[1]
        next
      end

      issue(:error, "client-specific argument substitution", number) if ARGUMENT.match?(line)
      issue(:error, "client-specific inline shell execution", number) if line.match?(/(?<!\\)!\x60[^\x60\n]+\x60/)
      issue(:error, "hardcoded client path", number) if CLIENT_PATH.match?(line)
      issue(:warning, "client-specific invocation; describe the action without / or $ syntax", number) if COMMAND.match?(line)

      prose = line.gsub(/(\x60+).*?\1/, "")
      destinations = prose.scan(LINK)
      definition = prose.match(REFERENCE)
      destinations << definition.captures if definition
      destinations.each do |angle, bare|
        target = angle || bare
        next if target.match?(%r{\A(?:[a-z][a-z0-9+.-]*:|//|#)}i)

        path = URI::DEFAULT_PARSER.unescape(target.split(/[?#]/, 2).first)
        check_bundled_file(path, "link", number, allow_directory: true) if BUNDLED.match?(path)
      end
    end
  end

  def check_bundled_file(path, label, line = nil, allow_directory: false)
    if path.empty? || path.start_with?("/", "~") || path.match?(/\A[a-z][a-z0-9+.-]*:/i)
      issue(:error, "#{label} must be relative to the skill directory: #{path.inspect}", line)
      return
    end
    candidate = File.expand_path(path, @directory)
    if candidate.start_with?("#{@directory}/") && File.exist?(candidate)
      resolved = File.realpath(candidate)
      return if resolved.start_with?("#{@directory}/") &&
                (File.file?(resolved) || (allow_directory && File.directory?(resolved)))
    end

    issue(:error, "#{label} is missing or escapes the skill directory: #{path.inspect}", line)
  end
end

if $PROGRAM_NAME == __FILE__
  paths = ARGV.empty? ? Dir.glob(File.join(SkillValidator::ROOT, "plugins/*/skills/*/")) : ARGV
  files = paths.map { |path| File.directory?(path) ? File.join(path, "SKILL.md") : path }
  if files.empty? || files.any? { |path| File.basename(path) != "SKILL.md" }
    warn "Usage: ruby scripts/validate-skills.rb [skill-directory | SKILL.md ...]"
    exit 2
  end

  validator = SkillValidator.new
  files.each { |file| validator.validate(file) }
  puts "#{files.size} skill(s): #{validator.errors} error(s), #{validator.warnings} warning(s)"
  exit(validator.errors.zero? ? 0 : 1)
end
