use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);
const MANIFEST: &str = r#"{
  "$schema": "../../schemas/v1/plugin.schema.json",
  "name": "addskill-tooling",
  "version": "0.0.0",
  "description": "Fixture",
  "author": {"name": "Example"},
  "license": "MIT"
}"#;

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "addskill-cli-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let fixture = Self(root);
        assert!(Command::new("git")
            .current_dir(&fixture.0)
            .args(["init", "-q"])
            .status()
            .unwrap()
            .success());
        fixture.write(
            "package.json",
            r#"{"name":"addskill","version":"0.0.0","private":true}"#,
        );
        fixture.write(
            "marketplace.json",
            r#"{"$schema":"./schemas/v1/marketplace.schema.json","name":"addskill","displayName":"Fixture","owner":"Example",
                "description":"Synthetic catalog","plugins":["tooling"]}"#,
        );
        fixture.write("plugins/tooling/plugin.json", MANIFEST);
        fixture.write(
            "plugins/tooling/skills/demo/SKILL.md",
            "---\nname: demo\ndescription: Use for a demo. Do not use for production.\n---\n\n# Demo\n\n## Overview\n\n## When to Use\n\n## Core Process\n\n## Common Rationalizations\n\n## Red Flags\n\n## Verification\n",
        );
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        fixture.write(
            "scripts/validate-skills.mjs",
            &format!(
                "process.argv.push({});\nawait import({});\n",
                serde_json::to_string(&fixture.0.join("plugins/tooling/skills/demo")).unwrap(),
                serde_json::to_string(&source.join("scripts/validate-skills.mjs")).unwrap()
            ),
        );
        let validator = serde_json::to_string(&source.join("scripts/marketplace.mjs")).unwrap();
        fixture.write(
            "scripts/marketplace.mjs",
            &format!("import {{ runMarketplace }} from {validator}; runMarketplace(process.cwd(), process.argv.slice(2));\n"),
        );
        fixture
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn run(&self, directory: &str, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_addskill"))
            .current_dir(self.0.join(directory))
            .args(args)
            .output()
            .unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn assert_ok(output: Output) {
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn scaffolds_from_a_nested_directory_without_replacing_an_existing_skill() {
    let f = Fixture::new();
    assert_ok(f.run(
        "plugins/tooling",
        &["init", "skill", "new-skill", "--domain", "tooling"],
    ));
    let path = f.0.join("plugins/tooling/skills/new-skill/SKILL.md");
    let original = fs::read_to_string(&path).unwrap();
    assert!(original.contains("\nname: new-skill\n"));
    let validator = Path::new(env!("CARGO_MANIFEST_DIR")).join("../scripts/validate-skills.mjs");
    assert_ok(
        Command::new("bun")
            .arg(validator)
            .arg(&path)
            .output()
            .unwrap(),
    );
    assert!(!f.run("", &["init", "skill", "new-skill"]).status.success());
    assert_eq!(original, fs::read_to_string(path).unwrap());
    assert!(!f.run("", &["init", "skill", "../escape"]).status.success());
    assert!(!f
        .run("", &["init", "skill", "again", "--domain", "absent"])
        .status
        .success());
}

#[test]
fn validates_the_catalog_without_rewriting_it() {
    let f = Fixture::new();
    assert_ok(f.run("", &["validate"]));
    let raw = r#"{"$schema":"./schemas/v1/marketplace.schema.json","name":"addskill","displayName":"Fixture","owner":"Example",
                "description":"Synthetic catalog","plugins":["unknown"]}"#;
    f.write("marketplace.json", raw);
    let rejected = f.run("", &["validate"]);
    assert!(!rejected.status.success());
    assert!(rejected.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&rejected.stderr);
    assert!(
        stderr.contains("unknown plugin domain: unknown"),
        "{stderr}"
    );
    assert!(!stderr.contains("at checkMarketplace"), "{stderr}");
    assert_eq!(
        fs::read_to_string(f.0.join("marketplace.json")).unwrap(),
        raw
    );
    assert!(!f.0.join(".claude-plugin").exists());
    assert!(!f.0.join(".agents").exists());
}

#[test]
fn refuses_duplicate_names_across_domains() {
    let f = Fixture::new();
    f.write(
        "plugins/knowledge/plugin.json",
        &MANIFEST.replace("addskill-tooling", "addskill-knowledge"),
    );
    fs::create_dir_all(f.0.join("plugins/knowledge/skills")).unwrap();
    let result = f.run("", &["init", "skill", "demo", "--domain", "knowledge"]);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("already exists"));
    assert!(!f.0.join("plugins/knowledge/skills/demo").exists());
}

#[test]
fn uses_addskill_for_the_executable_help_and_errors() {
    let f = Fixture::new();
    let help = f.run("", &["--help"]);
    assert!(help.status.success());
    let help = String::from_utf8_lossy(&help.stdout);
    assert!(help.contains("Usage: addskill"));
    assert!(help.contains("install"));
    assert!(help.contains("validate"));
    assert!(help.contains("completion"));
    let invalid = f.run("", &["unknown"]);
    assert!(!invalid.status.success());
    assert!(invalid.stdout.is_empty());
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("unknown"));
}

#[test]
fn explains_install_flags_and_emits_only_the_completion_script() {
    let f = Fixture::new();
    for command in [
        &["install", "--help"][..],
        &["install", "domain", "--help"][..],
    ] {
        let output = f.run("", command);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let help = String::from_utf8_lossy(&output.stdout);
        for flag in ["--client", "--rev", "--tag", "--source"] {
            assert!(help.contains(flag), "{help}");
        }
    }
    for shell in ["bash", "zsh", "fish"] {
        let output = f.run("", &["completion", shell]);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let script = String::from_utf8_lossy(&output.stdout);
        for value in [
            "addskill",
            "install",
            "update",
            "claude",
            "codex",
            "gemini",
            "cursor",
            "grok",
            "antigravity",
        ] {
            assert!(script.contains(value), "{shell}: missing {value}");
        }
        assert!(!script.starts_with("Generated"));
    }
}

#[test]
fn explains_missing_install_flags_without_printing_a_success_message() {
    let f = Fixture::new();
    let output = f.run("", &["install", "demo"]);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("--client"), "{error}");
    assert!(error.contains("--rev"), "{error}");
}

#[test]
fn reports_the_installed_cli_version() {
    let f = Fixture::new();
    let result = f.run("", &["--version"]);
    assert!(result.status.success());
    assert!(result.stderr.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&result.stdout),
        concat!("addskill ", env!("CARGO_PKG_VERSION"), "\n")
    );
}

#[test]
fn interactive_forms_fail_closed_without_a_terminal() {
    let f = Fixture::new();
    let url = "https://github.com/example/team/blob/main/plugin.json";
    for args in [&[url][..], &["to", "claude", url][..]] {
        let output = f.run("", args);
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(
            error.contains("Interactive install requires a terminal"),
            "{error}"
        );
    }
    assert!(!f.0.join(".claude").exists());
    assert!(!f.0.join(".agents").exists());
}
