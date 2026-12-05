use std::fs;
use std::path::Path;
use std::process::{Command, Output};

/// A checkout whose JavaScript scripts do nothing, so only installability can fail.
fn checkout() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git(root, &["init", "-q"]);
    write(root, "package.json", "{}");
    write(root, "scripts/marketplace.mjs", "");
    write(root, "scripts/validate-skills.mjs", "");
    write(root, ".gitignore", ".DS_Store\n");
    write(
        root,
        "marketplace.json",
        r#"{"name":"addskill","plugins":["tooling"]}"#,
    );
    skill(root, "tooling", "demo", "name: demo");
    dir
}

fn git(root: &Path, args: &[&str]) {
    assert!(Command::new("git")
        .current_dir(root)
        .args(args)
        .status()
        .unwrap()
        .success());
}

fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn skill(root: &Path, domain: &str, name: &str, name_line: &str) {
    write(
        root,
        &format!("plugins/{domain}/skills/{name}/SKILL.md"),
        &format!("---\n{name_line}\ndescription: Fixture.\n---\n\n# Fixture\n"),
    );
}

fn validate(root: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_addskill"))
        .current_dir(root)
        .arg("validate")
        .output()
        .unwrap()
}

fn rejected(root: &Path, expected: &[&str]) {
    let output = validate(root);
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "accepted: {expected:?}");
    for text in expected {
        assert!(error.contains(text), "missing {text:?} in:\n{error}");
    }
}

#[test]
fn accepts_an_installable_working_directory_without_a_commit() {
    let f = checkout();
    write(f.path(), "plugins/tooling/skills/.DS_Store", "ignored");
    let output = validate(f.path());
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("Installable catalog: 1 skill"));
}

#[test]
fn lists_every_installability_problem_with_its_path() {
    let f = checkout();
    let root = f.path();
    write(root, "plugins/tooling/skills/README.md", "stray");
    write(root, "plugins/tooling/skills/demo/references/CON.md", "x");
    skill(root, "tooling", "aux", "name: aux");
    skill(root, "tooling", "domain", "name: domain");
    skill(root, "tooling", "help", "name: help");
    skill(root, "tooling", "commented", "name: commented # note");
    write(root, "plugins/tooling/skills/bare/notes.md", "no SKILL.md");
    let big = fs::File::create(root.join("plugins/tooling/skills/demo/big.bin")).unwrap();
    big.set_len(8 * 1024 * 1024 + 1).unwrap();
    rejected(
        root,
        &[
            "plugins/tooling/skills/README.md",
            "plugins/tooling/skills/demo/references/CON.md",
            "plugins/tooling/skills/aux/SKILL.md",
            "plugins/tooling/skills/domain",
            "plugins/tooling/skills/help",
            "plugins/tooling/skills/commented",
            "plugins/tooling/skills/bare",
            "plugins/tooling/skills/demo/big.bin",
        ],
    );
}

#[cfg(unix)]
#[test]
fn rejects_a_symlink_inside_a_skill() {
    let f = checkout();
    std::os::unix::fs::symlink(
        "SKILL.md",
        f.path().join("plugins/tooling/skills/demo/alias.md"),
    )
    .unwrap();
    rejected(
        f.path(),
        &["Only regular files", "plugins/tooling/skills/demo/alias.md"],
    );
}

#[test]
fn rejects_an_oversize_domain_duplicate_skills_and_an_empty_domain() {
    let f = checkout();
    let root = f.path();
    write(
        root,
        "marketplace.json",
        r#"{"name":"addskill","plugins":["tooling","knowledge","empty"]}"#,
    );
    skill(root, "knowledge", "demo", "name: demo");
    for index in 0..5 {
        let path = root.join(format!("plugins/tooling/skills/demo/part{index}.bin"));
        fs::File::create(path)
            .unwrap()
            .set_len(7 * 1024 * 1024)
            .unwrap();
    }
    rejected(
        root,
        &[
            "plugins/tooling/skills exceeds the total size limit",
            "Duplicate skill in marketplace: demo",
            "plugins/empty/skills has no skills",
        ],
    );
}

#[test]
fn rejects_what_sync_cannot_add_notices_to() {
    let f = checkout();
    write(f.path(), "LICENSE", "terms");
    write(
        f.path(),
        "plugins/tooling/skills/demo/licenses/addskill/LICENSE",
        "mine",
    );
    rejected(
        f.path(),
        &["plugins/tooling/skills/demo/licenses/addskill/LICENSE"],
    );
}

#[test]
fn reports_installability_even_when_another_check_fails() {
    let f = checkout();
    write(f.path(), "scripts/marketplace.mjs", "process.exit(1);");
    write(f.path(), "plugins/tooling/skills/README.md", "stray");
    rejected(
        f.path(),
        &[
            "plugins/tooling/skills/README.md",
            "Marketplace validation failed",
        ],
    );
}

#[test]
fn refuses_to_scaffold_a_reserved_name() {
    let f = checkout();
    write(f.path(), "plugins/tooling/plugin.json", "{}");
    for name in ["domain", "help", "aux"] {
        let output = Command::new(env!("CARGO_BIN_EXE_addskill"))
            .current_dir(f.path())
            .args(["init", "skill", name])
            .output()
            .unwrap();
        assert!(!output.status.success(), "{name}");
    }
}
