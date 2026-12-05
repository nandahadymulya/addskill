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
        fs::write(
            base.join("SKILL.md"),
            format!("---\nname: {skill}\ndescription: Fixture.\n---\n\n# {skill}\n"),
        )
        .unwrap();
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

fn commit_catalog(repo: &Path, plugins: serde_json::Value) -> String {
    let marketplace = serde_json::json!({
        "name": "addskill",
        "owner": { "name": "Fixture" },
        "plugins": plugins,
    });
    fs::write(repo.join("marketplace.json"), marketplace.to_string()).unwrap();
    git(repo, &["add", "marketplace.json"]);
    git(
        repo,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "Update catalog fixture",
        ],
    );
    git(repo, &["rev-parse", "HEAD"])
}

#[test]
fn installs_from_an_object_catalog_and_limits_it_to_listed_domains() {
    let (repo, project, _) = fixture();
    let rev = commit_catalog(
        repo.path(),
        serde_json::json!([{ "name": "addskill-knowledge", "source": "./plugins/knowledge" }]),
    );
    let result = install(
        project.path(),
        repo.path(),
        &rev,
        &["domain", "knowledge", "--client", "codex"],
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(project.path().join(".agents/skills/one/SKILL.md").is_file());
    assert!(project.path().join(".agents/skills/two/SKILL.md").is_file());
    assert!(!project.path().join(".agents/skills/hidden").exists());
}

#[test]
fn refuses_mismatched_unsafe_or_duplicate_catalog_objects_before_installing() {
    let (repo, project, _) = fixture();
    for plugins in [
        serde_json::json!([{ "name": "addskill-knowledge", "source": "./plugins/../knowledge" }]),
        serde_json::json!([{ "name": "addskill-other", "source": "./plugins/knowledge" }]),
        serde_json::json!([{ "name": "addskill-knowledge", "source": "https://example.invalid" }]),
        serde_json::json!(["knowledge", { "name": "addskill-knowledge", "source": "./plugins/knowledge" }]),
    ] {
        let rev = commit_catalog(repo.path(), plugins);
        let result = install(
            project.path(),
            repo.path(),
            &rev,
            &["one", "--client", "codex"],
        );
        assert!(!result.status.success());
        let message = String::from_utf8_lossy(&result.stderr);
        assert!(
            message.to_ascii_lowercase().contains("marketplace"),
            "{message}"
        );
        assert!(!project.path().join(".agents").exists());
    }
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

fn cli(project: &Path, source: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_addskill"))
        .current_dir(project)
        .args(args)
        .arg("--source")
        .arg(source)
        .output()
        .unwrap()
}

fn ok(result: Output) -> String {
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap()
}

fn tag_update(repo: &Path) -> String {
    git(repo, &["tag", "v0.1.0"]);
    let skill = repo.join("plugins/knowledge/skills/one");
    fs::write(skill.join("SKILL.md"), "# Updated\n").unwrap();
    fs::remove_file(skill.join("references/format.md")).unwrap();
    fs::write(skill.join("references/new.md"), "# New\n").unwrap();
    git(repo, &["add", "."]);
    git(
        repo,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "Upgrade fixture",
        ],
    );
    git(
        repo,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "tag",
            "-a",
            "v0.2.0",
            "-m",
            "Annotated fixture",
        ],
    );
    git(repo, &["rev-parse", "HEAD"])
}

