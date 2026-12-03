use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);
const MANIFEST: &str = r#"{
  "$schema": "../../schemas/v1/plugin.schema.json",
  "name": "skillkit-tooling",
  "version": "0.0.0",
  "description": "Fixture",
  "author": {"name": "Example"},
  "license": "MIT"
}"#;

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "skillkit-cli-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let fixture = Self(root);
        fixture.write(
            "package.json",
            r#"{"name":"skillkit","version":"0.0.0","private":true}"#,
        );
        fixture.write(
            "marketplace.json",
            r#"{"$schema":"./schemas/v1/marketplace.schema.json","name":"fixture","displayName":"Fixture","owner":"Example",
                "description":"Synthetic catalog","plugins":["tooling"]}"#,
        );
        fixture.write("plugins/tooling/plugin.json", MANIFEST);
        fixture.write(
            "plugins/tooling/skills/demo/SKILL.md",
            "---\nname: demo\ndescription: Use for a demo. Do not use for production.\n---\n\n# Demo\n",
        );
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        for path in [
            "scripts/validate-skills.rb",
            "scripts/validation/skills.yml",
        ] {
            fixture.write(path, &fs::read_to_string(source.join(path)).unwrap());
        }
        let validator = serde_json::to_string(&source.join("scripts/marketplace.mjs")).unwrap();
        fixture.write(
            "scripts/marketplace.mjs",
            &format!("import {{ checkMarketplace }} from {validator}; checkMarketplace(process.cwd());\n"),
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
    assert!(!f.run("", &["init", "skill", "new-skill"]).status.success());
    assert_eq!(original, fs::read_to_string(path).unwrap());
    assert!(!f.run("", &["init", "skill", "../escape"]).status.success());
    assert!(!f
        .run("", &["init", "skill", "again", "--domain", "absent"])
        .status
        .success());
}

#[test]
fn checks_the_catalog_without_rewriting_it() {
    let f = Fixture::new();
    assert_ok(f.run("", &["check"]));
    let raw = r#"{"$schema":"./schemas/v1/marketplace.schema.json","name":"skillkit","displayName":"Fixture","owner":"Example",
                "description":"Synthetic catalog","plugins":["unknown"]}"#;
    f.write("marketplace.json", raw);
    assert!(!f.run("", &["check"]).status.success());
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
        &MANIFEST.replace("skillkit-tooling", "skillkit-knowledge"),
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
    assert!(help.contains("addskill install"));
    assert!(help.contains("addskill check"));
    let invalid = f.run("", &["unknown"]);
    assert!(!invalid.status.success());
    assert!(String::from_utf8_lossy(&invalid.stderr).starts_with("addskill:"));
}
