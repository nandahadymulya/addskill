use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn git(dir: &Path, args: &[&str]) -> String {
    let result = Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap().trim().to_owned()
}

fn install(project: &Path, source: &Path, rev: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_addskill"))
        .current_dir(project)
        .arg("install")
        .args(args)
        .args(["--rev", rev, "--source"])
        .arg(source)
        .output()
        .unwrap()
}

fn fixture() -> (tempfile::TempDir, tempfile::TempDir, String) {
    let repo = tempfile::Builder::new()
        .prefix("addskill source ")
        .tempdir()
        .unwrap();
    let project = tempfile::tempdir().unwrap();
    let p = repo.path();
    git(p, &["init", "-q"]);
    git(p, &["config", "core.autocrlf", "false"]);
    fs::write(
        p.join("marketplace.json"),
        r#"{"name":"addskill","plugins":["knowledge"]}"#,
    )
    .unwrap();
    for (domain, skill) in [
        ("knowledge", "one"),
        ("knowledge", "two"),
        ("unlisted", "hidden"),
    ] {
        let base = p.join("plugins").join(domain).join("skills").join(skill);
        fs::create_dir_all(base.join("references")).unwrap();
        fs::write(base.join("SKILL.md"), format!("# {skill}\n")).unwrap();
        fs::write(base.join("references/format.md"), "Pinned content\n").unwrap();
    }
    git(p, &["add", "."]);
    git(
        p,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "Fixture",
        ],
    );
    let sha = git(p, &["rev-parse", "HEAD"]);
    (repo, project, sha)
}

#[test]
fn installs_the_exact_pinned_skill_and_its_references_for_codex() {
    let (repo, project, rev) = fixture();
    fs::write(
        repo.path()
            .join("plugins/knowledge/skills/one/references/format.md"),
        "Dirty source\n",
    )
    .unwrap();
    let result = install(
        project.path(),
        repo.path(),
        &rev,
        &["one", "--client", "codex"],
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(result.stderr.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&result.stdout),
        format!(
            "Installed one for Codex\n  Path: {}\n  Commit: {rev}\n",
            Path::new(".agents").join("skills").join("one").display()
        )
    );
    let dest = project.path().join(".agents/skills");
    assert_eq!(
        fs::read_to_string(dest.join("one/references/format.md")).unwrap(),
        "Pinned content\n"
    );
    assert!(!dest.join("two").exists());
    let fail = install(
        project.path(),
        repo.path(),
        &rev,
        &["hidden", "--client", "codex"],
    );
    assert!(!fail.status.success());
    assert!(fail.stdout.is_empty());
}

#[test]
fn installs_domains_for_claude_and_never_overwrites_or_partially_installs_on_collision() {
    let (repo, project, rev) = fixture();
    let root = project.path().join(".claude/skills");
    fs::create_dir_all(root.join("two")).unwrap();
    fs::write(root.join("two/SKILL.md"), "Keep me").unwrap();
    let result = install(
        project.path(),
        repo.path(),
        &rev,
        &["domain", "knowledge", "--client", "claude"],
    );
    assert!(!result.status.success());
    assert!(!root.join("one").exists());
    assert_eq!(
        fs::read_to_string(root.join("two/SKILL.md")).unwrap(),
        "Keep me"
    );
    fs::remove_dir_all(root.join("two")).unwrap();
    let result = install(
        project.path(),
        repo.path(),
        &rev,
        &["domain", "knowledge", "--client", "claude"],
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(root.join("one/SKILL.md").is_file());
    assert!(root.join("two/SKILL.md").is_file());
}

#[cfg(unix)]
#[test]
fn rejects_unpinned_refs_and_linked_destination() {
    let (repo, project, rev) = fixture();
    let dest = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(dest.path(), project.path().join(".agents")).unwrap();
    assert!(!install(
        project.path(),
        repo.path(),
        "HEAD",
        &["one", "--client", "codex"]
    )
    .status
    .success());
    assert!(!install(
        project.path(),
        repo.path(),
        &rev,
        &["one", "--client", "codex"]
    )
    .status
    .success());
    assert!(!dest.path().join("skills").exists());
}

#[cfg(unix)]
#[test]
fn rejects_links_from_the_bundle_and_does_not_execute_regular_scripts() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let (repo, project, _) = fixture();
    let package = repo.path().join("plugins/knowledge/skills/one");
    let script = package.join("helper");
    fs::write(&script, "#!/bin/sh\ntouch SHOULD_NOT_RUN\n").unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    symlink("SKILL.md", package.join("linked")).unwrap();
    git(repo.path(), &["add", "."]);
    git(
        repo.path(),
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "Link and script",
        ],
    );
    let rev = git(repo.path(), &["rev-parse", "HEAD"]);
    let result = install(
        project.path(),
        repo.path(),
        &rev,
        &["one", "--client", "codex"],
    );
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("Only regular files"));
    assert!(!project.path().join(".agents").exists());

    git(
        repo.path(),
        &["rm", "-q", "plugins/knowledge/skills/one/linked"],
    );
    git(
        repo.path(),
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "Remove link",
        ],
    );
    let rev = git(repo.path(), &["rev-parse", "HEAD"]);
    let result = install(
        project.path(),
        repo.path(),
        &rev,
        &["one", "--client", "codex"],
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let skill = project.path().join(".agents/skills/one");
    assert!(!project.path().join("SHOULD_NOT_RUN").exists());
    assert!(!skill.join("SHOULD_NOT_RUN").exists());
    assert_ne!(
        fs::metadata(skill.join("helper"))
            .unwrap()
            .permissions()
            .mode()
            & 0o100,
        0
    );
}

#[test]
fn installs_for_each_client_without_duplicate_packages_in_the_shared_directory() {
    let (repo, _, rev) = fixture();
    for (client, location) in [
        ("codex", ".agents/skills"),
        ("claude", ".claude/skills"),
        ("gemini", ".agents/skills"),
        ("cursor", ".agents/skills"),
        ("antigravity", ".agents/skills"),
        ("grok", ".grok/skills"),
    ] {
        let project = tempfile::tempdir().unwrap();
        let result = install(
            project.path(),
            repo.path(),
            &rev,
            &["one", "--client", client],
        );
        assert!(
            result.status.success(),
            "{client}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        let skill = project.path().join(location).join("one");
        assert!(skill.join("SKILL.md").is_file(), "{client}");
        assert!(skill.join("references/format.md").is_file(), "{client}");
        assert_eq!(fs::read_dir(project.path()).unwrap().count(), 1, "{client}");
        if location == ".agents/skills" && client != "codex" {
            let repeated = install(
                project.path(),
                repo.path(),
                &rev,
                &["one", "--client", "codex"],
            );
            assert!(!repeated.status.success(), "{client}");
            assert!(String::from_utf8_lossy(&repeated.stderr).contains("refusing to overwrite"));
        }
    }
}