#[test]
fn resolves_stable_tags_and_previews_then_applies_updates() {
    let (repo, project, prior) = fixture();
    let head = tag_update(repo.path());
    let installed = project.path().join(".agents/skills/one");
    let install_args = ["install", "one", "--client", "codex", "--tag", "v0.1.0"];
    assert!(ok(cli(project.path(), repo.path(), &install_args)).contains(&prior));
    let pin = installed.join(".addskill.json");
    let before = fs::read_to_string(&pin).unwrap();
    assert!(before.contains(&prior));
    assert!(!before.contains(&repo.path().display().to_string()));
    let update = ["update", "one", "--client", "codex", "--tag", "v0.2.0"];
    let preview = ok(cli(project.path(), repo.path(), &update));
    for label in ["Preview only", "Change:", "Add:", "Remove:", &head] {
        assert!(preview.contains(label), "{preview}");
    }
    assert_eq!(fs::read_to_string(&pin).unwrap(), before);
    assert_eq!(
        fs::read_to_string(installed.join("SKILL.md")).unwrap(),
        "---\nname: one\ndescription: Fixture.\n---\n\n# one\n"
    );
    let apply = [&update[..], &["--apply"]].concat();
    assert!(ok(cli(project.path(), repo.path(), &apply)).contains("Updated one"));
    assert!(fs::read_to_string(&pin).unwrap().contains(&head));
    assert!(!installed.join("references/format.md").exists());
    assert!(installed.join("references/new.md").exists());
    assert!(ok(cli(project.path(), repo.path(), &apply)).contains("already points to"));
}

#[test]
fn refuses_to_overwrite_local_edits_or_untracked_files() {
    let (repo, project, _) = fixture();
    tag_update(repo.path());
    ok(cli(
        project.path(),
        repo.path(),
        &["install", "one", "--client", "codex", "--tag", "v0.1.0"],
    ));
    let skill = project.path().join(".agents/skills/one");
    let apply = [
        "update", "one", "--client", "codex", "--tag", "v0.2.0", "--apply",
    ];
    for name in ["SKILL.md", "local.md"] {
        let path = skill.join(name);
        fs::write(&path, "Keep this").unwrap();
        let result = cli(project.path(), repo.path(), &apply);
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains("Local changes"));
        assert_eq!(fs::read_to_string(path).unwrap(), "Keep this");
        fs::write(
            skill.join("SKILL.md"),
            "---\nname: one\ndescription: Fixture.\n---\n\n# one\n",
        )
        .unwrap();
    }
}

#[test]
fn migrates_a_legacy_install_only_when_the_baseline_tag_matches() {
    let (repo, project, prior) = fixture();
    tag_update(repo.path());
    ok(install(
        project.path(),
        repo.path(),
        &prior,
        &["one", "--client", "claude"],
    ));
    let pin = project.path().join(".claude/skills/one/.addskill.json");
    fs::remove_file(&pin).unwrap();
    let update = [
        "update", "one", "--client", "claude", "--tag", "v0.2.0", "--apply",
    ];
    assert!(!cli(project.path(), repo.path(), &update).status.success());
    let wrong = [&update[..], &["--from-tag", "v0.2.0"]].concat();
    assert!(!cli(project.path(), repo.path(), &wrong).status.success());
    assert!(!pin.exists());
    let correct = [&update[..], &["--from-tag", "v0.1.0"]].concat();
    ok(cli(project.path(), repo.path(), &correct));
    assert!(pin.exists());
}

#[test]
fn refuses_non_release_refs_and_accepts_only_one_install_selector() {
    let (repo, project, prior) = fixture();
    tag_update(repo.path());
    for tag in [
        "HEAD",
        "refs/tags/v0.1.0",
        "v00.1.0",
        "v0.1.0-rc.1",
        "v0.9.9",
    ] {
        assert!(
            !cli(
                project.path(),
                repo.path(),
                &["install", "one", "--client", "codex", "--tag", tag,]
            )
            .status
            .success(),
            "{tag}"
        );
    }
    assert!(!cli(
        project.path(),
        repo.path(),
        &["install", "one", "--client", "codex", "--tag", "v0.1.0", "--rev", &prior,]
    )
    .status
    .success());
    assert!(!project.path().join(".agents").exists());
}

fn write_manifest(project: &Path, dependencies: serde_json::Value) {
    let manifest = serde_json::json!({
        "$schema": "../../schemas/v1/plugin.schema.json",
        "name": "team-brain",
        "version": "0.1.0",
        "description": "Fixture",
        "author": { "name": "Fixture" },
        "license": "MIT",
        "dependencies": dependencies,
    });
    fs::write(project.join("plugin.json"), manifest.to_string()).unwrap();
}

fn sync_fixture(project: &Path, source: &Path, client: &str, apply: bool) -> Output {
    let mut args = vec!["sync", "--client", client, "--manifest", "plugin.json"];
    if apply {
        args.push("--apply");
    }
    cli(project, source, &args)
}

#[test]
fn manifest_sync_previews_and_installs_only_the_selected_skill() {
    let (repo, project, _) = fixture();
    git(repo.path(), &["tag", "v0.1.0"]);
    write_manifest(
        project.path(),
        serde_json::json!([{
            "marketplace": "addskill", "version": "0.1.0", "skill": "one",
            "expose": { "one": "team-brain" },
        }]),
    );
    let preview = ok(sync_fixture(project.path(), repo.path(), "claude", false));
    assert!(preview.contains("Would install one 0.1.0"));
    assert!(!project.path().join(".claude").exists());
    ok(sync_fixture(project.path(), repo.path(), "claude", true));
    let skills = project.path().join(".claude/skills");
    assert_eq!(fs::read_dir(&skills).unwrap().count(), 1);
    let text = fs::read_to_string(skills.join("team-brain/SKILL.md")).unwrap();
    assert!(text.contains("name: team-brain\n"));
    assert!(text.contains("user-invocable: true\n"));
    assert!(skills.join("team-brain/references/format.md").is_file());
    assert!(!sync_fixture(project.path(), repo.path(), "claude", true)
        .status
        .success());
}

#[test]
fn manifest_sync_selects_a_domain_and_rejects_invalid_dependencies_before_writing() {
    let (repo, project, _) = fixture();
    git(repo.path(), &["tag", "v0.1.0"]);
    let dep =
        serde_json::json!({"marketplace": "addskill", "version": "0.1.0", "domain": "knowledge"});
    for bad in [
        serde_json::json!([{"marketplace": "addskill", "version": "0.1.0", "domain": "knowledge", "skill": "one"}]),
        serde_json::json!([{"marketplace": "addskill", "version": "^0.1.0", "domain": "knowledge"}]),
        serde_json::json!([{"marketplace": "addskill", "version": "0.1.0", "skill": "one", "expose": {"two": "wrong"}}]),
        serde_json::json!([dep.clone(), dep.clone()]),
    ] {
        write_manifest(project.path(), bad);
        assert!(!sync_fixture(project.path(), repo.path(), "codex", true)
            .status
            .success());
        assert!(!project.path().join(".agents").exists());
    }
    write_manifest(project.path(), serde_json::json!([dep]));
    ok(sync_fixture(project.path(), repo.path(), "codex", true));
    let skills = project.path().join(".agents/skills");
    assert_eq!(fs::read_dir(&skills).unwrap().count(), 2);
    assert!(!fs::read_to_string(skills.join("one/SKILL.md"))
        .unwrap()
        .contains("user-invocable"));
}

const MIT: &str = "licenses/addskill/LICENSE";

fn commit_all(repo: &Path, message: &str) {
    git(repo, &["add", "."]);
    git(
        repo,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            message,
        ],
    );
}

/// Tags v0.1.0 and v0.2.0 of a licensed catalog whose `one` skill keeps valid frontmatter.
fn tag_licensed_releases(repo: &Path) {
    fs::write(repo.join("LICENSE"), "Terms 1\n").unwrap();
    commit_all(repo, "License");
    git(repo, &["tag", "v0.1.0"]);
    let skill = repo.join("plugins/knowledge/skills/one");
    fs::write(
        skill.join("SKILL.md"),
        "---\nname: one\ndescription: Fixture.\n---\n\n# Updated\n",
    )
    .unwrap();
    fs::write(repo.join("LICENSE"), "Terms 2\n").unwrap();
    commit_all(repo, "Release");
    git(repo, &["tag", "v0.2.0"]);
}

fn update(project: &Path, source: &Path, skill: &str, client: &str, extra: &[&str]) -> Output {
    let mut args = vec!["update", skill, "--client", client, "--tag", "v0.2.0"];
    args.extend(extra);
    cli(project, source, &args)
}

#[test]
fn updates_a_synced_skill_under_its_upstream_name() {
    for (client, root, flag) in [
        ("codex", ".agents", None),
        ("claude", ".claude", Some("user-invocable: false\n")),
    ] {
        let (repo, project, _) = fixture();
        tag_licensed_releases(repo.path());
        write_manifest(
            project.path(),
            serde_json::json!([{"marketplace": "addskill", "version": "0.1.0", "skill": "one"}]),
        );
        ok(sync_fixture(project.path(), repo.path(), client, true));
        let skill = project.path().join(root).join("skills/one");
        ok(update(
            project.path(),
            repo.path(),
            "one",
            client,
            &["--apply"],
        ));
        let text = fs::read_to_string(skill.join("SKILL.md")).unwrap();
        assert!(text.contains("# Updated"), "{text}");
        assert_eq!(text.contains("user-invocable"), flag.is_some(), "{text}");
        assert!(text.contains(flag.unwrap_or("name: one\n")), "{text}");
        assert_eq!(fs::read_to_string(skill.join(MIT)).unwrap(), "Terms 2\n");
    }
}

#[test]
fn updates_each_skill_synced_from_a_domain_and_keeps_its_visibility() {
    let (repo, project, _) = fixture();
    tag_licensed_releases(repo.path());
    write_manifest(
        project.path(),
        serde_json::json!([{
            "marketplace": "addskill", "version": "0.1.0", "domain": "knowledge",
            "expose": {"one": "team-one"},
        }]),
    );
    ok(sync_fixture(project.path(), repo.path(), "claude", true));
    let skills = project.path().join(".claude/skills");
    let read = |path: &str| fs::read_to_string(skills.join(path)).unwrap();
    let apply = |skill: &str| {
        ok(update(
            project.path(),
            repo.path(),
            skill,
            "claude",
            &["--apply"],
        ))
    };
    let untouched = [read("two/SKILL.md"), read("two/.addskill.json")];

    assert!(apply("team-one").contains("Updated team-one"));
    assert_eq!(
        read("team-one/SKILL.md"),
        "---\nname: team-one\ndescription: Fixture.\nuser-invocable: true\n---\n\n# Updated\n"
    );
    assert_eq!(read(&format!("team-one/{MIT}")), "Terms 2\n");
    assert_eq!(
        [read("two/SKILL.md"), read("two/.addskill.json")],
        untouched
    );
    assert_eq!(read(&format!("two/{MIT}")), "Terms 1\n");

    assert!(apply("two").contains("Updated two"));
    assert_eq!(read("two/SKILL.md"), untouched[0]);
    assert!(read("two/SKILL.md").contains("user-invocable: false\n"));
    assert_eq!(read(&format!("two/{MIT}")), "Terms 2\n");
    assert!(apply("two").contains("already points to"));
}

#[test]
fn updates_an_aliased_claude_skill_and_keeps_refusing_local_edits() {
    let (repo, project, _) = fixture();
    tag_licensed_releases(repo.path());
    write_manifest(
        project.path(),
        serde_json::json!([{
            "marketplace": "addskill", "version": "0.1.0", "skill": "one",
            "expose": {"one": "team-brain"},
        }]),
    );
    ok(sync_fixture(project.path(), repo.path(), "claude", true));
    let skill = project.path().join(".claude/skills/team-brain");
    let installed = fs::read_to_string(skill.join("SKILL.md")).unwrap();
    let apply = |project: &Path| update(project, repo.path(), "team-brain", "claude", &["--apply"]);

    fs::write(skill.join("SKILL.md"), "Keep this").unwrap();
    let result = apply(project.path());
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("Local changes at SKILL.md"));
    fs::write(skill.join("SKILL.md"), &installed).unwrap();

    let preview = ok(update(
        project.path(),
        repo.path(),
        "team-brain",
        "claude",
        &[],
    ));
    assert!(preview.contains("Change: SKILL.md"), "{preview}");
    assert_eq!(
        fs::read_to_string(skill.join("SKILL.md")).unwrap(),
        installed
    );
    assert!(ok(apply(project.path())).contains("Updated team-brain"));
    assert_eq!(
        fs::read_to_string(skill.join("SKILL.md")).unwrap(),
        "---\nname: team-brain\ndescription: Fixture.\nuser-invocable: true\n---\n\n# Updated\n"
    );
    assert!(ok(apply(project.path())).contains("already points to"));
}

#[test]
fn install_ships_the_license_and_upgrades_records_that_predate_it() {
    let (repo, project, _) = fixture();
    tag_licensed_releases(repo.path());
    let prior = git(repo.path(), &["rev-parse", "v0.1.0"]);
    let skill = project.path().join(".agents/skills/one");
    let install_args = ["install", "one", "--client", "codex", "--tag", "v0.1.0"];
    ok(cli(project.path(), repo.path(), &install_args));
    assert_eq!(fs::read_to_string(skill.join(MIT)).unwrap(), "Terms 1\n");

    // Rebuild what earlier releases wrote: no notices, with or without a version 1 pin.
    for (pin, extra) in [
        (
            Some(serde_json::json!({"version": 1, "commit": prior, "local": true})),
            vec!["--apply"],
        ),
        (None, vec!["--from-tag", "v0.1.0", "--apply"]),
    ] {
        fs::remove_dir_all(&skill).unwrap();
        ok(cli(project.path(), repo.path(), &install_args));
        fs::remove_dir_all(skill.join("licenses")).unwrap();
        match pin {
            Some(pin) => fs::write(skill.join(".addskill.json"), pin.to_string()).unwrap(),
            None => fs::remove_file(skill.join(".addskill.json")).unwrap(),
        }
        let output = ok(update(project.path(), repo.path(), "one", "codex", &extra));
        assert!(output.contains("Add: "), "{output}");
        assert_eq!(fs::read_to_string(skill.join(MIT)).unwrap(), "Terms 2\n");
    }
}

#[test]
fn explains_how_to_recover_a_skill_synced_without_a_record() {
    let (repo, project, _) = fixture();
    tag_licensed_releases(repo.path());
    write_manifest(
        project.path(),
        serde_json::json!([{
            "marketplace": "addskill", "version": "0.1.0", "skill": "one",
            "expose": {"one": "team-brain"},
        }]),
    );
    ok(sync_fixture(project.path(), repo.path(), "codex", true));
    let skill = project.path().join(".agents/skills/team-brain");
    fs::remove_file(skill.join(".addskill.json")).unwrap();
    for extra in [&["--apply"][..], &["--from-tag", "v0.1.0", "--apply"]] {
        let result = update(project.path(), repo.path(), "team-brain", "codex", extra);
        assert!(!result.status.success());
        let message = String::from_utf8_lossy(&result.stderr);
        assert!(message.contains("addskill sync"), "{message}");
        assert!(!message.contains("Local changes"), "{message}");
        assert!(skill.join(MIT).is_file());
    }
}

#[test]
fn refuses_a_skill_that_claims_the_reserved_notice_path() {
    let (repo, project, _) = fixture();
    let notices = repo
        .path()
        .join("plugins/knowledge/skills/one/licenses/addskill");
    fs::create_dir_all(&notices).unwrap();
    fs::write(notices.join("LICENSE"), "Mine\n").unwrap();
    tag_licensed_releases(repo.path());
    let result = cli(
        project.path(),
        repo.path(),
        &["install", "one", "--client", "codex", "--tag", "v0.1.0"],
    );
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("reserved notice path"));
    assert!(!project.path().join(".agents/skills/one").exists());
}
